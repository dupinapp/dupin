use std::fmt;

use jsonc_parser::ParseOptions;
use jsonc_parser::ast;
use jsonc_parser::common::Ranged;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

pub const FILE_NAME: &str = "config.jsonc";

pub const SCHEMA_KEY: &str = "$schema";

pub const SCHEMA_URL: &str = "https://dupin.app/config.schema.json";

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Segment {
    Key(String),
    Index(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceError {
    message: String,
    path: Vec<Segment>,
    offset: Option<usize>,
    unknown_key: bool,
}

impl SourceError {
    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn path(&self) -> &[Segment] {
        &self.path
    }

    pub fn offset(&self) -> Option<usize> {
        self.offset
    }

    pub fn is_unknown_key(&self) -> bool {
        self.unknown_key
    }

    pub fn located_in(mut self, source: &str) -> Self {
        if self.offset.is_none() {
            self.offset = locate(source, &self.path, self.unknown_key);
        }
        self
    }
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let within = match self.path.split_last() {
            Some((_, parents)) if self.unknown_key => parents,
            _ => &self.path,
        };
        if within.is_empty() {
            return f.write_str(&self.message);
        }
        write!(f, "{}: {}", dotted(within), self.message)
    }
}

impl std::error::Error for SourceError {}

pub fn dotted(path: &[Segment]) -> String {
    let mut text = String::new();
    for segment in path {
        match segment {
            Segment::Key(key) => {
                let plain = !key.is_empty()
                    && key
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
                if plain {
                    if !text.is_empty() {
                        text.push('.');
                    }
                    text.push_str(key);
                } else {
                    text.push('[');
                    text.push_str(&Value::String(key.clone()).to_string());
                    text.push(']');
                }
            }
            Segment::Index(index) => text.push_str(&format!("[{index}]")),
        }
    }
    text
}

fn options() -> ParseOptions {
    ParseOptions {
        allow_comments: true,
        allow_loose_object_property_names: false,
        allow_trailing_commas: true,
        allow_missing_commas: false,
        allow_single_quoted_strings: false,
        allow_hexadecimal_numbers: false,
        allow_unary_plus_numbers: false,
        allow_bare_decimal_point_numbers: false,
        allow_non_finite_numbers: false,
        allow_extended_string_escapes: false,
    }
}

pub fn parse_options() -> ParseOptions {
    options()
}

pub fn read(source: &str) -> Result<Map<String, Value>, SourceError> {
    let value: Option<Value> =
        jsonc_parser::parse_to_serde_value(source, &options()).map_err(|error| SourceError {
            message: error.kind().to_string(),
            path: Vec::new(),
            offset: Some(error.range().start),
            unknown_key: false,
        })?;
    match value {
        None => Ok(Map::new()),
        Some(Value::Object(mut map)) => {
            map.remove(SCHEMA_KEY);
            Ok(map)
        }
        Some(_) => Err(SourceError {
            message: "the file must hold one object, such as `{}`".into(),
            path: Vec::new(),
            offset: source.find(|c: char| !c.is_whitespace() && c != '/'),
            unknown_key: false,
        }),
    }
}

pub fn deserialize<T: DeserializeOwned>(value: &Value) -> Result<T, SourceError> {
    serde_path_to_error::deserialize(value).map_err(|error| {
        let mut path: Vec<Segment> = error
            .path()
            .iter()
            .filter_map(|segment| match segment {
                serde_path_to_error::Segment::Map { key } => Some(Segment::Key(key.clone())),
                serde_path_to_error::Segment::Seq { index } => Some(Segment::Index(*index)),
                _ => None,
            })
            .collect();
        let message = error.into_inner().to_string();
        let unknown = unknown_field(&message);
        let unknown_key = match (unknown, path.last()) {
            (Some(name), Some(Segment::Key(last))) if last == name => true,
            (Some(name), _) if lookup(value, &path).is_some_and(|at| at.get(name).is_some()) => {
                path.push(Segment::Key(name.to_owned()));
                true
            }
            _ => false,
        };
        SourceError {
            message,
            path,
            offset: None,
            unknown_key,
        }
    })
}

fn unknown_field(message: &str) -> Option<&str> {
    message
        .strip_prefix("unknown field `")?
        .split_once('`')
        .map(|(name, _)| name)
}

pub fn lookup<'a>(value: &'a Value, path: &[Segment]) -> Option<&'a Value> {
    path.iter()
        .try_fold(value, |value, segment| match (value, segment) {
            (Value::Object(map), Segment::Key(key)) => map.get(key),
            (Value::Array(entries), Segment::Index(index)) => entries.get(*index),
            _ => None,
        })
}

pub fn remove(object: &mut Map<String, Value>, path: &[Segment]) -> Option<Value> {
    let (Segment::Key(last), parents) = path.split_last()? else {
        return None;
    };
    let Some((Segment::Key(first), rest)) = parents.split_first() else {
        return object.remove(last);
    };
    let parent = rest
        .iter()
        .try_fold(object.get_mut(first)?, |value, segment| match (value, segment) {
            (Value::Object(map), Segment::Key(key)) => map.get_mut(key),
            (Value::Array(entries), Segment::Index(index)) => entries.get_mut(*index),
            _ => None,
        })?;
    match parent {
        Value::Object(map) => map.remove(last),
        _ => None,
    }
}

pub fn locate(source: &str, path: &[Segment], at_key: bool) -> Option<usize> {
    let parsed = jsonc_parser::parse_to_ast(source, &Default::default(), &options()).ok()?;
    let mut value = parsed.value?;
    let mut key_start = None;
    for segment in path {
        value = match (value, segment) {
            (ast::Value::Object(object), Segment::Key(key)) => {
                let property = object
                    .properties
                    .into_iter()
                    .find(|property| property.name.as_str() == key)?;
                key_start = Some(property.name.start());
                property.value
            }
            (ast::Value::Array(array), Segment::Index(index)) => {
                key_start = None;
                array.elements.into_iter().nth(*index)?
            }
            _ => return None,
        };
    }
    match key_start {
        Some(start) if at_key => Some(start),
        _ => Some(value.start()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Config;

    fn error(source: &str) -> SourceError {
        Config::parse(source).unwrap_err()
    }

    #[test]
    fn comments_trailing_commas_and_a_schema_key_are_allowed() {
        let config = Config::parse(
            "// mine\n{\n  \"$schema\": \"https://dupin.app/config.schema.json\",\n  /* block */ \"file_limit\": 37,\n}\n",
        )
        .unwrap();
        assert_eq!(config.file_limit, 37);
        assert_eq!(Config::parse("").unwrap(), Config::default());
        assert_eq!(Config::parse("  // nothing yet\n").unwrap(), Config::default());
    }

    #[test]
    fn json5_extras_and_other_roots_are_refused() {
        for source in [
            "{ file_limit: 3 }",
            "{ \"hotkey\": 'x' }",
            "{ \"file_limit\": 0x10 }",
            "[]",
            "{} {}",
        ] {
            assert!(Config::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn an_unknown_key_is_named_by_its_path_and_located_at_its_name() {
        let source = "{\n  \"theme\": {\n    \"panel_width\": 700,\n    \"panel_wide\": 1\n  }\n}";
        let found = error(source);
        assert!(found.is_unknown_key());
        assert_eq!(
            found.path(),
            [Segment::Key("theme".into()), Segment::Key("panel_wide".into())]
        );
        assert_eq!(found.offset(), source.find("\"panel_wide\""));

        let top = error("{ \"hotkye\": \"alt+space\" }");
        assert!(top.is_unknown_key());
        assert_eq!(top.path(), [Segment::Key("hotkye".into())]);
    }

    #[test]
    fn an_unknown_key_inside_a_tagged_binding_is_named_by_its_path_too() {
        let found = error(
            r#"{ "bindings": { "cmd+k": { "target": "command", "command": "clipboard", "extra": 1 } } }"#,
        );
        assert!(found.is_unknown_key());
        assert_eq!(
            found.path(),
            [
                Segment::Key("bindings".into()),
                Segment::Key("cmd+k".into()),
                Segment::Key("extra".into())
            ]
        );
    }

    #[test]
    fn a_wrong_value_is_located_at_the_value() {
        let source = "{\n  \"file_limit\": \"many\"\n}";
        let error = error(source);
        assert!(!error.is_unknown_key());
        assert_eq!(error.path(), [Segment::Key("file_limit".into())]);
        assert_eq!(error.offset(), source.find("\"many\""));
    }

    #[test]
    fn a_syntax_error_is_located() {
        let source = "{\n  \"file_limit\": 3,,\n}";
        assert_eq!(error(source).offset(), source.find(",,").map(|at| at + 1));
    }

    #[test]
    fn a_path_names_its_keys_as_javascript_would() {
        let path = [
            Segment::Key("bindings".into()),
            Segment::Key("cmd+k".into()),
            Segment::Key("say \"hi\"".into()),
            Segment::Index(0),
        ];
        assert_eq!(dotted(&path), r#"bindings["cmd+k"]["say \"hi\""][0]"#);
    }
}
