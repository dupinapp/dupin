use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// The clipboard history. Off by default: it records what you copy, which can be private.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, try_from = "ClipboardValues")]
pub struct Clipboard {
    pub enabled: bool,
    /// Whether the user chose to preserve the current history while recording is off.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub keep_history_when_disabled: bool,
    /// Parent of the dedicated clipboard storage directory, applied on restart.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storage_folder: Option<PathBuf>,
    pub max_entries: usize,
    /// Larger copies are skipped rather than truncated, so a copied-back entry is never partial.
    max_entry_bytes: usize,
    /// How long an entry is kept after it was copied.
    pub retention: Retention,
    pub include_images: bool,
    pub include_files: bool,
    /// The largest image kept, after converting it to PNG.
    max_image_bytes: usize,
    /// Bundle identifiers of apps whose copies are never recorded.
    ignored_apps: Vec<String>,
}

/// The bundle identifiers and settings labels of apps ignored by default.
pub const DEFAULT_IGNORED_CLIPBOARD_APPS: &[(&str, &str)] = &[
    ("com.apple.keychainaccess", "Keychain Access"),
    ("com.apple.Passwords", "Apple Passwords"),
    ("com.1password.1password", "1Password"),
    ("com.agilebits.onepassword7", "1Password 7"),
    ("com.bitwarden.desktop", "Bitwarden"),
];

const CLIPBOARD_ENTRIES: std::ops::RangeInclusive<usize> = 1..=10_000;
const CLIPBOARD_ENTRY_BYTES: std::ops::RangeInclusive<usize> = 1024..=1024 * 1024;
const CLIPBOARD_IMAGE_BYTES: std::ops::RangeInclusive<usize> = 64 * 1024..=32 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Retention {
    #[serde(rename = "1d")]
    Day,
    #[default]
    #[serde(rename = "7d")]
    Week,
    #[serde(rename = "30d")]
    Month,
    #[serde(rename = "90d")]
    Quarter,
    #[serde(rename = "forever")]
    Forever,
}

impl Clipboard {
    /// Apps whose copies are never read, which every extension follows too.
    pub fn ignored_apps(&self) -> &[String] {
        &self.ignored_apps
    }

    /// Change one exclusion without replacing the rest of the configured list.
    pub fn set_app_ignored(&mut self, id: &str, ignored: bool) {
        if ignored {
            if !self.ignored_apps.iter().any(|existing| existing == id) {
                self.ignored_apps.push(id.to_owned());
            }
        } else {
            self.ignored_apps.retain(|existing| existing != id);
        }
    }

    pub fn max_entry_bytes(&self) -> usize {
        self.max_entry_bytes
    }

    pub fn max_image_bytes(&self) -> usize {
        self.max_image_bytes
    }
}

impl Retention {
    pub const ALL: [Retention; 5] = [
        Retention::Day,
        Retention::Week,
        Retention::Month,
        Retention::Quarter,
        Retention::Forever,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Retention::Day => "1 day",
            Retention::Week => "7 days",
            Retention::Month => "30 days",
            Retention::Quarter => "90 days",
            Retention::Forever => "Forever",
        }
    }
}

impl Default for Clipboard {
    fn default() -> Self {
        Self {
            enabled: false,
            keep_history_when_disabled: false,
            storage_folder: None,
            max_entries: 200,
            max_entry_bytes: 64 * 1024,
            retention: Retention::default(),
            include_images: true,
            include_files: true,
            max_image_bytes: 4 * 1024 * 1024,
            ignored_apps: DEFAULT_IGNORED_CLIPBOARD_APPS
                .iter()
                .map(|(id, _)| (*id).to_owned())
                .collect(),
        }
    }
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ClipboardValues {
    enabled: bool,
    keep_history_when_disabled: bool,
    storage_folder: Option<PathBuf>,
    max_entries: usize,
    max_entry_bytes: usize,
    retention: Retention,
    include_images: bool,
    include_files: bool,
    max_image_bytes: usize,
    ignored_apps: Vec<String>,
}

impl Default for ClipboardValues {
    fn default() -> Self {
        let Clipboard {
            enabled,
            keep_history_when_disabled,
            storage_folder,
            max_entries,
            max_entry_bytes,
            retention,
            include_images,
            include_files,
            max_image_bytes,
            ignored_apps,
        } = Clipboard::default();
        Self {
            enabled,
            keep_history_when_disabled,
            storage_folder,
            max_entries,
            max_entry_bytes,
            retention,
            include_images,
            include_files,
            max_image_bytes,
            ignored_apps,
        }
    }
}

impl TryFrom<ClipboardValues> for Clipboard {
    type Error = String;
    fn try_from(v: ClipboardValues) -> Result<Self, String> {
        if !CLIPBOARD_ENTRIES.contains(&v.max_entries)
            || !CLIPBOARD_ENTRY_BYTES.contains(&v.max_entry_bytes)
            || !CLIPBOARD_IMAGE_BYTES.contains(&v.max_image_bytes)
        {
            return Err(format!(
                "clipboard limits out of range: max_entries {}..={}, max_entry_bytes {}..={}, max_image_bytes {}..={}",
                CLIPBOARD_ENTRIES.start(),
                CLIPBOARD_ENTRIES.end(),
                CLIPBOARD_ENTRY_BYTES.start(),
                CLIPBOARD_ENTRY_BYTES.end(),
                CLIPBOARD_IMAGE_BYTES.start(),
                CLIPBOARD_IMAGE_BYTES.end(),
            ));
        }
        if v.storage_folder.as_ref().is_some_and(|path| !path.is_absolute()) {
            return Err("clipboard storage_folder must be an absolute path".into());
        }
        Ok(Self {
            enabled: v.enabled,
            keep_history_when_disabled: v.keep_history_when_disabled,
            storage_folder: v.storage_folder,
            max_entries: v.max_entries,
            max_entry_bytes: v.max_entry_bytes,
            retention: v.retention,
            include_images: v.include_images,
            include_files: v.include_files,
            max_image_bytes: v.max_image_bytes,
            ignored_apps: v.ignored_apps,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Clipboard, Retention};
    use crate::config::Config;

    #[test]
    fn clipboard_history_is_off_by_default_and_round_trips() {
        let defaults = Config::parse("").unwrap().clipboard;
        assert!(!defaults.enabled);
        assert_eq!(defaults, Clipboard::default());
        assert_eq!(defaults.retention, Retention::Week);
        assert!(defaults.include_images && defaults.include_files);
        assert!(
            defaults
                .ignored_apps
                .iter()
                .any(|id| id == "com.apple.keychainaccess")
        );

        let config = Config::parse(
            "[clipboard]\nenabled = true\nmax_entries = 50\nmax_entry_bytes = 4096\nretention = \"forever\"\ninclude_images = false\ninclude_files = false\nmax_image_bytes = 65536\nignored_apps = [\"com.example.vault\"]",
        )
        .unwrap();
        assert!(config.clipboard.enabled);
        assert_eq!(config.clipboard.max_entries, 50);
        assert_eq!(config.clipboard.max_entry_bytes, 4096);
        assert_eq!(config.clipboard.retention, Retention::Forever);
        assert!(!config.clipboard.include_images && !config.clipboard.include_files);
        assert_eq!(config.clipboard.max_image_bytes, 65536);
        assert_eq!(config.clipboard.ignored_apps, ["com.example.vault"]);
        assert_eq!(Config::parse(&toml::to_string(&config).unwrap()).unwrap(), config);
        let encoded = serde_json::to_string(&config).unwrap();
        assert_eq!(serde_json::from_str::<Config>(&encoded).unwrap(), config);
    }

    #[test]
    fn exclusions_preserve_an_explicit_empty_list_and_custom_apps() {
        let mut config = Config::parse("[clipboard]\nignored_apps = []").unwrap();
        assert!(config.clipboard.ignored_apps().is_empty());
        config.clipboard.set_app_ignored("org.example.vault", true);
        config.clipboard.set_app_ignored("org.example.vault", true);
        config.clipboard.set_app_ignored("com.apple.Passwords", true);
        config.clipboard.set_app_ignored("com.apple.Passwords", false);
        assert_eq!(config.clipboard.ignored_apps(), ["org.example.vault"]);
        assert_eq!(Config::parse(&toml::to_string(&config).unwrap()).unwrap(), config);
    }

    #[test]
    fn history_storage_folder_is_optional_absolute_and_round_trips() {
        let config = Config::parse("[clipboard]\nstorage_folder = '/Volumes/Private'").unwrap();
        assert_eq!(
            config.clipboard.storage_folder.as_deref(),
            Some(std::path::Path::new("/Volumes/Private"))
        );
        assert_eq!(Config::parse(&toml::to_string(&config).unwrap()).unwrap(), config);
        assert!(Config::parse("[clipboard]\nstorage_folder = 'relative'").is_err());
        assert!(Config::default().clipboard.storage_folder.is_none());
    }

    #[test]
    fn retention_reads_every_documented_period() {
        for (value, retention) in [
            ("1d", Retention::Day),
            ("7d", Retention::Week),
            ("30d", Retention::Month),
            ("90d", Retention::Quarter),
            ("forever", Retention::Forever),
        ] {
            let config = Config::parse(&format!("[clipboard]\nretention = \"{value}\"")).unwrap();
            assert_eq!(config.clipboard.retention, retention);
            assert_eq!(
                serde_json::to_value(retention).unwrap(),
                value,
                "the package reads it as written"
            );
        }
        assert_eq!(Retention::ALL.len(), 5);
    }

    #[test]
    fn clipboard_limits_and_unknown_keys_are_rejected() {
        for field in [
            "max_entries = 0",
            "max_entries = 10001",
            "max_entry_bytes = 1023",
            "max_entry_bytes = 1048577",
            "max_entries = -1",
            "max_image_bytes = 65535",
            "max_image_bytes = 33554433",
            "retention = \"2d\"",
            "retention = 7",
            "history = true",
        ] {
            assert!(
                Config::parse(&format!("[clipboard]\n{field}")).is_err(),
                "{field}"
            );
        }
    }
}
