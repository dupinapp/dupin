use dupin_core::Config;
use dupin_core::config::source::{self, SCHEMA_KEY, SCHEMA_URL, Segment, dotted, lookup};
use jsonc_parser::ast;
use jsonc_parser::cst::{CstInputValue, CstNode, CstObject, CstObjectProp, CstRootNode};
use serde_json::{Map, Value};

const ENCODE: &str = "could not encode config.jsonc";
const EDIT: &str = "could not edit config.jsonc";

pub(super) fn edit(source: &str, before: &Config, after: &Config) -> Result<String, String> {
    let root = CstRootNode::parse(source, &source::parse_options()).map_err(|_| EDIT)?;
    let read = Read::of(source).ok_or(EDIT)?;
    let declared = serde_json::to_string(after).map_err(|_| ENCODE)?;
    let declared = jsonc_parser::parse_to_ast(&declared, &Default::default(), &Default::default())
        .ok()
        .and_then(|parsed| parsed.value)
        .ok_or(ENCODE)?;
    let ast::Value::Object(declared) = declared else {
        return Err(ENCODE.into());
    };
    let after_values = values(after)?;
    let fresh = root.value().is_none();
    let object = root.object_value_or_set();
    if fresh {
        object.append(SCHEMA_KEY, SCHEMA_URL.into());
    }
    let mut save = Save {
        after,
        after_values: &after_values,
        source: &read,
        path: Vec::new(),
    };
    save.apply(&object, &values(before)?, &after_values, Some(&declared))?;
    let mut edited = root.to_string();
    if fresh && !edited.ends_with('\n') {
        edited.push('\n');
    }
    if !keeps_unknown_keys(&read, &edited, after) {
        return Err(ENCODE.into());
    }
    Ok(edited)
}

fn values(config: &Config) -> Result<Map<String, Value>, String> {
    match serde_json::to_value(config).map(without_nulls) {
        Ok(Value::Object(values)) => Ok(values),
        _ => Err(ENCODE.into()),
    }
}

fn without_nulls(value: Value) -> Value {
    match value {
        Value::Object(object) => Value::Object(
            object
                .into_iter()
                .filter(|(_, value)| !value.is_null())
                .map(|(key, value)| (key, without_nulls(value)))
                .collect(),
        ),
        Value::Array(entries) => Value::Array(entries.into_iter().map(without_nulls).collect()),
        value => value,
    }
}

struct Read {
    full: Value,
    known: Value,
}

impl Read {
    fn of(source: &str) -> Option<Self> {
        let full = source::read(source).ok()?;
        let known = super::layers::known(source).ok()?.table;
        Some(Self {
            full: Value::Object(full),
            known: Value::Object(known),
        })
    }

    fn unknown_keys(&self) -> Vec<(Vec<Segment>, &Value)> {
        let mut found = Vec::new();
        unknown_keys(&self.full, &self.known, &mut Vec::new(), &mut found);
        found
    }
}

fn unknown_keys<'a>(
    full: &'a Value,
    known: &Value,
    path: &mut Vec<Segment>,
    found: &mut Vec<(Vec<Segment>, &'a Value)>,
) {
    match (full, known) {
        (Value::Object(full), Value::Object(known)) => {
            for (key, value) in full {
                path.push(Segment::Key(key.clone()));
                match known.get(key) {
                    Some(known) => unknown_keys(value, known, path, found),
                    None => found.push((path.clone(), value)),
                }
                path.pop();
            }
        }
        (Value::Array(full), Value::Array(known)) => {
            for (index, (value, known)) in full.iter().zip(known).enumerate() {
                path.push(Segment::Index(index));
                unknown_keys(value, known, path, found);
                path.pop();
            }
        }
        _ => {}
    }
}

fn emptied(mut value: Value, path: &[Segment]) -> Option<Value> {
    let mut slot = &mut value;
    for segment in path {
        slot = match (slot, segment) {
            (Value::Object(object), Segment::Key(key)) => object
                .entry(key.as_str())
                .or_insert_with(|| Value::Object(Map::new())),
            (Value::Array(entries), Segment::Index(index)) => entries.get_mut(*index)?,
            _ => return None,
        };
    }
    *slot = Value::Object(Map::new());
    Some(value)
}

fn reads_as(value: Value, config: &Config) -> bool {
    match value {
        Value::Object(object) => Config::from_object(object).is_ok_and(|read| read == *config),
        _ => false,
    }
}

fn keeps_unknown_keys(source: &Read, edited: &str, after: &Config) -> bool {
    let (Ok(known), Ok(full)) = (super::layers::known(edited), source::read(edited)) else {
        return false;
    };
    if known.config != *after {
        return false;
    }
    let full = Value::Object(full);
    source.unknown_keys().into_iter().all(|(path, value)| {
        lookup(&full, &path) == Some(value) || removed_with_its_object(&source.full, &full, &path, after)
    })
}

fn removed_with_its_object(source: &Value, edited: &Value, path: &[Segment], after: &Config) -> bool {
    (1..=path.len()).map(|end| &path[..end]).any(|object| {
        lookup(edited, object).is_none()
            && matches!(lookup(source, object), Some(Value::Object(_)))
            && emptied(edited.clone(), object).is_some_and(|probe| {
                super::layers::known(&probe.to_string())
                    .ok()
                    .is_none_or(|probe| probe.config != *after)
            })
    })
}

struct Save<'a> {
    after: &'a Config,
    after_values: &'a Map<String, Value>,
    source: &'a Read,
    path: Vec<Segment>,
}

impl Save<'_> {
    fn apply(
        &mut self,
        object: &CstObject,
        before: &Map<String, Value>,
        after: &Map<String, Value>,
        declared: Option<&ast::Object<'_>>,
    ) -> Result<(), String> {
        for (key, previous) in before.iter().filter(|(key, _)| !after.contains_key(*key)) {
            self.at(key, |save| save.remove(object, key, previous))?;
        }
        let Some(declared) = declared else {
            return Ok(());
        };
        for property in &declared.properties {
            let key = property.name.as_str();
            let (previous, Some(value)) = (before.get(key), after.get(key)) else {
                continue;
            };
            if previous == Some(value) {
                continue;
            }
            self.at(key, |save| {
                save.change(object, key, previous, value, &property.value)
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

    fn remove(&mut self, object: &CstObject, key: &str, previous: &Value) -> Result<(), String> {
        let Value::Object(previous) = previous else {
            self.rewrite()?;
            if let Some(property) = object.get(key) {
                remove_property(property);
            }
            return Ok(());
        };
        if self.empty_reads_as_absent()
            && let Some(inner) = object.get(key).and_then(|property| property.object_value())
        {
            self.apply(&inner, previous, &Map::new(), None)?;
            if !inner.properties().is_empty() {
                return Ok(());
            }
        }
        if let Some(property) = object.get(key) {
            remove_property(property);
        }
        Ok(())
    }

    fn change(
        &mut self,
        object: &CstObject,
        key: &str,
        previous: Option<&Value>,
        value: &Value,
        declared: &ast::Value<'_>,
    ) -> Result<(), String> {
        let existing = object.get(key);
        let unwritten = Map::new();
        let previous_object = match previous {
            Some(Value::Object(previous)) => Some(previous),
            None if existing
                .as_ref()
                .is_some_and(|property| property.object_value().is_some()) =>
            {
                Some(&unwritten)
            }
            _ => None,
        };
        if let (Some(previous), Value::Object(value), ast::Value::Object(declared)) =
            (previous_object, value, declared)
            && let Some(inner) = object.object_value_or_create(key)
        {
            self.apply(&inner, previous, value, Some(declared))?;
            if inner.properties().is_empty()
                && self.empty_reads_as_absent()
                && let Some(property) = object.get(key)
            {
                remove_property(property);
            }
            return Ok(());
        }
        self.rewrite()?;
        match existing {
            Some(property) => property.set_value(input(declared)),
            None => {
                object.append(key, input(declared));
            }
        }
        Ok(())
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
                "could not save config.jsonc: this change rewrites {}, which holds {}, a key Dupin doesn't know; make the change in config.jsonc",
                dotted(&self.path),
                dotted(key),
            )),
        }
    }

    fn empty_reads_as_absent(&self) -> bool {
        emptied(Value::Object(self.after_values.clone()), &self.path)
            .is_some_and(|probe| reads_as(probe, self.after))
    }
}

fn remove_property(property: CstObjectProp) {
    let above: Vec<CstNode> = property.previous_siblings().collect();
    let skip_spaces = |mut at: usize| {
        while above.get(at).is_some_and(CstNode::is_whitespace) {
            at += 1;
        }
        at
    };
    let mut doomed = Vec::new();
    let at = skip_spaces(0);
    if above.get(at).is_some_and(CstNode::is_newline) {
        let mut scan = at;
        loop {
            let comment = skip_spaces(scan + 1);
            let end = skip_spaces(comment + 1);
            if !above.get(comment).is_some_and(CstNode::is_comment)
                || !above.get(end).is_some_and(CstNode::is_newline)
            {
                break;
            }
            doomed.extend(above[scan + 1..=end].iter().cloned());
            scan = end;
        }
        if above.get(skip_spaces(scan + 1)).is_some_and(CstNode::is_newline) {
            doomed.push(above[at].clone());
        }
    }
    for node in doomed {
        node.remove();
    }
    property.remove();
}

fn input(value: &ast::Value<'_>) -> CstInputValue {
    match value {
        ast::Value::NullKeyword(_) => CstInputValue::Null,
        ast::Value::BooleanLit(lit) => CstInputValue::Bool(lit.value),
        ast::Value::NumberLit(lit) => CstInputValue::Number(lit.value.to_owned()),
        ast::Value::StringLit(lit) => CstInputValue::String(lit.value.to_string()),
        ast::Value::Array(array) => CstInputValue::Array(array.elements.iter().map(input).collect()),
        ast::Value::Object(object) => CstInputValue::Object(
            object
                .properties
                .iter()
                .filter(|property| !matches!(property.value, ast::Value::NullKeyword(_)))
                .map(|property| (property.name.as_str().to_owned(), input(&property.value)))
                .collect(),
        ),
    }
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

    const SOURCE: &str = r#"// Dupin, as I like it.
{
  "$schema": "https://dupin.app/config.schema.json",
  "hotkey":   "alt+space",   // muscle memory
  "show_recent": true,
  "dictionary_keywords": [
    "define",  // the one I use
    "word",
  ],
  "window_management": true,

  // Shorter results.
  "file_limit": 37,

  "theme": { "corner_radius": 20, "panel_width": 700 },

  "bindings": {
    "cmd+shift+v": { // clipboard
      "target": "command",
      "command": "clipboard"
    },
    // Keep for later.
    "alt+cmd+t": {
      "target": "script",
      "script": "todo.sh"
    }
  },

  "aliases": {
    "g": "web:g", // search
    "cal": "calendar"
  },

  "clipboard": {
    // A long memory.
    "max_entries": 900
  }
}
"#;

    #[test]
    fn saves_change_only_the_values_they_touch() {
        let mut expected = SOURCE.to_owned();
        let edited = save(SOURCE, |config| config.file_limit = 50);
        expected = expected.replace(r#""file_limit": 37"#, r#""file_limit": 50"#);
        assert_eq!(edited, expected);

        let edited = save(&edited, |config| config.hotkey = "ctrl+space".into());
        expected = expected.replace(r#""alt+space""#, r#""ctrl+space""#);
        assert_eq!(edited, expected);

        let edited = save(&edited, |config| config.theme.panel_width = 800);
        expected = expected.replace(r#""panel_width": 700"#, r#""panel_width": 800"#);
        assert_eq!(edited, expected);

        let edited = save(&edited, |config| config.clipboard.max_entries = 1000);
        expected = expected.replace(r#""max_entries": 900"#, r#""max_entries": 1000"#);
        assert_eq!(edited, expected);

        let edited = save(&edited, |config| {
            config.bindings.get_mut("cmd+shift+v").unwrap().clone_from(
                &parse(r#"{ "bindings": { "x": { "target": "command", "command": "snippets" } } }"#).bindings
                    ["x"],
            );
        });
        expected = expected.replace(r#""command": "clipboard""#, r#""command": "snippets""#);
        assert_eq!(edited, expected);

        assert_eq!(save(&edited, |_| {}), expected);
    }

    #[test]
    fn removing_a_binding_or_an_alias_removes_only_its_own_lines() {
        let edited = save(SOURCE, |config| {
            config.bindings.remove("alt+cmd+t");
        });
        assert_eq!(
            edited,
            SOURCE.replace(
                ",\n    // Keep for later.\n    \"alt+cmd+t\": {\n      \"target\": \"script\",\n      \"script\": \"todo.sh\"\n    }",
                ""
            )
        );

        let edited = save(SOURCE, |config| {
            config.aliases.0.remove("cal");
        });
        assert_eq!(
            edited,
            SOURCE.replace(
                "\"web:g\", // search\n    \"cal\": \"calendar\"",
                "\"web:g\" // search"
            )
        );

        let edited = save(SOURCE, |config| config.aliases = Default::default());
        assert_eq!(
            edited,
            SOURCE.replace(
                "  \"aliases\": {\n    \"g\": \"web:g\", // search\n    \"cal\": \"calendar\"\n  },\n\n",
                ""
            )
        );
    }

    #[test]
    fn a_key_joins_the_object_that_holds_it_or_a_new_one() {
        let edited = save(SOURCE, |config| config.clipboard.include_images = false);
        assert_eq!(
            edited,
            SOURCE.replace(
                "\"max_entries\": 900\n",
                "\"max_entries\": 900,\n    \"include_images\": false\n"
            )
        );

        let edited = save(SOURCE, |config| config.calendar.enabled = true);
        assert_eq!(
            edited,
            SOURCE.replace(
                "    \"max_entries\": 900\n  }\n",
                "    \"max_entries\": 900\n  },\n  \"calendar\": {\n    \"enabled\": true\n  }\n"
            )
        );

        let edited = save(SOURCE, |config| config.theme.font_size = 14);
        assert_eq!(
            edited,
            SOURCE.replace(
                "{ \"corner_radius\": 20, \"panel_width\": 700 }",
                "{\n    \"corner_radius\": 20,\n    \"panel_width\": 700,\n    \"font_size\": 14\n  }"
            )
        );

        let edited = save(SOURCE, |config| {
            config.bindings.extend(
                parse(r#"{ "bindings": { "ctrl+alt+n": { "target": "script", "script": "notes.sh" } } }"#)
                    .bindings,
            );
        });
        assert_eq!(
            edited,
            SOURCE.replace(
                "      \"script\": \"todo.sh\"\n    }\n",
                "      \"script\": \"todo.sh\"\n    },\n    \"ctrl+alt+n\": {\n      \"target\": \"script\",\n      \"script\": \"notes.sh\"\n    }\n"
            )
        );
    }

    #[test]
    fn a_new_file_names_its_schema_and_holds_only_what_changed() {
        let edited = save("", |config| config.file_limit = 50);
        assert_eq!(
            edited,
            "{\n  \"$schema\": \"https://dupin.app/config.schema.json\",\n  \"file_limit\": 50\n}\n"
        );
        let edited = save(&edited, |config| {
            config.bindings =
                parse(r#"{ "bindings": { "alt+cmd+t": { "target": "script", "script": "todo.sh" } } }"#)
                    .bindings;
        });
        assert_eq!(
            edited,
            "{\n  \"$schema\": \"https://dupin.app/config.schema.json\",\n  \"file_limit\": 50,\n  \"bindings\": {\n    \"alt+cmd+t\": {\n      \"target\": \"script\",\n      \"script\": \"todo.sh\"\n    }\n  }\n}\n"
        );
    }

    #[test]
    fn clipboard_exclusions_save_only_their_changes_to_the_defaults() {
        let edited = save("{}", |config| {
            config.clipboard.set_app_ignored("org.example.vault", true);
            config.clipboard.set_app_ignored("com.apple.Passwords", false);
        });
        assert_eq!(
            source::read(&edited).unwrap()["clipboard"],
            serde_json::json!({
                "add_ignored_apps": ["org.example.vault"],
                "remove_ignored_apps": ["com.apple.Passwords"]
            })
        );
        let restored = save(&edited, |config| {
            config.clipboard.set_app_ignored("org.example.vault", false);
            config.clipboard.set_app_ignored("com.apple.Passwords", true);
        });
        assert!(source::read(&restored).unwrap().get("clipboard").is_none());

        let listed =
            r#"{ "clipboard": { "ignored_apps": ["com.apple.keychainaccess", "org.example.vault"] } }"#;
        let edited = save(listed, |config| {
            config.clipboard.set_app_ignored("org.example.notes", true)
        });
        assert_eq!(
            source::read(&edited).unwrap()["clipboard"],
            serde_json::json!({
                "add_ignored_apps": ["org.example.vault", "org.example.notes"],
                "remove_ignored_apps": [
                    "com.apple.Passwords",
                    "com.1password.1password",
                    "com.agilebits.onepassword7",
                    "com.bitwarden.desktop"
                ]
            })
        );
    }

    const SEARCH: &str = r#"{
  "web_searches": {
    "docs": {
      "name": "Docs",
      "url": "https://docs.example/?q={query}",
      "future_search": true
    }
  }
}
"#;

    #[test]
    fn an_object_back_at_its_defaults_keeps_only_the_keys_dupin_does_not_know() {
        let synced =
            "{\n  \"sync\": {\n    \"folder\": \"/Users/me/Sync\",\n    \"future_sync\": true\n  }\n}\n";
        let cleared = save(synced, |config| config.sync.folder.clear());
        assert_eq!(cleared, "{\n  \"sync\": {\n    \"future_sync\": true\n  }\n}\n");
        assert_eq!(
            save(&cleared, |config| config.sync.folder = "/Users/me/Sync".into()),
            "{\n  \"sync\": {\n    \"future_sync\": true,\n    \"folder\": \"/Users/me/Sync\"\n  }\n}\n"
        );
        let known_only = "{\n  \"sync\": {\n    \"folder\": \"/Users/me/Sync\"\n  }\n}\n";
        assert_eq!(save(known_only, |config| config.sync.folder.clear()), "{}\n");

        let advanced = r#"{
  "advanced": {
    "future_advanced": 1,
    "commands": {
      "default": { "append_sources": ["files"], "future_route": true }
    },
    "sources": {
      "files": { "matcher": "exact" }
    }
  }
}
"#;
        assert_eq!(
            source::read(&save(advanced, |config| config.advanced = Default::default())).unwrap(),
            serde_json::json!({
                "advanced": { "future_advanced": 1, "commands": { "default": { "future_route": true } } }
            })
            .as_object()
            .unwrap()
            .clone()
        );

        assert_eq!(
            save(r#"{ "aliases": { "g": "web:g" } }"#, |config| config.aliases =
                Default::default()),
            "{}"
        );
        assert_eq!(save(SEARCH, |config| config.web_searches = None), "{}\n");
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
            source::read(&added).unwrap()["web_searches"],
            serde_json::json!({
                "docs": { "name": "Docs", "url": "https://docs.example/?q={query}", "future_search": true },
                "api": { "name": "API", "url": "https://docs.example/?q={query}" }
            })
        );

        let removed = save(&added, |config| {
            config.web_searches.as_mut().unwrap().remove("docs");
        });
        assert_eq!(
            source::read(&removed).unwrap()["web_searches"],
            serde_json::json!({ "api": { "name": "API", "url": "https://docs.example/?q={query}" } })
        );
    }

    #[test]
    fn an_object_holding_only_keys_dupin_does_not_know_keeps_them_when_a_key_joins_it() {
        assert_eq!(
            save(r#"{ "sync": { "future_sync": true } }"#, |config| config
                .sync
                .folder =
                "/Users/me/Sync".into()),
            "{ \"sync\": {\n    \"future_sync\": true,\n    \"folder\": \"/Users/me/Sync\"\n  } }"
        );
    }

    fn actions_source(first_extra: &str) -> String {
        format!(
            r#"{{
  "file_limit": 37,
  "advanced": {{
    "kinds": {{
      "text": {{
        "actions": [
          {{ "title": "Shout", "script": "shout.sh"{first_extra} }},
          {{ "title": "Count", "script": "count.sh" }}
        ]
      }}
    }}
  }}
}}
"#
        )
    }

    fn actions(config: &mut Config) -> &mut Vec<dupin_core::config::KindAction> {
        &mut config.advanced.kinds.text.actions
    }

    fn refused(key: &str) -> Result<String, String> {
        Err(format!(
            "could not save config.jsonc: this change rewrites advanced.kinds.text.actions, which holds advanced.kinds.text.actions{key}, a key Dupin doesn't know; make the change in config.jsonc"
        ))
    }

    fn rename_first(config: &mut Config) {
        actions(config)[0].title = "Yell".into();
    }

    #[test]
    fn an_unchanged_array_keeps_the_keys_dupin_does_not_know() {
        let source = actions_source(r#", "future_icon": "megaphone", "future_level": 1.5"#);
        assert_eq!(
            save(&source, |config| config.file_limit = 50),
            source.replace("\"file_limit\": 37", "\"file_limit\": 50")
        );
    }

    #[test]
    fn changing_an_array_that_holds_keys_dupin_does_not_know_is_refused() {
        let icon = actions_source(r#", "future_icon": "megaphone""#);
        let rename = |config: &mut Config| actions(config)[1].title = "Tally".into();
        assert_eq!(attempt(&icon, rename), refused("[0].future_icon"));
        assert_eq!(
            attempt(&icon, |config| actions(config).clear()),
            refused("[0].future_icon")
        );

        let style = actions_source(r#", "future_style": { "colour": "red" }"#);
        assert_eq!(attempt(&style, rename_first), refused("[0].future_style"));
    }

    #[test]
    fn changing_an_array_without_keys_dupin_does_not_know_rewrites_it() {
        let source = actions_source("");
        let renamed = save(&source, rename_first);
        assert_eq!(
            source::read(&renamed).unwrap()["advanced"]["kinds"]["text"]["actions"][0],
            serde_json::json!({ "title": "Yell", "script": "shout.sh" })
        );
        assert!(renamed.starts_with("{\n  \"file_limit\": 37,\n  \"advanced\""));
        let removed = save(&source, |config| {
            actions(config).remove(0);
        });
        assert_eq!(
            source::read(&removed).unwrap()["advanced"]["kinds"]["text"]["actions"],
            serde_json::json!([{ "title": "Count", "script": "count.sh" }])
        );
        assert!(removed.contains("\"file_limit\": 37,\n  \"advanced\""));
    }

    #[test]
    fn a_save_keeps_every_key_dupin_does_not_know_unless_its_entry_goes() {
        let check = |source: &str, edited: &str| {
            keeps_unknown_keys(&Read::of(source).unwrap(), edited, &known(edited))
        };
        let icon = actions_source(r#", "future_icon": "megaphone", "future_level": 1.5"#);
        assert!(check(&icon, &icon));
        assert!(!check(
            &icon,
            &icon.replace(r#", "future_icon": "megaphone""#, "")
        ));
        assert!(!check(&icon, &icon.replace("\"megaphone\"", "\"bell\"")));
        assert!(!check(&icon, "{}"));

        let synced = r#"{ "sync": { "folder": "/Users/me/Sync", "future_sync": true } }"#;
        assert!(check(synced, r#"{ "sync": { "future_sync": true } }"#));
        assert!(!check(synced, "{}"));

        assert!(check(SEARCH, "{}"));
    }

    #[test]
    fn the_schema_key_and_comments_survive_every_save() {
        let edited = save(SOURCE, |config| {
            config.file_limit = 1;
            config.theme.panel_width = 900;
            config.aliases.0.remove("g");
        });
        assert!(edited.starts_with("// Dupin, as I like it.\n{\n  \"$schema\""));
        for comment in [
            "// muscle memory",
            "// the one I use",
            "// Shorter results.",
            "// A long memory.",
        ] {
            assert!(edited.contains(comment), "{comment}");
        }
    }
}
