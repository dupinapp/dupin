use std::collections::{BTreeMap, HashMap};

use dupin_core::Config;
use toml_edit::{Array, ArrayOfTables, DocumentMut, InlineTable, Item, RawString, Table, TableLike, Value};

pub(super) fn edit(source: &str, before: &Config, after: &Config) -> Result<String, String> {
    const ENCODE: &str = "could not encode config.toml";
    let mut document: DocumentMut = source.parse().map_err(|_| "could not edit config.toml")?;
    let values = |config: &Config| toml::Table::try_from(config).map_err(|_| ENCODE);
    let in_declaration_order: DocumentMut = toml::to_string(after)
        .ok()
        .and_then(|source| source.parse().ok())
        .ok_or(ENCODE)?;
    let after_values = values(after)?;
    let mut save = Save {
        after,
        after_values: &after_values,
        path: Vec::new(),
    };
    save.apply(
        document.as_table_mut(),
        true,
        &values(before)?,
        &after_values,
        in_declaration_order.as_table(),
    );
    let edited = document.to_string();
    match Guard::check(source, &edited, after) {
        Ok(()) => Ok(edited),
        Err(Lost::Unmatched { array, key }) => Err(format!(
            "could not save config.toml: Dupin can't tell which entry of {array} holds {key}, a key it doesn't know, after this change; make the change in config.toml"
        )),
        Err(Lost::Unsaved) => Err(ENCODE.into()),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Segment {
    Key(String),
    Index(usize),
}

fn dotted(path: &[Segment]) -> String {
    let mut text = String::new();
    for segment in path {
        match segment {
            Segment::Key(key) => {
                if !text.is_empty() {
                    text.push('.');
                }
                let bare = !key.is_empty()
                    && key
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
                if bare {
                    text.push_str(key);
                } else {
                    text.push_str(&format!("{key:?}"));
                }
            }
            Segment::Index(index) => text.push_str(&format!("[{index}]")),
        }
    }
    text
}

#[derive(Debug, PartialEq)]
enum Lost {
    Unmatched { array: String, key: String },
    Unsaved,
}

#[derive(Clone, Copy)]
struct Node<'a> {
    full: &'a toml::Value,
    known: &'a toml::Value,
    values: Option<&'a toml::Value>,
}

impl<'a> Node<'a> {
    fn of((full, known, values, _): &'a Read) -> Self {
        Self {
            full,
            known,
            values: Some(values),
        }
    }

    fn child(self, key: &str) -> Option<Node<'a>> {
        Some(Node {
            full: self.full.get(key)?,
            known: self.known.get(key)?,
            values: self.values.and_then(|values| values.get(key)),
        })
    }

    fn unknown(self) -> Option<Vec<Segment>> {
        first_unknown(self.full, self.known)
    }
}

fn first_unknown(full: &toml::Value, known: &toml::Value) -> Option<Vec<Segment>> {
    let within =
        |segment: Segment, inner: Option<Vec<Segment>>| inner.map(|inner| [vec![segment], inner].concat());
    match (full, known) {
        (toml::Value::Table(full), toml::Value::Table(known)) => {
            full.iter().find_map(|(key, value)| match known.get(key) {
                None => Some(vec![Segment::Key(key.clone())]),
                Some(known) => within(Segment::Key(key.clone()), first_unknown(value, known)),
            })
        }
        (toml::Value::Array(full), toml::Value::Array(known)) => full
            .iter()
            .zip(known)
            .enumerate()
            .find_map(|(index, (value, known))| within(Segment::Index(index), first_unknown(value, known))),
        _ => None,
    }
}

fn text(value: &toml::Value) -> String {
    value.to_string()
}

struct Guard<'a> {
    after: &'a Config,
    edited: &'a toml::Value,
    path: Vec<Segment>,
}

type Read = (toml::Value, toml::Value, toml::Value, Config);

impl Guard<'_> {
    fn check(source: &str, edited: &str, after: &Config) -> Result<(), Lost> {
        let read = |text: &str| -> Option<Read> {
            let full: toml::Table = toml::from_str(text).ok()?;
            let known = super::layers::known(text).ok()?;
            let values = toml::Table::try_from(&known.config).ok()?;
            Some((
                toml::Value::Table(full),
                toml::Value::Table(known.table),
                toml::Value::Table(values),
                known.config,
            ))
        };
        let (Some(source), Some(edited)) = (read(source), read(edited)) else {
            return Err(Lost::Unsaved);
        };
        if edited.3 != *after {
            return Err(Lost::Unsaved);
        }
        let mut guard = Guard {
            after,
            edited: &edited.0,
            path: Vec::new(),
        };
        guard.compare(Node::of(&source), Some(Node::of(&edited)))
    }

    fn at<T>(&mut self, segment: Segment, check: impl FnOnce(&mut Self) -> T) -> T {
        self.path.push(segment);
        let result = check(self);
        self.path.pop();
        result
    }

    fn compare(&mut self, source: Node, edited: Option<Node>) -> Result<(), Lost> {
        if source.unknown().is_none() && edited.is_none_or(|edited| edited.unknown().is_none()) {
            return Ok(());
        }
        match source.full {
            toml::Value::Table(_) => self.table(source, edited),
            toml::Value::Array(_) => self.entries(source, edited),
            _ => Err(Lost::Unsaved),
        }
    }

    fn table(&mut self, source: Node, edited: Option<Node>) -> Result<(), Lost> {
        let (toml::Value::Table(full), toml::Value::Table(known)) = (source.full, source.known) else {
            return Err(Lost::Unsaved);
        };
        let tables = match edited.map(|edited| (edited.full, edited.known)) {
            None => None,
            Some((toml::Value::Table(full), toml::Value::Table(known))) => Some((full, known)),
            Some(_) => return Err(Lost::Unsaved),
        };
        let mut keepable = None;
        for (key, value) in full {
            if known.contains_key(key) {
                let source = source.child(key).ok_or(Lost::Unsaved)?;
                let edited = edited.and_then(|edited| edited.child(key));
                self.at(Segment::Key(key.clone()), |guard| guard.compare(source, edited))?;
                continue;
            }
            let kept = match tables {
                Some((edited_full, edited_known)) => {
                    !edited_known.contains_key(key)
                        && edited_full.get(key).is_some_and(|kept| text(kept) == text(value))
                }
                None => !*keepable.get_or_insert_with(|| self.keepable()),
            };
            if !kept {
                return Err(Lost::Unsaved);
            }
        }
        let Some((edited_full, edited_known)) = tables else {
            return Ok(());
        };
        let gained = edited_full.iter().any(|(key, value)| {
            !full.contains_key(key)
                && edited_known
                    .get(key)
                    .is_none_or(|known| first_unknown(value, known).is_some())
        });
        if gained {
            return Err(Lost::Unsaved);
        }
        Ok(())
    }

    fn keepable(&self) -> bool {
        let mut probe = self.edited.clone();
        let mut slot = &mut probe;
        for segment in &self.path {
            slot = match (slot, segment) {
                (toml::Value::Table(table), Segment::Key(key)) => table
                    .entry(key.as_str())
                    .or_insert_with(|| toml::Value::Table(toml::Table::new())),
                (toml::Value::Array(entries), Segment::Index(index)) => match entries.get_mut(*index) {
                    Some(entry) => entry,
                    None => return false,
                },
                _ => return false,
            };
        }
        toml::to_string(&probe)
            .ok()
            .and_then(|probe| super::layers::known(&probe).ok())
            .is_some_and(|probe| probe.config == *self.after)
    }

    fn entries(&mut self, source: Node, edited: Option<Node>) -> Result<(), Lost> {
        let (toml::Value::Array(full), toml::Value::Array(known)) = (source.full, source.known) else {
            return Err(Lost::Unsaved);
        };
        let (edited_full, edited_known): (&[toml::Value], &[toml::Value]) =
            match edited.map(|edited| (edited.full, edited.known)) {
                None => (&[], &[]),
                Some((toml::Value::Array(full), toml::Value::Array(known))) => {
                    (full.as_slice(), known.as_slice())
                }
                Some(_) => return Err(Lost::Unsaved),
            };
        let contents = |known: &'_ [toml::Value], values: Option<&'_ toml::Value>| {
            values
                .and_then(toml::Value::as_array)
                .filter(|values| values.len() == known.len())
                .map_or(known.to_vec(), Clone::clone)
        };
        let olds = contents(known, source.values);
        let news = contents(edited_known, edited.and_then(|edited| edited.values));
        if full.len() != known.len() || edited_full.len() != edited_known.len() {
            return Err(Lost::Unsaved);
        }
        let sources = pair(&olds, &news);
        let mut targets = vec![None; olds.len()];
        for (place, source) in sources.iter().enumerate() {
            if let Some(index) = source {
                targets[*index] = Some(place);
            }
        }
        let added = sources.contains(&None);
        for (index, target) in targets.into_iter().enumerate() {
            let entry = Node {
                full: &full[index],
                known: &known[index],
                values: olds.get(index),
            };
            match target {
                Some(place) => {
                    let other = Node {
                        full: &edited_full[place],
                        known: &edited_known[place],
                        values: news.get(place),
                    };
                    self.at(Segment::Index(place), |guard| guard.compare(entry, Some(other)))?;
                }
                None => {
                    if added && let Some(key) = entry.unknown() {
                        return Err(Lost::Unmatched {
                            array: dotted(&self.path),
                            key: dotted(&key),
                        });
                    }
                }
            }
        }
        let gained = sources.iter().enumerate().any(|(place, source)| {
            source.is_none() && first_unknown(&edited_full[place], &edited_known[place]).is_some()
        });
        if gained {
            return Err(Lost::Unsaved);
        }
        Ok(())
    }
}

fn pair(before: &[toml::Value], after: &[toml::Value]) -> Vec<Option<usize>> {
    let old: Vec<String> = before.iter().map(text).collect();
    let new: Vec<String> = after.iter().map(text).collect();
    let alike = |texts: &[String], value: &String| -> Vec<usize> {
        (0..texts.len()).filter(|index| texts[*index] == *value).collect()
    };
    let mut sources = vec![None; new.len()];
    for value in &new {
        let (olds, news) = (alike(&old, value), alike(&new, value));
        if olds.len() == news.len() {
            for (index, place) in olds.into_iter().zip(news) {
                sources[place] = Some(index);
            }
        }
    }
    let mut targets = vec![None; old.len()];
    for (place, source) in sources.iter().enumerate() {
        if let Some(index) = source {
            targets[*index] = Some(place);
        }
    }
    let anchored: Vec<Option<usize>> = sources
        .iter()
        .enumerate()
        .map(|(place, source)| source.map(|_| place))
        .collect();
    let between = |at: usize, anchors: &[Option<usize>]| {
        (
            anchors[..at].iter().rev().find_map(|anchor| *anchor),
            anchors[at + 1..].iter().find_map(|anchor| *anchor),
        )
    };
    type Gap = (Vec<usize>, Vec<usize>);
    let mut gaps: BTreeMap<(Option<usize>, Option<usize>), Gap> = BTreeMap::new();
    for index in (0..old.len()).filter(|index| targets[*index].is_none()) {
        gaps.entry(between(index, &targets)).or_default().0.push(index);
    }
    for place in (0..new.len()).filter(|place| sources[*place].is_none()) {
        gaps.entry(between(place, &anchored)).or_default().1.push(place);
    }
    for (removed, added) in gaps.values() {
        if let ([index], [place]) = (removed.as_slice(), added.as_slice()) {
            sources[*place] = Some(*index);
        }
    }
    sources
}

enum Step {
    Key(String),
    Entry(usize),
}

struct Save<'a> {
    after: &'a Config,
    after_values: &'a toml::Table,
    path: Vec<Step>,
}

impl Save<'_> {
    fn apply(
        &mut self,
        table: &mut dyn TableLike,
        standard: bool,
        before: &toml::Table,
        after: &toml::Table,
        written: &dyn TableLike,
    ) {
        for (key, previous) in before.iter().filter(|(key, _)| !after.contains_key(*key)) {
            self.at(Step::Key(key.clone()), |save| save.remove(table, key, previous));
        }
        for (key, written) in written.iter() {
            let (previous, Some(value)) = (before.get(key), after.get(key)) else {
                continue;
            };
            if previous == Some(value) {
                continue;
            }
            self.at(Step::Key(key.to_owned()), |save| {
                save.change(table, standard, key, previous, value, written);
            });
        }
    }

    fn at(&mut self, step: Step, edit: impl FnOnce(&mut Self)) {
        self.path.push(step);
        edit(self);
        self.path.pop();
    }

    fn remove(&mut self, table: &mut dyn TableLike, key: &str, previous: &toml::Value) {
        if let toml::Value::Table(previous) = previous
            && let Some(item) = table.get_mut(key)
            && self.empty_reads_as_absent()
            && self.within(item, previous, &toml::Table::new(), &Table::new())
            && item.as_table_like().is_some_and(|kept| !kept.is_empty())
        {
            return;
        }
        table.remove(key);
    }

    fn change(
        &mut self,
        table: &mut dyn TableLike,
        standard: bool,
        key: &str,
        previous: Option<&toml::Value>,
        value: &toml::Value,
        written: &Item,
    ) {
        let unwritten = toml::Table::new();
        let previous_table = match previous {
            Some(toml::Value::Table(previous)) => Some(previous),
            None if table.get(key).is_some_and(Item::is_table_like) => Some(&unwritten),
            _ => None,
        };
        if let (Some(previous), toml::Value::Table(value), Some(written)) =
            (previous_table, value, written.as_table_like())
        {
            if !table.contains_key(key) {
                table.insert(key, empty(standard));
            }
            if let Some(item) = table.get_mut(key)
                && self.within(item, previous, value, written)
            {
                return;
            }
        }
        if let (Some(toml::Value::Array(previous)), toml::Value::Array(value), Some(item)) =
            (previous, value, table.get_mut(key))
            && previous.iter().any(toml::Value::is_table)
            && self.entries(item, previous, value, written)
        {
            return;
        }
        match table.get_mut(key) {
            Some(Item::Value(old)) => {
                let decor = old.decor().clone();
                *old = inline(written);
                *old.decor_mut() = decor;
            }
            _ => {
                table.insert(key, fresh(written, standard));
            }
        }
    }

    fn within(
        &mut self,
        item: &mut Item,
        before: &toml::Table,
        after: &toml::Table,
        written: &dyn TableLike,
    ) -> bool {
        match item {
            Item::Table(inner) => self.table(inner, before, after, written),
            Item::Value(Value::InlineTable(inner)) => self.inline_table(inner, before, after, written),
            _ => return false,
        }
        true
    }

    fn table(
        &mut self,
        inner: &mut Table,
        before: &toml::Table,
        after: &toml::Table,
        written: &dyn TableLike,
    ) {
        let standard = !inner.is_dotted();
        self.apply(inner, standard, before, after, written);
    }

    fn inline_table(
        &mut self,
        inner: &mut InlineTable,
        before: &toml::Table,
        after: &toml::Table,
        written: &dyn TableLike,
    ) {
        let closing = last_suffix(inner);
        self.apply(inner, false, before, after, written);
        move_suffix(inner, closing);
    }

    fn entries(
        &mut self,
        item: &mut Item,
        before: &[toml::Value],
        after: &[toml::Value],
        written: &Item,
    ) -> bool {
        let written: Vec<Item> = match written {
            Item::ArrayOfTables(tables) => tables.iter().cloned().map(Item::Table).collect(),
            Item::Value(Value::Array(values)) => values.iter().cloned().map(Item::Value).collect(),
            _ => return false,
        };
        let length = match item {
            Item::ArrayOfTables(tables) => tables.len(),
            Item::Value(Value::Array(values)) => values.len(),
            _ => return false,
        };
        if length != before.len() || written.len() != after.len() {
            return false;
        }
        let sources = pair(before, after);
        rearrange(item, &sources, &written);
        for (place, source) in sources.into_iter().enumerate() {
            if let Some(index) = source
                && before[index] != after[place]
            {
                self.at(Step::Entry(place), |save| {
                    save.entry(item, place, &before[index], &after[place], &written[place]);
                });
            }
        }
        true
    }

    fn entry(
        &mut self,
        item: &mut Item,
        index: usize,
        before: &toml::Value,
        after: &toml::Value,
        written: &Item,
    ) {
        let tables = match (before, after, written.as_table_like()) {
            (toml::Value::Table(before), toml::Value::Table(after), Some(written)) => {
                Some((before, after, written))
            }
            _ => None,
        };
        match item {
            Item::ArrayOfTables(entries) => match (tables, entries.get_mut(index)) {
                (Some((before, after, written)), Some(table)) => self.table(table, before, after, written),
                _ => {
                    if let Some(table) = standard_table(written) {
                        entries.replace(index, table);
                    }
                }
            },
            Item::Value(Value::Array(values)) => match (tables, values.get_mut(index)) {
                (Some((before, after, written)), Some(Value::InlineTable(table))) => {
                    self.inline_table(table, before, after, written);
                }
                _ => {
                    values.replace(index, inline(written));
                }
            },
            _ => {}
        }
    }

    fn empty_reads_as_absent(&self) -> bool {
        let mut probe = toml::Value::Table(self.after_values.clone());
        let mut slot = &mut probe;
        for step in &self.path {
            slot = match (slot, step) {
                (toml::Value::Table(table), Step::Key(key)) => table
                    .entry(key.as_str())
                    .or_insert_with(|| toml::Value::Table(toml::Table::new())),
                (toml::Value::Array(entries), Step::Entry(place)) => match entries.get_mut(*place) {
                    Some(entry) => entry,
                    None => return false,
                },
                _ => return false,
            };
        }
        *slot = toml::Value::Table(toml::Table::new());
        probe.try_into::<Config>().is_ok_and(|probe| probe == *self.after)
    }
}

#[derive(Clone, Default)]
struct Layout {
    head: String,
    own: String,
    tail: String,
}

impl Layout {
    fn of(prefix: Option<&RawString>) -> Self {
        let prefix = prefix.and_then(RawString::as_str).unwrap_or_default();
        let body = prefix.rfind('\n').map_or(0, |end| end + 1);
        let (mut head, mut offset) = (0, 0);
        for line in prefix[..body].split_inclusive('\n') {
            offset += line.len();
            if line.trim().is_empty() {
                head = offset;
            }
        }
        Self {
            head: prefix[..head].into(),
            own: prefix[head..body].into(),
            tail: prefix[body..].into(),
        }
    }

    fn around(&self, own: &str) -> String {
        format!("{}{own}{}", self.head, self.tail)
    }
}

fn rearrange(item: &mut Item, sources: &[Option<usize>], written: &[Item]) {
    match item {
        Item::ArrayOfTables(tables) => {
            let slots: Vec<Layout> = tables
                .iter()
                .map(|table| Layout::of(table.decor().prefix()))
                .collect();
            let moved = renumber(tables, sources);
            let mut old: Vec<Option<Table>> = tables.iter().cloned().map(Some).collect();
            let beyond = Layout {
                head: "\n".into(),
                ..Layout::default()
            };
            tables.clear();
            for (place, source) in sources.iter().enumerate() {
                let entry = match *source {
                    Some(index) => old[index].take(),
                    None => standard_table(&written[place]),
                };
                let Some(mut table) = entry else {
                    continue;
                };
                if *source != Some(place) {
                    let own = Layout::of(table.decor().prefix()).own;
                    let slot = slots.get(place).unwrap_or(&beyond);
                    table.decor_mut().set_prefix(slot.around(&own));
                }
                reposition(&mut table, &moved);
                tables.push(table);
            }
        }
        Item::Value(Value::Array(values)) => {
            let slots: Vec<Layout> = values
                .iter()
                .map(|value| Layout::of(value.decor().prefix()))
                .collect();
            let beyond = match slots.as_slice() {
                [_, .., last] => last.clone(),
                _ => Layout {
                    tail: " ".into(),
                    ..Layout::default()
                },
            };
            let mut old: Vec<Option<Value>> = values.iter().cloned().map(Some).collect();
            values.clear();
            for (place, source) in sources.iter().enumerate() {
                let entry = match *source {
                    Some(index) => old[index].take(),
                    None => Some(inline(&written[place])),
                };
                let Some(mut value) = entry else {
                    continue;
                };
                if *source != Some(place) {
                    let own = Layout::of(value.decor().prefix()).own;
                    let slot = slots.get(place).unwrap_or(&beyond);
                    value.decor_mut().set_prefix(slot.around(&own));
                }
                values.push_formatted(value);
            }
        }
        _ => {}
    }
}

fn renumber(tables: &ArrayOfTables, sources: &[Option<usize>]) -> HashMap<isize, isize> {
    let held: Vec<Vec<isize>> = tables
        .iter()
        .map(|table| {
            let mut found = Vec::new();
            positions(table, &mut found);
            found.sort_unstable();
            found.dedup();
            found
        })
        .collect();
    let order: Vec<isize> = sources
        .iter()
        .flatten()
        .flat_map(|index| held[*index].iter().copied())
        .collect();
    let mut pool = order.clone();
    pool.sort_unstable();
    order.into_iter().zip(pool).collect()
}

fn positions(table: &Table, found: &mut Vec<isize>) {
    found.extend(table.position());
    for (_, item) in table.iter() {
        match item {
            Item::Table(inner) => positions(inner, found),
            Item::ArrayOfTables(inner) => inner.iter().for_each(|inner| positions(inner, found)),
            _ => {}
        }
    }
}

fn reposition(table: &mut Table, moved: &HashMap<isize, isize>) {
    if let Some(position) = table.position().and_then(|position| moved.get(&position)) {
        table.set_position(Some(*position));
    }
    for (_, item) in table.iter_mut() {
        match item {
            Item::Table(inner) => reposition(inner, moved),
            Item::ArrayOfTables(inner) => inner.iter_mut().for_each(|inner| reposition(inner, moved)),
            _ => {}
        }
    }
}

fn standard_table(written: &Item) -> Option<Table> {
    match fresh(written, true) {
        Item::Table(table) => Some(table),
        Item::Value(Value::InlineTable(table)) => Some(table.into_table()),
        _ => None,
    }
}

fn last_suffix(table: &InlineTable) -> Option<(String, RawString)> {
    let (key, value) = table.iter().last()?;
    Some((key.to_owned(), value.decor().suffix()?.clone()))
}

fn move_suffix(table: &mut InlineTable, closing: Option<(String, RawString)>) {
    let Some((last, suffix)) = closing else {
        return;
    };
    if table.iter().last().is_none_or(|(key, _)| key == last) {
        return;
    }
    if let Some(value) = table.get_mut(&last) {
        value.decor_mut().set_suffix("");
    }
    if let Some((_, value)) = table.iter_mut().last() {
        value.decor_mut().set_suffix(suffix);
    }
}

fn empty(standard: bool) -> Item {
    if standard {
        let mut table = Table::new();
        table.set_implicit(true);
        Item::Table(table)
    } else {
        Item::Value(Value::InlineTable(InlineTable::new()))
    }
}

fn fresh(written: &Item, standard: bool) -> Item {
    if !standard {
        return Item::Value(inline(written));
    }
    match written {
        Item::Table(entries) => {
            let mut table = Table::new();
            table.set_implicit(true);
            for (key, item) in entries.iter() {
                table.insert(key, fresh(item, true));
            }
            Item::Table(table)
        }
        Item::ArrayOfTables(entries) => {
            let mut tables = ArrayOfTables::new();
            for entry in entries.iter() {
                if let Item::Table(table) = fresh(&Item::Table(entry.clone()), true) {
                    tables.push(table);
                }
            }
            Item::ArrayOfTables(tables)
        }
        item => Item::Value(inline(item)),
    }
}

fn inline(written: &Item) -> Value {
    let mut value = match written {
        Item::Value(value) => value.clone(),
        Item::Table(entries) => entries
            .iter()
            .map(|(key, item)| (key, inline(item)))
            .collect::<InlineTable>()
            .into(),
        Item::ArrayOfTables(entries) => entries
            .iter()
            .map(|entry| inline(&Item::Table(entry.clone())))
            .collect::<Array>()
            .into(),
        Item::None => Value::from(""),
    };
    value.decor_mut().clear();
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(source: &str) -> Config {
        Config::parse(source).unwrap()
    }

    fn known(source: &str) -> Config {
        crate::settings::layers::known(source).unwrap().config
    }

    fn attempt(source: &str, change: impl FnOnce(&mut Config)) -> Result<String, String> {
        let before = known(source);
        let mut after = before.clone();
        change(&mut after);
        edit(source, &before, &after)
    }

    fn save(source: &str, change: impl FnOnce(&mut Config)) -> String {
        let before = known(source);
        let mut after = before.clone();
        change(&mut after);
        let edited = edit(source, &before, &after).unwrap();
        assert_eq!(known(&edited), after);
        edited
    }

    const SOURCE: &str = r#"# Dupin, as I like it.

hotkey   =   "alt+space"   # muscle memory
show_recent = true
dictionary_keywords = [
    "define",  # the one I use
    "word",
]
window_management = true

# Shorter results.
file_limit = 37

theme = { corner_radius = 20, panel_width = 700 }

[bindings."cmd+shift+v"]   # clipboard
target = "command"
command = "clipboard"

# Keep for later.
[bindings."alt+cmd+t"]
target = "script"
script = "todo.sh"

[aliases]
g = "web:g"   # search
cal = "calendar"

[clipboard]
# A long memory.
max_entries = 900
"#;

    const TODO: &str =
        "# Keep for later.\n[bindings.\"alt+cmd+t\"]\ntarget = \"script\"\nscript = \"todo.sh\"\n\n";

    #[test]
    fn saves_change_only_the_values_they_touch() {
        let mut expected = SOURCE.to_owned();
        let edited = save(SOURCE, |config| config.file_limit = 50);
        expected = expected.replace("file_limit = 37", "file_limit = 50");
        assert_eq!(edited, expected);

        let edited = save(&edited, |config| config.hotkey = "ctrl+space".into());
        expected = expected.replace(r#""alt+space""#, r#""ctrl+space""#);
        assert_eq!(edited, expected);

        let edited = save(&edited, |config| config.theme.panel_width = 800);
        expected = expected.replace("panel_width = 700", "panel_width = 800");
        assert_eq!(edited, expected);

        let edited = save(&edited, |config| config.clipboard.max_entries = 1000);
        expected = expected.replace("max_entries = 900", "max_entries = 1000");
        assert_eq!(edited, expected);

        let edited = save(&edited, |config| {
            config.bindings.get_mut("cmd+shift+v").unwrap().clone_from(
                &parse("[bindings.x]\ntarget = \"command\"\ncommand = \"snippets\"\n").bindings["x"],
            );
        });
        expected = expected.replace(r#"command = "clipboard""#, r#"command = "snippets""#);
        assert_eq!(edited, expected);

        assert_eq!(save(&edited, |_| {}), expected);
    }

    #[test]
    fn removing_a_binding_or_an_alias_removes_only_its_own_lines() {
        let edited = save(SOURCE, |config| {
            config.bindings.remove("alt+cmd+t");
        });
        assert_eq!(edited, SOURCE.replace(TODO, ""));

        let edited = save(SOURCE, |config| {
            config.aliases.0.remove("cal");
        });
        assert_eq!(edited, SOURCE.replace("cal = \"calendar\"\n", ""));

        let edited = save(SOURCE, |config| config.aliases = Default::default());
        assert_eq!(
            edited,
            SOURCE.replace("[aliases]\ng = \"web:g\"   # search\ncal = \"calendar\"\n\n", "")
        );
    }

    #[test]
    fn a_key_joins_the_table_that_holds_it_or_a_new_one() {
        let edited = save(SOURCE, |config| config.clipboard.include_images = false);
        assert_eq!(edited, format!("{SOURCE}include_images = false\n"));

        let edited = save(SOURCE, |config| {
            config.calendar.enabled = !config.calendar.enabled
        });
        assert_eq!(
            edited,
            format!(
                "{SOURCE}\n[calendar]\nenabled = {}\n",
                parse(&edited).calendar.enabled
            )
        );

        let edited = save(SOURCE, |config| config.theme.font_size = 14);
        assert_eq!(
            edited,
            SOURCE.replace("panel_width = 700 }", "panel_width = 700, font_size = 14 }")
        );

        let added = "[bindings.\"ctrl+alt+n\"]\ntarget = \"script\"\nscript = \"notes.sh\"\n";
        let edited = save(SOURCE, |config| {
            config.bindings.extend(parse(added).bindings);
        });
        assert_eq!(edited, SOURCE.replace(TODO, &format!("{TODO}{added}\n")));
    }

    #[test]
    fn a_new_file_holds_only_what_changed() {
        let edited = save("", |config| config.file_limit = 50);
        assert_eq!(edited, "file_limit = 50\n");
        let edited = save(&edited, |config| {
            config.bindings = parse(TODO).bindings;
        });
        assert_eq!(
            edited,
            "file_limit = 50\n\n[bindings.\"alt+cmd+t\"]\ntarget = \"script\"\nscript = \"todo.sh\"\n"
        );
    }

    #[test]
    fn clipboard_exclusions_save_only_their_changes_to_the_defaults() {
        let edited = save("", |config| {
            config.clipboard.set_app_ignored("org.example.vault", true);
            config.clipboard.set_app_ignored("com.apple.Passwords", false);
        });
        assert_eq!(
            edited,
            "[clipboard]\nadd_ignored_apps = [\"org.example.vault\"]\nremove_ignored_apps = [\"com.apple.Passwords\"]\n"
        );
        assert_eq!(
            save(&edited, |config| {
                config.clipboard.set_app_ignored("org.example.vault", false);
                config.clipboard.set_app_ignored("com.apple.Passwords", true);
            }),
            "[clipboard]\n"
        );

        let listed = "[clipboard]\nignored_apps = [\"com.apple.keychainaccess\", \"org.example.vault\"]\n";
        let edited = save(listed, |config| {
            config.clipboard.set_app_ignored("org.example.notes", true)
        });
        assert_eq!(
            edited,
            "[clipboard]\nadd_ignored_apps = [\"org.example.vault\", \"org.example.notes\"]\nremove_ignored_apps = [\"com.apple.Passwords\", \"com.1password.1password\", \"com.agilebits.onepassword7\", \"com.bitwarden.desktop\"]\n"
        );
    }

    const SEARCH: &str = "[web_searches.docs]\nname = \"Docs\"\nurl = \"https://docs.example/?q={query}\"\nfuture_search = true\n";

    #[test]
    fn a_table_back_at_its_defaults_keeps_only_the_keys_dupin_does_not_know() {
        let synced = "[sync]\nfolder = \"/Users/me/Sync\"\nfuture_sync = true\n";
        let cleared = save(synced, |config| config.sync.folder.clear());
        assert_eq!(cleared, "[sync]\nfuture_sync = true\n");
        assert_eq!(
            save(&cleared, |config| config.sync.folder = "/Users/me/Sync".into()),
            "[sync]\nfuture_sync = true\nfolder = \"/Users/me/Sync\"\n"
        );
        let known_only = synced.replace("future_sync = true\n", "");
        assert_eq!(save(&known_only, |config| config.sync.folder.clear()), "");

        let advanced = "[advanced]\nfuture_advanced = 1\n\n[advanced.commands.default]\nappend_sources = [\"files\"]\nfuture_route = true\n\n[advanced.sources.files]\nmatcher = \"exact\"\n";
        assert_eq!(
            save(advanced, |config| config.advanced = Default::default()),
            "[advanced]\nfuture_advanced = 1\n\n[advanced.commands.default]\nfuture_route = true\n"
        );

        assert_eq!(
            save("[aliases]\ng = \"web:g\"\n", |config| config.aliases =
                Default::default()),
            ""
        );
        assert_eq!(save(SEARCH, |config| config.web_searches = None), "");
    }

    #[test]
    fn an_entry_keeps_the_keys_dupin_does_not_know_while_it_stays() {
        let renamed = save(SEARCH, |config| {
            let searches = config.web_searches.as_mut().unwrap();
            searches.get_mut("docs").unwrap().name = "Manuals".into();
        });
        assert_eq!(renamed, SEARCH.replace("\"Docs\"", "\"Manuals\""));

        let added = save(SEARCH, |config| {
            let searches = config.web_searches.as_mut().unwrap();
            let mut api = searches["docs"].clone();
            api.name = "API".into();
            searches.insert("api".into(), api);
        });
        assert_eq!(
            added,
            format!(
                "{SEARCH}\n[web_searches.api]\nname = \"API\"\nurl = \"https://docs.example/?q={{query}}\"\n"
            )
        );

        let removed = save(&added, |config| {
            config.web_searches.as_mut().unwrap().remove("docs");
        });
        assert_eq!(
            removed.trim_start(),
            "[web_searches.api]\nname = \"API\"\nurl = \"https://docs.example/?q={query}\"\n"
        );
    }

    const ACTIONS: &str = "[[advanced.kinds.text.actions]]\ntitle = \"Shout\"\nscript = \"shout.sh\"\nfuture_icon = \"megaphone\"\n\n[[advanced.kinds.text.actions]]\ntitle = \"Count\"\nscript = \"count.sh\"\n";

    const INLINE_ACTIONS: &str = "[advanced.kinds.text]\nactions = [{ title = \"Shout\", script = \"shout.sh\", future_icon = \"megaphone\" }, { title = \"Count\", script = \"count.sh\" }]\n";

    fn actions(config: &mut Config) -> &mut Vec<dupin_core::config::KindAction> {
        &mut config.advanced.kinds.text.actions
    }

    fn block(title: &str, script: &str, icon: Option<&str>) -> String {
        let icon = icon
            .map(|icon| format!("future_icon = \"{icon}\"\n"))
            .unwrap_or_default();
        format!("[[advanced.kinds.text.actions]]\ntitle = \"{title}\"\nscript = \"{script}\"\n{icon}")
    }

    fn action(title: &str, script: &str) -> dupin_core::config::KindAction {
        parse(&block(title, script, None))
            .advanced
            .kinds
            .text
            .actions
            .remove(0)
    }

    fn unmatched(key: &str) -> String {
        format!(
            "could not save config.toml: Dupin can't tell which entry of advanced.kinds.text.actions holds {key}, a key it doesn't know, after this change; make the change in config.toml"
        )
    }

    #[test]
    fn entries_of_an_array_of_tables_keep_the_keys_dupin_does_not_know() {
        let echo = vec![action("Echo", "echo.sh")];

        assert_eq!(
            save(ACTIONS, |config| actions(config)[0].title = "Yell".into()),
            ACTIONS.replace("\"Shout\"", "\"Yell\"")
        );
        assert_eq!(
            save(ACTIONS, |config| actions(config)[1].title = "Tally".into()),
            ACTIONS.replace("\"Count\"", "\"Tally\"")
        );
        assert_eq!(
            save(ACTIONS, |config| {
                actions(config).remove(1);
            }),
            block("Shout", "shout.sh", Some("megaphone"))
        );
        assert_eq!(
            save(ACTIONS, |config| {
                actions(config).remove(0);
            }),
            block("Count", "count.sh", None)
        );
        assert_eq!(
            save(ACTIONS, |config| actions(config).extend(echo.clone())),
            format!("{ACTIONS}\n{}", block("Echo", "echo.sh", None))
        );
        assert_eq!(
            save(ACTIONS, |config| actions(config).insert(0, echo[0].clone())),
            format!("{}\n{ACTIONS}", block("Echo", "echo.sh", None))
        );

        assert_eq!(
            save(INLINE_ACTIONS, |config| actions(config)[0].title = "Yell".into()),
            INLINE_ACTIONS.replace("\"Shout\"", "\"Yell\"")
        );
        assert_eq!(
            save(INLINE_ACTIONS, |config| {
                actions(config).remove(0);
            }),
            "[advanced.kinds.text]\nactions = [{ title = \"Count\", script = \"count.sh\" }]\n"
        );
        assert_eq!(
            save(INLINE_ACTIONS, |config| actions(config).swap(0, 1)),
            "[advanced.kinds.text]\nactions = [{ title = \"Count\", script = \"count.sh\" }, { title = \"Shout\", script = \"shout.sh\", future_icon = \"megaphone\" }]\n"
        );
    }

    #[test]
    fn reordered_entries_take_the_keys_dupin_does_not_know_with_them() {
        let shout = block("Shout", "shout.sh", Some("megaphone"));
        let count = block("Count", "count.sh", None);
        let echo = block("Echo", "echo.sh", Some("parrot"));
        assert_eq!(ACTIONS, format!("{shout}\n{count}"));
        assert_eq!(
            save(ACTIONS, |config| actions(config).swap(0, 1)),
            format!("{count}\n{shout}")
        );
        assert_eq!(
            save(&format!("{shout}\n{count}\n{echo}"), |config| actions(config)
                .rotate_right(1)),
            format!("{echo}\n{shout}\n{count}")
        );
    }

    #[test]
    fn an_entry_edited_where_it_stands_keeps_its_keys() {
        let shout = block("Shout", "shout.sh", Some("megaphone"));
        let count = block("Count", "count.sh", Some("abacus"));
        let echo = block("Echo", "echo.sh", Some("parrot"));
        assert_eq!(
            save(&format!("{shout}\n{count}\n{echo}"), |config| {
                actions(config).remove(0);
                actions(config)[1].title = "Repeat".into();
            }),
            format!("{count}\n{}", echo.replace("\"Echo\"", "\"Repeat\""))
        );
    }

    #[test]
    fn a_save_refuses_to_guess_which_entry_holds_keys_dupin_does_not_know() {
        let shout = block("Shout", "shout.sh", Some("megaphone"));
        let count = block("Count", "count.sh", Some("abacus"));
        let echo = block("Echo", "echo.sh", Some("parrot"));
        let three = format!("{shout}\n{count}\n{echo}");

        let replaced = attempt(&three, |config| {
            actions(config).remove(1);
            actions(config).push(action("Joke", "joke.sh"));
        });
        assert_eq!(replaced, Err(unmatched("future_icon")));

        let plain = format!("{shout}\n{}\n{echo}", block("Count", "count.sh", None));
        assert_eq!(
            save(&plain, |config| {
                actions(config).remove(1);
                actions(config).push(action("Joke", "joke.sh"));
            }),
            format!("{shout}\n{echo}\n{}", block("Joke", "joke.sh", None))
        );

        let crossed = |config: &mut Config| {
            actions(config).swap(0, 2);
            actions(config)[1].title = "Tally".into();
        };
        assert_eq!(attempt(&three, crossed), Err(unmatched("future_icon")));
        assert_eq!(
            save(&plain, crossed),
            format!("{}\n{}\n{shout}", echo, block("Tally", "count.sh", None))
        );

        let four = format!("{shout}\n{count}\n{echo}\n{}", block("Joke", "joke.sh", None));
        let scattered = attempt(&four, |config| {
            let [shout, count, echo, joke] = <[_; 4]>::try_from(actions(config).clone()).unwrap();
            let edited = |mut action: dupin_core::config::KindAction| {
                action.title.push('!');
                action
            };
            *actions(config) = vec![edited(count), shout, joke, edited(echo)];
        });
        assert_eq!(scattered, Err(unmatched("future_icon")));

        let two = format!("{shout}\n{count}");
        let renamed_and_swapped = |config: &mut Config| {
            actions(config).swap(0, 1);
            actions(config)[0].title = "Tally".into();
            actions(config)[1].title = "Yell".into();
        };
        assert_eq!(attempt(&two, renamed_and_swapped), Err(unmatched("future_icon")));
        let known_only = format!(
            "{}\n{}",
            block("Shout", "shout.sh", None),
            block("Count", "count.sh", None)
        );
        assert_eq!(
            save(&known_only, renamed_and_swapped),
            format!(
                "{}\n{}",
                block("Tally", "count.sh", None),
                block("Yell", "shout.sh", None)
            )
        );
    }

    #[test]
    fn entries_dupin_cannot_tell_apart_keep_their_keys_only_while_they_all_stay() {
        let first = block("Shout", "shout.sh", Some("megaphone"));
        let second = block("Shout", "shout.sh", Some("bell"));
        let count = block("Count", "count.sh", None);

        let apart = format!("{first}\n{count}\n{second}");
        assert_eq!(
            save(&apart, |config| {
                let counted = actions(config).remove(1);
                actions(config).insert(0, counted);
            }),
            format!("{count}\n{first}\n{second}")
        );
        assert_eq!(
            save(&apart, |config| actions(config)[1].title = "Tally".into()),
            format!("{first}\n{}\n{second}", block("Tally", "count.sh", None))
        );

        let twins = format!("{first}\n{second}");
        assert_eq!(
            attempt(&twins, |config| actions(config)[0].title = "Yell".into()),
            Err(unmatched("future_icon"))
        );
        assert_eq!(
            attempt(&twins, |config| {
                actions(config).remove(0);
            }),
            Err(unmatched("future_icon"))
        );
    }

    #[test]
    fn each_entry_keeps_its_own_comments_when_entries_move() {
        let shout = format!("# Loud.\n{}", block("Shout", "shout.sh", Some("megaphone")));
        let count = format!("# Quiet.\n{}", block("Count", "count.sh", None));
        let source = format!("# My actions.\n\n{shout}\n{count}");
        assert_eq!(
            save(&source, |config| actions(config).swap(0, 1)),
            format!("# My actions.\n\n{count}\n{shout}")
        );
        assert_eq!(
            save(&source, |config| {
                actions(config).remove(0);
            }),
            format!("# My actions.\n\n{count}")
        );
    }

    #[test]
    fn a_table_dupin_does_not_know_moves_with_its_entry() {
        let shout = block("Shout", "shout.sh", None);
        let count = block("Count", "count.sh", None);
        let future = "[advanced.kinds.text.actions.future_style]\ncolour = \"red\"\n";
        let source = format!("{shout}\n{future}\n{count}");
        assert_eq!(
            save(&source, |config| actions(config).swap(0, 1)),
            format!("{count}\n{shout}\n{future}")
        );
        assert_eq!(
            save(&source, |config| actions(config)[0].title = "Yell".into()),
            source.replace("\"Shout\"", "\"Yell\"")
        );
    }

    #[test]
    fn a_value_that_is_not_a_number_still_counts_as_kept() {
        let source = format!("{}future_level = nan\n", block("Shout", "shout.sh", None));
        assert_eq!(
            save(&source, |config| actions(config)[0].title = "Yell".into()),
            source.replace("\"Shout\"", "\"Yell\"")
        );
        let added = save(&source, |config| {
            actions(config).push(action("Count", "count.sh"))
        });
        assert_eq!(added, format!("{source}\n{}", block("Count", "count.sh", None)));
    }

    #[test]
    fn the_keys_dupin_does_not_know_must_stay_with_their_owner() {
        let check = |source: &str, edited: &str| Guard::check(source, edited, &known(edited));
        let shout = block("Shout", "shout.sh", Some("megaphone"));
        let count = block("Count", "count.sh", None);
        assert_eq!(check(ACTIONS, ACTIONS), Ok(()));
        assert_eq!(check(ACTIONS, &format!("{count}\n{shout}")), Ok(()));
        assert_eq!(check(ACTIONS, &count), Ok(()));
        assert_eq!(
            check(ACTIONS, &ACTIONS.replace("future_icon = \"megaphone\"\n", "")),
            Err(Lost::Unsaved)
        );
        assert_eq!(
            check(ACTIONS, &ACTIONS.replace("\"megaphone\"", "\"bell\"")),
            Err(Lost::Unsaved)
        );
        let misplaced = format!(
            "{}\n{}",
            block("Shout", "shout.sh", None),
            block("Count", "count.sh", Some("megaphone"))
        );
        assert_eq!(check(ACTIONS, &misplaced), Err(Lost::Unsaved));
        let gained = format!("{shout}\n{}", block("Count", "count.sh", Some("abacus")));
        assert_eq!(check(ACTIONS, &gained), Err(Lost::Unsaved));
        let swapped_titles = format!(
            "{}\n{}",
            block("Count", "count.sh", Some("megaphone")),
            block("Shout", "shout.sh", None)
        );
        assert_eq!(check(ACTIONS, &swapped_titles), Err(Lost::Unsaved));
        let replaced = format!(
            "{}\n{}",
            block("Yell", "yell.sh", None),
            block("Tally", "tally.sh", None)
        );
        assert_eq!(
            check(ACTIONS, &replaced),
            Err(Lost::Unmatched {
                array: "advanced.kinds.text.actions".into(),
                key: "future_icon".into(),
            })
        );
        let nan = format!("{}future_level = nan\n", block("Shout", "shout.sh", None));
        assert_eq!(check(&nan, &nan), Ok(()));
    }

    const LETTERS: [&str; 5] = ["A", "B", "C", "D", "X"];

    fn arrays(letters: &[usize], longest: usize, repeat: bool) -> Vec<Vec<usize>> {
        let mut found = vec![Vec::new()];
        let mut last = vec![Vec::new()];
        for _ in 0..longest {
            last = last
                .iter()
                .flat_map(|array: &Vec<usize>| {
                    letters
                        .iter()
                        .filter(|letter| repeat || !array.contains(letter))
                        .map(|letter| [array.as_slice(), &[*letter]].concat())
                })
                .collect();
            found.extend(last.iter().cloned());
        }
        found
    }

    fn document(entries: &[usize], tagged: usize) -> String {
        entries
            .iter()
            .enumerate()
            .map(|(index, letter)| {
                let tag = if tagged & (1 << index) != 0 {
                    format!("future_tag = {index}\n")
                } else {
                    String::new()
                };
                format!(
                    "[[advanced.kinds.text.actions]]\ntitle = \"{0}\"\nscript = \"{0}.sh\"\n{tag}",
                    LETTERS[*letter]
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    struct Rule {
        sources: Vec<Option<usize>>,
    }

    impl Rule {
        fn new(old: &[usize], new: &[usize]) -> Self {
            let count =
                |array: &[usize], letter: usize| array.iter().filter(|other| **other == letter).count();
            let rank =
                |array: &[usize], at: usize| array[..at].iter().filter(|other| **other == array[at]).count();
            let anchor = |index: usize, place: usize| {
                old[index] == new[place]
                    && count(old, old[index]) == count(new, new[place])
                    && rank(old, index) == rank(new, place)
            };
            let partner = |index: usize| (0..new.len()).find(|place| anchor(index, *place));
            let anchored = |place: usize| (0..old.len()).any(|index| anchor(index, place));
            let old_gap = |index: usize| {
                (
                    (0..index).rev().find_map(partner),
                    (index + 1..old.len()).find_map(partner),
                )
            };
            let new_gap = |place: usize| {
                (
                    (0..place).rev().find(|other| anchored(*other)),
                    (place + 1..new.len()).find(|other| anchored(*other)),
                )
            };
            let loose_old: Vec<usize> = (0..old.len()).filter(|index| partner(*index).is_none()).collect();
            let loose_new: Vec<usize> = (0..new.len()).filter(|place| !anchored(*place)).collect();
            let sources = (0..new.len())
                .map(|place| {
                    if let Some(index) = (0..old.len()).find(|index| anchor(*index, place)) {
                        return Some(index);
                    }
                    let gap = new_gap(place);
                    let olds: Vec<usize> = loose_old
                        .iter()
                        .copied()
                        .filter(|index| old_gap(*index) == gap)
                        .collect();
                    let news = loose_new.iter().filter(|other| new_gap(**other) == gap).count();
                    match (olds.as_slice(), news) {
                        ([index], 1) => Some(*index),
                        _ => None,
                    }
                })
                .collect();
            Self { sources }
        }
    }

    #[test]
    fn every_small_save_keeps_each_unknown_key_with_its_entry_or_refuses() {
        let every = |length: usize| (0..1usize << length).collect::<Vec<_>>();
        let some = |length: usize| {
            let mut masks: Vec<usize> = (0..length).map(|index| 1 << index).collect();
            masks.extend([0, (1 << length) - 1]);
            masks.sort_unstable();
            masks.dedup();
            masks
        };
        let mut cases: Vec<(Vec<usize>, Vec<usize>, Vec<usize>)> = Vec::new();
        for old in arrays(&[0, 1], 3, true) {
            for new in arrays(&[0, 1, 4], 3, true) {
                cases.push((old.clone(), new, every(old.len())));
            }
        }
        for length in 0..=4 {
            let old: Vec<usize> = (0..length).collect();
            for new in arrays(&[0, 1, 2, 3, 4], 4, false) {
                cases.push((old.clone(), new, some(length)));
            }
        }
        let (mut saved, mut refusals) = (0, 0);
        for (old, new, masks) in cases {
            for tagged in masks {
                let source = document(&old, tagged);
                let desired: Vec<_> = new
                    .iter()
                    .map(|letter| action(LETTERS[*letter], &format!("{}.sh", LETTERS[*letter])))
                    .collect();
                let result = attempt(&source, |config| *actions(config) = desired.clone());
                let rule = Rule::new(&old, &new);
                let added = rule.sources.contains(&None);
                let refused = added
                    && (0..old.len())
                        .any(|index| tagged & (1 << index) != 0 && !rule.sources.contains(&Some(index)));
                let case = format!("{old:?} -> {new:?}, tagged {tagged:b}");
                let edited = match result {
                    Err(problem) => {
                        assert!(refused, "{case}: {problem}");
                        assert_eq!(problem, unmatched("future_tag"), "{case}");
                        refusals += 1;
                        continue;
                    }
                    Ok(edited) => edited,
                };
                assert!(!refused, "{case}: saved\n{edited}");
                assert_eq!(known(&edited).advanced.kinds.text.actions, desired, "{case}");
                let full: toml::Table = toml::from_str(&edited).unwrap();
                let tags: Vec<Option<usize>> = full
                    .get("advanced")
                    .and_then(|advanced| advanced.get("kinds"))
                    .and_then(|kinds| kinds.get("text"))
                    .and_then(|text| text.get("actions"))
                    .and_then(toml::Value::as_array)
                    .map(|entries| {
                        entries
                            .iter()
                            .map(|entry| {
                                entry
                                    .get("future_tag")
                                    .and_then(toml::Value::as_integer)
                                    .map(|tag| tag as usize)
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let expected: Vec<Option<usize>> = rule
                    .sources
                    .iter()
                    .map(|source| source.filter(|index| tagged & (1 << index) != 0))
                    .collect();
                assert_eq!(tags, expected, "{case}\n{edited}");
                saved += 1;
            }
        }
        assert!(saved > 0 && refusals > 0);
    }
}
