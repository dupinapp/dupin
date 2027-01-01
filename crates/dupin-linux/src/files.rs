use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::fs;
use std::path::PathBuf;

use dupin_core::{Action, Item, ItemAction, Provider, ProviderError, Request, fuzzy};

use crate::search::row;

pub struct Files;

impl Provider for Files {
    fn search(&self, request: &Request, emit: &mut dyn FnMut(Vec<Item>)) -> Result<(), ProviderError> {
        let folder = request
            .folder
            .clone()
            .or_else(std::env::home_dir)
            .filter(|path| path.is_absolute())
            .ok_or(ProviderError)?;
        search_in(folder, request, emit)
    }
}

fn search_in(root: PathBuf, request: &Request, emit: &mut dyn FnMut(Vec<Item>)) -> Result<(), ProviderError> {
    let query = request.query.trim();
    let recursive = request.folder.is_none() && !query.is_empty();
    let mut pending = VecDeque::from([root.clone()]);
    let mut best = BinaryHeap::new();
    while let Some(folder) = pending.pop_front() {
        if request.is_cancelled() {
            return Ok(());
        }
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(_) if folder == root => return Err(ProviderError),
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            if request.is_cancelled() {
                return Ok(());
            }
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            if name.starts_with('.') && !query.starts_with('.') {
                continue;
            }
            let Ok(kind) = entry.file_type() else { continue };
            if recursive
                && kind.is_dir()
                && !name.starts_with('.')
                && !matches!(name.as_str(), "node_modules" | "target" | "Library")
            {
                pending.push_back(entry.path());
            }
            let (score, matched) = if query.is_empty() {
                (0, Vec::new())
            } else if let Some(found) = fuzzy::score(query, &name) {
                (found.score, found.positions)
            } else {
                continue;
            };
            let directory = kind.is_dir() || (kind.is_symlink() && entry.path().is_dir());
            best.push((Reverse(score), !directory, name, folder.clone(), matched));
            if best.len() > request.limit {
                best.pop();
            }
        }
    }
    let items = best
        .into_sorted_vec()
        .into_iter()
        .map(|(_, file, name, folder, matched)| {
            let path = folder.join(&name);
            let title = if file { name } else { format!("{name}/") };
            let mut item = row(
                path.display().to_string(),
                title,
                "Open",
                Action::Open(path.clone()),
            );
            item.matched = matched;
            if recursive && let dupin_core::View::Text { subtitle, .. } = &mut item.view {
                *subtitle = dupin_core::item::tilde(&folder.to_string_lossy());
            }
            if !file {
                item.actions
                    .push(ItemAction::new("browse", "Browse", Action::Browse(path)));
            }
            item.actions.push(ItemAction::new(
                "parent",
                "Open Containing Folder",
                Action::Open(folder.clone()),
            ));
            item.alternate = Some("parent".into());
            item
        })
        .collect();
    emit(items);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_search_descends_but_folder_filter_stays_local() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let mut query = Request::detached("panel.rs", 10);
        let mut matches = Vec::new();
        search_in(root.clone(), &query, &mut |items| matches = items).unwrap();
        let panel = &matches[0];
        assert_eq!(
            panel.action("default"),
            Some(&Action::Open(root.join("src/panel.rs")))
        );
        assert_eq!(panel.action("parent"), Some(&Action::Open(root.join("src"))));
        query.folder = Some(root.clone());
        search_in(root, &query, &mut |items| matches = items).unwrap();
        assert!(matches.is_empty());
    }
}
