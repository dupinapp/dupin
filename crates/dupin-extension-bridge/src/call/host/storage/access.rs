use std::sync::Arc;

use dupin_broker::{Permit, Request, Scope, StorageOp};
use dupin_host_services::effects::{Effect, Handler};

use crate::call::authority::revoked;
use crate::call::blob_handle;
use crate::call::host::Host;
use crate::call::storage::{Clear, DeleteRecord, Usage};
use crate::storage::{Namespace, Reader};
use crate::watch::WatchedFile;
use crate::{Asker, Failure, PackageAccess, failure_for};

impl Host<'_> {
    fn open_storage(&self, op: StorageOp) -> Result<(Permit, Arc<Namespace>), Failure> {
        let permit = self.access.permit(&Request::Storage { op }, self.asker)?;
        let store = self.access.open_namespace(&permit)?;
        Ok((permit, store))
    }

    pub(super) fn read_storage<T>(
        &self,
        read: impl FnOnce(Reader<'_>) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        let (permit, namespace) = self.open_storage(StorageOp::Read)?;
        let value = read(namespace.reader())?;
        self.access.release(&permit, self.asker)?;
        Ok(value)
    }

    pub(super) fn put_record(
        &self,
        key: Option<&str>,
        record: dupin_storage::NewRecord,
        candidates: &[dupin_storage::Cursor],
    ) -> Result<dupin_storage::Record, Failure> {
        let (permit, namespace) = self.open_storage(StorageOp::Write)?;
        self.access.perform(&permit, self.asker, || {
            namespace.with(|store| store.put_evicting(key, record, candidates))
        })
    }
}

impl Handler<DeleteRecord> for Host<'_> {
    fn handle(&self, delete: DeleteRecord) -> Result<bool, Failure> {
        let (permit, namespace) = self.open_storage(StorageOp::Delete)?;
        self.access.perform(&permit, self.asker, || {
            namespace.with(|store| store.delete_if_current(&delete.id, delete.version))
        })
    }
}

impl Handler<Clear> for Host<'_> {
    fn handle(&self, _: Clear) -> Result<(), Failure> {
        let (permit, namespace) = self.open_storage(StorageOp::Delete)?;
        self.access.perform(&permit, self.asker, || {
            namespace.with(dupin_storage::Store::clear)
        })
    }
}

impl Handler<Usage> for Host<'_> {
    fn handle(&self, _: Usage) -> <Usage as Effect>::Output {
        let (permit, namespace) = self.open_storage(StorageOp::Read)?;
        let (checkpoint, usage) = namespace.reader().checkpoint()?;
        self.access.release(&permit, self.asker)?;
        Ok((checkpoint, usage, storage_limits(&permit)?))
    }
}

impl PackageAccess {
    fn open_namespace(&self, permit: &Permit) -> Result<Arc<Namespace>, Failure> {
        let storage = &self.bridge.services.storage;
        let synced = storage.synced_name(&self.package).filter(|_| {
            let state = self.bridge.lock();
            matches!(
                state.broker.check_unrecorded(
                    &self.package,
                    &self.revision,
                    &Request::StorageSync,
                    self.trigger
                ),
                dupin_broker::Decision::Allow(_)
            )
        });
        storage.open(&self.namespace, storage_limits(permit)?, synced.as_deref())
    }

    pub(crate) fn file_handle(&self, file: WatchedFile<'_>) -> Option<String> {
        let permit = {
            let state = self.bridge.lock();
            if file.watch().package() != &self.package
                || !state.broker.validate_for(file.watch(), self.generation)
            {
                return None;
            }
            match state.broker.check_unrecorded(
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
        namespace.issue_file_handle(file).ok()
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
            match state.broker.check_unrecorded(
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
                let bytes = namespace.reader().attachments().blob(&handle)?;
                self.release(&permit, Asker::dupin())?;
                read(crate::ImageData::Bytes(bytes.as_ref()))
            }
            crate::ImageRef::File { path, handle } => {
                if !namespace.reader().attachments().matches_file(path, handle)? {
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

fn storage_limits(permit: &Permit) -> Result<dupin_storage::Limits, Failure> {
    match permit.scope() {
        Scope::Storage {
            quota_bytes,
            retention_days,
        } => Ok(crate::storage::limits(*quota_bytes, *retention_days)),
        _ => Err(Failure::new("failed", "the permit isn't for storage")),
    }
}
