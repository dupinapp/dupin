use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};

use dupin_core::{Action, CommandId, ExtensionRequest, Item, Session, session::Results};
use dupin_extension_bridge::Generation;
use rune::Tx;

use super::Ui;
use crate::features::{
    apps::APPS,
    clipboard::CLIPBOARD,
    files::{BROWSE, CONTENTS, FILES},
    recent::{FOLDERS, RECENT},
};

const LIMIT: usize = 64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Operation {
    Add,
    Remove,
    Clear,
    Copy,
    Paths,
    Markdown,
}

#[derive(Debug, Eq, PartialEq)]
enum Target {
    File(PathBuf),
    Clip(Generation, String),
    Text(CommandId, Option<Generation>, String),
}

impl Target {
    fn accepts(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::File(_), Self::File(_)) => true,
            (Self::Clip(a, _), Self::Clip(b, _)) => a == b,
            (Self::Text(a, ga, _), Self::Text(b, gb, _)) => a == b && ga == gb,
            _ => false,
        }
    }
}

#[derive(Default)]
pub(super) struct Collection {
    rows: Vec<Target>,
    merge: Weak<()>,
}

impl Collection {
    pub(super) fn clear(&mut self) {
        self.rows.clear();
    }

    pub(super) fn discard_stale(&mut self, origin: &CommandId, current: Option<Generation>) {
        let stale = match self.rows.first() {
            Some(Target::Clip(held, _)) => origin.as_str() == CLIPBOARD && current != Some(*held),
            Some(Target::Text(command, held, _)) => command == origin && current != *held,
            _ => false,
        };
        if stale {
            self.clear();
        }
    }

    pub(super) fn reconcile(&mut self, session: &Session) {
        let command = session.command_id().as_str();
        match self.rows.first() {
            Some(Target::Clip(..)) if command != CLIPBOARD => self.clear(),
            Some(Target::File(_))
                if !matches!(command, APPS | FILES | CONTENTS | BROWSE | RECENT | FOLDERS) =>
            {
                self.clear()
            }
            Some(Target::Text(..)) => {
                let current = (0..session.items().len())
                    .map(|index| session.result_key(index))
                    .collect::<std::collections::HashSet<_>>();
                if self
                    .rows
                    .iter()
                    .any(|target| matches!(target, Target::Text(_, _, key) if !current.contains(key)))
                {
                    self.clear();
                }
            }
            _ => {}
        }
    }

    fn toggle(&mut self, target: Target) -> bool {
        if let Some(index) = self.rows.iter().position(|value| *value == target) {
            self.rows.remove(index);
        } else if self.rows.len() < LIMIT && self.rows.first().is_none_or(|first| first.accepts(&target)) {
            self.rows.push(target);
        } else {
            return false;
        }
        true
    }
}

fn markdown_link(path: &Path) -> Option<String> {
    if !path.is_absolute() {
        return None;
    }
    let label = path.file_name().unwrap_or(path.as_os_str()).to_str()?;
    let mut link = String::from("[");
    for ch in label.chars() {
        if ch.is_ascii_punctuation() && !matches!(ch, '.' | '-') {
            link.push('\\');
        }
        link.push(if ch.is_control() { ' ' } else { ch });
    }
    link.push_str("](file://");
    for component in path.to_str()?.split('/').skip(1) {
        link.push('/');
        link.push_str(&dupin_plugin_protocol::web_search::percent_encode(component));
    }
    link.push(')');
    Some(link)
}

fn copy_action<'a>(item: &'a Item, id: &str) -> Option<&'a Action> {
    let action = item.item_action(id)?;
    if !action.is_listed() || action.condition().is_some() || action.confirmation().is_some() {
        return None;
    }
    item.action(id)
}

fn copy_text(item: &Item) -> Option<&str> {
    ["copy", "copy-text"]
        .into_iter()
        .find_map(|id| match copy_action(item, id)? {
            Action::Copy(text) => Some(text.as_str()),
            _ => None,
        })
}

fn clip_id(item: &Item) -> Option<&str> {
    let Action::Extension {
        extension,
        request: ExtensionRequest::Run {
            action,
            data: Some(data),
        },
    } = copy_action(item, item.primary.as_deref()?)?
    else {
        return None;
    };
    if extension != crate::clipboard::PACKAGE || action != "copy" || data.get("kind")? != "text" {
        return None;
    }
    data.get("id")?.as_str().filter(|id| !id.is_empty())
}

impl Ui {
    fn collection_target(&self, index: usize) -> Option<Target> {
        if matches!(self.session.results(), Results::Searching { replaced: false }) {
            return None;
        }
        let item = self.session.items().get(index)?;
        let origin = &self.session.origins()[index];
        match origin.as_str() {
            FILES | CONTENTS | BROWSE | RECENT | FOLDERS => {
                let Action::CopyFiles(paths) = copy_action(item, "copy")? else {
                    return None;
                };
                let [path] = paths.as_slice() else { return None };
                (path.is_absolute() && paths == &item.payload.paths).then(|| Target::File(path.clone()))
            }
            CLIPBOARD => {
                if self.session.command_id() != origin
                    || self.extensions.package(origin) != Some("bundled:clipboard-history")
                {
                    return None;
                }
                Some(Target::Clip(
                    self.extensions.result_generation(origin)?,
                    clip_id(item)?.to_owned(),
                ))
            }
            _ => {
                copy_text(item)?;
                let generation = if self.extensions.package(origin).is_some() {
                    Some(self.extensions.result_generation(origin)?)
                } else {
                    None
                };
                Some(Target::Text(
                    origin.clone(),
                    generation,
                    self.session.result_key(index),
                ))
            }
        }
    }

    pub(crate) fn collection_count(&self) -> usize {
        self.collection.rows.len()
    }

    pub(crate) fn collection_label(&self, index: usize) -> Option<String> {
        let rows = &self.collection.rows;
        rows.first()?;
        let target = self.collection_target(index)?;
        let position = rows.iter().position(|row| *row == target)?;
        Some(format!("✓ {} of {}", position + 1, rows.len()))
    }

    pub(super) fn collection_operations(&self, index: usize) -> Vec<(Operation, String)> {
        let mut actions = Vec::new();
        let rows = &self.collection.rows;
        let count = rows.len();
        if let Some(target) = self.collection_target(index) {
            if rows.contains(&target) {
                actions.push((Operation::Remove, "Remove from selection  ⌘B".into()));
            } else if count < LIMIT && rows.first().is_none_or(|first| first.accepts(&target)) {
                actions.push((Operation::Add, "Add to selection  ⌘B".into()));
            }
        }
        match rows.first() {
            Some(Target::File(_)) => {
                actions.push((Operation::Copy, format!("Copy selected files ({count})")));
                actions.push((Operation::Paths, format!("Copy selected paths ({count})")));
                actions.push((
                    Operation::Markdown,
                    format!("Copy selected files as Markdown links ({count})"),
                ));
            }
            Some(Target::Clip(..)) if count >= 2 && self.collection.merge.strong_count() == 0 => actions
                .push((
                    Operation::Copy,
                    format!("Merge selected clipboard text ({count})"),
                )),
            Some(Target::Text(..)) => {
                actions.push((Operation::Copy, format!("Copy selected text ({count})")))
            }
            _ => {}
        }
        if count > 0 {
            actions.push((Operation::Clear, format!("Clear selection ({count})")));
        }
        actions
    }

    pub(super) fn toggle_collection(&mut self, tx: &mut Tx) {
        let unanswered = matches!(self.session.results(), Results::Searching { replaced: false });
        if unanswered || self.session.selected_item().is_none() {
            return;
        }
        if let Some(target) = self.collection_target(self.session.selected()) {
            if !self.collection.toggle(target) {
                self.show_notice(
                    "Clear the selection before adding more items or changing sources.".into(),
                    tx,
                );
            }
        } else {
            self.show_notice("This result cannot be collected.".into(), tx);
        }
    }

    pub(super) fn collect(&mut self, op: Operation, tx: &mut Tx) {
        match op {
            Operation::Add | Operation::Remove => self.toggle_collection(tx),
            Operation::Clear => self.collection.clear(),
            Operation::Copy | Operation::Paths | Operation::Markdown => {
                if let Err(problem) = self.copy_collection(op, tx) {
                    self.show_notice(problem, tx);
                }
            }
        }
    }

    fn copy_collection(&mut self, op: Operation, tx: &mut Tx) -> Result<(), String> {
        let unavailable = || "The selection changed or is unavailable. Nothing was copied.".to_owned();
        let rows = &self.collection.rows;
        let mut paths = Vec::new();
        let mut texts = Vec::new();
        let mut ids = Vec::new();
        for target in rows {
            match target {
                Target::File(path) => {
                    if op != Operation::Copy {
                        Self::check_file(path)?;
                    }
                    if op == Operation::Markdown {
                        let link = markdown_link(path).ok_or_else(unavailable)?;
                        texts.push(Cow::Owned(link));
                    } else if op == Operation::Paths {
                        let path = path.to_str().ok_or_else(unavailable)?;
                        if path.contains(['\n', '\r']) {
                            return Err(
                                "A file name has a line break. Use Copy selected files instead.".into()
                            );
                        }
                        texts.push(Cow::Borrowed(path));
                    } else {
                        paths.push(path.clone());
                    }
                }
                Target::Clip(_, id) => ids.push(id),
                Target::Text(_, _, key) => {
                    let Some(text) = self.session.items().iter().enumerate().find_map(|(i, item)| {
                        (self.session.result_key(i) == *key
                            && self.collection_target(i).as_ref() == Some(target))
                        .then(|| copy_text(item))
                        .flatten()
                    }) else {
                        return Err(unavailable());
                    };
                    texts.push(Cow::Borrowed(text));
                }
            }
        }
        if let Some(Target::Clip(generation, _)) = rows.first() {
            let origin = self.session.command_id();
            if ids.len() < 2
                || origin.as_str() != CLIPBOARD
                || self.extensions.package(origin) != Some("bundled:clipboard-history")
                || self.extensions.result_generation(origin) != Some(*generation)
            {
                return Err(unavailable());
            }
            let running = Arc::new(());
            let merge = Arc::downgrade(&running);
            let started = self.run_selected_extension_action(
                crate::clipboard::PACKAGE.into(),
                "merge".into(),
                serde_json::json!({"ids": ids}),
                *generation,
                running,
            );
            if !started {
                return Err(unavailable());
            }
            self.collection.merge = merge;
            return Ok(());
        }
        if !paths.is_empty() {
            Self::try_copy_files(&paths)?;
        } else if !texts.is_empty() {
            let bytes = texts.iter().map(|value| value.len()).sum::<usize>() + texts.len() - 1;
            if bytes > dupin_host_services::clipboard::MAX_TEXT_BYTES {
                return Err("The combined text exceeds 1 MiB. Nothing was copied.".into());
            }
            tx.copy(texts.join("\n"));
        } else {
            return Err(unavailable());
        }
        self.dismiss(tx);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dupin_core::ItemAction;
    use dupin_extension_bridge::{Broker, PackageId, Revision};

    #[test]
    fn markdown_links_preserve_file_boundaries_and_escape_the_label() {
        assert_eq!(
            markdown_link(Path::new("/a folder/本] (#1).md")).as_deref(),
            Some(r"[本\] \(\#1\).md](file:///a%20folder/%E6%9C%AC%5D%20%28%231%29.md)")
        );
        assert_eq!(markdown_link(Path::new("relative")), None);
    }

    #[test]
    fn toggles_preserve_pick_order_and_never_mix_sources() {
        let mut rows = Collection::default();
        let file = |n: usize| Target::File(format!("/fixture/{n}").into());
        let text = |origin| Target::Text(CommandId::new(origin).unwrap(), None, "row".into());
        for n in 0..LIMIT {
            assert!(rows.toggle(file(n)));
        }
        assert!(!rows.toggle(file(LIMIT)));
        assert!(rows.toggle(file(0)));
        assert!(!rows.toggle(text("sample.one")));
        assert!(rows.toggle(file(0)));
        assert_eq!(rows.rows.first(), Some(&file(1)));
        assert_eq!(rows.rows.last(), Some(&file(0)));
        rows.clear();
        assert!(rows.toggle(text("sample.one")));
        assert!(!rows.toggle(text("sample.two")));
    }

    #[test]
    fn a_selection_from_before_access_changed_is_dropped() {
        let mut broker = Broker::new(Default::default(), Default::default());
        let id = PackageId::new("sample").unwrap();
        let mut install = |revision: &str| {
            broker.install(id.clone(), Revision::new(revision).unwrap(), Default::default());
            broker.generation(&id).unwrap()
        };
        let (before, now) = (install("sha256:one"), install("sha256:two"));
        let clipboard = CommandId::new(CLIPBOARD).unwrap();
        let mut rows = Collection::default();
        assert!(rows.toggle(Target::Clip(before, "record".into())));
        rows.discard_stale(&clipboard, Some(before));
        assert_eq!(rows.rows.len(), 1);
        rows.discard_stale(&clipboard, Some(now));
        assert!(rows.rows.is_empty());
    }

    #[test]
    fn clipboard_requires_an_explicit_text_record_from_the_bundled_copy_action() {
        let mut item = Item::path("/fixture".into(), "Misleading title".into(), vec![]);
        item.primary = Some("action-0".into());
        let row = |extension: &str, kind: &str| {
            ItemAction::new(
                "action-0",
                "Copy",
                Action::Extension {
                    extension: extension.into(),
                    request: ExtensionRequest::Run {
                        action: "copy".into(),
                        data: Some(serde_json::json!({"kind":kind,"id":"record"})),
                    },
                },
            )
        };
        item.actions = vec![row("other", "text")];
        assert_eq!(clip_id(&item), None);
        item.actions = vec![row(crate::clipboard::PACKAGE, "image")];
        assert_eq!(clip_id(&item), None);
        item.actions = vec![row(crate::clipboard::PACKAGE, "text")];
        assert_eq!(clip_id(&item), Some("record"));
        item.actions = vec![row(crate::clipboard::PACKAGE, "text").confirm("Confirm", "Copy")];
        assert_eq!(clip_id(&item), None);
        assert_eq!(copy_text(&item), None);
    }
}
