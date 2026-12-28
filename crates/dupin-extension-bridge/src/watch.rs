use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};

use dupin_broker::{ClipboardAccess, Decision, Generation, PackageId, Permit, Request, Revision, Trigger};
use dupin_host_services::clipboard::MAX_TEXT_BYTES;
use serde_json::Value;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;

use crate::services::Subscription;
use crate::{Inner, PackageAccess};

const MAX_EVENT_TEXT_BYTES: usize = 64 * 1024;

pub(crate) struct WatchedFile<'a> {
    watch: &'a Permit,
    path: &'a str,
}

impl WatchedFile<'_> {
    pub(crate) fn watch(&self) -> &Permit {
        self.watch
    }

    pub(crate) fn path(&self) -> &str {
        self.path
    }
}

struct Staged {
    generation: Generation,
    token: String,
    bytes: Arc<Vec<u8>>,
}

pub(crate) type Deliver = Arc<dyn Fn(Value, PackageAccess) + Send + Sync>;

#[derive(Default)]
pub(crate) struct Watches {
    entries: Mutex<HashMap<PackageId, Watch>>,
    clips: Mutex<HashMap<PackageId, Staged>>,
    next_blob: AtomicU64,
}

#[derive(PartialEq, Eq)]
struct Access {
    permit: Permit,
    fulltext: bool,
}

struct Watch {
    revision: Revision,
    deliver: Deliver,
    active: Option<(Arc<Access>, Subscription)>,
    slot: Arc<Slot>,
}

#[derive(Default)]
struct Slot {
    latest: Mutex<Option<(Arc<Access>, Value)>>,
    busy: AtomicBool,
}

impl Watches {
    pub(crate) fn register(&self, id: PackageId, revision: Revision, deliver: Deliver) {
        let mut entries = self.lock();
        if let Some(watch) = entries.get_mut(&id)
            && watch.revision == revision
        {
            watch.deliver = deliver;
            return;
        }
        entries.insert(
            id,
            Watch {
                revision,
                deliver,
                active: None,
                slot: Arc::default(),
            },
        );
    }

    pub(crate) fn unregister(&self, id: &PackageId) {
        let mut clips = self.clips();
        self.lock().remove(id);
        clips.remove(id);
    }

    pub(crate) fn clip(&self, id: &PackageId, generation: Generation, token: &str) -> Option<Arc<Vec<u8>>> {
        self.clips()
            .get(id)
            .filter(|clip| clip.generation == generation && clip.token == token)
            .map(|clip| clip.bytes.clone())
    }

    fn clips(&self) -> std::sync::MutexGuard<'_, HashMap<PackageId, Staged>> {
        self.clips.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn handler(&self, access: &Arc<Access>) -> Option<Deliver> {
        let entries = self.lock();
        let watch = entries.get(access.permit.package())?;
        Arc::ptr_eq(&watch.active.as_ref()?.0, access).then(|| watch.deliver.clone())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<PackageId, Watch>> {
        self.entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl Inner {
    pub(crate) fn refresh_watches(self: &Arc<Self>) {
        let mut entries = self.watches.lock();
        for (id, watch) in entries.iter_mut() {
            let access = {
                let state = self.lock();
                let check = |access| {
                    state.broker.check_unrecorded(
                        id,
                        &watch.revision,
                        &Request::Clipboard(access),
                        Trigger::Background,
                    )
                };
                match check(ClipboardAccess::Watch) {
                    Decision::Allow(permit) => Some(Access {
                        permit,
                        fulltext: matches!(check(ClipboardAccess::FullText), Decision::Allow(_)),
                    }),
                    _ => None,
                }
            };
            if watch.active.as_ref().map(|(held, _)| held.as_ref()) == access.as_ref() {
                continue;
            }
            watch.active = None;
            if let Some(access) = access {
                let access = Arc::new(access);
                let changed = changed(Arc::downgrade(self), access.clone(), watch.slot.clone());
                if let Ok(subscription) = self.services.clipboard.watch(changed) {
                    watch.active = Some((access, subscription));
                }
            }
        }
    }

    fn still_holds(self: &Arc<Self>, permit: &Permit) -> bool {
        self.sync();
        self.lock().broker.validate(permit)
    }

    fn captured(self: &Arc<Self>, access: &Access, mut event: Value) -> Option<Value> {
        if !self.still_holds(&access.permit) {
            return None;
        }
        if let Some(Value::String(text)) = event.get_mut("text")
            && text.len() > MAX_EVENT_TEXT_BYTES
            && (text.len() > MAX_TEXT_BYTES || !access.fulltext)
        {
            text.truncate(text.floor_char_boundary(MAX_EVENT_TEXT_BYTES));
            event["truncated"] = true.into();
        }
        Some(event)
    }

    fn prepared(&self, access: &Arc<Access>, package: &PackageAccess, mut event: Value) -> Option<Value> {
        let permit = &access.permit;
        let id = permit.package();
        let bytes = if let Some(data) = event.as_object_mut().and_then(|event| event.remove("data")) {
            data.as_str().and_then(|data| BASE64.decode(data).ok())
        } else {
            event
                .get("text")
                .and_then(Value::as_str)
                .filter(|text| text.len() > MAX_EVENT_TEXT_BYTES)
                .map(|text| text.as_bytes().to_vec())
        };
        {
            let mut clips = self.watches.clips();
            self.watches.handler(access)?;
            if let Some(bytes) = bytes {
                let serial = self.watches.next_blob.fetch_add(1, Ordering::Relaxed);
                let token = format!("clip:{serial}");
                event["size"] = bytes.len().into();
                event["blob"] = token.clone().into();
                clips.insert(
                    id.clone(),
                    Staged {
                        generation: permit.generation(),
                        token,
                        bytes: Arc::new(bytes),
                    },
                );
            } else {
                clips.remove(id);
            }
        }
        if let Some(Value::Array(files)) = event.get_mut("files") {
            for file in files {
                if let Some(path) = file.get("path").and_then(Value::as_str)
                    && let Some(handle) = package.file_handle(WatchedFile { watch: permit, path })
                {
                    file["handle"] = handle.into();
                }
            }
        }
        Some(event)
    }
}

fn changed(inner: Weak<Inner>, access: Arc<Access>, slot: Arc<Slot>) -> Box<dyn Fn(Value) + Send + Sync> {
    Box::new(move |event| {
        let Some(bridge) = inner.upgrade() else { return };
        let Some(event) = bridge.captured(&access, event) else {
            return;
        };
        {
            let mut latest = slot
                .latest
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if bridge.watches.handler(&access).is_none() {
                return;
            }
            *latest = Some((access.clone(), event));
        }
        if slot.busy.swap(true, Ordering::AcqRel) {
            return;
        }
        let (inner, delivering) = (inner.clone(), slot.clone());
        let started = std::thread::Builder::new()
            .name("extension-clipboard-watch".into())
            .spawn(move || {
                let slot = delivering;
                loop {
                    let next = slot
                        .latest
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner())
                        .take();
                    let Some((access, event)) = next else {
                        slot.busy.store(false, Ordering::Release);
                        let landed_meanwhile = slot
                            .latest
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner())
                            .is_some();
                        if !landed_meanwhile || slot.busy.swap(true, Ordering::AcqRel) {
                            return;
                        }
                        continue;
                    };
                    let Some(bridge) = inner.upgrade() else { return };
                    let permit = &access.permit;
                    let Some(package) = bridge.access(permit.package(), Trigger::Background) else {
                        continue;
                    };
                    if package.generation != permit.generation() || !bridge.still_holds(permit) {
                        continue;
                    }
                    let Some(event) = bridge.prepared(&access, &package, event) else {
                        continue;
                    };
                    if bridge.still_holds(permit)
                        && let Some(deliver) = bridge.watches.handler(&access)
                    {
                        deliver(event, package);
                    }
                }
            });
        if started.is_err() {
            slot.busy.store(false, Ordering::Release);
        }
    })
}
