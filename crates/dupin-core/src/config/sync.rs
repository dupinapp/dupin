use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Sync {
    #[serde(skip_serializing_if = "String::is_empty")]
    #[schemars(
        description = "The folder this Mac syncs through; set here, it wins over the one chosen with dupin sync on."
    )]
    pub folder: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    #[schemars(description = "Allows a sync folder on an NFS share.")]
    pub allow_nfs: bool,
    #[serde(skip_serializing_if = "is_true")]
    #[schemars(description = "Syncs usage history.")]
    pub usage: bool,
    #[serde(skip_serializing_if = "is_true")]
    #[schemars(description = "Syncs the snippets you add in Dupin.")]
    pub snippets: bool,
    #[serde(skip_serializing_if = "is_true")]
    #[schemars(description = "Syncs shared settings stored over a read-only config.jsonc.")]
    pub settings: bool,
}

fn is_true(value: &bool) -> bool {
    *value
}

impl Default for Sync {
    fn default() -> Self {
        Self {
            folder: String::new(),
            allow_nfs: false,
            usage: true,
            snippets: true,
            settings: true,
        }
    }
}

impl Sync {
    pub(crate) fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn includes(&self, name: &str) -> bool {
        match name {
            "usage" => self.usage,
            "snippets" => self.snippets,
            "settings" => self.settings,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;

    #[test]
    fn sync_is_off_and_unwritten_by_default() {
        let config = Config::default();
        assert!(config.sync.is_empty());
        assert!(serde_json::to_value(&config).unwrap().get("sync").is_none());
        let set = Config::parse(r#"{ "sync": { "folder": "/Users/me/Sync" } }"#).unwrap();
        assert_eq!(set.sync.folder, "/Users/me/Sync");
        assert!(Config::parse(r#"{ "sync": { "unknown": 1 } }"#).is_err());
    }

    #[test]
    fn every_namespace_syncs_until_its_switch_is_off() {
        let config = Config::default();
        assert!(
            ["usage", "snippets", "settings"]
                .iter()
                .all(|name| config.sync.includes(name))
        );
        assert!(!config.sync.includes("snapshots"));
        let off = Config::parse(r#"{ "sync": { "snippets": false } }"#).unwrap();
        assert!(!off.sync.includes("snippets"));
        assert!(off.sync.includes("usage"));
        assert_eq!(
            serde_json::to_value(&off).unwrap()["sync"]["snippets"],
            serde_json::Value::Bool(false)
        );
    }
}
