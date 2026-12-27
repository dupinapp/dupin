mod access;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use dupin_broker::StorageOp;
use dupin_host_services::effects::{Effect, Handler};
use dupin_storage::Store;

use super::Host;
use crate::Failure;
use crate::call::storage::{
    Clear, DeleteRecord, Get, List, MAX_PAGE_BYTES, ReadBlob, Since, Usage, Write, new_record,
};
use crate::storage::Namespace;
use access::storage_limits;

const FILE_HANDLE_PURPOSE: &str = "clipboard file";

pub(super) fn handle_for(store: &Store, path: &str) -> String {
    store.host_tag(FILE_HANDLE_PURPOSE, path)
}

impl Host<'_> {
    pub(super) fn read_storage<T>(
        &self,
        read: impl FnOnce(&Namespace) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        let (permit, namespace) = self.open_storage(StorageOp::Read)?;
        let value = read(&namespace)?;
        self.session.release(&permit, self.asker)?;
        Ok(value)
    }

    fn remove_from_storage<T>(
        &self,
        remove: impl FnOnce(&Store) -> Result<T, dupin_storage::Error>,
    ) -> Result<T, Failure> {
        let (permit, namespace) = self.open_storage(StorageOp::Delete)?;
        self.session
            .perform(&permit, self.asker, || namespace.with(remove))
    }
}

impl Handler<Write> for Host<'_> {
    fn handle(&self, write: Write) -> Result<dupin_storage::Record, Failure> {
        let session = self.session;
        let record = new_record(write.data, write.blobs, |token| {
            session
                .bridge
                .watches
                .clip(&session.package, session.generation, token)
                .ok_or_else(|| Failure::new("not-found", "that clipboard blob is no longer available"))
        })?;
        let (permit, namespace) = self.open_storage(StorageOp::Write)?;
        session.perform(&permit, self.asker, || {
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

impl Handler<Get> for Host<'_> {
    fn handle(&self, Get(id): Get) -> Result<Option<dupin_storage::Record>, Failure> {
        self.read_storage(|namespace| namespace.with(|store| store.get(&id)))
    }
}

impl Handler<List> for Host<'_> {
    fn handle(&self, list: List) -> Result<dupin_storage::Page, Failure> {
        self.read_storage(|namespace| {
            namespace.with(|store| store.list_ordered(list.before.as_ref(), list.limit, list.oldest_first))
        })
    }
}

impl Handler<Since> for Host<'_> {
    fn handle(&self, request: Since) -> Result<Option<dupin_storage::Changes>, Failure> {
        self.read_storage(|namespace| namespace.with(|store| store.changes(&request.since, MAX_PAGE_BYTES)))
    }
}

impl Handler<ReadBlob> for Host<'_> {
    fn handle(&self, ReadBlob(handle): ReadBlob) -> Result<String, Failure> {
        let bytes = self.read_storage(|namespace| namespace.with(|store| store.read_blob(&handle)))?;
        Ok(BASE64.encode(&*bytes))
    }
}

impl Handler<Usage> for Host<'_> {
    fn handle(&self, _: Usage) -> <Usage as Effect>::Output {
        let (permit, namespace) = self.open_storage(StorageOp::Read)?;
        let (checkpoint, usage) = namespace.with(Store::checkpoint)?;
        self.session.release(&permit, self.asker)?;
        Ok((checkpoint, usage, storage_limits(&permit)?))
    }
}
