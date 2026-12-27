use dupin_broker::{ClipboardAccess, Request};
use dupin_host_services::clipboard::Write;
use dupin_host_services::effects::Handler;
use serde_json::Value;

use super::{Host, read};
use crate::Failure;
use crate::call::blob_handle;
use crate::call::clipboard::{self, BlobKind, Copy, Read};

impl Handler<Read> for Host<'_> {
    fn handle(&self, _: Read) -> Result<Option<Value>, Failure> {
        self.read(read::CLIPBOARD, |clipboard| clipboard.read())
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
                let data = self.read_attachments(|attachments| attachments.blob(&handle))?;
                if matches!(kind, BlobKind::Text) {
                    let text = std::str::from_utf8(data.as_ref())
                        .map_err(|_| Failure::invalid("text must be UTF-8"))?;
                    clipboard::check_text(text)?;
                    Write::Text(text.to_owned())
                } else {
                    Write::image(data.as_ref().to_vec())?
                }
            }
            Copy::Files(files) => self.read_attachments(|attachments| {
                let paths = files
                    .into_iter()
                    .map(|file| {
                        if !attachments.matches_file(&file.path, &file.handle)? {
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
