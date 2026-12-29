use schemars::JsonSchema;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const MAX_KIND_ACTIONS: usize = 16;
const MAX_ARRANGED: usize = 32;
const MAX_TITLE_BYTES: usize = 128;
const MAX_TEMPLATE_BYTES: usize = 4096;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields, try_from = "AdvancedValues")]
pub struct Advanced {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub sources: BTreeMap<String, SourceStages>,
    #[serde(skip_serializing_if = "Routes::is_empty")]
    pub commands: Routes,
    #[serde(skip_serializing_if = "KindActions::is_empty")]
    pub kinds: KindActions,
}

impl Advanced {
    pub(crate) fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct SourceStages {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "How the source matches the query: \"builtin.fuzzy\", \"builtin.prefix\", \"builtin.kana\", or a package's \"<package>/<filter>\"."
    )]
    pub matcher: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "How the source orders its matches: \"builtin.relevance\", \"builtin.title\", or a package's \"<package>/<filter>\"."
    )]
    pub sorter: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Routes {
    #[serde(skip_serializing_if = "Route::is_empty")]
    #[schemars(description = "The main search.")]
    pub default: Route,
}

impl Routes {
    fn is_empty(&self) -> bool {
        self.default.is_empty()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Route {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[schemars(
        description = "Sources searched after the command's own: \"files\" and \"files.contents\" add Spotlight results below the apps."
    )]
    pub append_sources: Vec<String>,
}

impl Route {
    fn is_empty(&self) -> bool {
        self.append_sources.is_empty()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct KindActions {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[schemars(
        description = "Finder tag names to offer as add and remove actions on native files and folders."
    )]
    pub(crate) finder_tags: Vec<String>,
    #[serde(skip_serializing_if = "KindConfig::is_empty")]
    #[schemars(description = "Text rows.")]
    pub text: KindConfig,
    #[serde(skip_serializing_if = "KindConfig::is_empty")]
    #[schemars(description = "URL rows.")]
    pub url: KindConfig,
    #[serde(skip_serializing_if = "KindConfig::is_empty")]
    #[schemars(description = "File and folder rows.")]
    pub file: KindConfig,
    #[serde(skip_serializing_if = "KindConfig::is_empty")]
    #[schemars(description = "App rows.")]
    pub app: KindConfig,
}

impl KindActions {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    fn each(&self) -> [(&'static str, &KindConfig, &'static [&'static str]); 4] {
        [
            ("text", &self.text, &["{text}"]),
            ("url", &self.url, &["{url}"]),
            ("file", &self.file, &["{path}", "{name}"]),
            ("app", &self.app, &["{path}", "{name}"]),
        ]
    }
}

fn native_actions(kind: &str) -> Option<&'static [&'static str]> {
    match kind {
        "file" => Some(&crate::kind::FILE_ACTIONS),
        "app" => Some(&crate::kind::APP_ACTIONS),
        _ => None,
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct KindConfig {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[schemars(
        description = "Up to 16 actions added to every row of this kind, after its own, each with a title and one of script, url or extension."
    )]
    pub actions: Vec<KindAction>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[schemars(
        description = "Action IDs, or \"<package>/<action>\", left out of the action screen, up to 32; their keys still run them. File and app rows only."
    )]
    pub hide: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[schemars(
        description = "Action IDs, or \"<package>/<action>\", listed first in this order, up to 32; the rest follow as usual. File and app rows only."
    )]
    pub order: Vec<String>,
}

impl KindConfig {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    fn check_arranged(&self, kind: &str) -> Result<(), String> {
        let native = native_actions(kind);
        for (field, names) in [("hide", &self.hide), ("order", &self.order)] {
            if names.is_empty() {
                continue;
            }
            let table = format!("advanced.kinds.{kind}.{field}");
            let Some(native) = native else {
                return Err(format!(
                    "{table}: only `file` and `app` take `hide` and `order`; a {kind} row lists the actions of the extension that made it"
                ));
            };
            if names.len() > MAX_ARRANGED {
                return Err(format!(
                    "{table} names {} actions; it takes at most {MAX_ARRANGED}",
                    names.len()
                ));
            }
            for (index, name) in names.iter().enumerate() {
                if !native.contains(&name.as_str()) && contribution(name).is_none() {
                    return Err(format!(
                        "{table} names `{name}`, which isn't one of the {kind} kind's actions ({}) or a package's kind action, written `<package>/<action>`",
                        native.join(", ")
                    ));
                }
                if names[..index].contains(name) {
                    return Err(format!("{table} names `{name}` more than once"));
                }
            }
        }
        if let Some(name) = self.hide.iter().find(|name| self.order.contains(name)) {
            return Err(format!("advanced.kinds.{kind} both hides and orders `{name}`"));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KindAction {
    #[schemars(description = "The action's name in the action screen.")]
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "The file name of a script command in the scripts folder, run with the row's value as its one argument."
    )]
    pub(crate) script: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "An http or https URL with a host, opened with the row's value percent-encoded into its placeholders: {text}, {url}, {path} or {name}, by kind."
    )]
    pub(crate) url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(description = "An extension's kind action, as \"<package>/<name>\".")]
    pub(crate) extension: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "Offer this text or URL action only on rows from this package. Prefix a bundled source with bundled:. Each transfer requires confirmation."
    )]
    pub(crate) from_extension: Option<String>,
}

pub fn contribution(reference: &str) -> Option<(&str, &str)> {
    let (package, name) = reference.split_once('/')?;
    let package_ok = (1..=64).contains(&package.len())
        && package
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
    let name_ok = (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
    (package_ok && name_ok).then_some((package, name))
}

#[derive(Default, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
struct AdvancedValues {
    #[schemars(
        description = "The matcher and sorter of a source, \"apps\" (installed apps) or \"folder\" (folder browsing)."
    )]
    sources: BTreeMap<String, SourceStages>,
    #[schemars(description = "What a command searches; \"default\" is the main search.")]
    commands: Routes,
    #[schemars(
        description = "Actions added to every row of a kind, and which of a kind's actions the action screen hides and lists first."
    )]
    kinds: KindActions,
}

impl TryFrom<AdvancedValues> for Advanced {
    type Error = String;

    fn try_from(values: AdvancedValues) -> Result<Self, String> {
        for (name, stages) in &values.sources {
            if stages.matcher.is_none() && stages.sorter.is_none() {
                return Err(format!(
                    "advanced.sources.{name} sets neither `matcher` nor `sorter`"
                ));
            }
        }
        let route = &values.commands.default.append_sources;
        for (index, name) in route.iter().enumerate() {
            if route[..index].contains(name) {
                return Err(format!(
                    "advanced.commands.default.append_sources names `{name}` more than once"
                ));
            }
        }
        let tags = &values.kinds.finder_tags;
        if tags.len() > MAX_KIND_ACTIONS / 2 {
            return Err(format!(
                "advanced.kinds.finder_tags takes at most {} names",
                MAX_KIND_ACTIONS / 2
            ));
        }
        for (index, tag) in tags.iter().enumerate() {
            if tag.is_empty()
                || tag.trim() != tag
                || tag.len() > MAX_TITLE_BYTES
                || tag.chars().any(char::is_control)
                || tags[..index]
                    .iter()
                    .any(|listed| crate::same_finder_tag(listed, tag))
            {
                return Err(format!(
                    "advanced.kinds.finder_tags[{index}] must be a single-line name of 1 to {MAX_TITLE_BYTES} bytes without outer whitespace, listed once; names differing only in case are one tag"
                ));
            }
        }
        for (kind, config, placeholders) in values.kinds.each() {
            config.check_arranged(kind)?;
            let actions = &config.actions;
            if actions.len() > MAX_KIND_ACTIONS {
                return Err(format!(
                    "advanced.kinds.{kind}.actions has {} actions; a kind takes at most {MAX_KIND_ACTIONS}",
                    actions.len()
                ));
            }
            for (index, action) in actions.iter().enumerate() {
                action
                    .check(kind, placeholders)
                    .map_err(|problem| format!("advanced.kinds.{kind}.actions[{index}]: {problem}"))?;
            }
        }
        Ok(Self {
            sources: values.sources,
            commands: values.commands,
            kinds: values.kinds,
        })
    }
}

impl KindAction {
    fn check(&self, kind: &str, placeholders: &[&str]) -> Result<(), String> {
        if let Some(source) = &self.from_extension {
            if !matches!(kind, "text" | "url") || self.extension.is_none() {
                return Err(
                    "`from_extension` requires a text or URL action with an `extension` target".into(),
                );
            }
            let package = source.strip_prefix("bundled:").unwrap_or(source);
            super::aliases::check_command_name(package)?;
            if self
                .extension
                .as_deref()
                .and_then(contribution)
                .is_some_and(|(target, _)| target == package)
            {
                return Err("`from_extension` must name a different package from the receiver".into());
            }
        }
        let title = self.title.trim();
        if title.is_empty()
            || title != self.title
            || self.title.len() > MAX_TITLE_BYTES
            || self.title.chars().any(char::is_control)
        {
            return Err(format!(
                "`title` must be one line of 1 to {MAX_TITLE_BYTES} bytes without outer whitespace"
            ));
        }
        match (&self.script, &self.url, &self.extension) {
            (Some(script), None, None) => check_script(script),
            (None, Some(url), None) => check_template(url, placeholders),
            (None, None, Some(extension)) => contribution(extension).map(drop).ok_or_else(|| {
                format!(
                    "`extension` must be `<package>/<action>`: the package's name and an action it provides, not {extension:?}"
                )
            }),
            _ => Err("set exactly one of `script`, `url` and `extension`".into()),
        }
    }
}

fn check_script(script: &str) -> Result<(), String> {
    if script.is_empty()
        || script.contains('/')
        || script.starts_with('.')
        || script.chars().any(char::is_control)
    {
        return Err(format!(
            "`script` must be the file name of a script in the scripts folder, not {script:?}"
        ));
    }
    Ok(())
}

fn check_template(template: &str, placeholders: &[&str]) -> Result<(), String> {
    let allowed = placeholders.join(", ");
    let invalid = || {
        Err(format!(
            "`url` must be an http or https URL of up to {MAX_TEMPLATE_BYTES} bytes with a host, no credentials and at least one of {allowed} after the host"
        ))
    };
    if template.len() > MAX_TEMPLATE_BYTES || template.chars().any(|ch| ch.is_whitespace() || ch.is_control())
    {
        return invalid();
    }
    let Some((scheme, rest)) = template.split_once("://") else {
        return invalid();
    };
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return invalid();
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority
        .rsplit_once(':')
        .filter(|(_, port)| port.bytes().all(|byte| byte.is_ascii_digit()))
        .map_or(authority, |(host, _)| host);
    if host.is_empty() || authority.contains('@') || authority.contains('{') {
        return invalid();
    }
    let mut found = false;
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        let Some(length) = rest[start..].find('}') else {
            return Err("`url` has a `{` without a closing `}`".into());
        };
        let placeholder = &rest[start..=start + length];
        if !placeholders.contains(&placeholder) {
            return Err(format!(
                "`url` uses {placeholder}, which this kind doesn't fill; it fills {allowed}"
            ));
        }
        found = true;
        rest = &rest[start + length + 1..];
    }
    if !found {
        return invalid();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::config::Config;

    use super::*;

    fn problem(source: &str) -> String {
        Config::parse(source).unwrap_err().to_string()
    }

    #[test]
    fn absent_or_empty_advanced_is_the_default_composition_and_is_never_written() {
        for source in [
            "",
            r#"{ "advanced": {} }"#,
            r#"{ "advanced": { "kinds": { "file": { "actions": [] } } } }"#,
        ] {
            let config = Config::parse(source).unwrap();
            assert_eq!(config, Config::default(), "{source:?}");
            assert!(config.advanced.is_empty());
            assert!(
                serde_json::to_value(&config).unwrap().get("advanced").is_none(),
                "{source:?}"
            );
        }
    }

    #[test]
    fn the_designs_example_parses_and_round_trips() {
        let config = Config::parse(
            r#"{
  "advanced": {
    "commands": { "default": { "append_sources": ["recent"] } },
    "sources": { "apps": { "matcher": "builtin.prefix" } },
    "kinds": {
      "file": { "actions": [{ "title": "Open in Zed", "script": "open-in-zed" }] },
      "url": { "actions": [{ "title": "Archive", "url": "https://web.archive.org/web/{url}" }] }
    }
  }
}"#,
        )
        .unwrap();
        let advanced = &config.advanced;
        assert_eq!(advanced.commands.default.append_sources, ["recent"]);
        assert_eq!(
            advanced.sources["apps"].matcher.as_deref(),
            Some("builtin.prefix")
        );
        assert_eq!(advanced.sources["apps"].sorter, None);
        assert_eq!(
            advanced.kinds.file.actions[0].script.as_deref(),
            Some("open-in-zed")
        );
        assert_eq!(
            Config::parse(&serde_json::to_string(&config).unwrap()).unwrap(),
            config
        );
        let encoded = serde_json::to_string(&config).unwrap();
        assert_eq!(serde_json::from_str::<Config>(&encoded).unwrap(), config);
    }

    #[test]
    fn invalid_composition_is_reported_where_it_is() {
        for (source, expected) in [
            (
                r#"{"advanced":{"kinds":{"file":{"actions":[{"title":"x","from_extension":"files","extension":"editor/open"}]}}}}"#,
                "`from_extension` requires a text or URL action",
            ),
            (
                r#"{"advanced":{"kinds":{"url":{"actions":[{"title":"x","from_extension":"bookmarks","script":"open"}]}}}}"#,
                "`from_extension` requires a text or URL action",
            ),
            (
                r#"{"advanced":{"kinds":{"text":{"actions":[{"title":"x","from_extension":"*","extension":"editor/inspect"}]}}}}"#,
                "a command is named",
            ),
            (
                r#"{"advanced":{"kinds":{"text":{"actions":[{"title":"x","from_extension":"editor","extension":"editor/inspect"}]}}}}"#,
                "`from_extension` must name a different package",
            ),
            (
                r#"{ "advanced": { "source": { "apps": { "matcher": "x" } } } }"#,
                "unknown field `source`",
            ),
            (
                r#"{ "advanced": { "sources": { "apps": { "match": "x" } } } }"#,
                "unknown field `match`",
            ),
            (
                r#"{ "advanced": { "sources": { "apps": {} } } }"#,
                "advanced.sources.apps sets neither",
            ),
            (
                r#"{ "advanced": { "commands": { "files": { "append_sources": [] } } } }"#,
                "unknown field `files`",
            ),
            (
                r#"{ "advanced": { "commands": { "default": { "append_sources": ["files", "files"] } } } }"#,
                "names `files` more than once",
            ),
            (
                r#"{ "advanced": { "kinds": { "folder": { "actions": [{ "title": "x", "script": "x" }] } } } }"#,
                "unknown field `folder`",
            ),
            (
                r#"{ "advanced": { "kinds": { "file": { "actions": [{ "title": "Both", "script": "x", "url": "https://e.example/{path}" }] } } } }"#,
                "advanced.kinds.file.actions[0]: set exactly one of `script`, `url` and `extension`",
            ),
            (
                r#"{ "advanced": { "kinds": { "file": { "actions": [{ "title": "Neither" }] } } } }"#,
                "set exactly one of `script`, `url` and `extension`",
            ),
            (
                r#"{ "advanced": { "kinds": { "file": { "actions": [{ "title": "x", "extension": "Uploader/upload" }] } } } }"#,
                "`extension` must be `<package>/<action>`",
            ),
            (
                r#"{ "advanced": { "kinds": { "file": { "actions": [{ "title": "x", "extension": "uploader" }] } } } }"#,
                "`extension` must be `<package>/<action>`",
            ),
            (
                r#"{ "advanced": { "kinds": { "file": { "actions": [{ "title": "x", "extension": "uploader/up-load" }] } } } }"#,
                "`extension` must be `<package>/<action>`",
            ),
            (
                r#"{ "advanced": { "kinds": { "text": { "actions": [{ "title": " Padded", "script": "x" }] } } } }"#,
                "`title` must be one line",
            ),
            (
                r#"{ "advanced": { "kinds": { "text": { "actions": [{ "title": "x", "script": "../bin/sh" }] } } } }"#,
                "`script` must be the file name",
            ),
            (
                r#"{ "advanced": { "kinds": { "text": { "actions": [{ "title": "x", "script": ".hidden" }] } } } }"#,
                "`script` must be the file name",
            ),
            (
                r#"{ "advanced": { "kinds": { "text": { "actions": [{ "title": "x", "url": "https://e.example/{path}" }] } } } }"#,
                "`url` uses {path}, which this kind doesn't fill; it fills {text}",
            ),
            (
                r#"{ "advanced": { "kinds": { "text": { "actions": [{ "title": "x", "url": "file:///{text}" }] } } } }"#,
                "must be an http or https URL",
            ),
            (
                r#"{ "advanced": { "kinds": { "text": { "actions": [{ "title": "x", "url": "https://{text}.example/" }] } } } }"#,
                "must be an http or https URL",
            ),
            (
                r#"{ "advanced": { "kinds": { "text": { "actions": [{ "title": "x", "url": "https://u:p@e.example/{text}" }] } } } }"#,
                "must be an http or https URL",
            ),
            (
                r#"{ "advanced": { "kinds": { "text": { "actions": [{ "title": "x", "url": "https://e.example/" }] } } } }"#,
                "must be an http or https URL",
            ),
            (
                r#"{ "advanced": { "kinds": { "text": { "actions": [{ "title": "x", "url": "https://:443/{text}" }] } } } }"#,
                "must be an http or https URL",
            ),
            (
                r#"{ "advanced": { "kinds": { "text": { "actions": [{ "title": "x", "url": "https://e.example/{text" }] } } } }"#,
                "without a closing",
            ),
            (
                r#"{ "advanced": { "kinds": { "text": { "actions": [{ "title": "x", "script": "x", "extra": 1 }] } } } }"#,
                "unknown field `extra`",
            ),
        ] {
            let message = problem(source);
            assert!(message.contains(expected), "{source:?}: {message}");
        }
        let many = format!(
            r#"{{ "advanced": {{ "kinds": {{ "app": {{ "actions": [{}] }} }} }} }}"#,
            vec![r#"{ "title": "x", "script": "x" }"#; MAX_KIND_ACTIONS + 1].join(", ")
        );
        assert!(problem(&many).contains("a kind takes at most 16"));
    }

    #[test]
    fn hide_and_order_name_native_actions_and_packages_kind_actions() {
        let config = Config::parse(
            r#"{
  "advanced": {
    "kinds": {
      "file": { "hide": ["quick-look", "uploader/upload"], "order": ["reveal", "open"] },
      "app": { "order": ["quick-look"] }
    }
  }
}"#,
        )
        .unwrap();
        let kinds = &config.advanced.kinds;
        assert_eq!(kinds.file.hide, ["quick-look", "uploader/upload"]);
        assert_eq!(kinds.file.order, ["reveal", "open"]);
        assert_eq!(kinds.app.order, ["quick-look"]);
        assert_eq!(
            Config::parse(&serde_json::to_string(&config).unwrap()).unwrap(),
            config
        );
        let encoded = serde_json::to_string(&config).unwrap();
        assert_eq!(serde_json::from_str::<Config>(&encoded).unwrap(), config);
        for id in crate::kind::FILE_ACTIONS {
            Config::parse(&format!(
                r#"{{ "advanced": {{ "kinds": {{ "file": {{ "hide": [{id:?}] }} }} }} }}"#
            ))
            .unwrap();
        }
        for id in crate::kind::APP_ACTIONS {
            Config::parse(&format!(
                r#"{{ "advanced": {{ "kinds": {{ "app": {{ "order": [{id:?}] }} }} }} }}"#
            ))
            .unwrap();
        }
    }

    #[test]
    fn hide_and_order_reject_what_no_kind_action_is() {
        for (source, expected) in [
            (
                r#"{ "advanced": { "kinds": { "file": { "hide": ["quicklook"] } } } }"#,
                "advanced.kinds.file.hide names `quicklook`, which isn't one of the file kind's actions (open, browse, open-with, reveal, quick-look, copy, copy-name, rename, move-to, copy-to, duplicate, compress, trash) or a package's kind action, written `<package>/<action>`",
            ),
            (
                r#"{ "advanced": { "kinds": { "app": { "order": ["trash"] } } } }"#,
                "advanced.kinds.app.order names `trash`, which isn't one of the app kind's actions (open, reveal, quick-look, pin, unpin, forget-usage)",
            ),
            (
                r#"{ "advanced": { "kinds": { "file": { "order": ["configured-file-0"] } } } }"#,
                "names `configured-file-0`, which isn't one of the file kind's actions",
            ),
            (
                r#"{ "advanced": { "kinds": { "file": { "order": ["reveal", "reveal"] } } } }"#,
                "advanced.kinds.file.order names `reveal` more than once",
            ),
            (
                r#"{ "advanced": { "kinds": { "file": { "hide": ["reveal"], "order": ["reveal"] } } } }"#,
                "advanced.kinds.file both hides and orders `reveal`",
            ),
            (
                r#"{ "advanced": { "kinds": { "text": { "hide": ["copy"] } } } }"#,
                "advanced.kinds.text.hide: only `file` and `app` take `hide` and `order`",
            ),
            (
                r#"{ "advanced": { "kinds": { "url": { "order": ["open"] } } } }"#,
                "advanced.kinds.url.order: only `file` and `app` take `hide` and `order`",
            ),
            (
                r#"{ "advanced": { "kinds": { "file": { "show": [] } } } }"#,
                "unknown field `show`",
            ),
        ] {
            let message = problem(source);
            assert!(message.contains(expected), "{source:?}: {message}");
        }
        let many = Vec::from_fn(MAX_ARRANGED + 1, |index| format!("\"p/a{index}\""));
        assert!(
            problem(&format!(
                r#"{{ "advanced": {{ "kinds": {{ "file": {{ "hide": [{}] }} }} }} }}"#,
                many.join(", ")
            ))
            .contains("it takes at most 32")
        );
    }

    #[test]
    fn a_problem_carries_its_location() {
        let source = "{\n  \"show_recent\": true,\n  \"advanced\": { \"kinds\": { \"file\": { \"actions\": [{ \"title\": \"Neither\" }] } } }\n}\n";
        let error = Config::parse(source).unwrap_err();
        let offset = error.offset().unwrap();
        assert!(offset >= source.find("\"advanced\"").unwrap(), "{offset}");
    }
}
