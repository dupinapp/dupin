use dupin_host_services::effects::{Effect, Handler};
use dupin_host_services::reminders::MAX_ID_BYTES;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{bounded, decode};
use crate::services::Failure;

const MAX_QUERY_BYTES: usize = 4 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Read {
    pub(super) query: Option<String>,
    pub(super) completed_days: Option<u32>,
    pub(super) limit: Option<u64>,
}

impl Effect for Read {
    type Output = Result<Value, Failure>;
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReminderId {
    id: String,
}

pub(super) struct Complete(pub(super) String);

impl Effect for Complete {
    type Output = Result<bool, Failure>;
}

pub(super) fn list(host: &impl Handler<Read>, args: &[u8]) -> Result<Value, Failure> {
    let read: Read = decode(args)?;
    if let Some(query) = &read.query {
        bounded(query, "query", MAX_QUERY_BYTES)?;
    }
    Ok(json!({ "reminders": host.handle(read)? }))
}

pub(super) fn complete(host: &impl Handler<Complete>, args: &[u8]) -> Result<Value, Failure> {
    let ReminderId { id } = decode(args)?;
    bounded(&id, "id", MAX_ID_BYTES)?;
    Ok(json!({ "completed": host.handle(Complete(id))? }))
}
