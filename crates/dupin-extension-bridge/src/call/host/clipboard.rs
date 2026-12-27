use dupin_broker::{ClipboardAccess, Request, StorageOp};
use dupin_host_services::clipboard::Write;
use dupin_host_services::effects::Handler;
use serde_json::Value;

use super::Host;
use crate::Failure;
use crate::call::clipboard::{self, BlobKind, Copy, Read};
use crate::call::storage::{blob_handle, handle_for};
use crate::storage::Namespace;

impl Host<'_> {
    fn read_storage<T>(&self, read: impl FnOnce(&Namespace) -> Result<T, Failure>) -> Result<T, Failure> {
        let (permit, namespace) = self.session.open_storage(StorageOp::Read, self.asker)?;
        let value = read(&namespace)?;
        self.session.release(&permit, self.asker)?;
        Ok(value)
    }
}

impl Handler<Read> for Host<'_> {
    fn handle(&self, _: Read) -> Result<Option<Value>, Failure> {
        self.read(Request::Clipboard(ClipboardAccess::Read), |services| {
            services.clipboard.read()
        })
    }
}

impl Handler<Copy> for Host<'_> {
    fn handle(&self, copy: Copy) -> Result<(), Failure> {
        let session = self.session;
        let asker = self.asker;
        let clipboard = &session.bridge.services.clipboard;
        let permit = session.permit(&Request::Clipboard(ClipboardAccess::Write), asker)?;
        let content = match copy {
            Copy::Text(text) => Write::Text(text),
            Copy::Blob(kind, blob) => {
                let handle = blob_handle(&blob, "`blob` is a stored blob's handle")?;
                let data = self.read_storage(|namespace| namespace.with(|store| store.read_blob(&handle)))?;
                if matches!(kind, BlobKind::Text) {
                    let text =
                        std::str::from_utf8(&data).map_err(|_| Failure::invalid("text must be UTF-8"))?;
                    clipboard::check_text(text)?;
                    Write::Text(text.to_owned())
                } else {
                    Write::image(data.to_vec())?
                }
            }
            Copy::Files(files) => self.read_storage(|namespace| {
                let paths = files
                    .into_iter()
                    .map(|file| {
                        let expected = namespace.with(|store| Ok(handle_for(store, &file.path)))?;
                        if expected != file.handle {
                            return Err(Failure::new(
                                "out-of-scope",
                                "only files a clipboard watch delivered, with their handles, can be copied",
                            ));
                        }
                        Ok(std::path::PathBuf::from(file.path))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Write::copied_files(paths).map_err(Failure::from)
            })?,
        };
        session.effect(&permit, asker, |authority| clipboard.write(content, authority))
    }
}
