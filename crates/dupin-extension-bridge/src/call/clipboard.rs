use dupin_host_services::clipboard::MAX_TEXT_BYTES;
use dupin_host_services::effects::{Effect, Handler};
use serde::Deserialize;
use serde_json::Value;

use super::{Nothing, bounded, decode};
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

pub(super) fn read(host: &impl Handler<Read>, args: &[u8]) -> Result<Value, Failure> {
    let Nothing {} = decode(args)?;
    Ok(host.handle(Read)?.unwrap_or(Value::Null))
}

pub(super) fn write(host: &impl Handler<Copy>, args: &[u8]) -> Result<Value, Failure> {
    host.handle(decode::<ClipWrite>(args)?.validate()?)?;
    Ok(Value::Null)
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

pub(super) fn check_text(text: &str) -> Result<(), Failure> {
    bounded(text, "text", MAX_TEXT_BYTES)?;
    if text.is_empty() {
        return Err(Failure::invalid("the text is empty"));
    }
    Ok(())
}
