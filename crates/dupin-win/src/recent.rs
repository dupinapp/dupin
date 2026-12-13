use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use dupin_core::kind::Kinds;
use dupin_core::{Item, Provider, ProviderError, Request, session::RecentHistory};

use crate::AppsProvider;

pub struct RecentProvider {
    apps: Arc<AppsProvider>,
    history: RecentHistory,
    kinds: Kinds,
}

impl RecentProvider {
    pub fn new(apps: Arc<AppsProvider>, history: RecentHistory, kinds: Kinds) -> Self {
        Self { apps, history, kinds }
    }
}

impl Provider for RecentProvider {
    fn search(&self, request: &Request, emit: &mut dyn FnMut(Vec<Item>)) -> Result<(), ProviderError> {
        if !request.query.trim().is_empty() || request.limit == 0 || request.is_cancelled() {
            return Ok(());
        }
        let pinned: Vec<String> = self
            .apps
            .pinned()
            .into_iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        let ranked = self.history.ranked_ids();
        let ids: Vec<_> = pinned
            .iter()
            .cloned()
            .chain(ranked.into_iter().filter(|id| !pinned.contains(id)))
            .collect();
        let apps = self.apps.catalog_items();
        let items = collect_items(&self.kinds, &ids, &apps, request.limit, || request.is_cancelled());
        if !items.is_empty() && !request.is_cancelled() {
            emit(items);
        }
        Ok(())
    }
}

fn collect_items(
    kinds: &Kinds,
    ids: &[String],
    apps: &HashMap<PathBuf, Item>,
    limit: usize,
    cancelled: impl Fn() -> bool,
) -> Vec<Item> {
    ids.iter()
        .take_while(|_| !cancelled())
        .filter_map(|id| {
            let path = Path::new(id);
            if !path.is_absolute() || !path.exists() {
                return None;
            }
            if let Some(item) = apps.get(path) {
                return Some(item.clone());
            }
            let title = path.file_name()?.to_string_lossy().into_owned();
            Some(crate::kinds::file(kinds, path.to_owned(), title, Vec::new()))
        })
        .take(limit)
        .collect()
}
