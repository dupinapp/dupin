//! Clipboard history's lifetime and dedicated encrypted storage routing.

use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use dupin_core::config;
use dupin_extension_bridge::{Bridge, Origin, PackageId};

/// The bundled extension that keeps and lists the history.
pub(crate) const PACKAGE: &str = "clipboard-history";

pub struct Clipboard {
    /// What the clipboard service reads for every copy: the apps whose copies are never read
    /// and the largest text and image kept, which every extension follows too.
    settings: Arc<RwLock<config::Clipboard>>,
    enabled: bool,
}

impl Clipboard {
    pub fn new(config: &config::Clipboard) -> Self {
        Self {
            settings: Arc::new(RwLock::new(config.clone())),
            enabled: config.enabled,
        }
    }

    pub fn settings(&self) -> Arc<RwLock<config::Clipboard>> {
        self.settings.clone()
    }

    /// Deletes what the history stored while it is off, however that came about: turned off in
    /// the config file while Dupin was quit, or a deletion that quitting cut short. Nothing runs
    /// for the history yet, so this waits for nothing.
    pub fn start(&self, bridge: &Bridge) {
        if !self.enabled
            && !self
                .settings
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .keep_history_when_disabled
        {
            delete(bridge);
        }
    }

    /// Follows `config`, and deletes what the history stored when it was turned off. Returns
    /// whether the history was turned on or off.
    pub fn apply(&mut self, config: &config::Clipboard, bridge: &Bridge) -> bool {
        let was_keeping = {
            let mut settings = self
                .settings
                .write()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let previous = settings.keep_history_when_disabled;
            *settings = config.clone();
            previous
        };
        let toggled = self.enabled != config.enabled;
        self.enabled = config.enabled;
        if (toggled || was_keeping) && !config.enabled && !config.keep_history_when_disabled {
            forget(bridge);
        }
        toggled
    }
}

/// Deletes what the history stored off the panel's thread, since deleting waits for the
/// history's requests already running.
fn forget(bridge: &Bridge) {
    let bridge = bridge.clone();
    std::thread::spawn(move || delete(&bridge));
}

const FOLDER: &str = "Dupin Clipboard History";

pub(crate) fn storage_path(folder: Option<&Path>) -> Option<PathBuf> {
    folder
        .map(|p| p.join(FOLDER))
        .or_else(crate::extensions::access::storage_path)
}

fn history_packages() -> [(PackageId, Origin); 2] {
    [
        (
            PackageId::new(format!("bundled:{PACKAGE}")).expect("bundled ID"),
            Origin::Bundled,
        ),
        (PackageId::new(PACKAGE).expect("user ID"), Origin::User),
    ]
}

fn history_namespaces() -> [String; 2] {
    history_packages().map(|(id, origin)| dupin_extension_bridge::storage::namespace(&id, origin))
}

fn delete(bridge: &Bridge) {
    for (id, origin) in history_packages() {
        if let Err(error) = bridge.delete_data(&id, origin) {
            crate::log::warn(&format!("couldn't delete the stored clipboard history: {error}"));
        }
    }
}

/// Only clipboard history's two namespaces can use the selected folder.
pub(crate) struct RoutedStorage {
    pub shared: Arc<dupin_extension_bridge::PackageStorage>,
    pub history: Box<dyn dupin_extension_bridge::services::Storage>,
    namespaces: [String; 2],
    folder: PathBuf,
}

impl RoutedStorage {
    pub fn new(
        shared: Arc<dupin_extension_bridge::PackageStorage>,
        history: Box<dyn dupin_extension_bridge::services::Storage>,
        folder: PathBuf,
    ) -> Self {
        Self {
            shared,
            history,
            namespaces: history_namespaces(),
            folder,
        }
    }

    fn custom(&self, namespace: &str) -> bool {
        self.namespaces.iter().any(|item| item == namespace)
    }
    fn ensure_folder(&self, namespace: &str) -> Result<(), dupin_extension_bridge::services::Failure> {
        let root = self.folder.join(FOLDER);
        let redirects = |path: &Path| match path.symlink_metadata() {
            Ok(meta) => !meta.is_dir() || meta.is_symlink(),
            Err(error) => error.kind() != std::io::ErrorKind::NotFound,
        };
        if self.folder.is_dir() && !redirects(&root) && !redirects(&root.join(namespace)) {
            return Ok(());
        }
        Err(dupin_extension_bridge::services::Failure::new(
            "unavailable",
            "The clipboard storage folder is unavailable.",
        ))
    }
}

impl dupin_extension_bridge::services::Storage for RoutedStorage {
    fn open(
        &self,
        namespace: &str,
        limits: dupin_storage::Limits,
        synced: Option<&str>,
    ) -> Result<Arc<dupin_extension_bridge::storage::Namespace>, dupin_extension_bridge::services::Failure>
    {
        if self.custom(namespace) {
            self.ensure_folder(namespace)?;
            self.history.open(namespace, limits, None)
        } else {
            self.shared.open(namespace, limits, synced)
        }
    }

    fn synced_name(&self, package: &PackageId) -> Option<String> {
        if history_packages().iter().any(|(id, _)| id == package) {
            None
        } else {
            self.shared.synced_name(package)
        }
    }

    fn discard(&self, namespace: &str) -> Result<(), dupin_extension_bridge::services::Failure> {
        if self.custom(namespace) {
            self.ensure_folder(namespace)?;
            self.history.discard(namespace)
        } else {
            self.shared.discard(namespace)
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct FixtureEntry {
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    files: Vec<std::path::PathBuf>,
    /// A PNG, relative to the fixture, stored beside the entry as a copied image is.
    #[serde(default)]
    image: Option<std::path::PathBuf>,
    /// The app it was copied from.
    #[serde(default)]
    source: Option<String>,
    /// Seconds before the render.
    age: u64,
}

/// The bundled clipboard history's records, as its package stores them, from
/// `DUPIN_HEADLESS_CLIPBOARD`, a JSON list of entries, oldest first.
fn fixture_records(now_ms: u64) -> Vec<dupin_storage::NewRecord> {
    let Some(path) = std::env::var_os("DUPIN_HEADLESS_CLIPBOARD") else {
        return Vec::new();
    };
    let folder = std::path::Path::new(&path)
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_default();
    let entries: Vec<FixtureEntry> = match std::fs::read_to_string(&path)
        .map_err(|error| error.to_string())
        .and_then(|source| serde_json::from_str(&source).map_err(|error| error.to_string()))
    {
        Ok(entries) => entries,
        Err(error) => {
            crate::log::warn(&format!("couldn't read the clipboard fixture: {error}"));
            return Vec::new();
        }
    };
    entries
        .into_iter()
        .filter_map(|entry| {
            let copied_at = now_ms.saturating_sub(entry.age * 1000);
            let mut blobs = Vec::new();
            let mut data = match (entry.text, entry.image) {
                (Some(text), _) => serde_json::json!({ "kind": "text", "text": text, "copiedAt": copied_at }),
                (None, Some(image)) => {
                    let png = std::fs::read(folder.join(&image))
                        .inspect_err(|error| {
                            crate::log::warn(&format!(
                                "couldn't read the clipboard fixture's {}: {error}",
                                image.display()
                            ));
                        })
                        .ok()?;
                    let (width, height) = png_size(&png)?;
                    let size = png.len();
                    blobs.push(png);
                    serde_json::json!({
                        "kind": "image", "width": width, "height": height, "size": size, "copiedAt": copied_at,
                    })
                }
                (None, None) => {
                    let files: Vec<_> = entry
                        .files
                        .iter()
                        .map(|path| {
                            serde_json::json!({
                                "path": path,
                                "name": path.file_name().map(|name| name.to_string_lossy()),
                                "folder": path.parent().map(|parent| dupin_core::item::tilde(&parent.to_string_lossy())),
                            })
                        })
                        .collect();
                    serde_json::json!({ "kind": "files", "files": files, "copiedAt": copied_at })
                }
            };
            if let Some(source) = entry.source {
                data["source"] = source.into();
            }
            Some(dupin_storage::NewRecord { data, blobs })
        })
        .collect()
}

/// The width and height a PNG's header states.
fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    let header = png.strip_prefix(b"\x89PNG\r\n\x1a\n")?.get(8..16)?;
    let (width, height) = header.split_at(4);
    Some((
        u32::from_be_bytes(width.try_into().ok()?),
        u32::from_be_bytes(height.try_into().ok()?),
    ))
}

/// Storage for a headless run: a scratch store, gone with the process, holding the clipboard
/// fixture in the bundled clipboard history's namespace, as copies it watched would have left.
pub fn headless_storage() -> Option<dupin_extension_bridge::PackageStorage> {
    dupin_storage::scratch_process();
    let root = tempfile::Builder::new()
        .prefix("dupin-headless-storage-")
        .tempdir()
        .ok()?
        .keep();
    let storage = dupin_storage::Storage::new(root, dupin_storage::MemoryKey::random());
    seed_fixture(&storage);
    Some(dupin_extension_bridge::PackageStorage::new(storage))
}

/// Puts the clipboard fixture into `storage`, in the bundled clipboard history's namespace, as
/// copies it watched would have left. Does nothing without `DUPIN_HEADLESS_CLIPBOARD`.
pub fn seed_fixture(storage: &dupin_storage::Storage) {
    let records = fixture_records(crate::extensions::Clock::launcher().now_ms());
    if records.is_empty() {
        return;
    }
    let Ok(package) = dupin_extension_bridge::PackageId::new(format!("bundled:{PACKAGE}")) else {
        return;
    };
    let namespace =
        dupin_extension_bridge::storage::namespace(&package, dupin_extension_bridge::Origin::Bundled);
    let store = match storage.open(&namespace, dupin_storage::Limits::default()) {
        Ok(store) => store,
        Err(error) => {
            crate::log::warn(&format!("couldn't seed the clipboard fixture: {error}"));
            return;
        }
    };
    for record in records {
        if let Err(error) = store.put(record) {
            crate::log::warn(&format!("couldn't seed the clipboard fixture: {error}"));
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dupin_extension_bridge::services::Storage as _;

    /// A bridge over storage in `root` that holds a record in the bundled history's namespace,
    /// and that namespace's folder.
    fn stored_history(root: &std::path::Path) -> (Bridge, std::path::PathBuf) {
        let package = PackageId::new(format!("bundled:{PACKAGE}")).unwrap();
        let namespace = dupin_extension_bridge::storage::namespace(&package, Origin::Bundled);
        let storage = dupin_storage::Storage::new(root, dupin_storage::MemoryKey::random());
        storage
            .open(&namespace, dupin_storage::Limits::default())
            .unwrap()
            .put(dupin_storage::NewRecord {
                data: serde_json::json!({ "kind": "text", "text": "secret", "copiedAt": 0 }),
                blobs: Vec::new(),
            })
            .unwrap();
        let bridge = Bridge::new(
            dupin_extension_bridge::Broker::new(Default::default(), Default::default()),
            None,
            dupin_extension_bridge::Services {
                storage: Box::new(dupin_extension_bridge::PackageStorage::new(storage)),
                ..dupin_extension_bridge::Services::none()
            },
        );
        (bridge, root.join(namespace))
    }

    #[test]
    fn the_chosen_folder_only_receives_clipboard_history_and_never_falls_back() {
        let shared = tempfile::tempdir().unwrap();
        let chosen = tempfile::tempdir().unwrap();
        let custom = storage_path(Some(chosen.path())).unwrap();
        let shared_storage = Arc::new(dupin_extension_bridge::PackageStorage::new(
            dupin_storage::Storage::new(shared.path(), dupin_storage::MemoryKey::random()),
        ));
        let history_storage = Box::new(dupin_extension_bridge::PackageStorage::new(
            dupin_storage::Storage::new(&custom, dupin_storage::MemoryKey::random()),
        ));
        let route = RoutedStorage::new(shared_storage.clone(), history_storage, chosen.path().to_owned());
        let limits = dupin_storage::Limits::default();
        let [bundled, ejected] = history_namespaces();
        shared_storage.open(&bundled, limits, None).unwrap();
        route.open(&bundled, limits, None).unwrap();
        route.open(&ejected, limits, None).unwrap();
        route.open("ext-other", limits, None).unwrap();
        assert!(custom.join(&bundled).exists() && custom.join(&ejected).exists());
        assert!(shared.path().join("ext-other").exists() && !custom.join("ext-other").exists());
        route.discard(&bundled).unwrap();
        assert!(!custom.join(&bundled).exists() && shared.path().join(&bundled).exists());
        std::os::unix::fs::symlink(shared.path().join(&bundled), custom.join(&bundled)).unwrap();
        assert!(route.open(&bundled, limits, None).is_err());
        assert!(route.discard(&bundled).is_err());
        assert!(shared.path().join(&bundled).exists());
    }

    #[test]
    fn choosing_keep_survives_disabling_and_restart_but_can_be_cleared() {
        let root = tempfile::tempdir().unwrap();
        let (bridge, namespace) = stored_history(root.path());
        let mut config = config::Clipboard::default();
        config.enabled = true;
        let mut clipboard = Clipboard::new(&config);
        config.enabled = false;
        config.keep_history_when_disabled = true;
        assert!(clipboard.apply(&config, &bridge));
        Clipboard::new(&config).start(&bridge);
        assert!(namespace.exists());
        config.keep_history_when_disabled = false;
        Clipboard::new(&config).start(&bridge);
        assert!(!namespace.exists());
    }

    #[test]
    fn a_history_that_starts_off_deletes_what_it_stored_before() {
        let root = tempfile::tempdir().unwrap();
        let (bridge, namespace) = stored_history(root.path());
        let mut config = config::Clipboard::default();
        config.enabled = true;
        Clipboard::new(&config).start(&bridge);
        assert!(namespace.exists(), "kept while on");

        config.enabled = false;
        Clipboard::new(&config).start(&bridge);
        assert!(!namespace.exists(), "deleted at start while off");
    }
}
