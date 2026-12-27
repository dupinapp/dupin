use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};

use dupin_broker::{ClipboardAccess, Decision, Generation, PackageId, Permit, Request, Trigger};
use dupin_host_services::clipboard::MAX_TEXT_BYTES;
use serde_json::Value;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;

use crate::services::Subscription;
use crate::{Inner, Session};

const MAX_EVENT_TEXT_BYTES: usize = 64 * 1024;

pub(crate) struct Staged {
    pub generation: Generation,
    pub token: String,
    pub bytes: Arc<Vec<u8>>,
}

pub(crate) type Deliver = Arc<dyn Fn(Value, Session) + Send + Sync>;

#[derive(Default)]
pub(crate) struct Watches {
    entries: Mutex<HashMap<PackageId, Watch>>,
    next_blob: AtomicU64,
}

struct Watch {
    deliver: Deliver,
    active: Option<(Permit, Subscription)>,
    slot: Arc<Slot>,
}

#[derive(Default)]
struct Slot {
    latest: Mutex<Option<(Permit, Value)>>,
    busy: AtomicBool,
}

impl Watches {
    pub(crate) fn register(&self, id: PackageId, deliver: Deliver) {
        let mut entries = self.lock();
        if let Some(watch) = entries.get_mut(&id) {
            watch.deliver = deliver;
            return;
        }
        entries.insert(
            id,
            Watch {
                deliver,
                active: None,
                slot: Arc::default(),
            },
        );
    }

    pub(crate) fn unregister(&self, id: &PackageId) {
        self.lock().remove(id);
    }

    fn handler(&self, permit: &Permit, slot: &Arc<Slot>) -> Option<Deliver> {
        let entries = self.lock();
        let watch = entries.get(permit.package())?;
        (Arc::ptr_eq(slot, &watch.slot) && watch.active.as_ref()?.0 == *permit).then(|| watch.deliver.clone())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<PackageId, Watch>> {
        self.entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl Inner {
    pub(crate) fn refresh_watches(self: &Arc<Self>) {
        let ids: Vec<_> = self.watches.lock().keys().cloned().collect();
        for id in ids {
            let permit = {
                let state = self.lock();
                state.broker.revision(&id).and_then(|revision| {
                    match state.broker.check(
                        &id,
                        revision,
                        &Request::Clipboard(ClipboardAccess::Watch),
                        Trigger::Background,
                    ) {
                        Decision::Allow(permit) => Some(permit),
                        _ => None,
                    }
                })
            };
            let mut entries = self.watches.lock();
            let Some(watch) = entries.get_mut(&id) else {
                continue;
            };
            match permit {
                None => watch.active = None,
                Some(permit) if watch.active.as_ref().is_some_and(|(held, _)| *held == permit) => {}
                Some(permit) => {
                    watch.active = None;
                    let changed = changed(Arc::downgrade(self), permit.clone(), watch.slot.clone());
                    match self.services.clipboard.watch(changed) {
                        Ok(subscription) => watch.active = Some((permit, subscription)),
                        Err(_) => watch.active = None,
                    }
                }
            }
        }
    }

    fn still_holds(self: &Arc<Self>, permit: &Permit) -> bool {
        self.sync();
        self.lock().broker.validate(permit)
    }

    fn captured(self: &Arc<Self>, permit: &Permit, mut event: Value) -> Option<Value> {
        self.sync();
        let state = self.lock();
        if !state.broker.validate(permit) {
            return None;
        }
        if let Some(Value::String(text)) = event.get_mut("text")
            && text.len() > MAX_EVENT_TEXT_BYTES
        {
            let id = permit.package();
            let revision = state.broker.revision(id)?;
            if text.len() > MAX_TEXT_BYTES
                || !matches!(
                    state.broker.check(
                        id,
                        revision,
                        &Request::Clipboard(ClipboardAccess::FullText),
                        Trigger::Background
                    ),
                    Decision::Allow(_)
                )
            {
                text.truncate(text.floor_char_boundary(MAX_EVENT_TEXT_BYTES));
                event["truncated"] = true.into();
            }
        }
        Some(event)
    }

    fn prepared(
        &self,
        permit: &Permit,
        slot: &Arc<Slot>,
        session: &Session,
        mut event: Value,
    ) -> Option<Value> {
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
            let mut clips = self.clips.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            self.watches.handler(permit, slot)?;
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
                    && let Some(handle) = session.file_handle(path)
                {
                    file["handle"] = handle.into();
                }
            }
        }
        Some(event)
    }
}

fn changed(inner: Weak<Inner>, permit: Permit, slot: Arc<Slot>) -> Box<dyn Fn(Value) + Send + Sync> {
    Box::new(move |event| {
        let Some(bridge) = inner.upgrade() else { return };
        let Some(event) = bridge.captured(&permit, event) else {
            return;
        };
        *slot
            .latest
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some((permit.clone(), event));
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
                    let Some((permit, event)) = next else {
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
                    let Some(session) = bridge.session(permit.package(), Trigger::Background) else {
                        continue;
                    };
                    if session.generation != permit.generation() || !bridge.still_holds(&permit) {
                        continue;
                    }
                    let Some(event) = bridge.prepared(&permit, &slot, &session, event) else {
                        continue;
                    };
                    if bridge.still_holds(&permit)
                        && let Some(deliver) = bridge.watches.handler(&permit, &slot)
                    {
                        deliver(event, session);
                    }
                }
            });
        if started.is_err() {
            slot.busy.store(false, Ordering::Release);
        }
    })
}
