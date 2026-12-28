use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

use dupin_core::config::extensions::{MAX_PREFERENCES, MAX_TEXT_BYTES, valid_name, valid_text};
use dupin_extension_bridge::PackageId;
use dupin_js_runtime::Diagnostic;
use serde_json::{Map, Value};

use super::manifest::PACKAGE_JSON;

const MAX_TITLE_BYTES: usize = 128;
const MAX_OPTIONS: usize = 32;
const MAX_OPTION_BYTES: usize = 64;
const HINT: &str = "Declare `{ \"name\": { \"type\": \"checkbox\", \"title\": \"…\", \"default\": true } }`, a `select` with `options` and a `default` among them, a `text` with a single-line string `default`, or a `number` with whole `min`, `max` and `default`.";

#[derive(Clone, Debug, PartialEq, Eq)]
enum Kind {
    Text,
    Checkbox,
    Select(Vec<String>),
    Number(i64, i64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Preference {
    title: String,
    kind: Kind,
    default: Value,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Preferences(Vec<(String, Preference)>);

impl Preferences {
    pub(super) fn parse(value: &Value) -> Result<Self, Diagnostic> {
        let invalid = |field: String, message: &str| {
            Diagnostic::new("invalid-manifest", message)
                .file(PACKAGE_JSON)
                .field(field)
                .hint(HINT)
        };
        let Value::Object(declared) = value else {
            return Err(invalid("dupin.preferences".into(), "must be an object"));
        };
        if declared.len() > MAX_PREFERENCES {
            return Err(invalid(
                "dupin.preferences".into(),
                &format!("declares more than {MAX_PREFERENCES} preferences"),
            ));
        }
        let mut preferences = Vec::with_capacity(declared.len());
        for (name, declaration) in declared {
            let field = |key: &str| format!("dupin.preferences.{name}{key}");
            if !valid_name(name) {
                return Err(invalid(field(""), "must be named with letters, digits or `_`"));
            }
            let Value::Object(declaration) = declaration else {
                return Err(invalid(field(""), "must be an object"));
            };
            if let Some(key) = declaration.keys().find(|key| {
                !matches!(
                    key.as_str(),
                    "type" | "title" | "options" | "default" | "min" | "max"
                )
            }) {
                return Err(invalid(field(&format!(".{key}")), "is not a preference field"));
            }
            let Some(title) = declaration.get("title").and_then(Value::as_str).filter(|title| {
                !title.trim().is_empty()
                    && title.len() <= MAX_TITLE_BYTES
                    && !title.chars().any(char::is_control)
            }) else {
                return Err(invalid(
                    field(".title"),
                    &format!("must be one line of 1–{MAX_TITLE_BYTES} bytes"),
                ));
            };
            let default = declaration.get("default").cloned().unwrap_or(Value::Null);
            let kind = declaration.get("type").and_then(Value::as_str);
            if kind != Some("select") && declaration.contains_key("options") {
                return Err(invalid(field(".options"), "only goes with `select`"));
            }
            if let Some(key) = ["min", "max"]
                .into_iter()
                .find(|key| kind != Some("number") && declaration.contains_key(*key))
            {
                return Err(invalid(field(&format!(".{key}")), "only goes with `number`"));
            }
            let kind = match kind {
                Some("text") => {
                    if !default.as_str().is_some_and(valid_text) {
                        return Err(invalid(
                            field(".default"),
                            &format!("must be a single-line string of at most {MAX_TEXT_BYTES} bytes"),
                        ));
                    }
                    Kind::Text
                }
                Some("checkbox") => {
                    if !default.is_boolean() {
                        return Err(invalid(field(".default"), "must be true or false"));
                    }
                    Kind::Checkbox
                }
                Some("select") => {
                    let options: Vec<String> = declaration
                        .get("options")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(|option| option.as_str())
                        .filter(|option| {
                            !option.is_empty()
                                && option.len() <= MAX_OPTION_BYTES
                                && !option.chars().any(char::is_control)
                        })
                        .map(str::to_owned)
                        .collect();
                    let listed = declaration
                        .get("options")
                        .and_then(Value::as_array)
                        .map_or(0, Vec::len);
                    if options.is_empty() || options.len() != listed || options.len() > MAX_OPTIONS {
                        return Err(invalid(
                            field(".options"),
                            &format!("must list 1–{MAX_OPTIONS} one-line strings"),
                        ));
                    }
                    if !default
                        .as_str()
                        .is_some_and(|default| options.iter().any(|option| option == default))
                    {
                        return Err(invalid(field(".default"), "must be one of `options`"));
                    }
                    Kind::Select(options)
                }
                Some("number") => {
                    let bound = |key: &str| declaration.get(key).and_then(Value::as_i64);
                    let (Some(min), Some(max)) = (bound("min"), bound("max")) else {
                        return Err(invalid(field(".min"), "and `max` must be whole numbers"));
                    };
                    if min > max {
                        return Err(invalid(field(".min"), "must not be above `max`"));
                    }
                    if !default
                        .as_i64()
                        .is_some_and(|default| (min..=max).contains(&default))
                    {
                        return Err(invalid(
                            field(".default"),
                            "must be a whole number from `min` to `max`",
                        ));
                    }
                    Kind::Number(min, max)
                }
                _ => {
                    return Err(invalid(
                        field(".type"),
                        "must be \"checkbox\", \"select\", \"text\" or \"number\"",
                    ));
                }
            };
            preferences.push((
                name.clone(),
                Preference {
                    title: title.to_owned(),
                    kind,
                    default,
                },
            ));
        }
        Ok(Self(preferences))
    }

    pub(crate) fn text_fields(&self) -> impl Iterator<Item = (&str, &str, &str)> {
        self.0.iter().filter_map(|(name, preference)| {
            if preference.kind != Kind::Text {
                return None;
            }
            Some((
                name.as_str(),
                preference.title.as_str(),
                preference.default.as_str()?,
            ))
        })
    }

    pub(crate) fn configured(&self, config: &dupin_core::Config, package: &str) -> Settings {
        let Some(fields) = config.extension_preferences.get(package) else {
            return Settings::new();
        };
        self.text_fields()
            .filter_map(|(name, _, _)| {
                let value = fields.get(name)?;
                valid_text(value).then(|| (name.to_owned(), Value::String(value.clone())))
            })
            .collect()
    }

    pub(super) fn values(&self, package: &str, settings: &Settings) -> Value {
        let chosen = lock_read().get(package).cloned().unwrap_or_default();
        let mut values = settings.clone();
        for (name, preference) in &self.0 {
            let value = settings
                .get(name)
                .filter(|value| preference.kind != Kind::Text || preference.accepts(value))
                .or_else(|| chosen.get(name).filter(|value| preference.accepts(value)))
                .unwrap_or(&preference.default);
            values.insert(name.clone(), value.clone());
        }
        Value::Object(values)
    }
}

impl Preference {
    fn accepts(&self, value: &Value) -> bool {
        match &self.kind {
            Kind::Text => value.as_str().is_some_and(valid_text),
            Kind::Checkbox => value.is_boolean(),
            Kind::Select(options) => value
                .as_str()
                .is_some_and(|value| options.iter().any(|option| option == value)),
            Kind::Number(min, max) => value.as_i64().is_some_and(|value| (*min..=*max).contains(&value)),
        }
    }
}

fn chosen() -> &'static RwLock<HashMap<String, Map<String, Value>>> {
    launcher_wide!(RwLock<HashMap<String, Map<String, Value>>>, RwLock::default())
}

fn lock_read() -> std::sync::RwLockReadGuard<'static, HashMap<String, Map<String, Value>>> {
    chosen().read().unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub(crate) fn choose(package: &str, values: Map<String, Value>) -> bool {
    let mut chosen = chosen()
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if chosen.get(package) == Some(&values) {
        return false;
    }
    chosen.insert(package.to_owned(), values);
    true
}

pub(crate) type Settings = dupin_js_runtime::Preferences;

fn held() -> &'static RwLock<HashMap<String, Arc<Settings>>> {
    launcher_wide!(RwLock<HashMap<String, Arc<Settings>>>, RwLock::default())
}

fn none() -> &'static Arc<Settings> {
    static NONE: OnceLock<Arc<Settings>> = OnceLock::new();
    NONE.get_or_init(Arc::default)
}

pub(crate) fn set(package: &str, settings: Settings) -> bool {
    let mut held = held().write().unwrap_or_else(std::sync::PoisonError::into_inner);
    if held.get(package).is_some_and(|current| **current == settings) {
        return false;
    }
    if settings.is_empty() {
        return held.remove(package).is_some();
    }
    held.insert(package.to_owned(), Arc::new(settings));
    true
}

pub(crate) fn of(package: &PackageId) -> Arc<Settings> {
    held()
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(package.as_str())
        .unwrap_or_else(|| none())
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn settings_stay_the_same_value_until_they_change() {
        let package = PackageId::new("bundled:preferences-test").unwrap();
        assert!(of(&package).is_empty());
        let mut settings = Settings::new();
        settings.insert("a".into(), 1.into());
        assert!(set(package.as_str(), settings.clone()));
        let first = of(&package);
        assert!(!set(package.as_str(), settings));
        assert!(Arc::ptr_eq(&first, &of(&package)));
        assert!(set(package.as_str(), Settings::new()));
        assert!(of(&package).is_empty());
        assert!(!set(package.as_str(), Settings::new()));
    }

    #[test]
    fn declared_defaults_give_way_to_valid_chosen_values() {
        let preferences = Preferences::parse(&json!({
            "retention": { "type": "select", "title": "Keep", "options": ["1d", "7d"], "default": "7d" },
            "images": { "type": "checkbox", "title": "Images", "default": true },
            "entries": { "type": "number", "title": "Entries", "min": 1, "max": 10, "default": 5 },
        }))
        .unwrap();
        assert_eq!(
            preferences.values("preferences-test-a", &Settings::new()),
            json!({ "retention": "7d", "images": true, "entries": 5 })
        );
        let mut values = Map::new();
        values.insert("retention".into(), json!("1d"));
        values.insert("images".into(), json!("no"));
        values.insert("entries".into(), json!(11));
        values.insert("undeclared".into(), json!(1));
        assert!(choose("preferences-test-a", values.clone()));
        assert!(!choose("preferences-test-a", values));
        assert_eq!(
            preferences.values("preferences-test-a", &Settings::new()),
            json!({ "retention": "1d", "images": true, "entries": 5 })
        );
    }

    #[test]
    fn text_preferences_are_exact_and_can_be_cleared() {
        let declare = |value: Value| {
            Preferences::parse(&json!({
                "project": {"type": "text", "title": "Project", "default": value},
                "other": {"type": "select", "title": "Other", "options": ["x"], "default": "x"}
            }))
        };
        let config = |value: Value| {
            dupin_core::Config::parse(
                &json!({
                    "extension_preferences": {"t3": {"project": value, "Project": "wrong", "other": "x"}}
                })
                .to_string(),
            )
        };
        let preferences = declare(json!("default")).unwrap();
        for text in [
            String::new(),
            "  a b  ".to_owned(),
            "é".repeat(MAX_TEXT_BYTES / 2),
        ] {
            let config = config(json!(text)).unwrap();
            assert!(preferences.configured(&config, "t30").is_empty());
            let settings = preferences.configured(&config, "t3");
            assert_eq!(
                preferences.values("t3", &settings),
                json!({"project": text, "other": "x"})
            );
            assert_eq!(Value::Object(settings), json!({"project": text}));
            assert!(declare(json!(text)).is_ok());
        }
        for invalid in [
            json!(false),
            json!(null),
            json!("a\nb"),
            json!("\u{0}"),
            json!("\u{85}"),
            json!("\u{2028}"),
            json!("\u{2029}"),
            json!("é".repeat(MAX_TEXT_BYTES / 2 + 1)),
        ] {
            assert!(config(invalid.clone()).is_err());
            let mut settings = Settings::new();
            settings.insert("project".into(), invalid.clone());
            assert_eq!(preferences.values("t3", &settings)["project"], "default");
            assert_eq!(
                declare(invalid).unwrap_err().field.as_deref(),
                Some("dupin.preferences.project.default")
            );
        }
    }

    #[test]
    fn malformed_declarations_name_the_field() {
        for (declared, field) in [
            (json!([]), "dupin.preferences"),
            (json!({ "a-b": {} }), "dupin.preferences.a-b"),
            (
                json!({ "a": { "type": "select", "title": "A", "options": [], "default": "x" } }),
                "dupin.preferences.a.options",
            ),
            (
                json!({ "a": { "type": "select", "title": "A", "options": ["x"], "default": "y" } }),
                "dupin.preferences.a.default",
            ),
            (
                json!({ "a": { "type": "checkbox", "title": "A", "default": "yes" } }),
                "dupin.preferences.a.default",
            ),
            (
                json!({ "a": { "type": "secret", "title": "A", "default": "" } }),
                "dupin.preferences.a.type",
            ),
            (
                json!({ "a": { "type": "number", "title": "A", "min": 1, "max": 3, "default": 4 } }),
                "dupin.preferences.a.default",
            ),
            (
                json!({ "a": { "type": "checkbox", "title": "A", "min": 1, "default": true } }),
                "dupin.preferences.a.min",
            ),
        ] {
            let problem = Preferences::parse(&declared).unwrap_err();
            assert_eq!(problem.field.as_deref(), Some(field), "{declared}");
        }
    }
}
