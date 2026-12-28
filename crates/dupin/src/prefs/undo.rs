use std::time::{Duration, Instant};

use dupin_core::Config;
use serde_json::Value;

use crate::settings::LockedKeys;

const LIMIT: usize = 20;
const PAUSE: Duration = Duration::from_secs(1);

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

#[derive(Clone, Copy)]
pub(super) struct Slide {
    pub(super) slider: &'static str,
    pub(super) done: bool,
    pub(super) at: Instant,
}

struct Run {
    slider: &'static str,
    pointer: bool,
    at: Instant,
    redo: Option<Vec<Change>>,
}

impl Run {
    fn takes(&self, slide: Slide) -> bool {
        self.slider == slide.slider
            && (self.pointer || slide.done && slide.at.duration_since(self.at) < PAUSE)
    }
}

#[derive(Default)]
pub(super) struct History {
    done: Vec<Change>,
    undone: Vec<Change>,
    run: Option<Run>,
}

impl History {
    pub(super) fn record(
        &mut self,
        before: &Config,
        after: &Config,
        locked: &LockedKeys,
        slide: Option<Slide>,
    ) {
        self.forget_stale(before, locked);
        let previous = self.run.take();
        let (Ok(Value::Object(old)), Ok(Value::Object(new))) =
            (serde_json::to_value(before), serde_json::to_value(after))
        else {
            return;
        };
        let barrier = old.keys().chain(new.keys()).any(|changed| {
            old.get(changed) != new.get(changed) && !UNDOABLE.iter().any(|(key, _)| key == changed)
        });
        if barrier {
            *self = Self::default();
            return;
        }
        let mut run = slide.map(|slide| match previous.filter(|run| run.takes(slide)) {
            Some(run) => Run { at: slide.at, ..run },
            None => Run {
                slider: slide.slider,
                pointer: !slide.done,
                at: slide.at,
                redo: None,
            },
        });
        for (key, name) in UNDOABLE {
            let (Some(from), Some(to)) = (old.get(key), new.get(key)) else {
                continue;
            };
            if from == to {
                continue;
            }
            let extends = run.as_ref().is_some_and(|run| run.redo.is_some());
            match self.done.last_mut() {
                Some(last) if extends && last.key == key => last.after = to.clone(),
                _ => {
                    self.done.push(Change {
                        key,
                        name,
                        before: from.clone(),
                        after: to.clone(),
                    });
                    let redo = std::mem::take(&mut self.undone);
                    if let Some(run) = &mut run {
                        run.redo = Some(redo);
                    }
                }
            }
        }
        if let (Some(slide), Some(run)) = (slide, run) {
            let released = run.pointer && slide.done;
            let back_at_start = self
                .done
                .last()
                .is_some_and(|change| change.before == change.after);
            if back_at_start && (released || !run.pointer) {
                self.done.pop();
                self.undone = run.redo.unwrap_or_default();
                self.forget_stale(after, locked);
            } else if !released {
                self.run = Some(run);
            }
        }
        self.done.drain(..self.done.len().saturating_sub(LIMIT));
    }

    pub(super) fn forget_stale(&mut self, config: &Config, locked: &LockedKeys) {
        let Ok(config) = serde_json::to_value(config) else {
            *self = Self::default();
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
        self.run = None;
        let change = self.done.pop()?;
        let restored = with(config, change.key, &change.before);
        self.undone.push(change);
        restored
    }

    pub(super) fn redo(&mut self, config: &Config) -> Option<Config> {
        self.run = None;
        let change = self.undone.pop()?;
        let restored = with(config, change.key, &change.after);
        self.done.push(change);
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
