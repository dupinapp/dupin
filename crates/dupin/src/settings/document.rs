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
    Save {
        after,
        after_values: &after_values,
        path: Vec::new(),
    }
    .apply(
        document.as_table_mut(),
        true,
        &values(before)?,
        &after_values,
        in_declaration_order.as_table(),
    );
    let edited = document.to_string();
    if !super::layers::known(&edited).is_ok_and(|known| known.config == *after) {
        return Err(ENCODE.into());
    }
    Ok(edited)
}

enum Step {
    Key(String),
    Index(usize),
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
        let front = before
            .iter()
            .zip(after)
            .take_while(|(old, new)| old == new)
            .count();
        let back = before[front..]
            .iter()
            .rev()
            .zip(after[front..].iter().rev())
            .take_while(|(old, new)| old == new)
            .count();
        let (removed, added) = (before.len() - back, after.len() - back);
        let paired = removed.min(added);
        for index in front..paired {
            self.at(Step::Index(index), |save| {
                save.entry(item, index, &before[index], &after[index], &written[index]);
            });
        }
        for _ in paired..removed {
            remove_entry(item, paired);
        }
        for (index, written) in written.iter().enumerate().take(added).skip(paired) {
            insert_entry(item, index, written);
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
                (toml::Value::Array(entries), Step::Index(index)) => match entries.get_mut(*index) {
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

fn remove_entry(item: &mut Item, index: usize) {
    let prefix = match item {
        Item::ArrayOfTables(tables) => tables.remove(index).decor().prefix().cloned(),
        Item::Value(Value::Array(values)) => values.remove(index).decor().prefix().cloned(),
        _ => None,
    };
    let first = match item {
        Item::ArrayOfTables(tables) if index == 0 => tables.get_mut(0).map(Table::decor_mut),
        Item::Value(Value::Array(values)) if index == 0 => values.get_mut(0).map(Value::decor_mut),
        _ => None,
    };
    if let (Some(first), Some(prefix)) = (first, prefix) {
        first.set_prefix(prefix);
    }
}

fn insert_entry(item: &mut Item, index: usize, written: &Item) {
    match item {
        Item::ArrayOfTables(tables) => {
            let Some(mut table) = standard_table(written) else {
                return;
            };
            if index == 0
                && let Some(first) = tables.get_mut(0)
            {
                take_prefix(table.decor_mut(), first.decor_mut(), "\n");
            }
            tables.insert(index, table);
        }
        Item::Value(Value::Array(values)) => {
            let mut value = inline(written);
            if index == 0
                && let Some(first) = values.get_mut(0)
            {
                take_prefix(value.decor_mut(), first.decor_mut(), " ");
            }
            values.insert(index, value);
        }
        _ => {}
    }
}

fn take_prefix(new: &mut Decor, first: &mut Decor, separator: &str) {
    new.set_prefix(first.prefix().cloned().unwrap_or_default());
    first.set_prefix(separator);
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
}
