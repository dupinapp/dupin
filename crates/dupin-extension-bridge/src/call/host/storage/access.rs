use std::sync::Arc;

use dupin_broker::{Permit, Request, Scope, StorageOp};

use super::handle_for;
use crate::call::authority::revoked;
use crate::call::host::Host;
use crate::call::storage::blob_handle;
use crate::storage::Namespace;
use crate::{Asker, Failure, Session, failure_for};

impl Host<'_> {
    pub(super) fn open_storage(&self, op: StorageOp) -> Result<(Permit, Arc<Namespace>), Failure> {
        let permit = self.session.permit(&Request::Storage { op }, self.asker)?;
        let store = self.session.open_namespace(&permit)?;
        Ok((permit, store))
    }
}

impl Session {
    fn open_namespace(&self, permit: &Permit) -> Result<Arc<Namespace>, Failure> {
        let storage = &self.bridge.services.storage;
        let synced = storage.synced_name(&self.package).filter(|_| {
            let state = self.bridge.lock();
            matches!(
                state
                    .broker
                    .check(&self.package, &self.revision, &Request::StorageSync, self.trigger),
                dupin_broker::Decision::Allow(_)
            )
        });
        storage.open(&self.namespace, storage_limits(permit)?, synced.as_deref())
    }

    pub(crate) fn file_handle(&self, path: &str) -> Option<String> {
        let permit = {
            let state = self.bridge.lock();
            match state.broker.check(
                &self.package,
                &self.revision,
                &Request::Storage { op: StorageOp::Read },
                self.trigger,
            ) {
                dupin_broker::Decision::Allow(permit) => permit,
                _ => return None,
            }
        };
        let namespace = self.open_namespace(&permit).ok()?;
        namespace.with(|store| Ok(handle_for(store, path))).ok()
    }

    pub(crate) fn read_image<R>(
        &self,
        image: &crate::ImageRef<'_>,
        read: impl FnOnce(crate::ImageData<'_>) -> R,
    ) -> Result<R, Failure> {
        let permit = {
            let state = self.bridge.lock();
            if state.broker.generation(&self.package) != Some(self.generation) {
                return Err(revoked());
            }
            match state.broker.check(
                &self.package,
                &self.revision,
                &Request::Storage { op: StorageOp::Read },
                self.trigger,
            ) {
                dupin_broker::Decision::Allow(permit) => permit,
                dupin_broker::Decision::Deny(denial) => return Err(failure_for(&denial)),
                dupin_broker::Decision::NeedsConsent(_) => {
                    return Err(
                        Failure::new("needs-consent", "the package may not read its storage yet")
                            .scope("storage"),
                    );
                }
            }
        };
        let namespace = self.open_namespace(&permit)?;
        let result = match image {
            crate::ImageRef::Blob(handle) => {
                let handle = blob_handle(handle, "not a blob handle")?;
                let bytes = namespace.with(|store| store.read_blob(&handle))?;
                self.release(&permit, Asker::dupin())?;
                read(crate::ImageData::Bytes(&bytes))
            }
            crate::ImageRef::File { path, handle } => {
                let expected = namespace.with(|store| Ok(handle_for(store, path)))?;
                if expected != *handle {
                    return Err(Failure::new(
                        "out-of-scope",
                        "only files a clipboard watch delivered, with their handles, can be drawn",
                    ));
                }
                self.release(&permit, Asker::dupin())?;
                read(crate::ImageData::File(std::path::Path::new(path)))
            }
        };
        Ok(result)
    }
}

pub(super) fn storage_limits(permit: &Permit) -> Result<dupin_storage::Limits, Failure> {
    match permit.scope() {
        Scope::Storage {
            quota_bytes,
            retention_days,
        } => Ok(crate::storage::limits(*quota_bytes, *retention_days)),
        _ => Err(Failure::new("failed", "the permit isn't for storage")),
    }
}
