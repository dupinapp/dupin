use schemars::JsonSchema;
mod advanced;
mod aliases;
mod calculator;
mod calendar;
mod clipboard;
mod dictionary;
pub mod extensions;
mod files;
mod hotkeys;
mod panel;
pub mod schema;
mod snippets;
pub mod source;
mod sync;
mod telemetry;
mod theme;
mod updates;
mod web;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use advanced::{
    Advanced, KindAction, KindActions, KindConfig, Route, Routes, SourceStages, contribution,
};
use aliases::check_command_name;
pub use aliases::{AliasTarget, Aliases, MAX_ALIASES, check_alias};
pub use calendar::Calendar;
pub use clipboard::{Clipboard, DEFAULT_IGNORED_CLIPBOARD_APPS, MergeSeparator, Retention};
pub use hotkeys::{Address, HotkeyTarget};
pub use panel::{DisplaySelection, InputSource, Position, Rows};
pub use snippets::Snippet;
pub use sync::Sync;
pub use theme::{Backdrop, Colors, DEFAULT_SEARCH_SYMBOL, FontFamily, SearchIcon, Theme};
pub use web::WebSearch;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    #[schemars(
        description = "The shortcut that shows and hides the panel: modifiers cmd, alt, ctrl and shift joined with + to a key, such as \"alt+space\". Empty disables it."
    )]
    pub hotkey: String,
    #[schemars(
        description = "The shortcut that searches the text selected in the front app. Empty keeps selected-text search off."
    )]
    pub selection_hotkey: String,
    #[schemars(
        description = "Global shortcuts, keyed by chord, that open one of Dupin's commands or web searches, run a row, launch an app, or run a shell command or script."
    )]
    pub bindings: BTreeMap<String, HotkeyTarget>,
    #[schemars(
        description = "Lists recently and frequently used apps and files before you type. Settings → Search → Show recent items."
    )]
    pub show_recent: bool,
    #[schemars(description = "Paths of the apps pinned to lead the recent items shown before you type.")]
    pub pinned_apps: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[schemars(description = "Absolute app paths excluded from usage learning and ranking on this Mac.")]
    pub history_excluded_apps: Vec<String>,
    #[schemars(description = "The most file search results shown, capped at 10,000; 0 shows none.")]
    pub file_limit: usize,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    #[schemars(
        description = "Lowercase file extensions without dots mapped to application bundle identifiers for Open.",
        extend(
            "propertyNames" = {"pattern": r"^[^./\sA-Z]+$"},
            "additionalProperties" = {"type": "string", "pattern": "^[A-Za-z0-9._-]+$"}
        )
    )]
    pub preferred_apps: BTreeMap<String, String>,
    #[schemars(
        description = "Directories whose files rank lower in file search without being excluded; an empty list turns this off."
    )]
    pub file_demotions: Vec<String>,
    #[schemars(description = "Keywords that enter Dictionary search.")]
    pub dictionary_keywords: Vec<String>,
    #[serde(skip_serializing)]
    #[schemars(skip)]
    pub window_management: Retired,
    #[schemars(description = "Shows calculator results. Settings → Search → Calculator.")]
    pub calculator: bool,
    #[schemars(description = "Converts currencies in app search. Settings → Search → Currency conversion.")]
    pub calculator_currency: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "Web searches by keyword, each a display name and a URL template with one {query}. Setting this replaces the built-in ones; an empty object disables them all."
    )]
    pub web_searches: Option<BTreeMap<String, WebSearch>>,
    #[schemars(
        description = "Web search keywords, in display order (up to 20), shown only when the main search finds no match."
    )]
    pub web_fallbacks: Vec<String>,
    #[schemars(
        description = "Read-only snippets keyed by a short keyword, listed beside the ones you add in Dupin."
    )]
    pub snippets: BTreeMap<String, Snippet>,
    #[schemars(description = "Keywords that enter Snippets search.")]
    pub snippet_keywords: Vec<String>,
    #[schemars(
        description = "Makes Enter on a snippet also paste it into the app you were using. Settings → Search → Paste snippets."
    )]
    pub snippet_paste: bool,
    #[schemars(
        description = "Which display the panel opens on: \"mouse\" (the one with the pointer), \"main\", or \"active\" (the one with the focused window)."
    )]
    pub display: DisplaySelection,
    #[schemars(
        description = "Where the query field sits: \"center\" in the middle of the display, \"top\" near its top, or \"bottom\" near its bottom with the results above it."
    )]
    pub position: Position,
    #[schemars(
        description = "How many result rows show before the list scrolls: \"auto\" fills the room the display leaves, or a count from 3 to 16."
    )]
    pub rows: Rows,
    #[schemars(
        description = "The keyboard input source while the panel shows: \"ascii\" switches to one that types ASCII, \"keep\" leaves it alone, or an input source identifier such as \"com.apple.keylayout.ABC\"."
    )]
    pub input_source: InputSource,
    #[schemars(
        description = "A chord that works as ↑ in the lists, written as hotkey is, such as \"ctrl+p\". Needs ctrl or alt unless it is a function key; empty for none."
    )]
    pub up_key: String,
    #[schemars(
        description = "A chord that works as ↓ in the lists, written as hotkey is, such as \"ctrl+n\". Needs ctrl or alt unless it is a function key; empty for none."
    )]
    pub down_key: String,
    #[schemars(
        description = "Whether up_key and down_key stop at the first and last result of the main results list, without wrapping or bringing back a previous query. The arrow keys, and the keys elsewhere, keep their usual behavior."
    )]
    pub list_keys_stop_at_ends: bool,
    #[schemars(
        description = "Whether a release build checks for and installs its channel's updates by itself."
    )]
    pub auto_update: bool,
    #[schemars(
        description = "Whether an official release sends the anonymous daily usage ping; other builds never do."
    )]
    pub telemetry: bool,
    #[schemars(
        description = "Shows Restart, Shut Down, Log Out and Empty Trash. Settings → General → Advanced → System Command Automation."
    )]
    pub system_automation: bool,
    #[schemars(
        description = "A shader animated behind the panel: \"off\", \"flow\", a package's shader as \"ext:<package>/<shader>\", or the path to a WGSL file."
    )]
    pub backdrop: Backdrop,
    #[schemars(description = "Runs the extensions in the extensions folder beside config.jsonc.")]
    pub extensions: bool,
    #[serde(
        deserialize_with = "extensions::preferences",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    #[schemars(description = "Non-secret text preferences by extension package and preference name.")]
    pub extension_preferences: BTreeMap<String, BTreeMap<String, String>>,
    #[schemars(description = "The panel's size, font, search icon and colours.")]
    pub theme: Theme,
    #[schemars(description = "Calendar search.")]
    pub calendar: Calendar,
    #[schemars(description = "Clipboard history.")]
    pub clipboard: Clipboard,
    #[serde(skip_serializing_if = "Sync::is_empty")]
    #[schemars(description = "Syncing through a shared folder.")]
    pub sync: Sync,
    #[serde(skip_serializing_if = "Aliases::is_empty")]
    #[schemars(
        description = "Shorthands typed in the main search, mapped to a command name, \"app:<bundle id>\", \"web:<keyword>\" or \"file:<path>\". Up to 64."
    )]
    pub aliases: Aliases,
    #[serde(skip_serializing_if = "Advanced::is_empty")]
    #[schemars(
        description = "Recomposes searches: the sources' matchers and sorters, what the main search searches, and the actions each kind of row offers."
    )]
    pub advanced: Advanced,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            hotkey: hotkeys::DEFAULT_HOTKEY.into(),
            selection_hotkey: String::new(),
            bindings: BTreeMap::new(),
            show_recent: false,
            pinned_apps: Vec::new(),
            history_excluded_apps: Vec::new(),
            file_limit: files::DEFAULT_LIMIT,
            preferred_apps: BTreeMap::new(),
            file_demotions: files::default_demotions(),
            dictionary_keywords: dictionary::default_keywords(),
            display: DisplaySelection::default(),
            window_management: Retired,
            calculator: calculator::DEFAULT_ENABLED,
            calculator_currency: calculator::DEFAULT_CURRENCY,
            web_searches: None,
            web_fallbacks: Vec::new(),
            snippets: BTreeMap::new(),
            snippet_keywords: snippets::default_keywords(),
            snippet_paste: snippets::DEFAULT_PASTE,
            position: Position::default(),
            rows: Rows::default(),
            input_source: InputSource::default(),
            up_key: String::new(),
            down_key: String::new(),
            list_keys_stop_at_ends: false,
            auto_update: updates::DEFAULT_ENABLED,
            telemetry: telemetry::DEFAULT_ENABLED,
            system_automation: false,
            backdrop: Backdrop::default(),
            extensions: extensions::DEFAULT_ENABLED,
            extension_preferences: BTreeMap::new(),
            theme: Theme::default(),
            calendar: Calendar::default(),
            clipboard: Clipboard::default(),
            sync: Sync::default(),
            aliases: Aliases::default(),
            advanced: Advanced::default(),
        }
    }
}

impl Config {
    pub fn preferred_app(&self, path: &std::path::Path) -> Option<&str> {
        let extension = path.extension()?.to_str()?.to_lowercase();
        self.preferred_apps.get(&extension).map(String::as_str)
    }

    pub fn check_preferred_apps(&self) -> Result<(), String> {
        self.preferred_apps
            .iter()
            .try_for_each(|(extension, bundle)| check_preferred_app(extension, bundle))
    }

    pub fn drop_invalid_preferred_apps(&mut self) {
        self.preferred_apps
            .retain(|extension, bundle| check_preferred_app(extension, bundle).is_ok());
    }

    pub fn parse(src: &str) -> Result<Config, source::SourceError> {
        Self::from_object(source::read(src)?).map_err(|error| error.located_in(src))
    }

    pub fn from_object(
        object: serde_json::Map<String, serde_json::Value>,
    ) -> Result<Config, source::SourceError> {
        source::deserialize(&serde_json::Value::Object(object))
    }

    pub fn check_history_excluded_apps(&self) -> Result<(), String> {
        match self.history_excluded_apps.iter().find(|path| !is_app_path(path)) {
            Some(path) => Err(format!(
                "an excluded app is an absolute path with no trailing slash, such as `/System/Applications/Notes.app`, not {path:?}"
            )),
            None => Ok(()),
        }
    }

    pub fn drop_unmatchable_excluded_apps(&mut self) {
        self.history_excluded_apps.retain(|path| is_app_path(path));
    }
}

fn is_app_path(path: &str) -> bool {
    path.starts_with('/') && !path.ends_with('/')
}

fn check_preferred_app(extension: &str, bundle: &str) -> Result<(), String> {
    let refused = |ch: char| matches!(ch, '.' | '/') || ch.is_whitespace() || ch.is_control();
    if extension.is_empty() || extension != extension.to_lowercase() || extension.contains(refused) {
        return Err(format!(
            "a `preferred_apps` key is a lowercase file extension without a dot, such as `md`, not {extension:?}"
        ));
    }
    AliasTarget::parse(&format!("app:{bundle}")).map(drop).map_err(|_| {
        format!(
            "`preferred_apps.{extension}` takes a bundle identifier such as `com.apple.TextEdit`, not {bundle:?}"
        )
    })
}

const SHARED_KEYS: &[&str] = &[
    "show_recent",
    "file_limit",
    "file_demotions",
    "dictionary_keywords",
    "calculator",
    "calculator_currency",
    "web_searches",
    "web_fallbacks",
    "snippet_keywords",
    "theme",
    "aliases",
    "advanced",
];

pub fn is_shared(key: &str) -> bool {
    SHARED_KEYS.contains(&key)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retired;

impl<'de> Deserialize<'de> for Retired {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        serde::de::IgnoredAny::deserialize(deserializer).map(|_| Self)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn preferred_apps_match_only_the_final_extension() {
        let config = super::Config::parse(r#"{ "preferred_apps": { "md": "org.example.Editor" } }"#).unwrap();
        assert_eq!(
            config.preferred_app("notes.MD".as_ref()),
            Some("org.example.Editor")
        );
        assert_eq!(config.preferred_app("notes.md.txt".as_ref()), None);
        assert_eq!(config.preferred_app(".md".as_ref()), None);
    }

    #[test]
    fn a_preferred_app_that_cant_match_is_named_and_the_others_kept() {
        for (entry, expected) in [
            (r#""MD": "org.example.Editor""#, "not \"MD\""),
            (r#"".md": "org.example.Editor""#, "not \".md\""),
            (r#""": "org.example.Editor""#, "not \"\""),
            (r#""txt": """#, "`preferred_apps.txt` takes a bundle identifier"),
            (
                r#""txt": "app:org.example.Editor""#,
                "`preferred_apps.txt` takes a bundle identifier",
            ),
        ] {
            let source = format!(r#"{{ "preferred_apps": {{ "rs": "org.example.Editor", {entry} }} }}"#);
            let mut config = super::Config::parse(&source).unwrap();
            let problem = config.check_preferred_apps().unwrap_err();
            assert!(problem.contains(expected), "{source}: {problem}");
            config.drop_invalid_preferred_apps();
            assert_eq!(config.preferred_apps.keys().collect::<Vec<_>>(), ["rs"]);
        }
    }

    use super::Config;

    #[test]
    fn rejects_unknown_keys() {
        assert!(Config::parse(r#"{ "hotkye": "alt+space" }"#).is_err());
    }

    #[test]
    fn a_retired_key_loads_and_is_never_written() {
        let config = Config::parse(r#"{ "window_management": true, "show_recent": true }"#).unwrap();
        assert!(config.show_recent);
        assert_eq!(config, Config::parse(r#"{ "show_recent": true }"#).unwrap());
        assert!(
            serde_json::to_value(&config)
                .unwrap()
                .get("window_management")
                .is_none()
        );
    }

    #[test]
    fn every_shared_key_is_a_key_and_the_device_local_ones_stay_local() {
        let written = serde_json::to_value(Config {
            web_searches: Some(Default::default()),
            aliases: super::Aliases::default(),
            ..Config::default()
        })
        .unwrap();
        for key in super::SHARED_KEYS {
            assert!(
                written.get(*key).is_some() || ["aliases", "advanced"].contains(key),
                "{key} isn't a key of config.jsonc"
            );
        }
        for key in [
            "hotkey",
            "selection_hotkey",
            "bindings",
            "display",
            "position",
            "rows",
            "input_source",
            "backdrop",
            "calendar",
            "system_automation",
            "snippet_paste",
            "extensions",
            "extension_preferences",
            "clipboard",
            "auto_update",
            "telemetry",
            "snippets",
            "a key added later",
        ] {
            assert!(!super::is_shared(key), "{key} must stay on this Mac");
        }
    }
}
