use std::path::{Path, PathBuf};
use std::sync::Arc;

use dupin_core::kind::Kinds;
use dupin_core::{Item, Provider, ProviderError, Request, session::RecentHistory};
use unicode_normalization::UnicodeNormalization;

use crate::AppsProvider;

pub struct RecentFolders {
    pub history: RecentHistory,
    pub kinds: Kinds,
}

impl Provider for RecentFolders {
    fn search(&self, request: &Request, emit: &mut dyn FnMut(Vec<Item>)) -> Result<(), ProviderError> {
        if request.limit == 0 || request.is_cancelled() {
            return Ok(());
        }
        let query = folded(request.query.trim());
        let items: Vec<_> = self
            .history
            .ranked_ids()
            .iter()
            .take_while(|_| !request.is_cancelled())
            .filter_map(|id| recent_folder(&self.kinds, Path::new(id), &query))
            .take(request.limit)
            .collect();
        if !items.is_empty() && !request.is_cancelled() {
            emit(items);
        }
        Ok(())
    }
}

fn folded(text: &str) -> String {
    text.nfc().collect::<String>().to_lowercase()
}

fn recent_folder(kinds: &Kinds, path: &Path, query: &str) -> Option<Item> {
    let title = path.file_name()?.to_string_lossy();
    if !path.is_absolute()
        || !folded(&title).contains(query)
        || path.extension().is_some_and(|extension| extension == "app")
        || !path.is_dir()
        || crate::folder::is_package(path)
    {
        return None;
    }
    Some(kinds.file(path.to_owned(), title.into_owned(), Vec::new(), true))
}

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
        let ids = pinned_first(self.apps.pinned(), self.history.ranked_ids());
        if ids.is_empty() {
            return Ok(());
        }
        let items = collect_items(&self.kinds, &ids, self.apps.app_lookup(), request.limit, || {
            request.is_cancelled()
        });
        if !items.is_empty() && !request.is_cancelled() {
            emit(items);
        }
        Ok(())
    }
}

fn pinned_first(pinned: Vec<PathBuf>, ranked: Vec<String>) -> Vec<String> {
    let pinned: Vec<String> = pinned
        .into_iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect();
    let rest: Vec<String> = ranked.into_iter().filter(|id| !pinned.contains(id)).collect();
    pinned.into_iter().chain(rest).collect()
}

fn collect_items(
    kinds: &Kinds,
    ids: &[String],
    app_item: impl Fn(&Path) -> Option<Item>,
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
            if let Some(item) = app_item(path) {
                return Some(item);
            }
            if path.is_dir() && path.extension().is_some_and(|extension| extension == "app") {
                let title = path.file_stem()?.to_string_lossy().into_owned();
                return Some(Item {
                    icon: Some(dupin_core::Icon::File(path.to_owned())),
                    ..kinds.app(path.to_owned(), title, Vec::new())
                });
            }
            let title = path.file_name()?.to_string_lossy().into_owned();
            Some(crate::kinds::file(kinds, path.to_owned(), title, Vec::new()))
        })
        .take(limit)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_paths_do_not_consume_the_limit_and_app_metadata_is_reused() {
        let root = std::env::temp_dir().join(format!("dupin-recent-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let app = root.join("Example.app");
        let file = root.join("report.txt");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(&file, "fixture").unwrap();
        let rows = crate::kinds::Rows::native();
        let kinds = rows.kinds.clone();
        assert!(recent_folder(&kinds, &root, "dupin").is_some());
        assert!(recent_folder(&kinds, &root, "other").is_none());
        assert!(recent_folder(&kinds, &app, "").is_none());
        assert!(recent_folder(&kinds, &file, "").is_none());
        let voiced = root.join("ケ\u{3099}ーム");
        std::fs::create_dir_all(&voiced).unwrap();
        assert!(recent_folder(&kinds, &voiced, &folded("ゲー")).is_some());
        let apps = AppsProvider::fixed([(app.clone(), "Display name".into(), Vec::new())], rows);
        let expected = Item {
            icon: Some(dupin_core::Icon::File(app.clone())),
            ..kinds.app(app.clone(), "Display name".into(), Vec::new())
        };
        let ids = [root.join("missing"), app, file.clone()].map(|p| p.to_string_lossy().into_owned());
        let items = collect_items(&kinds, &ids, apps.app_lookup(), 2, || false);
        assert_eq!(items[0], expected);
        assert_eq!(items[1].id, file.to_string_lossy());
        assert_eq!(
            items[1],
            crate::kinds::file(&kinds, file, "report.txt".into(), Vec::new())
        );
        assert_eq!(
            collect_items(&kinds, &ids, apps.app_lookup(), 1, || false).len(),
            1
        );
        assert!(collect_items(&kinds, &ids, apps.app_lookup(), 2, || true).is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn an_app_outside_the_apps_index_is_still_an_app_row() {
        let root = std::env::temp_dir().join(format!("dupin-recent-stray-{}", std::process::id()));
        let app = root.join("Downloaded.app");
        std::fs::create_dir_all(&app).unwrap();
        let kinds = crate::kinds::native();
        let ids = [app.to_string_lossy().into_owned()];
        let items = collect_items(&kinds, &ids, |_| None, 1, || false);
        assert_eq!(items[0].display_title(), "Downloaded");
        assert!(items[0].item_action("unpin").is_some(), "{:?}", items[0].actions);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn pinned_apps_lead_in_pin_order_and_are_not_repeated_from_history() {
        let ids = pinned_first(
            vec![PathBuf::from("/A/Notes.app"), PathBuf::from("/A/Safari.app")],
            ["/A/Mail.app", "/A/Safari.app", "/f/report.txt"]
                .map(String::from)
                .to_vec(),
        );
        assert_eq!(
            ids,
            ["/A/Notes.app", "/A/Safari.app", "/A/Mail.app", "/f/report.txt"]
        );
    }
}
