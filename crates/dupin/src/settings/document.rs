use dupin_core::Config;
use toml_edit::{
    Array, ArrayOfTables, DocumentMut, InlineTable, Item, Key, RawString, Table, TableLike, Value,
};

pub(super) fn edit(source: &str, before: &Config, after: &Config) -> Result<String, String> {
    const ENCODE: &str = "could not encode config.toml";
    const EDIT: &str = "could not edit config.toml";
    let mut document: DocumentMut = source.parse().map_err(|_| EDIT)?;
    let read = Read::of(source).ok_or(EDIT)?;
    let values = |config: &Config| toml::Table::try_from(config).map_err(|_| ENCODE);
    let in_declaration_order: DocumentMut = toml::to_string(after)
        .ok()
        .and_then(|source| source.parse().ok())
        .ok_or(ENCODE)?;
    let after_values = values(after)?;
    let mut save = Save {
        after,
        after_values: &after_values,
        source: &read,
        path: Vec::new(),
    };
    save.apply(
        document.as_table_mut(),
        true,
        &values(before)?,
        &after_values,
        in_declaration_order.as_table(),
    )?;
    let edited = document.to_string();
    if !keeps_unknown_keys(&read, &edited, after) {
        return Err(ENCODE.into());
    }
    Ok(edited)
}

#[derive(Clone)]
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
                text.push_str(&Key::new(key.as_str()).display_repr());
            }
            Segment::Index(index) => text.push_str(&format!("[{index}]")),
        }
    }
    text
}

struct Read {
    full: toml::Value,
    known: toml::Value,
}

impl Read {
    fn of(source: &str) -> Option<Self> {
        let full: toml::Table = toml::from_str(source).ok()?;
        let known = super::layers::known(source).ok()?.table;
        Some(Self {
            full: toml::Value::Table(full),
            known: toml::Value::Table(known),
        })
    }

    fn unknown_keys(&self) -> Vec<(Vec<Segment>, &toml::Value)> {
        let mut found = Vec::new();
        unknown_keys(&self.full, &self.known, &mut Vec::new(), &mut found);
        found
    }
}

fn unknown_keys<'a>(
    full: &'a toml::Value,
    known: &toml::Value,
    path: &mut Vec<Segment>,
    found: &mut Vec<(Vec<Segment>, &'a toml::Value)>,
) {
    match (full, known) {
        (toml::Value::Table(full), toml::Value::Table(known)) => {
            for (key, value) in full {
                path.push(Segment::Key(key.clone()));
                match known.get(key) {
                    Some(known) => unknown_keys(value, known, path, found),
                    None => found.push((path.clone(), value)),
                }
                path.pop();
            }
        }
        (toml::Value::Array(full), toml::Value::Array(known)) => {
            for (index, (value, known)) in full.iter().zip(known).enumerate() {
                path.push(Segment::Index(index));
                unknown_keys(value, known, path, found);
                path.pop();
            }
        }
        _ => {}
    }
}

fn lookup<'a>(value: &'a toml::Value, path: &[Segment]) -> Option<&'a toml::Value> {
    path.iter()
        .try_fold(value, |value, segment| match (value, segment) {
            (toml::Value::Table(table), Segment::Key(key)) => table.get(key),
            (toml::Value::Array(entries), Segment::Index(index)) => entries.get(*index),
            _ => None,
        })
}

fn emptied(mut value: toml::Value, path: &[Segment]) -> Option<toml::Value> {
    let mut slot = &mut value;
    for segment in path {
        slot = match (slot, segment) {
            (toml::Value::Table(table), Segment::Key(key)) => table
                .entry(key.as_str())
                .or_insert_with(|| toml::Value::Table(toml::Table::new())),
            (toml::Value::Array(entries), Segment::Index(index)) => entries.get_mut(*index)?,
            _ => return None,
        };
    }
    *slot = toml::Value::Table(toml::Table::new());
    Some(value)
}

fn keeps_unknown_keys(source: &Read, edited: &str, after: &Config) -> bool {
    let (Ok(known), Ok(full)) = (
        super::layers::known(edited),
        toml::from_str::<toml::Table>(edited),
    ) else {
        return false;
    };
    if known.config != *after {
        return false;
    }
    let full = toml::Value::Table(full);
    source.unknown_keys().into_iter().all(|(path, value)| {
        lookup(&full, &path).is_some_and(|kept| kept.to_string() == value.to_string())
            || removed_with_its_table(&source.full, &full, &path, after)
    })
}

fn removed_with_its_table(
    source: &toml::Value,
    edited: &toml::Value,
    path: &[Segment],
    after: &Config,
) -> bool {
    (1..=path.len()).map(|end| &path[..end]).any(|table| {
        lookup(edited, table).is_none()
            && matches!(lookup(source, table), Some(toml::Value::Table(_)))
            && emptied(edited.clone(), table)
                .and_then(|probe| toml::to_string(&probe).ok())
                .is_some_and(|probe| {
                    super::layers::known(&probe)
                        .ok()
                        .is_none_or(|probe| probe.config != *after)
                })
    })
}

struct Save<'a> {
    after: &'a Config,
    after_values: &'a toml::Table,
    source: &'a Read,
    path: Vec<Segment>,
}

impl Save<'_> {
    fn apply(
        &mut self,
        table: &mut dyn TableLike,
        standard: bool,
        before: &toml::Table,
        after: &toml::Table,
        written: &dyn TableLike,
    ) -> Result<(), String> {
        for (key, previous) in before.iter().filter(|(key, _)| !after.contains_key(*key)) {
            self.at(key, |save| save.remove(table, key, previous))?;
        }
        for (key, written) in written.iter() {
            let (previous, Some(value)) = (before.get(key), after.get(key)) else {
                continue;
            };
            if previous == Some(value) {
                continue;
            }
            self.at(key, |save| {
                save.change(table, standard, key, previous, value, written)
            })?;
        }
        Ok(())
    }

    fn at<T>(&mut self, key: &str, edit: impl FnOnce(&mut Self) -> T) -> T {
        self.path.push(Segment::Key(key.to_owned()));
        let result = edit(self);
        self.path.pop();
        result
    }

    fn remove(&mut self, table: &mut dyn TableLike, key: &str, previous: &toml::Value) -> Result<(), String> {
        let toml::Value::Table(previous) = previous else {
            self.rewrite()?;
            table.remove(key);
            return Ok(());
        };
        if self.empty_reads_as_absent()
            && let Some(item) = table.get_mut(key)
            && self.within(item, previous, &toml::Table::new(), &Table::new())?
            && item.as_table_like().is_some_and(|kept| !kept.is_empty())
        {
            return Ok(());
        }
        table.remove(key);
        Ok(())
    }

    fn change(
        &mut self,
        table: &mut dyn TableLike,
        standard: bool,
        key: &str,
        previous: Option<&toml::Value>,
        value: &toml::Value,
        written: &Item,
    ) -> Result<(), String> {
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
                && self.within(item, previous, value, written)?
            {
                return Ok(());
            }
        }
        self.rewrite()?;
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
        Ok(())
    }

    fn within(
        &mut self,
        item: &mut Item,
        before: &toml::Table,
        after: &toml::Table,
        written: &dyn TableLike,
    ) -> Result<bool, String> {
        match item {
            Item::Table(inner) => {
                let standard = !inner.is_dotted();
                self.apply(inner, standard, before, after, written)?;
            }
            Item::Value(Value::InlineTable(inner)) => {
                let closing = last_suffix(inner);
                self.apply(inner, false, before, after, written)?;
                move_suffix(inner, closing);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn rewrite(&self) -> Result<(), String> {
        let (Some(full), Some(known)) = (
            lookup(&self.source.full, &self.path),
            lookup(&self.source.known, &self.path),
        ) else {
            return Ok(());
        };
        let mut found = Vec::new();
        unknown_keys(full, known, &mut self.path.clone(), &mut found);
        match found.first() {
            None => Ok(()),
            Some((key, _)) => Err(format!(
                "could not save config.toml: this change rewrites {}, which holds {}, a key Dupin doesn't know; make the change in config.toml",
                dotted(&self.path),
                dotted(key),
            )),
        }
    }

    fn empty_reads_as_absent(&self) -> bool {
        emptied(toml::Value::Table(self.after_values.clone()), &self.path)
            .and_then(|probe| probe.try_into::<Config>().ok())
            .is_some_and(|probe| probe == *self.after)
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

    #[test]
    fn a_table_holding_only_keys_dupin_does_not_know_keeps_them_when_a_key_joins_it() {
        assert_eq!(
            save("[sync]\nfuture_sync = true\n", |config| config.sync.folder =
                "/Users/me/Sync".into()),
            "[sync]\nfuture_sync = true\nfolder = \"/Users/me/Sync\"\n"
        );
    }

    fn block(title: &str, script: &str, extra: &str) -> String {
        format!("[[advanced.kinds.text.actions]]\ntitle = \"{title}\"\nscript = \"{script}\"\n{extra}")
    }

    fn actions(config: &mut Config) -> &mut Vec<dupin_core::config::KindAction> {
        &mut config.advanced.kinds.text.actions
    }

    fn refused(key: &str) -> Result<String, String> {
        Err(format!(
            "could not save config.toml: this change rewrites advanced.kinds.text.actions, which holds advanced.kinds.text.actions{key}, a key Dupin doesn't know; make the change in config.toml"
        ))
    }

    #[test]
    fn an_unchanged_array_keeps_the_keys_dupin_does_not_know() {
        let source = format!(
            "file_limit = 37\n\n{}\n{}",
            block(
                "Shout",
                "shout.sh",
                "future_icon = \"megaphone\"\nfuture_level = nan\n"
            ),
            block("Count", "count.sh", "")
        );
        assert_eq!(
            save(&source, |config| config.file_limit = 50),
            source.replace("file_limit = 37", "file_limit = 50")
        );

        let inline = "file_limit = 37\n\n[advanced.kinds.text]\nactions = [{ title = \"Shout\", script = \"shout.sh\", future_icon = \"megaphone\" }]\n";
        assert_eq!(
            save(inline, |config| config.file_limit = 50),
            inline.replace("file_limit = 37", "file_limit = 50")
        );
    }

    #[test]
    fn changing_an_array_that_holds_keys_dupin_does_not_know_is_refused() {
        let icon = format!(
            "{}\n{}",
            block("Shout", "shout.sh", "future_icon = \"megaphone\"\n"),
            block("Count", "count.sh", "")
        );
        let rename = |config: &mut Config| actions(config)[1].title = "Tally".into();
        assert_eq!(attempt(&icon, rename), refused("[0].future_icon"));
        assert_eq!(
            attempt(&icon, |config| actions(config).clear()),
            refused("[0].future_icon")
        );

        let style = format!(
            "{}\n[advanced.kinds.text.actions.future_style]\ncolour = \"red\"\n",
            block("Shout", "shout.sh", "")
        );
        assert_eq!(attempt(&style, rename_first), refused("[0].future_style"));

        let inline = "[advanced.kinds.text]\nactions = [{ title = \"Shout\", script = \"shout.sh\", future_icon = \"megaphone\" }]\n";
        assert_eq!(attempt(inline, rename_first), refused("[0].future_icon"));
    }

    fn rename_first(config: &mut Config) {
        actions(config)[0].title = "Yell".into();
    }

    #[test]
    fn changing_an_array_without_keys_dupin_does_not_know_rewrites_it() {
        let source = format!(
            "{}\n{}",
            block("Shout", "shout.sh", ""),
            block("Count", "count.sh", "")
        );
        assert_eq!(
            save(&source, rename_first),
            source.replace("\"Shout\"", "\"Yell\"")
        );
        assert_eq!(
            save(&source, |config| {
                actions(config).remove(0);
            }),
            block("Count", "count.sh", "")
        );

        let inline =
            "[advanced.kinds.text]\nactions = [{ title = \"Shout\", script = \"shout.sh\" }]   # mine\n";
        assert_eq!(
            save(inline, rename_first),
            inline.replace("\"Shout\"", "\"Yell\"")
        );
    }

    #[test]
    fn a_save_keeps_every_key_dupin_does_not_know_unless_its_entry_goes() {
        let check = |source: &str, edited: &str| {
            keeps_unknown_keys(&Read::of(source).unwrap(), edited, &known(edited))
        };
        let icon = block(
            "Shout",
            "shout.sh",
            "future_icon = \"megaphone\"\nfuture_level = nan\n",
        );
        assert!(check(&icon, &icon));
        assert!(!check(&icon, &icon.replace("future_icon = \"megaphone\"\n", "")));
        assert!(!check(&icon, &icon.replace("\"megaphone\"", "\"bell\"")));
        assert!(!check(&icon, ""));
        let inline = "[advanced.kinds.text]\nactions = [{ title = \"Shout\", script = \"shout.sh\", future_icon = \"megaphone\" }]\n";
        assert!(!check(inline, ""));

        let synced = "[sync]\nfolder = \"/Users/me/Sync\"\nfuture_sync = true\n";
        assert!(check(synced, "[sync]\nfuture_sync = true\n"));
        assert!(!check(synced, ""));

        assert!(check(SEARCH, ""));
    }

    #[test]
    fn a_path_names_its_keys_as_toml_writes_them() {
        let path = [
            Segment::Key("bindings".into()),
            Segment::Key("cmd+k".into()),
            Segment::Key("say \"hi\"".into()),
            Segment::Index(0),
        ];
        assert_eq!(dotted(&path), r#"bindings."cmd+k".'say "hi"'[0]"#);
    }
}
