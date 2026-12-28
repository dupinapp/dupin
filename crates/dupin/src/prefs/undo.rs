use dupin_core::Config;
use serde_json::Value;

use crate::settings::LockedKeys;

const LIMIT: usize = 20;

const UNDOABLE: [(&str, &str); 8] = [
    ("theme", "Appearance"),
    ("position", "Position"),
    ("rows", "Rows"),
    ("display", "Display"),
    ("input_source", "Input Source"),
    ("calculator", "Calculator"),
    ("show_recent", "Recent Items"),
    ("file_limit", "File Results"),
];

struct Change {
    key: &'static str,
    name: &'static str,
    before: Value,
    after: Value,
}

#[derive(Default)]
pub(super) struct History {
    done: Vec<Change>,
    undone: Vec<Change>,
    dragging: bool,
}

impl History {
    pub(super) fn record(&mut self, before: &Config, after: &Config, locked: &LockedKeys, held: bool) {
        self.forget_stale(before, locked);
        let (Ok(before), Ok(after)) = (serde_json::to_value(before), serde_json::to_value(after)) else {
            return;
        };
        for (key, name) in UNDOABLE {
            if before[key] == after[key] {
                continue;
            }
            self.undone.clear();
            match self.done.last_mut() {
                Some(last) if self.dragging && last.key == key => last.after = after[key].clone(),
                _ => self.done.push(Change {
                    key,
                    name,
                    before: before[key].clone(),
                    after: after[key].clone(),
                }),
            }
            self.dragging = held;
        }
        if !held {
            self.dragging = false;
            self.done.pop_if(|change| change.before == change.after);
        }
        self.done.drain(..self.done.len().saturating_sub(LIMIT));
    }

    pub(super) fn forget_stale(&mut self, config: &Config, locked: &LockedKeys) {
        let Ok(config) = serde_json::to_value(config) else {
            self.done.clear();
            self.undone.clear();
            return;
        };
        for (key, _) in UNDOABLE {
            let done = self.done.iter().rfind(|change| change.key == key);
            let undone = self.undone.iter().rfind(|change| change.key == key);
            let mut expected = done
                .map(|change| &change.after)
                .into_iter()
                .chain(undone.map(|change| &change.before));
            if expected.any(|value| locked.contains(key) || config[key] != *value) {
                self.done.retain(|change| change.key != key);
                self.undone.retain(|change| change.key != key);
            }
        }
    }

    pub(super) fn undo_name(&self) -> Option<&'static str> {
        self.done.last().map(|change| change.name)
    }

    pub(super) fn redo_name(&self) -> Option<&'static str> {
        self.undone.last().map(|change| change.name)
    }

    pub(super) fn undo(&mut self, config: &Config) -> Option<Config> {
        let change = self.done.pop()?;
        let restored = with(config, change.key, &change.before);
        self.undone.push(change);
        self.dragging = false;
        restored
    }

    pub(super) fn redo(&mut self, config: &Config) -> Option<Config> {
        let change = self.undone.pop()?;
        let restored = with(config, change.key, &change.after);
        self.done.push(change);
        self.dragging = false;
        restored
    }
}

fn with(config: &Config, key: &str, value: &Value) -> Option<Config> {
    let Ok(Value::Object(mut values)) = serde_json::to_value(config) else {
        return None;
    };
    values.insert(key.to_owned(), value.clone());
    Config::from_object(values).ok()
}
