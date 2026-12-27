use dupin_host_services::effects::{Effect, Handler};
use serde_json::{Value, json};

use super::{Nothing, decode};
use crate::services::Failure;

pub(super) struct Frontmost;

impl Effect for Frontmost {
    type Output = Result<Value, Failure>;
}

pub(super) struct Document;

impl Effect for Document {
    type Output = Result<Value, Failure>;
}

pub(super) fn frontmost(host: &impl Handler<Frontmost>, args: &[u8]) -> Result<Value, Failure> {
    let Nothing {} = decode(args)?;
    Ok(json!({ "app": host.handle(Frontmost)? }))
}

pub(super) fn document(host: &impl Handler<Document>, args: &[u8]) -> Result<Value, Failure> {
    let Nothing {} = decode(args)?;
    Ok(json!({ "document": host.handle(Document)? }))
}
