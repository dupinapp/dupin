use dupin_broker::StorageOp;
use dupin_host_services::effects::Handler;
use dupin_storage::Store;

use super::Host;
use crate::Failure;
use crate::call::storage::{Clear, DeleteRecord, Write, new_record};

impl Host<'_> {
    fn remove_from_storage<T>(
        &self,
        remove: impl FnOnce(&Store) -> Result<T, dupin_storage::Error>,
    ) -> Result<T, Failure> {
        let (permit, namespace) = self.session.open_storage(StorageOp::Delete, self.asker)?;
        self.session
            .perform(&permit, self.asker, || namespace.with(remove))
    }
}

impl Handler<Write> for Host<'_> {
    fn handle(&self, write: Write) -> Result<dupin_storage::Record, Failure> {
        let record = new_record(write.data, write.blobs, |token| self.session.clip(token))?;
        let (permit, namespace) = self.session.open_storage(StorageOp::Write, self.asker)?;
        self.session.perform(&permit, self.asker, || {
            namespace.with(|store| store.put_evicting(write.key.as_deref(), record, &write.candidates))
        })
    }
}

impl Handler<DeleteRecord> for Host<'_> {
    fn handle(&self, delete: DeleteRecord) -> Result<bool, Failure> {
        self.remove_from_storage(|store| store.delete_if_current(&delete.id, delete.version))
    }
}

impl Handler<Clear> for Host<'_> {
    fn handle(&self, _: Clear) -> Result<(), Failure> {
        self.remove_from_storage(Store::clear)
    }
}
