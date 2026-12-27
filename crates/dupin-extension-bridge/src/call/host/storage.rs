use dupin_broker::StorageOp;
use dupin_host_services::effects::Handler;

use super::Host;
use crate::Failure;
use crate::call::storage::{Write, new_record};

impl Handler<Write> for Host<'_> {
    fn handle(&self, write: Write) -> Result<dupin_storage::Record, Failure> {
        let record = new_record(write.data, write.blobs, |token| self.session.clip(token))?;
        let (permit, namespace) = self.session.open_storage(StorageOp::Write, self.asker)?;
        self.session.perform(&permit, self.asker, || {
            namespace.with(|store| store.put_evicting(write.key.as_deref(), record, &write.candidates))
        })
    }
}
