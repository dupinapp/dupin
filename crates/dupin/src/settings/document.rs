use std::collections::BTreeMap;

use dupin_core::Config;
use toml_edit::{
    Array, ArrayOfTables, Decor, DocumentMut, InlineTable, Item, RawString, Table, TableLike, Value,
};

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
        ledger: Ledger::default(),
    };
    save.apply(
        document.as_table_mut(),
        true,
        &values(before)?,
        &after_values,
        in_declaration_order.as_table(),
    );
    let edited = document.to_string();
    let saved = super::layers::known(&edited).is_ok_and(|known| known.config == *after)
        && save.ledger.keeps_unknown_keys(source, &edited);
    if !saved {
        return Err(ENCODE.into());
    }
    Ok(edited)
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Segment {
    Key(String),
    Index(usize),
}

#[derive(Default)]
struct Ledger {
    removed: Vec<Vec<Segment>>,
    renumbered: BTreeMap<Vec<Segment>, Vec<Option<usize>>>,
}

impl Ledger {
    fn keeps_unknown_keys(&self, source: &str, edited: &str) -> bool {
        let (Some(before), Some(after)) = (unknown_keys(source), unknown_keys(edited)) else {
            return false;
        };
        let expected: Option<BTreeMap<_, _>> = before
            .into_iter()
            .filter(|(location, _)| !self.removed.iter().any(|removed| location.starts_with(removed)))
            .map(|(location, value)| Some((self.renumber(&location)?, value)))
            .collect();
        expected.is_some_and(|expected| expected == after)
    }

    fn renumber(&self, location: &[Segment]) -> Option<Vec<Segment>> {
        location
            .iter()
            .enumerate()
            .map(
                |(depth, segment)| match (segment, self.renumbered.get(&location[..depth])) {
                    (Segment::Index(index), Some(places)) => {
                        places.get(*index).copied().flatten().map(Segment::Index)
                    }
                    _ => Some(segment.clone()),
                },
            )
            .collect()
    }
}

fn unknown_keys(source: &str) -> Option<BTreeMap<Vec<Segment>, toml::Value>> {
    let full: toml::Table = toml::from_str(source).ok()?;
    let known = super::layers::known(source).ok()?.table;
    let mut found = BTreeMap::new();
    unknown_within(
        &mut Vec::new(),
        &toml::Value::Table(full),
        &toml::Value::Table(known),
        &mut found,
    );
    Some(found)
}

fn unknown_within(
    location: &mut Vec<Segment>,
    full: &toml::Value,
    known: &toml::Value,
    found: &mut BTreeMap<Vec<Segment>, toml::Value>,
) {
    match (full, known) {
        (toml::Value::Table(full), toml::Value::Table(known)) => {
            for (key, value) in full {
                location.push(Segment::Key(key.clone()));
                match known.get(key) {
                    Some(known) => unknown_within(location, value, known, found),
                    None => {
                        found.insert(location.clone(), value.clone());
                    }
                }
                location.pop();
            }
        }
        (toml::Value::Array(full), toml::Value::Array(known)) => {
            for (index, (value, known)) in full.iter().zip(known).enumerate() {
                location.push(Segment::Index(index));
                unknown_within(location, value, known, found);
                location.pop();
            }
        }
        _ => {}
    }
}

enum Step {
    Key(String),
    Entry { before: usize, after: usize },
}

struct Save<'a> {
    after: &'a Config,
    after_values: &'a toml::Table,
    path: Vec<Step>,
    ledger: Ledger,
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

    fn source_location(&self) -> Vec<Segment> {
        self.path
            .iter()
            .map(|step| match step {
                Step::Key(key) => Segment::Key(key.clone()),
                Step::Entry { before, .. } => Segment::Index(*before),
            })
            .collect()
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
        let removed = self.source_location();
        self.ledger.removed.push(removed);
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
        let origins = origins(before, after);
        let mut places = vec![None; before.len()];
        for (place, origin) in origins.iter().enumerate() {
            if let Some(index) = origin.source() {
                places[index] = Some(place);
            }
        }
        let array = self.source_location();
        for (index, _) in places.iter().enumerate().filter(|(_, place)| place.is_none()) {
            let mut removed = array.clone();
            removed.push(Segment::Index(index));
            self.ledger.removed.push(removed);
        }
        self.ledger.renumbered.insert(array, places);
        rearrange(item, &origins, &written);
        for (place, origin) in origins.iter().enumerate() {
            if let Origin::Edited(index) = *origin {
                self.at(
                    Step::Entry {
                        before: index,
                        after: place,
                    },
                    |save| {
                        save.entry(item, place, &before[index], &after[place], &written[place]);
                    },
                );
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
                (toml::Value::Array(entries), Step::Entry { after, .. }) => match entries.get_mut(*after) {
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

#[derive(Clone, Copy, Debug, PartialEq)]
enum Origin {
    Kept(usize),
    Edited(usize),
    Added,
}

impl Origin {
    fn source(self) -> Option<usize> {
        match self {
            Self::Kept(index) | Self::Edited(index) => Some(index),
            Self::Added => None,
        }
    }
}

fn origins(before: &[toml::Value], after: &[toml::Value]) -> Vec<Origin> {
    let mut longest = vec![vec![0; after.len() + 1]; before.len() + 1];
    for old in (0..before.len()).rev() {
        for new in (0..after.len()).rev() {
            longest[old][new] = if before[old] == after[new] {
                longest[old + 1][new + 1] + 1
            } else {
                longest[old + 1][new].max(longest[old][new + 1])
            };
        }
    }
    let mut origins = vec![Origin::Added; after.len()];
    let mut anchors = Vec::new();
    let (mut old, mut new) = (0, 0);
    while old < before.len() && new < after.len() {
        if before[old] == after[new] {
            origins[new] = Origin::Kept(old);
            anchors.push((old, new));
            old += 1;
            new += 1;
        } else if longest[old + 1][new] >= longest[old][new + 1] {
            old += 1;
        } else {
            new += 1;
        }
    }
    anchors.push((before.len(), after.len()));

    let mut left: Vec<usize> = (0..before.len())
        .filter(|old| !anchors.iter().any(|(anchor, _)| anchor == old))
        .collect();
    for new in 0..after.len() {
        if origins[new] == Origin::Added
            && let Some(at) = left.iter().position(|old| before[*old] == after[new])
        {
            origins[new] = Origin::Kept(left.remove(at));
        }
    }
    for (place, value) in after.iter().enumerate() {
        let equal: Vec<usize> = (place..after.len())
            .filter(|other| matches!(origins[*other], Origin::Kept(_)) && after[*other] == *value)
            .collect();
        let mut sources: Vec<usize> = equal
            .iter()
            .filter_map(|other| origins[*other].source())
            .collect();
        sources.sort_unstable();
        for (other, source) in equal.into_iter().zip(sources) {
            origins[other] = Origin::Kept(source);
        }
    }

    let (mut old_start, mut new_start) = (0, 0);
    for (old_end, new_end) in anchors {
        let removed: Vec<usize> = left
            .iter()
            .copied()
            .filter(|old| (old_start..old_end).contains(old))
            .collect();
        let added: Vec<usize> = (new_start..new_end)
            .filter(|new| origins[*new] == Origin::Added)
            .collect();
        if removed.len() == added.len() {
            for (old, new) in removed.into_iter().zip(added) {
                origins[new] = Origin::Edited(old);
            }
        }
        (old_start, new_start) = (old_end + 1, new_end + 1);
    }
    origins
}

fn rearrange(item: &mut Item, origins: &[Origin], written: &[Item]) {
    match item {
        Item::ArrayOfTables(tables) => {
            let mut old: Vec<Option<Table>> = tables.iter().cloned().map(Some).collect();
            let first = first_prefix(old.first().and_then(Option::as_ref).map(Table::decor));
            let mut positions: Vec<Option<isize>> = origins
                .iter()
                .filter_map(|origin| origin.source())
                .map(|index| old[index].as_ref().and_then(Table::position))
                .collect();
            positions.sort_unstable();
            let mut positions = positions.into_iter();
            tables.clear();
            for (place, origin) in origins.iter().enumerate() {
                let table = match origin.source() {
                    Some(index) => old[index].take().map(|mut table| {
                        table.set_position(positions.next().flatten());
                        lead(table.decor_mut(), place, Some(index), first.as_ref(), "\n");
                        table
                    }),
                    None => standard_table(&written[place]).map(|mut table| {
                        lead(table.decor_mut(), place, None, first.as_ref(), "\n");
                        table
                    }),
                };
                if let Some(table) = table {
                    tables.push(table);
                }
            }
        }
        Item::Value(Value::Array(values)) => {
            let mut old: Vec<Option<Value>> = values.iter().cloned().map(Some).collect();
            let first = first_prefix(old.first().and_then(Option::as_ref).map(Value::decor));
            values.clear();
            for (place, origin) in origins.iter().enumerate() {
                let value = match origin.source() {
                    Some(index) => old[index].take(),
                    None => Some(inline(&written[place])),
                };
                if let Some(mut value) = value {
                    lead(value.decor_mut(), place, origin.source(), first.as_ref(), " ");
                    values.push_formatted(value);
                }
            }
        }
        _ => {}
    }
}

fn first_prefix(decor: Option<&Decor>) -> Option<RawString> {
    decor.and_then(Decor::prefix).cloned()
}

fn lead(decor: &mut Decor, place: usize, source: Option<usize>, first: Option<&RawString>, separator: &str) {
    match (place, source) {
        (0, Some(0)) => {}
        (0, _) => {
            if let Some(first) = first {
                decor.set_prefix(first.clone());
            }
        }
        (_, Some(0)) => decor.set_prefix(separator),
        _ => {}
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

    fn parse(source: &str) -> Config {
        Config::parse(source).unwrap()
    }

    fn known(source: &str) -> Config {
        crate::settings::layers::known(source).unwrap().config
    }

    fn save(source: &str, change: impl FnOnce(&mut Config)) -> String {
        let before = known(source);
        let mut after = before.clone();
        change(&mut after);
        let edited = edit(source, &before, &after).unwrap();
        assert_eq!(known(&edited), after);
        edited
    }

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

    #[test]
    fn entries_of_an_array_of_tables_keep_the_keys_dupin_does_not_know() {
        let echo = parse("[[advanced.kinds.text.actions]]\ntitle = \"Echo\"\nscript = \"echo.sh\"\n")
            .advanced
            .kinds
            .text
            .actions;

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
            "[[advanced.kinds.text.actions]]\ntitle = \"Shout\"\nscript = \"shout.sh\"\nfuture_icon = \"megaphone\"\n"
        );
        assert_eq!(
            save(ACTIONS, |config| {
                actions(config).remove(0);
            }),
            "[[advanced.kinds.text.actions]]\ntitle = \"Count\"\nscript = \"count.sh\"\n"
        );
        assert_eq!(
            save(ACTIONS, |config| actions(config).extend(echo.clone())),
            format!("{ACTIONS}\n[[advanced.kinds.text.actions]]\ntitle = \"Echo\"\nscript = \"echo.sh\"\n")
        );
        assert_eq!(
            save(ACTIONS, |config| actions(config).insert(0, echo[0].clone())),
            format!("[[advanced.kinds.text.actions]]\ntitle = \"Echo\"\nscript = \"echo.sh\"\n\n{ACTIONS}")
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

    #[test]
    fn reordered_entries_take_the_keys_dupin_does_not_know_with_them() {
        let shout = block("Shout", "shout.sh", Some("megaphone"));
        let count = block("Count", "count.sh", None);
        assert_eq!(ACTIONS, format!("{shout}\n{count}"));
        assert_eq!(
            save(ACTIONS, |config| actions(config).swap(0, 1)),
            format!("{count}\n{shout}")
        );
    }

    #[test]
    fn removing_and_adding_entries_in_one_save_keeps_each_entry_its_own_keys() {
        let shout = block("Shout", "shout.sh", Some("megaphone"));
        let count = block("Count", "count.sh", Some("abacus"));
        let echo = block("Echo", "echo.sh", Some("parrot"));
        let edited = save(&format!("{shout}\n{count}\n{echo}"), |config| {
            actions(config).remove(1);
            actions(config).push(action("Joke", "joke.sh"));
        });
        assert_eq!(
            edited,
            format!("{shout}\n{echo}\n{}", block("Joke", "joke.sh", None))
        );
    }

    #[test]
    fn equal_entries_keep_their_own_keys_in_their_own_order() {
        let first = block("Shout", "shout.sh", Some("megaphone"));
        let second = block("Shout", "shout.sh", Some("bell"));
        let count = block("Count", "count.sh", None);
        let yell = |entry: &str| entry.replace("\"Shout\"", "\"Yell\"");

        let twins = format!("{first}\n{second}");
        assert_eq!(
            save(&twins, |config| actions(config)[0].title = "Yell".into()),
            format!("{}\n{second}", yell(&first))
        );
        assert_eq!(
            save(&twins, |config| actions(config)[1].title = "Yell".into()),
            format!("{first}\n{}", yell(&second))
        );

        let apart = format!("{first}\n{count}\n{second}");
        assert_eq!(
            save(&apart, |config| {
                let counted = actions(config).remove(1);
                actions(config).insert(0, counted);
            }),
            format!("{count}\n{first}\n{second}")
        );
    }

    #[test]
    fn the_keys_dupin_does_not_know_must_stay_with_their_owner() {
        let kept = Ledger::default();
        assert!(kept.keeps_unknown_keys(SEARCH, SEARCH));
        assert!(!kept.keeps_unknown_keys(SEARCH, &SEARCH.replace("future_search = true\n", "")));
        assert!(!kept.keeps_unknown_keys(SEARCH, &SEARCH.replace("true", "false")));

        let removed = Ledger {
            removed: vec![vec![
                Segment::Key("web_searches".into()),
                Segment::Key("docs".into()),
            ]],
            ..Ledger::default()
        };
        assert!(removed.keeps_unknown_keys(SEARCH, ""));

        let shout = block("Shout", "shout.sh", Some("megaphone"));
        let count = block("Count", "count.sh", None);
        let misplaced = format!(
            "{}\n{}",
            block("Shout", "shout.sh", None),
            block("Count", "count.sh", Some("megaphone"))
        );
        assert!(!kept.keeps_unknown_keys(ACTIONS, &misplaced));

        let actions = ["advanced", "kinds", "text", "actions"].map(|key| Segment::Key(key.into()));
        let swapped = Ledger {
            renumbered: BTreeMap::from([(actions.to_vec(), vec![Some(1), Some(0)])]),
            ..Ledger::default()
        };
        assert!(swapped.keeps_unknown_keys(ACTIONS, &format!("{count}\n{shout}")));
        assert!(!swapped.keeps_unknown_keys(ACTIONS, ACTIONS));
    }
}
