mod access;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use dupin_host_services::effects::Handler;

use super::Host;
use crate::Failure;
use crate::call::storage::{Get, List, MAX_PAGE_BYTES, ReadBlob, Since, Write, new_record};
use crate::storage::Attachments;

impl Host<'_> {
    pub(super) fn read_attachments<T>(
        &self,
        read: impl FnOnce(Attachments<'_>) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        self.read_storage(|reader| read(reader.attachments()))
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
        self.put_record(write.key.as_deref(), record, &write.candidates)
    }
}

impl Handler<Get> for Host<'_> {
    fn handle(&self, Get(id): Get) -> Result<Option<dupin_storage::Record>, Failure> {
        self.read_storage(|reader| reader.get(&id))
    }
}

impl Handler<List> for Host<'_> {
    fn handle(&self, list: List) -> Result<dupin_storage::Page, Failure> {
        self.read_storage(|reader| reader.list(list.before.as_ref(), list.limit, list.oldest_first))
    }
}

impl Handler<Since> for Host<'_> {
    fn handle(&self, request: Since) -> Result<Option<dupin_storage::Changes>, Failure> {
        self.read_storage(|reader| reader.changes(&request.since, MAX_PAGE_BYTES))
    }
}

impl Handler<ReadBlob> for Host<'_> {
    fn handle(&self, ReadBlob(handle): ReadBlob) -> Result<String, Failure> {
        let bytes = self.read_attachments(|attachments| attachments.blob(&handle))?;
        Ok(BASE64.encode(bytes))
    }
}
