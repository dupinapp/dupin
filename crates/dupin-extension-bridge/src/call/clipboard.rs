use std::sync::Arc;

use dupin_host_services::clipboard::MAX_TEXT_BYTES;
use dupin_host_services::effects::{Effect, Handler};
use serde::Deserialize;
use serde_json::Value;

use super::{Nothing, Op, bounded};
use crate::Session;
use crate::services::Failure;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClipWrite {
    #[serde(rename = "type")]
    kind: Option<String>,
    text: Option<String>,
    blob: Option<String>,
    files: Option<Vec<FileWrite>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FileWrite {
    pub(super) path: String,
    pub(super) handle: String,
}

pub(super) struct Read;

impl Effect for Read {
    type Output = Result<Option<Value>, Failure>;
}

pub(super) enum BlobKind {
    Text,
    Image,
}

pub(super) enum Copy {
    Text(String),
    Blob(BlobKind, String),
    Files(Vec<FileWrite>),
}

impl Effect for Copy {
    type Output = Result<(), Failure>;
}

pub(super) fn call(host: &(impl Handler<Read> + Handler<Copy>), op: &Op<'_>) -> Result<Value, Failure> {
    match op.method {
        "read" => {
            let Nothing {} = op.decode()?;
            Ok(host.handle(Read)?.unwrap_or(Value::Null))
        }
        "write" => {
            host.handle(op.decode::<ClipWrite>()?.validate()?)?;
            Ok(Value::Null)
        }
        _ => Err(op.unknown()),
    }
}

impl ClipWrite {
    fn validate(self) -> Result<Copy, Failure> {
        let shape = |kind: &str| {
            Failure::invalid(format!(
                "a `{kind}` copy takes only what `clipboard.write` documents for it"
            ))
        };
        match (self.kind.as_deref(), self.text, self.blob, self.files) {
            (None | Some("text"), Some(text), None, None) => {
                check_text(&text)?;
                Ok(Copy::Text(text))
            }
            (Some("text"), None, Some(blob), None) => Ok(Copy::Blob(BlobKind::Text, blob)),
            (Some("image"), None, Some(blob), None) => Ok(Copy::Blob(BlobKind::Image, blob)),
            (Some("files"), None, None, Some(files)) => Ok(Copy::Files(files)),
            (Some(kind @ ("text" | "image" | "files")), ..) => Err(shape(kind)),
            _ => Err(Failure::invalid(
                "write text, a stored text or image blob, or files with their handles",
            )),
        }
    }
}

impl Session {
    pub(super) fn clip(&self, token: &str) -> Result<Arc<Vec<u8>>, Failure> {
        self.bridge
            .clips
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(&self.package)
            .filter(|staged| staged.generation == self.generation && staged.token == token)
            .map(|staged| staged.bytes.clone())
            .ok_or_else(|| Failure::new("not-found", "that clipboard blob is no longer available"))
    }
}

pub(super) fn check_text(text: &str) -> Result<(), Failure> {
    bounded(text, "text", MAX_TEXT_BYTES)?;
    if text.is_empty() {
        return Err(Failure::invalid("the text is empty"));
    }
    Ok(())
}
