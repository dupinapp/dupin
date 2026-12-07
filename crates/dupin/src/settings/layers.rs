use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use dupin_core::Config;
use serde::Deserialize;
use toml::de::{DeTable, DeValue, Deserializer};
use toml::{Spanned, Table};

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
        let base_read_only = self.base.as_ref().is_some_and(|path| !super::writable(path));
        let base = read_layer(self.base.as_deref(), "config.toml")?;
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
        let base = known(source).map_err(|e| parse_problem("config.toml", source, &e))?;
        let unknown_fields = base
            .unknown
            .map(|e| unreadable(&parse_problem("config.toml", source, &e)));
        let mut config = base.config;
        let mut locked_keys = LockedKeys::new();
        let mut overlay = Table::new();
        if self.base_read_only {
            locked_keys.extend(top_level(source, "config.toml")?.keys().cloned());
            if let Some(source) = &self.overlay {
                Config::parse(source).map_err(|e| parse_problem("the stored settings", source, &e))?;
                overlay = top_level(source, "the stored settings")?;
                let mut merged = overlay.clone();
                merged.extend(base.table);
                config = merged
                    .try_into()
                    .map_err(|_| "could not merge the stored settings")?;
            }
        }
        crate::composition::check(&config.advanced)
            .and_then(|()| crate::list_keys::check(&config))
            .map_err(|problem| format!("config.toml is invalid: {problem}"))?;
        Ok(Effective {
            config,
            locked_keys,
            overlay,
            unknown_fields,
        })
    }

    fn readable(&self) -> (Config, LockedKeys) {
        let Ok(base) = DeTable::parse(self.base_source()) else {
            return (Config::default(), LockedKeys::new());
        };
        let mut locked_keys = LockedKeys::new();
        if self.base_read_only {
            locked_keys.extend(base.get_ref().keys().map(|key| key.get_ref().to_string()));
        }
        let mut table = readable_entries(base);
        if self.base_read_only
            && let Some(Ok(overlay)) = self.overlay.as_deref().map(DeTable::parse)
        {
            let mut merged = readable_entries(overlay);
            merged.extend(table);
            table = merged;
        }
        let mut config: Config = table.try_into().unwrap_or_default();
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
    pub unknown: Option<toml::de::Error>,
}

pub(super) fn known(source: &str) -> Result<Known, toml::de::Error> {
    known_in(DeTable::parse(source)?)
}

fn known_in(mut root: Spanned<DeTable<'_>>) -> Result<Known, toml::de::Error> {
    let mut unknown = None;
    let config = loop {
        let error = match Config::deserialize(Deserializer::from(root.clone())) {
            Ok(config) => break config,
            Err(error) => error,
        };
        let removed = error.message().starts_with("unknown field")
            && error
                .span()
                .is_some_and(|span| remove_key(root.get_mut(), span.start));
        if !removed {
            return Err(error);
        }
        unknown.get_or_insert(error);
    };
    let table = Table::deserialize(Deserializer::from(root))?;
    Ok(Known {
        config,
        table,
        unknown,
    })
}

fn remove_key(table: &mut DeTable<'_>, start: usize) -> bool {
    let named = table
        .keys()
        .find(|key| key.span().start == start)
        .map(|key| key.get_ref().to_string());
    match named {
        Some(key) => table.remove(key.as_str()).is_some(),
        None => table
            .iter_mut()
            .any(|(_, value)| remove_within(value.get_mut(), start)),
    }
}

fn remove_within(value: &mut DeValue<'_>, start: usize) -> bool {
    match value {
        DeValue::Table(table) => remove_key(table, start),
        DeValue::Array(array) => array.iter_mut().any(|item| remove_within(item.get_mut(), start)),
        _ => false,
    }
}

fn readable_entries(root: Spanned<DeTable<'_>>) -> Table {
    let span = root.span();
    root.into_inner()
        .into_iter()
        .filter_map(|entry| known_in(Spanned::new(span.clone(), DeTable::from_iter([entry]))).ok())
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

pub fn top_level(source: &str, name: &str) -> Result<Table, String> {
    source.parse().map_err(|e| parse_problem(name, source, &e))
}

fn parse_problem(name: &str, source: &str, error: &toml::de::Error) -> String {
    let Some(span) = error.span() else {
        return format!("{name} is invalid (location unavailable)");
    };
    let (line, column) = super::location(source, span.start);
    format!("{name} is invalid at line {line}, column {column}")
}
