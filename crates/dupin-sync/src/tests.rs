use std::assert_matches;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use dupin_storage::{Clock, DeviceId, Limits, MemoryKey, NewRecord, Storage, Store};
use serde_json::json;

use crate::SharedKeyStore;
use crate::keys::MemoryKeys;
use crate::{
    DeviceInfo, Engine, Error, Folder, FolderOptions, Joined, KdfParams, KeyMode, Mode, Namespace,
    Passphrase, Report,
};

const DAY: Duration = Duration::from_hours(24);
const NAMESPACE: &str = "notes";

#[derive(Clone)]
struct FakeClock(Arc<AtomicU64>);

impl FakeClock {
    fn new() -> Self {
        Self(Arc::new(AtomicU64::new(1_800_000_000_000)))
    }

    fn advance(&self, by: Duration) {
        self.0.fetch_add(by.as_millis() as u64, Ordering::SeqCst);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_millis(self.0.load(Ordering::SeqCst))
    }
}

fn passphrase() -> Passphrase {
    Passphrase::chosen("correct horse battery staple").unwrap()
}

struct World {
    _dir: tempfile::TempDir,
    folder: PathBuf,
    clock: FakeClock,
}

struct Device {
    name: &'static str,
    keys: MemoryKeys,
    data: PathBuf,
    storage: Arc<Storage>,
    engine: Engine,
    store: Option<Store>,
    previous: Vec<dupin_storage::VaultKey>,
    shared: Option<Arc<dyn SharedKeyStore>>,
}

impl World {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("iCloud/Dupin");
        Self {
            folder,
            _dir: dir,
            clock: FakeClock::new(),
        }
    }

    fn data_dir(&self, name: &str) -> PathBuf {
        self._dir.path().join(name)
    }

    fn storage(&self, name: &str, key: MemoryKey) -> Arc<Storage> {
        Arc::new(Storage::new(self.data_dir(name).join("storage"), key).with_clock(self.clock.clone()))
    }

    fn open_folder(&self, name: &str) -> Folder {
        Folder::open(&self.folder, &self.data_dir(name), FolderOptions::default()).unwrap()
    }

    fn device(
        &self,
        name: &'static str,
        joined: impl FnOnce(&Folder, &Arc<Storage>, &MemoryKeys) -> Joined,
    ) -> Device {
        self.device_with(name, MemoryKey::random(), joined)
    }

    fn device_with(
        &self,
        name: &'static str,
        key: MemoryKey,
        joined: impl FnOnce(&Folder, &Arc<Storage>, &MemoryKeys) -> Joined,
    ) -> Device {
        let storage = self.storage(name, key);
        let folder = self.open_folder(name);
        let keys = MemoryKeys::default();
        let joined = joined(&folder, &storage, &keys);
        let store = storage
            .open_synced(NAMESPACE, Limits::default(), &joined.key)
            .unwrap();
        let engine = Engine::new(
            folder,
            storage.clone(),
            joined.key,
            joined.header,
            DeviceInfo {
                name: name.into(),
                platform: "macos".into(),
                version: "test".into(),
            },
            Arc::new(self.clock.clone()),
        )
        .unwrap();
        Device {
            name,
            keys,
            data: self.data_dir(name),
            storage,
            engine,
            store: Some(store),
            previous: Vec::new(),
            shared: None,
        }
    }

    fn first(&self, name: &'static str) -> Device {
        self.device(name, |folder, storage, keys| {
            crate::create(
                folder,
                storage.device_id().unwrap(),
                &passphrase(),
                KdfParams::FLOOR,
                keys,
                None,
            )
            .unwrap()
        })
    }

    fn joiner(&self, name: &'static str) -> Device {
        self.device(name, |folder, _, keys| {
            crate::join(folder, Some(&passphrase()), keys, None).unwrap()
        })
    }
}

impl Device {
    fn store(&self) -> &Store {
        self.store.as_ref().unwrap()
    }

    fn id(&self) -> DeviceId {
        self.storage.device_id().unwrap()
    }

    fn sync(&mut self) -> Report {
        let store = self.store.as_ref().unwrap();
        let namespace = Namespace {
            name: NAMESPACE,
            store,
            mode: Mode::Lww,
            fold: None,
        };
        self.engine.run(&[namespace], &[]).unwrap()
    }

    fn shared_store(&self) -> Option<&dyn SharedKeyStore> {
        self.shared.as_deref()
    }

    fn rotate(&mut self, world: &World, passphrase: &Passphrase) -> Result<(), Error> {
        let current = self.engine.vault().clone();
        let folder = world.open_folder(self.name);
        let joined = crate::rotate(
            &folder,
            self.id(),
            &current,
            passphrase,
            KdfParams::FLOOR,
            &self.keys,
            self.shared_store(),
        )?;
        self.move_to(world, folder, joined, current);
        Ok(())
    }

    fn adopt(&mut self, world: &World, passphrase: &Passphrase) -> Result<(), Error> {
        let current = self.engine.vault().clone();
        let folder = world.open_folder(self.name);
        let joined = crate::adopt(
            &folder,
            Some(passphrase),
            &current,
            &self.keys,
            self.shared_store(),
        )?;
        self.move_to(world, folder, joined, current);
        Ok(())
    }

    fn move_to(&mut self, world: &World, folder: Folder, joined: Joined, previous: dupin_storage::VaultKey) {
        self.store = None;
        self.storage.hold_vault_key(joined.key.clone());
        self.store = Some(
            self.storage
                .open_synced(NAMESPACE, Limits::default(), &joined.key)
                .unwrap(),
        );
        let mut engine = Engine::new(
            folder,
            self.storage.clone(),
            joined.key,
            joined.header,
            DeviceInfo {
                name: self.name.into(),
                platform: "macos".into(),
                version: "test".into(),
            },
            Arc::new(world.clock.clone()),
        )
        .unwrap();
        self.previous.push(previous);
        for held in &self.previous {
            engine.follow_rotation_from(held.clone());
        }
        self.engine = engine;
    }

    fn settle(&mut self, report: &Report) -> crate::Settlement {
        let pending: Vec<u32> = self.previous.iter().map(|key| key.epoch()).collect();
        let shared = self.shared.clone();
        let settlement =
            self.engine
                .settle_previous_epochs(&pending, &[NAMESPACE], report, &self.keys, shared.as_deref());
        self.previous
            .retain(|key| settlement.remaining.contains(&key.epoch()));
        settlement
    }

    fn finish_rotation(&mut self) {
        let settlement = self.settle(&Report::default());
        assert_eq!(settlement.remaining, Vec::<u32>::new(), "{settlement:?}");
    }

    fn leave(&mut self) -> Report {
        self.engine.run(&[], &[NAMESPACE]).unwrap()
    }

    fn set(&self, key: &str, value: &str) {
        self.store()
            .upsert(
                key,
                NewRecord {
                    data: json!(value),
                    blobs: Vec::new(),
                },
            )
            .unwrap();
    }

    fn get(&self, key: &str) -> Option<String> {
        let store = self.store();
        store
            .get(&store.key_id(key))
            .unwrap()
            .map(|record| record.data.as_str().unwrap().to_owned())
    }

    fn values(&self) -> Vec<String> {
        let mut values: Vec<String> = self
            .store()
            .list(None, 200)
            .unwrap()
            .records
            .into_iter()
            .map(|record| record.data.as_str().unwrap().to_owned())
            .collect();
        values.sort();
        values
    }

    fn ns_dir(&self, world: &World) -> PathBuf {
        world.folder.join("ns").join(self.store().namespace_id())
    }

    fn own_dir(&self, world: &World) -> PathBuf {
        self.ns_dir(world).join(self.id().to_string())
    }
}

fn files_under(path: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(path) else {
        return out;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        let meta = std::fs::symlink_metadata(&path).unwrap();
        if meta.is_dir() {
            out.extend(files_under(&path));
        } else {
            out.push(path);
        }
    }
    out
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|window| window == needle)
}

fn sync_all(devices: &mut [&mut Device]) {
    for _ in 0..2 {
        for device in devices.iter_mut() {
            device.sync();
        }
    }
}

#[test]
fn two_devices_converge_and_nothing_lands_in_the_clear() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    a.set("greeting", "hello from a");
    a.store()
        .put(NewRecord {
            data: json!("a picture"),
            blobs: vec![b"PIXELDATA-SECRET".to_vec()],
        })
        .unwrap();
    sync_all(&mut [&mut a, &mut b]);
    assert_eq!(b.get("greeting").as_deref(), Some("hello from a"));
    assert_eq!(b.values(), ["a picture", "hello from a"]);

    world.clock.advance(Duration::from_secs(1));
    b.set("greeting", "edited on b");
    sync_all(&mut [&mut a, &mut b]);
    assert_eq!(a.get("greeting").as_deref(), Some("edited on b"));
    assert_eq!(a.values(), b.values());

    let header = std::fs::read(world.folder.join("vault.dupin")).unwrap();
    for file in files_under(&world.folder) {
        let bytes = std::fs::read(&file).unwrap();
        for secret in [
            &b"hello from a"[..],
            b"edited on b",
            b"PIXELDATA-SECRET",
            b"greeting",
            NAMESPACE.as_bytes(),
            b"correct horse",
        ] {
            assert!(!contains(&bytes, secret), "{} holds {:?}", file.display(), secret);
        }
        if bytes != header {
            assert!(
                !contains(&bytes, b"\"vault\""),
                "only the vault header is plaintext JSON"
            );
        }
    }
    let ns = world.folder.join("ns");
    let namespaces: Vec<_> = std::fs::read_dir(&ns).unwrap().collect();
    assert_eq!(namespaces.len(), 1, "one folder per namespace, named by its ID");
}

#[test]
fn each_device_writes_only_its_own_directory() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    a.set("k1", "a");
    b.set("k2", "b");
    sync_all(&mut [&mut a, &mut b]);
    let mut dirs: Vec<String> = std::fs::read_dir(a.ns_dir(&world))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    dirs.sort();
    let mut expected = vec![a.id().to_string(), b.id().to_string(), "blobs".to_owned()];
    expected.sort();
    assert_eq!(dirs, expected);
    assert_eq!(files_under(&a.own_dir(&world)).len(), 1);
    assert_eq!(files_under(&b.own_dir(&world)).len(), 1);
    assert_eq!(a.values(), ["a", "b"]);

    world.clock.advance(Duration::from_secs(1));
    b.set("k1", "b took over");
    sync_all(&mut [&mut a, &mut b]);
    assert_eq!(files_under(&a.own_dir(&world)).len(), 0);
    assert_eq!(files_under(&b.own_dir(&world)).len(), 2);
    let devices: Vec<_> = std::fs::read_dir(world.folder.join("devices")).unwrap().collect();
    assert_eq!(devices.len(), 2);
}

#[test]
fn concurrent_edits_settle_on_the_later_one_everywhere() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    a.set("k", "a first");
    world.clock.advance(Duration::from_millis(10));
    b.set("k", "b later");
    sync_all(&mut [&mut a, &mut b]);
    assert_eq!(a.get("k").as_deref(), Some("b later"));
    assert_eq!(b.get("k").as_deref(), Some("b later"));
}

#[test]
fn deletions_propagate_and_tombstones_are_collected_once_acknowledged() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    a.set("doomed", "x");
    sync_all(&mut [&mut a, &mut b]);
    world.clock.advance(Duration::from_secs(1));
    let id = a.store().key_id("doomed");
    assert!(a.store().delete(&id).unwrap());
    sync_all(&mut [&mut a, &mut b]);
    assert_eq!(b.get("doomed"), None);
    assert_eq!(files_under(&a.own_dir(&world)).len(), 1, "the tombstone stays");

    world.clock.advance(29 * DAY);
    sync_all(&mut [&mut a, &mut b]);
    assert_eq!(files_under(&a.own_dir(&world)).len(), 1, "not before 30 days");
    world.clock.advance(2 * DAY);
    sync_all(&mut [&mut a, &mut b]);
    assert!(files_under(&a.own_dir(&world)).is_empty());
    assert!(a.store().versions().is_empty());
    assert_eq!(b.get("doomed"), None);
}

#[test]
fn a_tombstone_waits_for_a_device_that_has_not_acknowledged_it() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    a.set("doomed", "x");
    sync_all(&mut [&mut a, &mut b]);
    let id = a.store().key_id("doomed");
    a.store().delete(&id).unwrap();
    world.clock.advance(40 * DAY);
    for _ in 0..3 {
        a.sync();
    }
    assert_eq!(files_under(&a.own_dir(&world)).len(), 1);
    sync_all(&mut [&mut b, &mut a]);
    assert_eq!(b.get("doomed"), None);
    assert_eq!(a.get("doomed"), None);
    assert!(files_under(&a.own_dir(&world)).is_empty());
}

#[test]
fn a_clear_on_one_device_clears_older_versions_everywhere() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    a.set("one", "1");
    b.set("two", "2");
    sync_all(&mut [&mut a, &mut b]);
    world.clock.advance(Duration::from_secs(1));
    b.store().clear().unwrap();
    world.clock.advance(Duration::from_secs(1));
    a.set("three", "3");
    sync_all(&mut [&mut a, &mut b]);
    assert_eq!(a.values(), ["3"]);
    assert_eq!(b.values(), ["3"]);
}

#[test]
fn blobs_arrive_after_their_records_and_equal_blobs_are_one_file() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    let image = || NewRecord {
        data: json!("screenshot"),
        blobs: vec![vec![7; 4096]],
    };
    a.store().put(image()).unwrap();
    b.store().put(image()).unwrap();
    sync_all(&mut [&mut a, &mut b]);
    let blobs = files_under(&a.ns_dir(&world).join("blobs"));
    assert_eq!(blobs.len(), 1);
    assert_eq!(a.values(), ["screenshot", "screenshot"]);

    let c = NewRecord {
        data: json!("late"),
        blobs: vec![vec![9; 100]],
    };
    a.store().put(c).unwrap();
    a.sync();
    for blob in files_under(&a.ns_dir(&world).join("blobs")) {
        std::fs::remove_file(blob).unwrap();
    }
    b.sync();
    assert!(!b.values().contains(&"late".to_owned()));
    a.sync();
    b.sync();
    assert!(b.values().contains(&"late".to_owned()));
}

#[test]
fn tampered_truncated_and_garbage_files_are_skipped_and_kept() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    b.set("first", "1");
    b.set("second", "2");
    b.sync();
    let b_dir = b.own_dir(&world);
    let mut files = files_under(&b_dir);
    files.sort();
    let mut tampered = std::fs::read(&files[0]).unwrap();
    let last = tampered.len() - 1;
    tampered[last] ^= 1;
    std::fs::write(&files[0], &tampered).unwrap();
    let truncated = std::fs::read(&files[1]).unwrap();
    std::fs::write(&files[1], &truncated[..truncated.len() / 2]).unwrap();
    std::fs::write(b_dir.join(format!("{}.rec", "ab".repeat(16))), b"garbage").unwrap();
    std::fs::write(b_dir.join(format!("{} 2.rec", "cd".repeat(16))), b"copy").unwrap();
    std::fs::write(b_dir.join(".DS_Store"), b"finder").unwrap();
    std::fs::write(a.ns_dir(&world).join("blobs").join("junk.blob"), b"x").unwrap_or(());

    let report = a.sync();
    assert!(a.values().is_empty());
    assert_eq!(report.unreadable.len(), 3, "{:?}", report.unreadable);
    assert!(
        std::fs::read(&files[0]).unwrap() == tampered,
        "never deleted by a reader"
    );
    assert!(b_dir.join(format!("{} 2.rec", "cd".repeat(16))).exists());
    assert!(b_dir.join(".DS_Store").exists());
}

#[test]
fn replayed_older_files_never_win() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    b.set("k", "old");
    b.sync();
    let file = files_under(&b.own_dir(&world)).pop().unwrap();
    let old = std::fs::read(&file).unwrap();
    a.sync();
    world.clock.advance(Duration::from_secs(1));
    b.set("k", "new");
    b.sync();
    a.sync();
    assert_eq!(a.get("k").as_deref(), Some("new"));
    std::fs::write(&file, &old).unwrap();
    a.sync();
    assert_eq!(a.get("k").as_deref(), Some("new"));
    b.sync();
    a.sync();
    assert_eq!(a.get("k").as_deref(), Some("new"));
}

#[test]
fn links_in_the_folder_are_never_followed() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    b.set("k", "v");
    sync_all(&mut [&mut a, &mut b]);
    let outside = world.data_dir("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("secret.txt"), b"private").unwrap();

    let b_dir = b.own_dir(&world);
    std::os::unix::fs::symlink(
        outside.join("secret.txt"),
        b_dir.join(format!("{}.rec", "ef".repeat(16))),
    )
    .unwrap();
    let a_dir = a.own_dir(&world);
    std::fs::remove_dir_all(&a_dir).unwrap();
    std::os::unix::fs::symlink(&outside, &a_dir).unwrap();
    a.set("mine", "must not leak");
    let result = {
        let store = a.store.as_ref().unwrap();
        a.engine.run(
            &[Namespace {
                name: NAMESPACE,
                store,
                mode: Mode::Lww,
                fold: None,
            }],
            &[],
        )
    };
    assert!(result.is_err(), "writing through a planted link fails");
    assert_eq!(
        std::fs::read_dir(&outside).unwrap().count(),
        1,
        "nothing was written outside the folder"
    );
    assert_eq!(std::fs::read(outside.join("secret.txt")).unwrap(), b"private");

    std::fs::remove_file(&a_dir).unwrap();
    let moved = world.data_dir("moved");
    std::fs::rename(&b_dir, &moved).unwrap();
    std::os::unix::fs::symlink(&moved, &b_dir).unwrap();
    a.sync();
    assert_eq!(a.get("k").as_deref(), Some("v"));
    assert!(
        std::fs::symlink_metadata(&b_dir)
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

#[test]
fn a_wrong_passphrase_or_a_downgraded_kdf_is_refused_without_changes() {
    let world = World::new();
    let _a = world.first("a");
    let header = std::fs::read(world.folder.join("vault.dupin")).unwrap();
    let folder = world.open_folder("b");
    let keys = MemoryKeys::default();
    assert_matches!(
        crate::join(
            &folder,
            Some(&Passphrase::entered("not the passphrase")),
            &keys,
            None
        ),
        Err(Error::WrongPassphrase)
    );
    assert_matches!(
        crate::join(&folder, None, &keys, None),
        Err(Error::KeyUnavailable)
    );
    assert_eq!(std::fs::read(world.folder.join("vault.dupin")).unwrap(), header);

    let text = String::from_utf8(header[5..].to_vec()).unwrap();
    let mut downgraded = header[..5].to_vec();
    downgraded.extend_from_slice(
        text.replace("\"memory_kib\": 65536", "\"memory_kib\": 1024")
            .as_bytes(),
    );
    std::fs::write(world.folder.join("vault.dupin"), &downgraded).unwrap();
    assert_matches!(
        crate::join(&folder, Some(&passphrase()), &keys, None),
        Err(Error::UnacceptableKdf(_))
    );
    assert!(crate::join(&folder, Some(&passphrase()), &keys, None).is_err());
}

#[test]
fn a_tampered_header_is_put_back_by_a_member() {
    let world = World::new();
    let mut a = world.first("a");
    let header = std::fs::read(world.folder.join("vault.dupin")).unwrap();
    let text = String::from_utf8(header[5..].to_vec()).unwrap();
    let mut tampered = header[..5].to_vec();
    tampered.extend_from_slice(
        text.replace("\"mode\": \"passphrase\"", "\"mode\": \"keychain\"")
            .as_bytes(),
    );
    std::fs::write(world.folder.join("vault.dupin"), &tampered).unwrap();
    a.sync();
    assert_eq!(std::fs::read(world.folder.join("vault.dupin")).unwrap(), header);
}

#[test]
fn creating_a_second_vault_in_a_claimed_folder_is_refused() {
    let world = World::new();
    let _a = world.first("a");
    let storage = world.storage("b", MemoryKey::random());
    let folder = world.open_folder("b");
    assert_matches!(
        crate::create(
            &folder,
            storage.device_id().unwrap(),
            &passphrase(),
            KdfParams::FLOOR,
            &MemoryKeys::default(),
            None
        ),
        Err(Error::Refused(crate::Refusal::HoldsAVault))
    );
    assert_matches!(
        crate::create(
            &folder,
            storage.device_id().unwrap(),
            &Passphrase::entered("unchecked passphrase"),
            KdfParams::FLOOR,
            &MemoryKeys::default(),
            None
        ),
        Err(Error::KeyUnavailable)
    );
}

#[test]
fn competing_vaults_settle_on_the_lowest_id() {
    let world = World::new();
    let mut a = world.first("a");
    let other = World::new();
    let c = other.first("c");
    let c_header = std::fs::read(other.folder.join("vault.dupin")).unwrap();
    std::fs::write(world.folder.join("vault 2.dupin"), &c_header).unwrap();
    let report = a.sync();
    let a_id = a.engine.vault().id();
    let c_id = c.engine.vault().id();
    if c_id < a_id {
        assert!(report.losing_vault);
        assert_eq!(
            files_under(&world.folder.join("ns")).len(),
            0,
            "a losing Mac exports nothing"
        );
    } else {
        assert!(!report.losing_vault);
        assert!(
            !world.folder.join("vault 2.dupin").exists(),
            "the losing copy is removed"
        );
    }
    let joiner = world.open_folder("d");
    let joined = crate::join(&joiner, Some(&passphrase()), &MemoryKeys::default(), None);
    if c_id < a_id {
        assert_eq!(joined.unwrap().key.id(), c_id, "a new Mac joins the winner");
    } else {
        assert_eq!(joined.unwrap().key.id(), a_id);
    }
}

#[test]
fn a_tampered_descriptor_is_reported_and_ignored() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    sync_all(&mut [&mut a, &mut b]);
    let path = world.folder.join("devices").join(format!("{}.dev", b.id()));
    let mut bytes = std::fs::read(&path).unwrap();
    bytes[10] ^= 1;
    std::fs::write(&path, &bytes).unwrap();
    let report = a.sync();
    assert!(report.unreadable.iter().any(|path| path.starts_with("devices/")));
    assert_eq!(report.devices.len(), 0);
}

#[test]
fn a_clock_far_ahead_is_named_and_held() {
    let world = World::new();
    let mut a = world.first("a");
    let fast = FakeClock::new();
    fast.advance(Duration::from_hours(1));
    let b_storage = Arc::new(
        Storage::new(world.data_dir("b").join("storage"), MemoryKey::random()).with_clock(fast.clone()),
    );
    let b_folder = world.open_folder("b");
    let keys = MemoryKeys::default();
    let joined = crate::join(&b_folder, Some(&passphrase()), &keys, None).unwrap();
    let b_store = b_storage
        .open_synced(NAMESPACE, Limits::default(), &joined.key)
        .unwrap();
    let mut b_engine = Engine::new(
        b_folder,
        b_storage.clone(),
        joined.key,
        joined.header,
        DeviceInfo::default(),
        Arc::new(fast),
    )
    .unwrap();
    b_store
        .upsert(
            "k",
            NewRecord {
                data: json!("from the future"),
                blobs: Vec::new(),
            },
        )
        .unwrap();
    b_engine
        .run(
            &[Namespace {
                name: NAMESPACE,
                store: &b_store,
                mode: Mode::Lww,
                fold: None,
            }],
            &[],
        )
        .unwrap();
    let report = a.sync();
    assert!(report.clock_ahead.contains(&b_storage.device_id().unwrap()));
    assert_eq!(a.get("k"), None);
    world.clock.advance(Duration::from_hours(1));
    a.sync();
    assert_eq!(a.get("k").as_deref(), Some("from the future"));
}

#[test]
fn a_leaving_device_hands_its_files_over_before_removing_them() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    a.set("only-a", "a wrote this");
    sync_all(&mut [&mut a, &mut b]);
    assert_eq!(b.get("only-a").as_deref(), Some("a wrote this"));

    a.leave();
    assert!(a.own_dir(&world).exists(), "kept until B takes it over");
    b.sync();
    a.leave();
    assert!(!a.own_dir(&world).exists());
    assert_eq!(files_under(&b.own_dir(&world)).len(), 1, "B carries A's version");

    let mut c = world.joiner("c");
    c.sync();
    assert_eq!(c.get("only-a").as_deref(), Some("a wrote this"));
}

#[test]
fn a_device_that_rejoins_drops_what_was_deleted_while_it_was_away() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    a.set("doomed", "x");
    a.set("kept", "y");
    sync_all(&mut [&mut a, &mut b]);
    b.leave();
    a.sync();
    b.leave();
    let id = a.store().key_id("doomed");
    world.clock.advance(Duration::from_secs(1));
    a.store().delete(&id).unwrap();
    world.clock.advance(31 * DAY);
    sync_all(&mut [&mut a]);
    assert!(
        a.store().versions().iter().all(|version| version.id != id),
        "collected without B"
    );

    world.clock.advance(Duration::from_secs(1));
    b.set("written-after", "z");
    b.sync();
    b.sync();
    a.sync();
    assert_eq!(b.get("doomed"), None, "nothing deleted comes back");
    assert_eq!(b.get("kept").as_deref(), Some("y"));
    assert_eq!(a.get("written-after").as_deref(), Some("z"));
    assert_eq!(a.get("doomed"), None);
}

#[test]
fn a_removed_mac_is_taken_over_and_rejoins_under_a_new_id() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    let mut c = world.joiner("c");
    c.set("from-c", "c's record");
    sync_all(&mut [&mut a, &mut b, &mut c]);
    let old_c = c.id();
    a.engine.retire(old_c).unwrap();
    sync_all(&mut [&mut a, &mut b]);
    sync_all(&mut [&mut a, &mut b]);
    assert!(!a.ns_dir(&world).join(old_c.to_string()).exists());
    assert!(!world.folder.join("devices").join(format!("{old_c}.dev")).exists());
    assert_eq!(a.get("from-c").as_deref(), Some("c's record"));

    let report = c.sync();
    assert!(report.reminted);
    assert_ne!(c.id(), old_c);
    sync_all(&mut [&mut c, &mut a, &mut b]);
    assert_eq!(c.get("from-c").as_deref(), Some("c's record"));
    assert!(!a.ns_dir(&world).join(old_c.to_string()).exists());
}

#[test]
fn a_cloned_data_directory_takes_a_new_device_id() {
    let world = World::new();
    let key = MemoryKey::random();
    let mut a = world.device_with("a", key.clone(), |folder, storage, keys| {
        crate::create(
            folder,
            storage.device_id().unwrap(),
            &passphrase(),
            KdfParams::FLOOR,
            keys,
            None,
        )
        .unwrap()
    });
    a.set("k", "original");
    a.sync();
    a.store.take();
    copy_tree(&a.data, &world.data_dir("clone"));
    a.store = Some(
        a.storage
            .open_synced(NAMESPACE, Limits::default(), a.engine.vault())
            .unwrap(),
    );
    let mut clone = world.device_with("clone", key, |folder, _, keys| {
        crate::join(folder, Some(&passphrase()), keys, None).unwrap()
    });
    assert_eq!(clone.id(), a.id());
    world.clock.advance(Duration::from_secs(1));
    clone.set("k", "clone edit");
    clone.sync();
    let report = a.sync();
    assert!(
        report.reminted,
        "A finds a version in its directory it never wrote"
    );
    assert_ne!(a.id(), clone.id());
    sync_all(&mut [&mut a, &mut clone]);
    assert_eq!(a.get("k").as_deref(), Some("clone edit"));
}

#[test]
fn icloud_keychain_mode_joins_without_the_passphrase_and_keeps_a_backup() {
    let world = World::new();
    let shared = MemoryKeys::default();
    let storage = world.storage("a", MemoryKey::random());
    let folder = world.open_folder("a");
    let created = crate::create(
        &folder,
        storage.device_id().unwrap(),
        &passphrase(),
        KdfParams::FLOOR,
        &MemoryKeys::default(),
        Some(&shared),
    )
    .unwrap();
    assert_eq!(created.header.mode, KeyMode::Keychain);
    assert!(created.header.has_passphrase());
    let joiner = world.open_folder("b");
    let local = MemoryKeys::default();
    let joined = crate::join(&joiner, None, &local, Some(&shared)).unwrap();
    assert_eq!(joined.key.key().as_bytes(), created.key.key().as_bytes());
    let resumed = crate::resume(joined.key.id(), 1, Some(&joiner), &local).unwrap();
    assert_eq!(resumed.key.key().as_bytes(), created.key.key().as_bytes());
    let backup = crate::join(&joiner, Some(&passphrase()), &MemoryKeys::default(), None).unwrap();
    assert_eq!(backup.key.key().as_bytes(), created.key.key().as_bytes());
}

#[test]
fn the_folder_cannot_be_the_data_directory() {
    let world = World::new();
    let data = world.data_dir("a");
    std::fs::create_dir_all(data.join("storage")).unwrap();
    assert_matches!(
        Folder::open(&data.join("storage/sync"), &data, FolderOptions::default()),
        Err(Error::Refused(crate::Refusal::InsideDataDirectory))
    );
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else if entry.file_name() != "lock" {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}

struct Lcg(u64);

impl Lcg {
    fn next(&mut self, bound: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % bound
    }
}

#[test]
fn random_interleavings_converge_on_the_last_write() {
    for seed in 1..=4u64 {
        let world = World::new();
        let mut devices = vec![world.first("a"), world.joiner("b"), world.joiner("c")];
        let mut rng = Lcg(seed);
        let mut model: std::collections::BTreeMap<String, Option<String>> = Default::default();
        for step in 0..160 {
            world.clock.advance(Duration::from_millis(1 + rng.next(5)));
            let device = rng.next(devices.len() as u64) as usize;
            let key = format!("k{}", rng.next(5));
            match rng.next(10) {
                0..=3 => {
                    let value = format!("{key}@{step}");
                    devices[device].set(&key, &value);
                    model.insert(key, Some(value));
                }
                4 => {
                    let store = devices[device].store();
                    if store.delete(&store.key_id(&key)).unwrap() {
                        model.insert(key, None);
                    }
                }
                5 => {
                    let files: Vec<PathBuf> = files_under(&world.folder.join("ns"))
                        .into_iter()
                        .filter(|path| path.extension().is_some_and(|ext| ext == "rec"))
                        .collect();
                    if !files.is_empty() {
                        let victim = &files[rng.next(files.len() as u64) as usize];
                        let bytes = std::fs::read(victim).unwrap();
                        std::fs::write(victim, &bytes[..bytes.len() / 2]).unwrap();
                    }
                }
                6 => {
                    let dirs = files_under(&world.folder.join("ns"));
                    if let Some(file) = dirs.first() {
                        let copy =
                            file.with_file_name(format!("{} 2.rec", file.file_stem().unwrap().display()));
                        let _ = std::fs::copy(file, copy);
                    }
                }
                7 => world.clock.advance(Duration::from_hours(rng.next(4) * 12 * 24)),
                _ => {
                    devices[device].sync();
                }
            }
        }
        for _ in 0..4 {
            for device in devices.iter_mut() {
                device.sync();
            }
        }
        for _ in 0..3 {
            for device in devices.iter_mut() {
                device.sync();
            }
        }
        for device in &devices {
            for (key, expected) in &model {
                assert_eq!(
                    device.get(key).as_ref(),
                    expected.as_ref(),
                    "seed {seed}: {key} on {}",
                    device.id()
                );
            }
        }
    }
}

struct SumFold;

impl crate::Fold for SumFold {
    fn fold(&self, store: &Store, own: DeviceId, leaving: DeviceId) -> Result<(), dupin_storage::Error> {
        let count = |device: DeviceId| -> Result<u64, dupin_storage::Error> {
            Ok(store
                .get(&store.key_id(&device.to_string()))?
                .and_then(|record| record.data.as_u64())
                .unwrap_or(0))
        };
        let total = count(own)? + count(leaving)?;
        store.upsert(
            &own.to_string(),
            NewRecord {
                data: json!(total),
                blobs: Vec::new(),
            },
        )?;
        Ok(())
    }
}

fn per_device_sync(device: &mut Device) -> Report {
    let store = device.store.as_ref().unwrap();
    device
        .engine
        .run(
            &[Namespace {
                name: NAMESPACE,
                store,
                mode: Mode::PerDevice,
                fold: Some(&SumFold),
            }],
            &[],
        )
        .unwrap()
}

fn per_device_total(device: &Device) -> u64 {
    device
        .store()
        .list(None, 200)
        .unwrap()
        .records
        .iter()
        .filter_map(|record| record.data.as_u64())
        .sum()
}

#[test]
fn a_removed_macs_per_device_record_is_folded_once() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    let mut c = world.joiner("c");
    for (device, count) in [(&a, 1u64), (&b, 10), (&c, 100)] {
        device
            .store()
            .upsert(
                &device.id().to_string(),
                NewRecord {
                    data: json!(count),
                    blobs: Vec::new(),
                },
            )
            .unwrap();
    }
    for _ in 0..2 {
        for device in [&mut a, &mut b, &mut c] {
            per_device_sync(device);
        }
    }
    assert_eq!(per_device_total(&a), 111);
    let gone = c.id();
    a.engine.retire(gone).unwrap();
    for _ in 0..3 {
        for device in [&mut a, &mut b] {
            per_device_sync(device);
        }
    }
    assert!(!a.ns_dir(&world).join(gone.to_string()).exists());
    assert_eq!(
        per_device_total(&a),
        111,
        "the removed Mac's count is kept exactly once"
    );
    assert_eq!(per_device_total(&b), 111);
}

fn new_passphrase() -> Passphrase {
    Passphrase::chosen("a different horse battery staple").unwrap()
}

fn header_epoch(world: &World) -> u32 {
    let bytes = std::fs::read(world.folder.join("vault.dupin")).unwrap();
    crate::VaultHeader::parse(&bytes).unwrap().epoch
}

#[test]
fn rotating_moves_every_mac_to_a_new_random_key_and_shuts_out_the_old_one() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    a.set("before", "written under epoch one");
    sync_all(&mut [&mut a, &mut b]);
    let old = a.engine.vault().clone();
    let old_namespace = a.store().namespace_id();
    let old_dir = world.folder.join("ns").join(&old_namespace);
    assert!(old_dir.is_dir());

    a.rotate(&world, &new_passphrase()).unwrap();
    assert_eq!(header_epoch(&world), 2);
    let new = a.engine.vault().clone();
    assert_eq!((new.id(), new.epoch()), (old.id(), 2));
    assert_ne!(new.key().as_bytes(), old.key().as_bytes());
    assert_ne!(a.store().namespace_id(), old_namespace);
    assert_eq!(a.get("before").as_deref(), Some("written under epoch one"));

    a.sync();
    let behind = b.sync();
    assert!(behind.newer_epoch);
    assert_eq!(behind.exported, 0, "a Mac without the new key does not export");
    b.set("offline", "written while behind");
    assert_eq!(b.get("offline").as_deref(), Some("written while behind"));
    assert_matches!(
        b.adopt(&world, &passphrase()),
        Err(Error::WrongPassphrase),
        "the old passphrase doesn't open the new key"
    );
    b.adopt(&world, &new_passphrase()).unwrap();
    assert_eq!(b.engine.vault().key().as_bytes(), new.key().as_bytes());
    sync_all(&mut [&mut a, &mut b]);
    assert_eq!(a.values(), ["written under epoch one", "written while behind"]);
    assert_eq!(a.values(), b.values());

    let settled = a.sync();
    assert!(settled.every_device_at_epoch);
    assert!(
        old_dir.is_dir(),
        "the old epoch's files stay until each Mac has re-sealed"
    );
    a.finish_rotation();
    b.finish_rotation();
    assert!(
        !old_dir.exists(),
        "the last Mac out removes the old epoch's folder"
    );
    assert!(
        crate::LocalKeyStore::load(&a.keys, old.id(), 1)
            .unwrap()
            .is_none()
    );
    assert!(
        crate::LocalKeyStore::load(&a.keys, old.id(), 2)
            .unwrap()
            .is_some()
    );

    let lost_world = World::new();
    let lost_storage = lost_world.storage("lost", MemoryKey::random());
    let lost = lost_storage
        .open_synced(NAMESPACE, Limits::default(), &old)
        .unwrap();
    for file in files_under(&world.folder.join("ns")) {
        let name = file.file_name().unwrap().to_str().unwrap().to_owned();
        if let Some(id) = name.strip_suffix(".rec").and_then(|id| id.parse().ok()) {
            assert!(lost.inspect(&id, &std::fs::read(&file).unwrap()).is_err());
        }
    }
    for file in files_under(&world.folder.join("devices")) {
        let device: DeviceId = file.file_stem().unwrap().to_str().unwrap().parse().unwrap();
        assert!(crate::descriptor::Descriptor::open(&std::fs::read(&file).unwrap(), &old, device).is_none());
    }
    let new_header =
        crate::VaultHeader::parse(&std::fs::read(world.folder.join("vault.dupin")).unwrap()).unwrap();
    assert!(!new_header.verify(&old));
}

#[test]
fn a_rotation_is_refused_without_the_current_key_and_an_old_header_is_never_adopted() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    sync_all(&mut [&mut a, &mut b]);
    let epoch_one = std::fs::read(world.folder.join("vault.dupin")).unwrap();
    a.rotate(&world, &new_passphrase()).unwrap();
    a.sync();

    assert_matches!(
        b.rotate(&world, &Passphrase::chosen("yet another horse staple").unwrap()),
        Err(Error::Rotation(crate::RotationRefusal::NotCurrent))
    );
    assert_matches!(
        a.rotate(&world, &Passphrase::entered("unchecked passphrase")),
        Err(Error::Rotation(crate::RotationRefusal::UncheckedPassphrase))
    );
    assert_matches!(
        a.adopt(&world, &new_passphrase()),
        Err(Error::Rotation(crate::RotationRefusal::NothingNewer))
    );

    std::fs::write(world.folder.join("vault.dupin"), &epoch_one).unwrap();
    std::fs::write(world.folder.join("vault 2.dupin"), &epoch_one).unwrap();
    let healed = a.sync();
    assert!(!healed.newer_epoch);
    assert_eq!(header_epoch(&world), 2, "a rolled-back header is replaced");
    assert!(!world.folder.join("vault 2.dupin").exists());

    let folder = world.open_folder("late");
    let late = crate::join(&folder, Some(&passphrase()), &MemoryKeys::default(), None);
    assert_matches!(
        late,
        Err(Error::WrongPassphrase),
        "only the newest header is tried"
    );
    let late = crate::join(&folder, Some(&new_passphrase()), &MemoryKeys::default(), None).unwrap();
    assert_eq!(late.key.epoch(), 2);
}

#[test]
fn macs_rotating_at_once_settle_on_one_winner_and_the_other_must_join_again() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    sync_all(&mut [&mut a, &mut b]);
    let epoch_one = std::fs::read(world.folder.join("vault.dupin")).unwrap();

    b.rotate(
        &world,
        &Passphrase::chosen("the second horse battery staple").unwrap(),
    )
    .unwrap();
    let from_b = std::fs::read(world.folder.join("vault.dupin")).unwrap();
    std::fs::write(world.folder.join("vault.dupin"), &epoch_one).unwrap();
    a.rotate(&world, &new_passphrase()).unwrap();
    let from_a = std::fs::read(world.folder.join("vault.dupin")).unwrap();
    assert_eq!(header_epoch(&world), 2);
    assert_ne!(
        a.engine.vault().key().as_bytes(),
        b.engine.vault().key().as_bytes()
    );

    let header_a = crate::VaultHeader::parse(&from_a).unwrap();
    let header_b = crate::VaultHeader::parse(&from_b).unwrap();
    let a_wins = header_a.outranks(&header_b);
    assert_ne!(a_wins, header_b.outranks(&header_a), "exactly one outranks");
    std::fs::write(world.folder.join("vault.dupin"), &from_a).unwrap();
    std::fs::write(world.folder.join("vault 2.dupin"), &from_b).unwrap();

    let (winner, loser) = match a_wins {
        true => (&mut a, &mut b),
        false => (&mut b, &mut a),
    };
    let loser_report = loser.sync();
    assert!(loser_report.newer_epoch);
    assert_eq!(loser_report.exported, 0);
    let winner_report = winner.sync();
    assert!(!winner_report.newer_epoch);
    let winning = match a_wins {
        true => from_a,
        false => from_b,
    };
    assert_eq!(std::fs::read(world.folder.join("vault.dupin")).unwrap(), winning);
    assert!(!world.folder.join("vault 2.dupin").exists());
    assert_matches!(
        loser.adopt(&world, &new_passphrase()),
        Err(Error::Rotation(crate::RotationRefusal::SameEpochOtherKey))
    );
}

#[test]
fn an_interrupted_rotation_is_picked_up_again_by_both_sides() {
    let world = World::new();
    let mut a = world.first("a");
    let b = world.joiner("b");
    let old = a.engine.vault().clone();
    let folder = world.open_folder("a");

    let pending = dupin_storage::DataKey::generate().unwrap();
    crate::LocalKeyStore::store(&a.keys, old.id(), 2, &pending).unwrap();
    a.rotate(&world, &new_passphrase()).unwrap();
    assert_eq!(
        a.engine.vault().key().as_bytes(),
        pending.as_bytes(),
        "a key that was never committed is reused"
    );

    let resumed = crate::resume(old.id(), 1, Some(&folder), &a.keys).unwrap();
    assert_eq!(
        resumed.key.epoch(),
        2,
        "a crash before the state was saved recovers"
    );
    let behind_folder = world.open_folder("b");
    assert_matches!(
        crate::resume(old.id(), 1, Some(&behind_folder), &b.keys),
        Err(Error::NewerEpoch)
    );
}

#[test]
fn a_tombstone_is_not_collected_while_a_mac_has_not_moved_to_the_new_key() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    a.set("doomed", "x");
    sync_all(&mut [&mut a, &mut b]);
    a.store().delete(&a.store().key_id("doomed")).unwrap();
    sync_all(&mut [&mut a, &mut b]);
    world.clock.advance(DAY * 31);

    a.rotate(&world, &new_passphrase()).unwrap();
    a.sync();
    a.sync();
    assert_eq!(
        files_under(&a.own_dir(&world)).len(),
        1,
        "the tombstone waits for the Mac that can't be heard yet"
    );
    b.adopt(&world, &new_passphrase()).unwrap();
    sync_all(&mut [&mut a, &mut b]);
    sync_all(&mut [&mut a, &mut b]);
    assert_eq!(files_under(&a.own_dir(&world)).len(), 0);
    assert_eq!(a.values(), b.values());
}

#[test]
fn a_removed_mac_does_not_hold_up_the_rotation() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    sync_all(&mut [&mut a, &mut b]);
    a.engine.retire(b.id()).unwrap();
    a.sync();
    a.rotate(&world, &new_passphrase()).unwrap();
    let report = a.sync();
    assert!(
        report.every_device_at_epoch,
        "a removed Mac is not waited for: {report:?}"
    );
}

fn second_passphrase() -> Passphrase {
    Passphrase::chosen("the second horse battery staple").unwrap()
}

fn begin_rotation<'a>(
    world: &World,
    device: &'a Device,
    folder: &'a Folder,
    current: &'a dupin_storage::VaultKey,
    passphrase: &Passphrase,
) -> Result<crate::setup::Rotation<'a>, Error> {
    let _ = world;
    crate::setup::Rotation::begin(
        folder,
        device.id(),
        current,
        passphrase,
        KdfParams::FLOOR,
        &device.keys,
        device.shared_store(),
    )
}

fn namespace_dirs(world: &World) -> usize {
    std::fs::read_dir(world.folder.join("ns")).map_or(0, |entries| entries.count())
}

struct Flaky {
    inner: MemoryKeys,
    fail_stores: std::sync::atomic::AtomicUsize,
    fail_loads: std::sync::atomic::AtomicUsize,
    fail_deletes: std::sync::atomic::AtomicUsize,
    pinned_elsewhere: std::sync::atomic::AtomicBool,
}

impl Flaky {
    fn new() -> Self {
        Self {
            inner: MemoryKeys::default(),
            fail_stores: 0.into(),
            fail_loads: 0.into(),
            fail_deletes: 0.into(),
            pinned_elsewhere: false.into(),
        }
    }

    fn fails(counter: &std::sync::atomic::AtomicUsize) -> Result<(), Error> {
        match counter.try_update(Ordering::SeqCst, Ordering::SeqCst, |left| left.checked_sub(1)) {
            Ok(_) => Err(Error::KeyStore("the Keychain refused".into())),
            Err(_) => Ok(()),
        }
    }
}

impl crate::LocalKeyStore for Flaky {
    fn load(&self, vault: [u8; 16], epoch: u32) -> Result<Option<dupin_storage::DataKey>, Error> {
        crate::LocalKeyStore::load(&self.inner, vault, epoch)
    }

    fn store(&self, vault: [u8; 16], epoch: u32, key: &dupin_storage::DataKey) -> Result<(), Error> {
        Self::fails(&self.fail_stores)?;
        crate::LocalKeyStore::store(&self.inner, vault, epoch, key)
    }

    fn delete(&self, vault: [u8; 16], epoch: u32) -> Result<(), Error> {
        Self::fails(&self.fail_deletes)?;
        crate::LocalKeyStore::delete(&self.inner, vault, epoch)
    }
}

impl SharedKeyStore for Flaky {
    fn load(&self, vault: [u8; 16], epoch: u32) -> Result<Option<dupin_storage::DataKey>, Error> {
        Self::fails(&self.fail_loads)?;
        SharedKeyStore::load(&self.inner, vault, epoch)
    }

    fn store_without_replacing(
        &self,
        vault: [u8; 16],
        epoch: u32,
        key: &dupin_storage::DataKey,
    ) -> Result<(), Error> {
        Self::fails(&self.fail_stores)?;
        self.inner.store_without_replacing(vault, epoch, key)
    }

    fn delete_matching(
        &self,
        vault: [u8; 16],
        epoch: u32,
        key: &dupin_storage::DataKey,
    ) -> Result<(), Error> {
        Self::fails(&self.fail_deletes)?;
        match self.pinned_elsewhere.load(Ordering::SeqCst) {
            true => Ok(()),
            false => self.inner.delete_matching(vault, epoch, key),
        }
    }
}

#[test]
fn two_macs_replacing_the_header_from_the_same_read_leave_one_winner_and_one_refusal() {
    for first_writer_is_a in [true, false] {
        let world = World::new();
        let mut a = world.first("a");
        let mut b = world.joiner("b");
        a.set("from a", "written on a");
        b.set("from b", "written on b");
        sync_all(&mut [&mut a, &mut b]);
        let (folder_a, folder_b) = (world.open_folder("a"), world.open_folder("b"));
        let (current_a, current_b) = (a.engine.vault().clone(), b.engine.vault().clone());
        let rotation_a = begin_rotation(&world, &a, &folder_a, &current_a, &new_passphrase()).unwrap();
        let rotation_b = begin_rotation(&world, &b, &folder_b, &current_b, &second_passphrase()).unwrap();
        rotation_a.check().unwrap();
        rotation_b.check().unwrap();
        let (first, second) = match first_writer_is_a {
            true => (&rotation_a, &rotation_b),
            false => (&rotation_b, &rotation_a),
        };
        first.write().unwrap();
        second.write().unwrap();
        let first_outcome = first.conclude(first.confirm());
        let second_outcome = second.conclude(second.confirm());
        let (a_outcome, b_outcome) = match first_writer_is_a {
            true => (first_outcome, second_outcome),
            false => (second_outcome, first_outcome),
        };
        assert_ne!(
            a_outcome.is_ok(),
            b_outcome.is_ok(),
            "exactly one rotation stands"
        );
        let a_wins = a_outcome.is_ok();
        let refusal = if a_wins { &b_outcome } else { &a_outcome };
        assert_matches!(
            refusal,
            Err(Error::Rotation(crate::RotationRefusal::SameEpochOtherKey))
        );

        let headers = world.open_folder("a").parsed_headers().unwrap();
        assert_eq!(headers.len(), 1);
        assert!(headers[0].verify(&if a_wins {
            rotation_a.joined().key
        } else {
            rotation_b.joined().key
        }));
        let (winner, loser, winner_passphrase) = match a_wins {
            true => (&mut a, &mut b, new_passphrase()),
            false => (&mut b, &mut a, second_passphrase()),
        };
        assert!(
            crate::LocalKeyStore::load(&loser.keys, current_a.id(), 2)
                .unwrap()
                .is_none(),
            "the refused rotation leaves no key behind"
        );
        assert!(
            crate::LocalKeyStore::load(&winner.keys, current_a.id(), 2)
                .unwrap()
                .is_some()
        );
        let joined = crate::resume(
            current_a.id(),
            1,
            Some(&world.open_folder(winner.name)),
            &winner.keys,
        )
        .unwrap();
        let before = winner.engine.vault().clone();
        winner.move_to(&world, world.open_folder(winner.name), joined, before);
        let still_old = loser.sync();
        assert!(still_old.newer_epoch);
        assert_eq!(still_old.exported, 0);
        loser.adopt(&world, &winner_passphrase).unwrap();
        sync_all(&mut [winner, loser]);
        assert_eq!(a.values(), b.values());
        assert_eq!(a.values(), ["written on a", "written on b"]);
    }
}

#[test]
fn a_rotation_that_wins_the_shared_keychain_item_first_cannot_be_overwritten_or_deleted() {
    let world = World::new();
    let shared = Arc::new(MemoryKeys::default());
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    a.shared = Some(shared.clone() as Arc<dyn SharedKeyStore>);
    b.shared = Some(shared.clone() as Arc<dyn SharedKeyStore>);
    let (folder_a, folder_b) = (world.open_folder("a"), world.open_folder("b"));
    let (current_a, current_b) = (a.engine.vault().clone(), b.engine.vault().clone());
    let id = current_a.id();

    let rotation_a = begin_rotation(&world, &a, &folder_a, &current_a, &new_passphrase()).unwrap();
    let stored = SharedKeyStore::load(&*shared, id, 2).unwrap().unwrap();
    assert_matches!(
        begin_rotation(&world, &b, &folder_b, &current_b, &second_passphrase()).map(drop),
        Err(Error::Rotation(crate::RotationRefusal::ClaimUnfinished))
    );
    assert_eq!(
        SharedKeyStore::load(&*shared, id, 2).unwrap().unwrap().as_bytes(),
        stored.as_bytes(),
        "the second Mac did not replace the first Mac's item"
    );
    assert!(crate::LocalKeyStore::load(&b.keys, id, 2).unwrap().is_none());

    rotation_a.commit().unwrap();
    let joined = rotation_a.joined();
    assert_eq!(joined.header.mode, KeyMode::Keychain);
    let opened = crate::adopt(&folder_b, None, &current_b, &b.keys, Some(&*shared)).unwrap();
    assert_eq!(
        opened.key.key().as_bytes(),
        stored.as_bytes(),
        "a Mac joins through the item alone"
    );
}

#[test]
fn a_claim_left_unfinished_is_named_to_other_macs_and_finished_by_the_claiming_mac() {
    let world = World::new();
    let shared = Arc::new(MemoryKeys::default());
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    a.shared = Some(shared.clone() as Arc<dyn SharedKeyStore>);
    b.shared = Some(shared.clone() as Arc<dyn SharedKeyStore>);
    let folder_a = world.open_folder("a");
    let current_a = a.engine.vault().clone();
    let id = current_a.id();

    drop(begin_rotation(&world, &a, &folder_a, &current_a, &new_passphrase()).unwrap());
    let claimed = SharedKeyStore::load(&*shared, id, 2).unwrap().unwrap();

    let (folder_b, current_b) = (world.open_folder("b"), b.engine.vault().clone());
    let refused = begin_rotation(&world, &b, &folder_b, &current_b, &second_passphrase())
        .map(drop)
        .unwrap_err();
    assert_matches!(refused, Error::Rotation(crate::RotationRefusal::ClaimUnfinished));
    assert!(refused.to_string().contains("hasn't finished"), "{refused}");

    a.rotate(&world, &new_passphrase()).unwrap();
    assert_eq!(a.engine.vault().key().as_bytes(), claimed.as_bytes());
    assert_eq!(header_epoch(&world), 2);
    b.adopt(&world, &new_passphrase()).unwrap();
    assert_eq!(b.engine.vault().key().as_bytes(), claimed.as_bytes());
}

#[test]
fn the_engine_lets_go_of_an_epoch_once_it_is_settled() {
    let world = World::new();
    let mut a = world.first("a");
    a.set("one", "sealed under the first key");
    a.rotate(&world, &new_passphrase()).unwrap();
    assert_eq!(a.engine.followed_epochs(), [1]);
    a.sync();
    a.rotate(&world, &second_passphrase()).unwrap();
    assert_eq!(a.engine.followed_epochs(), [1, 2]);
    a.sync();
    a.finish_rotation();
    assert_eq!(a.engine.followed_epochs(), Vec::<u32>::new());
}

#[test]
fn abandoning_a_rotation_never_deletes_a_different_key_that_arrived_for_the_same_epoch() {
    let world = World::new();
    let shared = Arc::new(MemoryKeys::default());
    let mut a = world.first("a");
    a.shared = Some(shared.clone() as Arc<dyn SharedKeyStore>);
    let folder = world.open_folder("a");
    let current = a.engine.vault().clone();
    let id = current.id();
    let rotation = begin_rotation(&world, &a, &folder, &current, &new_passphrase()).unwrap();
    let ours = SharedKeyStore::load(&*shared, id, 2).unwrap().unwrap();

    shared.delete_matching(id, 2, &ours).unwrap();
    let theirs = dupin_storage::DataKey::generate().unwrap();
    shared.store_without_replacing(id, 2, &theirs).unwrap();
    let error = rotation.abandon(false, Error::NoVault);
    assert_matches!(error, Error::NoVault);
    assert_eq!(
        SharedKeyStore::load(&*shared, id, 2).unwrap().unwrap().as_bytes(),
        theirs.as_bytes(),
        "another Mac's item survives"
    );
    assert!(
        crate::LocalKeyStore::load(&a.keys, id, 2).unwrap().is_some(),
        "this Mac keeps its own pending key for a retry"
    );

    let other = dupin_storage::DataKey::generate().unwrap();
    assert_matches!(
        shared.store_without_replacing(id, 2, &other),
        Err(Error::KeyConflict)
    );
    shared.store_without_replacing(id, 2, &theirs).unwrap();
}

#[test]
fn resume_never_falls_back_to_an_older_epoch_while_a_higher_ranked_header_exists() {
    let world = World::new();
    let mut a = world.first("a");
    let b = world.joiner("b");
    let epoch_one = std::fs::read(world.folder.join("vault.dupin")).unwrap();
    a.rotate(&world, &new_passphrase()).unwrap();
    let id = a.engine.vault().id();

    std::fs::write(world.folder.join("vault 2.dupin"), &epoch_one).unwrap();
    let folder = world.open_folder("b");
    assert_matches!(
        crate::resume(id, 1, Some(&folder), &b.keys),
        Err(Error::NewerEpoch)
    );

    std::fs::remove_file(world.folder.join("vault 2.dupin")).unwrap();
    assert_matches!(
        crate::resume(id, 1, Some(&folder), &b.keys),
        Err(Error::NewerEpoch)
    );
    assert_matches!(crate::resume(id, 3, Some(&folder), &b.keys), Err(Error::NoVault));
    let resumed = crate::resume(id, 1, Some(&world.open_folder("a")), &a.keys).unwrap();
    assert_eq!(resumed.key.epoch(), 2);
}

#[test]
fn resume_names_the_lost_simultaneous_rotation_instead_of_a_missing_vault() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    sync_all(&mut [&mut a, &mut b]);
    let epoch_one = std::fs::read(world.folder.join("vault.dupin")).unwrap();
    let id = a.engine.vault().id();
    b.rotate(&world, &second_passphrase()).unwrap();
    let from_b = std::fs::read(world.folder.join("vault.dupin")).unwrap();
    std::fs::write(world.folder.join("vault.dupin"), &epoch_one).unwrap();
    a.rotate(&world, &new_passphrase()).unwrap();
    let from_a = std::fs::read(world.folder.join("vault.dupin")).unwrap();
    let a_wins = crate::VaultHeader::parse(&from_a)
        .unwrap()
        .outranks(&crate::VaultHeader::parse(&from_b).unwrap());
    let winning = if a_wins { &from_a } else { &from_b };
    std::fs::write(world.folder.join("vault.dupin"), winning).unwrap();

    let (loser, name) = if a_wins { (&b, "b") } else { (&a, "a") };
    assert_matches!(
        crate::resume(id, 2, Some(&world.open_folder(name)), &loser.keys),
        Err(Error::Rotation(crate::RotationRefusal::SameEpochOtherKey))
    );
}

#[test]
fn a_mac_still_on_the_first_key_adopts_the_third_after_two_rotations() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    b.set("offline", "written under epoch one");
    a.set("before", "written before any rotation");
    sync_all(&mut [&mut a, &mut b]);

    a.rotate(&world, &new_passphrase()).unwrap();
    a.sync();
    a.finish_rotation();
    a.rotate(&world, &second_passphrase()).unwrap();
    a.set("after", "written under epoch three");
    a.sync();
    assert_eq!(header_epoch(&world), 3);

    assert_matches!(b.adopt(&world, &new_passphrase()), Err(Error::WrongPassphrase));
    b.set("while behind", "written while two rotations behind");
    let behind = a.sync();
    assert!(
        !behind.every_device_at_epoch,
        "a Mac that hasn't answered is waited for"
    );
    b.adopt(&world, &second_passphrase()).unwrap();
    assert_eq!(b.engine.vault().epoch(), 3);
    sync_all(&mut [&mut a, &mut b]);
    let settled = a.sync();
    assert!(settled.every_device_at_epoch);
    assert_eq!(a.values(), b.values());
    assert_eq!(
        a.values(),
        [
            "written before any rotation",
            "written under epoch one",
            "written under epoch three",
            "written while two rotations behind"
        ]
    );
    a.finish_rotation();
    b.finish_rotation();
    assert_eq!(namespace_dirs(&world), 1, "only the third epoch's folder is left");
}

#[test]
fn a_mac_in_the_middle_of_moving_to_the_second_key_adopts_the_third_and_finishes_both() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    a.set("one", "from a");
    b.set("two", "from b");
    sync_all(&mut [&mut a, &mut b]);

    a.rotate(&world, &new_passphrase()).unwrap();
    a.sync();
    b.adopt(&world, &new_passphrase()).unwrap();
    assert_eq!(b.previous.len(), 1);

    a.rotate(&world, &second_passphrase()).unwrap();
    assert_eq!(
        a.previous.len(),
        2,
        "this Mac is still moving off the first key when it rotates again"
    );
    let report = a.sync();
    assert!(!report.every_device_at_epoch);
    b.set("three", "written mid-migration");
    let behind = b.sync();
    assert!(behind.newer_epoch, "B has to wait for the third passphrase");
    assert_eq!(behind.exported, 0);
    b.adopt(&world, &second_passphrase()).unwrap();
    assert_eq!(b.previous.len(), 2);
    sync_all(&mut [&mut a, &mut b]);
    assert!(a.sync().every_device_at_epoch);
    assert_eq!(a.values(), ["from a", "from b", "written mid-migration"]);
    assert_eq!(a.values(), b.values());

    for device in [&mut a, &mut b] {
        let report = device.sync();
        let settlement = device.settle(&report);
        assert_eq!(settlement, crate::Settlement::default(), "{}", device.name);
    }
    assert_eq!(namespace_dirs(&world), 1, "both older epochs' folders are gone");
    for device in [&a, &b] {
        for epoch in [1, 2] {
            assert!(
                crate::LocalKeyStore::load(&device.keys, a.engine.vault().id(), epoch)
                    .unwrap()
                    .is_none(),
                "{} epoch {epoch}",
                device.name
            );
        }
    }
}

#[test]
fn a_namespace_nothing_opened_holds_back_only_its_own_key_and_never_an_adoption() {
    let world = World::new();
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    let first = b.engine.vault().clone();
    let extension = b
        .storage
        .open_synced("ext-s-closed", Limits::default(), &first)
        .unwrap();
    extension
        .upsert(
            "kept",
            NewRecord {
                data: json!("an extension nobody opened"),
                blobs: Vec::new(),
            },
        )
        .unwrap();
    drop(extension);
    sync_all(&mut [&mut a, &mut b]);

    a.rotate(&world, &new_passphrase()).unwrap();
    a.sync();
    b.adopt(&world, &new_passphrase()).unwrap();
    a.rotate(&world, &second_passphrase()).unwrap();
    a.sync();
    b.adopt(&world, &second_passphrase()).unwrap();
    sync_all(&mut [&mut a, &mut b]);

    let report = b.sync();
    let settlement = b.settle(&report);
    assert_eq!(settlement.remaining, [1]);
    assert_eq!(settlement.waiting_on, ["ext-s-closed"]);
    assert_eq!(settlement.problem, None);
    assert!(
        crate::LocalKeyStore::load(&b.keys, first.id(), 1)
            .unwrap()
            .is_some()
    );
    assert!(
        crate::LocalKeyStore::load(&b.keys, first.id(), 2)
            .unwrap()
            .is_none()
    );

    b.storage
        .reseal_synced_as("ext-s-closed", "ext-s-closed", b.engine.vault())
        .unwrap();
    let report = b.sync();
    assert_eq!(b.settle(&report), crate::Settlement::default());
    assert!(
        crate::LocalKeyStore::load(&b.keys, first.id(), 1)
            .unwrap()
            .is_none()
    );
    let reopened = b
        .storage
        .open_synced("ext-s-closed", Limits::default(), b.engine.vault())
        .unwrap();
    let kept = reopened.get(&reopened.key_id("kept")).unwrap().unwrap();
    assert_eq!(kept.data, json!("an extension nobody opened"));
}

#[test]
fn a_keychain_that_fails_during_a_rotation_leaves_it_retryable_with_the_same_key() {
    let world = World::new();
    let flaky = Arc::new(Flaky::new());
    let a = world.first("a");
    let folder = world.open_folder("a");
    let current = a.engine.vault().clone();
    let begin = |passphrase: &Passphrase| {
        crate::setup::Rotation::begin(
            &folder,
            a.id(),
            &current,
            passphrase,
            KdfParams::FLOOR,
            &a.keys,
            Some(&*flaky),
        )
    };

    flaky.fail_stores.store(1, Ordering::SeqCst);
    assert_matches!(begin(&new_passphrase()).map(drop), Err(Error::KeyStore(_)));
    assert_eq!(header_epoch(&world), 1);
    let pending = crate::LocalKeyStore::load(&a.keys, current.id(), 2)
        .unwrap()
        .expect("the key made for the attempt is kept");
    assert!(SharedKeyStore::load(&*flaky, current.id(), 2).unwrap().is_none());

    let retried = begin(&second_passphrase()).unwrap();
    retried.commit().unwrap();
    let joined = retried.joined();
    assert_eq!(joined.key.key().as_bytes(), pending.as_bytes());
    assert_eq!(header_epoch(&world), 2);
    assert_eq!(
        SharedKeyStore::load(&*flaky, current.id(), 2)
            .unwrap()
            .unwrap()
            .as_bytes(),
        pending.as_bytes()
    );
}

#[test]
fn a_failed_cleanup_is_reported_with_its_cause_and_leaves_the_item_for_a_retry() {
    let world = World::new();
    let flaky = Arc::new(Flaky::new());
    let a = world.first("a");
    let folder = world.open_folder("a");
    let current = a.engine.vault().clone();
    let rotation = crate::setup::Rotation::begin(
        &folder,
        a.id(),
        &current,
        &new_passphrase(),
        KdfParams::FLOOR,
        &a.keys,
        Some(&*flaky),
    )
    .unwrap();
    flaky.fail_deletes.store(1, Ordering::SeqCst);
    let Error::KeyStore(message) = rotation.abandon(true, Error::NoVault) else {
        panic!("a failed cleanup is reported");
    };
    assert!(message.contains("holds no sync vault"), "{message}");
    assert!(message.contains("the Keychain refused"), "{message}");
    assert!(SharedKeyStore::load(&*flaky, current.id(), 2).unwrap().is_some());
    assert_matches!(rotation.abandon(true, Error::NoVault), Error::NoVault);
    assert!(SharedKeyStore::load(&*flaky, current.id(), 2).unwrap().is_none());
}

#[test]
fn adopting_the_new_key_is_retryable_after_a_keychain_failure() {
    let world = World::new();
    let mut a = world.first("a");
    let b = world.joiner("b");
    a.rotate(&world, &new_passphrase()).unwrap();
    let flaky = Flaky::new();
    let folder = world.open_folder("b");
    let current = b.engine.vault().clone();

    flaky.fail_stores.store(1, Ordering::SeqCst);
    assert_matches!(
        crate::adopt(&folder, Some(&new_passphrase()), &current, &flaky, None),
        Err(Error::KeyStore(_))
    );
    assert!(
        crate::LocalKeyStore::load(&flaky, current.id(), 2)
            .unwrap()
            .is_none()
    );
    let adopted = crate::adopt(&folder, Some(&new_passphrase()), &current, &flaky, None).unwrap();
    assert_eq!(adopted.key.epoch(), 2);
    assert!(
        crate::LocalKeyStore::load(&flaky, current.id(), 2)
            .unwrap()
            .is_some()
    );
}

#[test]
fn a_keychain_failure_while_settling_keeps_the_old_epoch_and_is_retried() {
    let world = World::new();
    let shared = Arc::new(Flaky::new());
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    let first = a.engine.vault().clone();
    shared
        .inner
        .store_without_replacing(first.id(), 1, first.key())
        .unwrap();
    a.shared = Some(shared.clone() as Arc<dyn SharedKeyStore>);
    b.shared = Some(shared.clone() as Arc<dyn SharedKeyStore>);
    sync_all(&mut [&mut a, &mut b]);
    a.rotate(&world, &new_passphrase()).unwrap();
    a.sync();
    b.adopt(&world, &new_passphrase()).unwrap();
    sync_all(&mut [&mut a, &mut b]);
    let report = a.sync();
    assert!(report.every_device_at_epoch);

    shared.fail_loads.store(1, Ordering::SeqCst);
    let settlement = a.settle(&report);
    assert_eq!(
        settlement.remaining,
        [1],
        "a Keychain read that fails settles nothing"
    );
    assert!(
        settlement
            .problem
            .as_deref()
            .unwrap()
            .contains("the Keychain refused")
    );
    assert!(
        crate::LocalKeyStore::load(&a.keys, first.id(), 1)
            .unwrap()
            .is_some()
    );
    assert!(SharedKeyStore::load(&*shared, first.id(), 1).unwrap().is_some());

    shared.fail_deletes.store(1, Ordering::SeqCst);
    let settlement = a.settle(&report);
    assert_eq!(settlement.remaining, [1]);
    assert!(settlement.problem.is_some());
    assert!(SharedKeyStore::load(&*shared, first.id(), 1).unwrap().is_some());
    assert!(
        crate::LocalKeyStore::load(&a.keys, first.id(), 1)
            .unwrap()
            .is_some()
    );

    assert_eq!(a.settle(&report), crate::Settlement::default());
    assert!(SharedKeyStore::load(&*shared, first.id(), 1).unwrap().is_none());
    assert!(
        crate::LocalKeyStore::load(&a.keys, first.id(), 1)
            .unwrap()
            .is_none()
    );
}

#[test]
fn a_shared_item_that_survives_its_delete_keeps_the_old_epoch_for_a_retry() {
    let world = World::new();
    let shared = Arc::new(Flaky::new());
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    let first = a.engine.vault().clone();
    shared
        .inner
        .store_without_replacing(first.id(), 1, first.key())
        .unwrap();
    a.shared = Some(shared.clone() as Arc<dyn SharedKeyStore>);
    b.shared = Some(shared.clone() as Arc<dyn SharedKeyStore>);
    sync_all(&mut [&mut a, &mut b]);
    a.rotate(&world, &new_passphrase()).unwrap();
    a.sync();
    b.adopt(&world, &new_passphrase()).unwrap();
    sync_all(&mut [&mut a, &mut b]);
    let report = a.sync();
    assert!(report.every_device_at_epoch);

    shared.pinned_elsewhere.store(true, Ordering::SeqCst);
    let settlement = a.settle(&report);
    assert_eq!(settlement.remaining, [1]);
    assert!(
        settlement
            .problem
            .as_deref()
            .unwrap()
            .contains("still in iCloud Keychain"),
        "{settlement:?}"
    );
    assert!(
        crate::LocalKeyStore::load(&a.keys, first.id(), 1)
            .unwrap()
            .is_some(),
        "the local copy stays until the shared item is really gone"
    );

    shared.pinned_elsewhere.store(false, Ordering::SeqCst);
    assert_eq!(a.settle(&report), crate::Settlement::default());
    assert!(SharedKeyStore::load(&*shared, first.id(), 1).unwrap().is_none());
}

#[test]
fn the_shared_item_of_an_older_epoch_waits_until_every_mac_has_moved() {
    let world = World::new();
    let shared = Arc::new(MemoryKeys::default());
    let mut a = world.first("a");
    let mut b = world.joiner("b");
    let first = a.engine.vault().clone();
    shared
        .store_without_replacing(first.id(), 1, first.key())
        .unwrap();
    a.shared = Some(shared.clone() as Arc<dyn SharedKeyStore>);
    b.shared = Some(shared.clone() as Arc<dyn SharedKeyStore>);
    sync_all(&mut [&mut a, &mut b]);
    a.rotate(&world, &new_passphrase()).unwrap();
    let report = a.sync();
    assert!(!report.every_device_at_epoch);
    let settlement = a.settle(&report);
    assert_eq!(settlement.remaining, [1]);
    assert!(SharedKeyStore::load(&*shared, first.id(), 1).unwrap().is_some());
    assert!(
        crate::LocalKeyStore::load(&a.keys, first.id(), 1)
            .unwrap()
            .is_some(),
        "the local copy stays while the shared item does"
    );

    b.adopt(&world, &Passphrase::entered("not needed with the item"))
        .ok();
    sync_all(&mut [&mut a, &mut b]);
    let report = a.sync();
    assert!(report.every_device_at_epoch);
    assert_eq!(a.settle(&report), crate::Settlement::default());
    assert!(SharedKeyStore::load(&*shared, first.id(), 1).unwrap().is_none());
}
