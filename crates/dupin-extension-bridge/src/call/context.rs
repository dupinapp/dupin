use dupin_host_services::effects::{Effect, Handler};
use serde_json::{Value, json};

use super::{Nothing, Op};
use crate::services::Failure;

pub(super) struct Frontmost;

impl Effect for Frontmost {
    type Output = Result<Value, Failure>;
}

pub(super) struct Document;

impl Effect for Document {
    type Output = Result<Value, Failure>;
}

pub(super) fn frontmost(host: &impl Handler<Frontmost>, op: &Op<'_>) -> Result<Value, Failure> {
    let Nothing {} = op.decode()?;
    Ok(json!({ "app": host.handle(Frontmost)? }))
}

pub(super) fn document(host: &impl Handler<Document>, op: &Op<'_>) -> Result<Value, Failure> {
    let Nothing {} = op.decode()?;
    Ok(json!({ "document": host.handle(Document)? }))
}
