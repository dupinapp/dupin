use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use dupin_extension_bridge::{Bridge, ConsentState, Local, LocalStore, PackageId};
use dupin_storage::{Error, Limits, NewRecord, Storage, Store};
use serde_json::Value;

pub const NAMESPACE: &str = "extension-grants";
const NAME: &str = "Extension grants";

const LIMITS: Limits = Limits {
    max_age: None,
    max_entries: 10_000,
    max_total_bytes: 64 * 1024 * 1024,
    max_item_bytes: 1024 * 1024,
};

pub struct Grants {
    storage: Option<Arc<Storage>>,
    store: Option<Store>,
    reports: bool,
}

pub fn shared() -> &'static Mutex<Grants> {
    static GRANTS: OnceLock<Mutex<Grants>> = OnceLock::new();
    GRANTS.get_or_init(|| {
        let storage = if cfg!(test) || rune::tooling::is_headless() {
            None
        } else {
            crate::extensions::access::shared_storage()
        };
        Mutex::new(Grants {
            reports: true,
            ..Grants::new(storage)
        })
    })
}

pub struct Shared;

impl LocalStore for Shared {
    fn read(&mut self) -> Result<Vec<Value>, String> {
        shared().lock().unwrap_or_else(PoisonError::into_inner).read()
    }

    fn write(&mut self, changes: Vec<(PackageId, Option<Value>)>) -> Result<(), String> {
        shared()
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .write(changes)
    }
}

impl Grants {
    pub fn new(storage: Option<Arc<Storage>>) -> Self {
        Self {
            storage,
            store: None,
            reports: false,
        }
    }

    fn namespace(&mut self, create: bool) -> Result<Option<&Store>, Error> {
        if self.store.is_none() {
            let storage = self
                .storage
                .as_ref()
                .ok_or_else(|| Error::Key("extension grants need XDG_DATA_HOME or HOME".into()))?;
            let opened = storage.open_preserving(NAMESPACE, LIMITS, create);
            if self.reports {
                let problem = opened.as_ref().err().map(ToString::to_string);
                crate::stored::report(NAME, problem.as_deref());
            }

            self.store = opened?;
        }
        Ok(self.store.as_ref())
    }

    pub fn forget(&mut self, package: &PackageId) -> Result<(), Error> {
        let changes = self
            .local()?
            .changes_for_removal(package)
            .map_err(|error| Error::Unreadable(error.to_string()))?;
        self.apply(changes)
    }

    pub fn local(&mut self) -> Result<Local, Error> {
        let records = match self.namespace(false)? {
            Some(store) => records(store)?,
            None => Vec::new(),
        };
        Local::from_records(records).map_err(|error| Error::Unreadable(error.to_string()))
    }

    fn apply(&mut self, changes: Vec<(PackageId, Option<Value>)>) -> Result<(), Error> {
        if changes.is_empty() {
            return Ok(());
        }
        let store = self.namespace(true)?.ok_or(Error::NotFound)?;
        for (package, record) in changes {
            match record {
                Some(data) => store
                    .upsert_within_limits(
                        package.as_str(),
                        NewRecord {
                            data,
                            blobs: Vec::new(),
                        },
                    )
                    .map(drop),
                None => store.delete(&store.key_id(package.as_str())).map(drop),
            }?;
        }
        Ok(())
    }
}

impl LocalStore for Grants {
    fn read(&mut self) -> Result<Vec<Value>, String> {
        match self.namespace(false).map_err(|error| error.to_string())? {
            Some(store) => records(store).map_err(|error| error.to_string()),
            None => Ok(Vec::new()),
        }
    }

    fn write(&mut self, changes: Vec<(PackageId, Option<Value>)>) -> Result<(), String> {
        self.apply(changes).map_err(|error| error.to_string())
    }
}

pub fn answer(bridge: &Bridge, command: &crate::control::Command) -> Result<Value, String> {
    bridge.open_grants();
    match command {
        crate::control::Command::ExtensionGrantsForget { package } => {
            let id = PackageId::new(package.as_str())?;
            bridge
                .forget_grants(&id)
                .map(|()| Value::Null)
                .map_err(|error| error.to_string())
        }
        crate::control::Command::ExtensionGrantsList { packages } => {
            let mut granted = serde_json::Map::new();
            for package in packages {
                let id = PackageId::new(package.as_str())?;
                let scopes: Vec<_> = bridge
                    .scopes(&id)
                    .into_iter()
                    .filter(|entry| matches!(entry.state, ConsentState::Granted(_)))
                    .map(|entry| Value::from(entry.scope.key().to_string()))
                    .collect();
                granted.insert(package.clone(), scopes.into());
            }
            Ok(serde_json::json!({ "granted": granted }))
        }
        _ => Err("not a request about extension grants".into()),
    }
}

fn records(store: &Store) -> Result<Vec<Value>, Error> {
    let mut records = Vec::new();
    let mut before = None;
    loop {
        let page = store.list(before.as_ref(), 200)?;
        for record in page.records {
            match Local::record_package(&record.data) {
                Some(package) if store.key_id(package.as_str()) == record.id => records.push(record.data),
                _ => return Err(Error::Unreadable("grants saved under another package".into())),
            }
        }
        match page.next {
            Some(next) => before = Some(next),
            None => break,
        }
    }
    Ok(records)
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;
    use dupin_extension_bridge::{Capabilities, Revision, Services};
    use dupin_storage::{DataKey, MemoryKey};

    fn storage(root: &std::path::Path, key: &DataKey) -> Option<Arc<Storage>> {
        Some(Arc::new(Storage::new(root, MemoryKey::new(key.clone()))))
    }

    fn files(dir: &std::path::Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
        let mut found = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                found.extend(files(&path));
            } else {
                let bytes = std::fs::read(&path).unwrap();
                found.push((path, bytes));
            }
        }
        found.sort();
        found
    }

    const SECRET: &str = "/Users/x/Secret Folder";

    fn open_bridge(grants: Grants, allow: bool) -> (Bridge, PackageId) {
        let base = tempfile::tempdir().unwrap();
        let bridge = Bridge::open(
            &base.path().join("extension-grants.toml"),
            Box::new(grants),
            Services::none(),
        );
        bridge.open_grants();
        let notes = PackageId::new("notes").unwrap();
        let capabilities = Capabilities::parse(&serde_json::json!({
            "files": { "notes": { "kind": "directory", "access": ["read"] } }
        }))
        .unwrap();
        bridge.install(&notes, Revision::new("sha256:notes").unwrap(), capabilities);
        if allow {
            bridge.set_enabled(&notes, true).unwrap();
            let scope = bridge.scopes(&notes).remove(0).scope;
            bridge
                .allow(
                    &notes,
                    &Revision::new("sha256:notes").unwrap(),
                    &scope,
                    Some(SECRET.into()),
                )
                .unwrap();
        }
        (bridge, notes)
    }

    fn granted(bridge: &Bridge, id: &PackageId) -> bool {
        bridge
            .scopes(id)
            .iter()
            .any(|entry| matches!(entry.state, dupin_extension_bridge::ConsentState::Granted(_)))
    }

    #[test]
    fn grants_are_sealed_and_outlive_the_launcher() {
        let root = tempfile::tempdir().unwrap();
        let key = DataKey::generate().unwrap();
        let (bridge, notes) = open_bridge(Grants::new(storage(root.path(), &key)), false);
        assert!(
            !root.path().join(NAMESPACE).exists(),
            "nothing is opened, and no key read, before the first decision"
        );
        bridge.set_enabled(&notes, true).unwrap();
        let scope = bridge.scopes(&notes).remove(0).scope;
        bridge
            .allow(
                &notes,
                &Revision::new("sha256:notes").unwrap(),
                &scope,
                Some(SECRET.into()),
            )
            .unwrap();
        for (path, bytes) in files(root.path()) {
            let text = String::from_utf8_lossy(&bytes);
            for plain in [SECRET, "Secret Folder", "notes", "granted"] {
                assert!(
                    !text.contains(plain),
                    "{plain} is in {} in the clear",
                    path.display()
                );
            }
        }
        drop(bridge);

        let (reopened, notes) = open_bridge(Grants::new(storage(root.path(), &key)), false);
        assert!(granted(&reopened, &notes));
        assert!(reopened.is_enabled(&notes));
        assert!(reopened.problems().is_empty());

        reopened.forget_grants(&notes).unwrap();
        drop(reopened);
        let mut grants = Grants::new(storage(root.path(), &key));
        assert_eq!(
            grants.read().unwrap(),
            Vec::<Value>::new(),
            "no decisions, no record"
        );
    }

    #[test]
    fn removing_an_extension_offline_keeps_its_block_on_this_mac() {
        let root = tempfile::tempdir().unwrap();
        let key = DataKey::generate().unwrap();
        let grants = || Grants::new(storage(root.path(), &key));
        let (bridge, notes) = open_bridge(grants(), true);
        let revision = bridge.revision(&notes).unwrap();
        bridge.set_blocked(&notes, &revision, true).unwrap();
        assert!(!granted(&bridge, &notes));
        drop(bridge);
        grants().forget(&notes).unwrap();

        let (reopened, notes) = open_bridge(grants(), false);
        assert!(reopened.is_blocked(&notes));
        assert!(reopened.set_enabled(&notes, true).is_err());
        reopened.set_blocked(&notes, &revision, false).unwrap();
        assert!(reopened.is_turned_off(&notes));
        assert!(!granted(&reopened, &notes));
    }

    #[test]
    fn a_wrong_or_missing_key_fails_closed_and_writes_nothing() {
        let root = tempfile::tempdir().unwrap();
        let key = DataKey::generate().unwrap();
        drop(open_bridge(Grants::new(storage(root.path(), &key)), true));
        let before = files(root.path());

        let other = DataKey::generate().unwrap();
        let (wrong, notes) = open_bridge(Grants::new(storage(root.path(), &other)), false);
        assert!(!granted(&wrong, &notes), "nothing is granted");
        assert!(!wrong.is_enabled(&notes));
        assert!(!wrong.problems().is_empty());
        assert!(wrong.set_enabled(&notes, true).is_err());
        assert!(wrong.forget_grants(&notes).is_err());
        drop(wrong);
        assert!(Grants::new(storage(root.path(), &other)).local().is_err());

        let refusing = Some(Arc::new(Storage::new(root.path(), NoKey)));
        let (locked, notes) = open_bridge(Grants::new(refusing.clone()), false);
        assert!(locked.problems()[0].contains("the Keychain is locked"));
        assert!(locked.set_enabled(&notes, false).is_err());
        drop(locked);
        assert!(Grants::new(refusing.clone()).forget(&notes).is_err());

        assert_eq!(files(root.path()), before, "nothing written");
        let (kept, notes) = open_bridge(Grants::new(storage(root.path(), &key)), false);
        assert!(granted(&kept, &notes));
    }

    #[test]
    fn damaged_blocks_stop_a_pinned_base_grant_across_restarts() {
        let root = tempfile::tempdir().unwrap();
        let key = DataKey::generate().unwrap();
        let (bridge, notes) = open_bridge(Grants::new(storage(root.path(), &key)), true);
        let revision = Revision::new("sha256:notes").unwrap();
        bridge.set_blocked(&notes, &revision, true).unwrap();
        drop(bridge);
        let base = root.path().join("grants.toml");
        std::fs::write(
            &base,
            "version = 1\n[packages.notes]\nenabled = true\nrevision = \"sha256:notes\"\n",
        )
        .unwrap();
        let record = std::fs::read_dir(root.path().join(NAMESPACE).join("records"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let valid = std::fs::read(&record).unwrap();
        for offset in [valid.len() - 1, 0] {
            let mut damaged = valid.clone();
            damaged[offset] ^= 1;
            std::fs::write(&record, &damaged).unwrap();
            for _ in 0..2 {
                let bridge = Bridge::open(
                    &base,
                    Box::new(Grants::new(storage(root.path(), &key))),
                    Services::none(),
                );
                bridge.open_grants();
                bridge.install(&notes, revision.clone(), Capabilities::default());
                assert!(!bridge.is_enabled(&notes));
                assert!(!bridge.problems().is_empty());
                assert_eq!(std::fs::read(&record).unwrap(), damaged);
            }
        }
    }

    #[test]
    fn a_grant_saved_under_another_package_cannot_hide_a_denial() {
        let root = tempfile::tempdir().unwrap();
        let key = DataKey::generate().unwrap();
        let record = |package: &str| serde_json::json!({ "package": package, "enabled": true });
        let storage = storage(root.path(), &key).unwrap();
        {
            let namespace = storage.open(NAMESPACE, LIMITS).unwrap();
            namespace
                .upsert(
                    "notes",
                    NewRecord {
                        data: record("bundled:clipboard"),
                        blobs: Vec::new(),
                    },
                )
                .unwrap();
        }
        let mut moved = Grants::new(Some(storage));
        assert!(moved.read().is_err());
        assert!(moved.local().is_err());
    }

    #[test]
    fn a_second_owner_is_busy() {
        let root = tempfile::tempdir().unwrap();
        let key = DataKey::generate().unwrap();
        let mut owner = Grants::new(storage(root.path(), &key));
        owner
            .write(vec![(
                PackageId::new("notes").unwrap(),
                Some(serde_json::json!({ "package": "notes", "enabled": false })),
            )])
            .unwrap();
        let mut second = Grants::new(storage(root.path(), &key));
        assert_matches!(second.local(), Err(Error::Busy));
        assert_matches!(second.forget(&PackageId::new("notes").unwrap()), Err(Error::Busy));
        drop(owner);
        assert_eq!(
            second.local().unwrap(),
            Local::from_records(vec![serde_json::json!({ "package": "notes", "enabled": false })]).unwrap()
        );
    }

    #[test]
    fn a_decision_that_cannot_be_saved_changes_nothing() {
        let root = tempfile::tempdir().unwrap();
        let (bridge, notes) = open_bridge(
            Grants::new(Some(Arc::new(Storage::new(root.path(), NoKey)))),
            false,
        );
        assert!(
            bridge.problems().is_empty(),
            "nothing saved yet reads as no decisions"
        );
        assert!(bridge.set_enabled(&notes, false).is_err());
        assert!(!bridge.is_turned_off(&notes));
    }

    struct NoKey;

    impl dupin_storage::KeyProvider for NoKey {
        fn data_key(&self) -> Result<DataKey, Error> {
            Err(Error::Key("the Keychain is locked".into()))
        }
    }
}
