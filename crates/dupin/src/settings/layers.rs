use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use dupin_core::Config;
use dupin_core::config::source::{self, SourceError};
use serde_json::{Map, Value};

pub type Table = Map<String, Value>;

pub type LockedKeys = BTreeSet<String>;

#[derive(Clone, Default)]
pub struct Paths {
    pub base: Option<PathBuf>,
    pub overlay: Option<Arc<super::overlay::Overlay>>,
}

impl Paths {
    pub fn discover() -> Self {
        Self {
            base: super::path(),
            overlay: super::overlay::shared(),
        }
    }

    pub(super) fn read(&self) -> Result<Layers, String> {
        if let Some(path) = self.base.as_deref() {
            migrate(path)?;
        }
        let base_read_only = self.base.as_ref().is_some_and(|path| !super::writable(path));
        let base = read_layer(self.base.as_deref(), "config.jsonc")?;
        let overlay = match &self.overlay {
            Some(overlay) if base_read_only => read_overlay(overlay)?,
            _ => None,
        };
        Ok(Layers {
            base_read_only,
            base,
            overlay,
        })
    }
}

fn migrate(path: &Path) -> Result<(), String> {
    if path.exists() {
        return Ok(());
    }
    let Some(toml_path) = path.parent().map(|parent| parent.join("config.toml")) else {
        return Ok(());
    };
    if !toml_path.exists() {
        return Ok(());
    }
    let source_text = super::read_source(&toml_path)
        .map_err(|error| format!("could not read {} for migration: {error}", toml_path.display()))?;
    let value: toml::Value = toml::from_str(&source_text)
        .map_err(|error| format!("could not migrate {}: {error}", toml_path.display()))?;
    let mut value = serde_json::to_value(value)
        .map_err(|error| format!("could not migrate {}: {error}", toml_path.display()))?;
    let Some(object) = value.as_object_mut() else {
        return Err(format!(
            "could not migrate {}: expected a table",
            toml_path.display()
        ));
    };
    object.insert(
        source::SCHEMA_KEY.into(),
        Value::String(source::SCHEMA_URL.into()),
    );
    let converted = serde_json::to_string_pretty(&value)
        .map_err(|error| format!("could not migrate {}: {error}", toml_path.display()))?;
    check_migrated(&converted)
        .map_err(|error| format!("could not check migrated {}: {error}", toml_path.display()))?;
    super::write(path, &converted).map_err(|error| {
        format!(
            "could not write {} while migrating {}: {error}",
            path.display(),
            toml_path.display()
        )
    })?;
    let written = super::read_source(path)
        .map_err(|error| format!("could not check migrated {}: {error}", path.display()))?;
    if let Err(error) = check_migrated(&written) {
        let _ = std::fs::remove_file(path);
        return Err(format!("could not check migrated {}: {error}", path.display()));
    }
    std::fs::remove_file(&toml_path).map_err(|error| {
        format!(
            "migrated {} but could not remove {}: {error}",
            path.display(),
            toml_path.display()
        )
    })
}

fn check_migrated(source: &str) -> Result<(), String> {
    let config = known(source).map_err(|error| error.to_string())?.config;
    crate::composition::check(&config.advanced)?;
    crate::list_keys::check(&config)?;
    crate::hotkey::parse(&config.hotkey).map_err(|_| format!("the hotkey {:?} is invalid", config.hotkey))?;
    crate::hotkey::parse(&config.selection_hotkey)
        .map_err(|_| format!("the selection hotkey {:?} is invalid", config.selection_hotkey))?;
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Layers {
    pub base_read_only: bool,
    base: Option<String>,
    overlay: Option<String>,
}

pub(super) struct Effective {
    pub config: Config,
    pub locked_keys: LockedKeys,
    pub overlay: Table,
    pub unknown_fields: Option<String>,
}

impl Layers {
    pub fn base_source(&self) -> &str {
        self.base.as_deref().unwrap_or_default()
    }

    pub fn effective(&self) -> Result<Effective, String> {
        let source = self.base_source();
        let base = known(source).map_err(|e| parse_problem("config.jsonc", source, &e))?;
        let unknown_fields = base
            .unknown
            .map(|e| unreadable(&parse_problem("config.jsonc", source, &e)));
        let mut config = base.config;
        let mut locked_keys = LockedKeys::new();
        let mut overlay = Table::new();
        if self.base_read_only {
            locked_keys.extend(top_level(source, "config.jsonc")?.keys().cloned());
            if let Some(source) = &self.overlay {
                Config::parse(source).map_err(|e| parse_problem("the stored settings", source, &e))?;
                overlay = top_level(source, "the stored settings")?;
                let mut merged = overlay.clone();
                merged.extend(base.table);
                config = Config::from_object(merged).map_err(|_| "could not merge the stored settings")?;
            }
        }
        crate::composition::check(&config.advanced)
            .and_then(|()| crate::list_keys::check(&config))
            .map_err(|problem| format!("config.jsonc is invalid: {problem}"))?;
        Ok(Effective {
            config,
            locked_keys,
            overlay,
            unknown_fields,
        })
    }

    fn readable(&self) -> (Config, LockedKeys) {
        let Ok(base) = source::read(self.base_source()) else {
            return (Config::default(), LockedKeys::new());
        };
        let mut locked_keys = LockedKeys::new();
        if self.base_read_only {
            locked_keys.extend(base.keys().cloned());
        }
        let mut table = readable_entries(base);
        if self.base_read_only
            && let Some(Ok(overlay)) = self.overlay.as_deref().map(source::read)
        {
            let mut merged = readable_entries(overlay);
            merged.extend(table);
            table = merged;
        }
        let mut config = Config::from_object(table).unwrap_or_default();
        if crate::composition::check(&config.advanced).is_err() {
            config.advanced = Default::default();
        }
        if crate::list_keys::check(&config).is_err() {
            config.up_key.clear();
            config.down_key.clear();
        }
        (config, locked_keys)
    }
}

pub(super) struct Known {
    pub config: Config,
    pub table: Table,
    pub unknown: Option<SourceError>,
}

pub(super) fn known(text: &str) -> Result<Known, SourceError> {
    let mut known = known_in(source::read(text)?).map_err(|error| error.located_in(text))?;
    known.unknown = known.unknown.map(|error| error.located_in(text));
    Ok(known)
}

fn known_in(mut table: Table) -> Result<Known, SourceError> {
    let mut unknown = None;
    let config = loop {
        let error = match Config::from_object(table.clone()) {
            Ok(config) => break config,
            Err(error) => error,
        };
        if !error.is_unknown_key() || source::remove(&mut table, error.path()).is_none() {
            return Err(error);
        }
        unknown.get_or_insert(error);
    };
    Ok(Known {
        config,
        table,
        unknown,
    })
}

fn readable_entries(root: Table) -> Table {
    root.into_iter()
        .filter_map(|entry| known_in(Table::from_iter([entry])).ok())
        .flat_map(|known| known.table)
        .collect()
}

fn unreadable(problem: &str) -> String {
    format!("{problem}; settings Dupin can't read use their defaults")
}

pub fn load(paths: &Paths) -> (Config, LockedKeys, Option<String>) {
    let layers = match paths.read() {
        Ok(layers) => layers,
        Err(error) => {
            let problem = format!("{error}; using the defaults");
            crate::log::warn(&problem);
            return (Config::default(), LockedKeys::new(), Some(problem));
        }
    };
    match layers.effective() {
        Ok(effective) => {
            if let Some(problem) = &effective.unknown_fields {
                crate::log::warn(problem);
            }
            (effective.config, effective.locked_keys, effective.unknown_fields)
        }
        Err(error) => {
            let problem = unreadable(&error);
            crate::log::warn(&problem);
            let (config, locked_keys) = layers.readable();
            (config, locked_keys, Some(problem))
        }
    }
}

pub fn read_overlay(overlay: &super::overlay::Overlay) -> Result<Option<String>, String> {
    match overlay.read() {
        Ok(source) => Ok(source),
        Err(dupin_storage::Error::Busy) => {
            crate::control::exchange(crate::control::Command::ConfigOverlay {})
                .and_then(|source| serde_json::from_value(source).map_err(|error| error.to_string()))
                .map_err(|error| format!("could not read the stored settings Dupin holds ({error})"))
        }
        Err(error) => Err(format!("could not read the stored settings ({error})")),
    }
}

pub fn read_layer(path: Option<&Path>, name: &str) -> Result<Option<String>, String> {
    let Some(path) = path else {
        return Ok(None);
    };
    match super::read_source(path) {
        Ok(source) => Ok(Some(source)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("could not read {name} ({:?})", error.kind())),
    }
}

pub fn top_level(text: &str, name: &str) -> Result<Table, String> {
    source::read(text).map_err(|e| parse_problem(name, text, &e))
}

fn parse_problem(name: &str, text: &str, error: &SourceError) -> String {
    let Some(offset) = error.offset() else {
        return format!("{name} is invalid (location unavailable)");
    };
    let (line, column) = super::location(text, offset);
    format!("{name} is invalid at line {line}, column {column}")
}
