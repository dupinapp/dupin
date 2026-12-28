use dupin_host_services::contacts::{MAX_ID_BYTES, Start};
use dupin_host_services::effects::{Effect, Handler};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{bounded, decode};
use crate::services::Failure;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ContactsPage {
    after: Option<String>,
    offset: Option<u32>,
    limit: Option<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ContactId {
    id: String,
}

pub(super) struct List {
    pub(super) start: Start,
    pub(super) limit: Option<usize>,
}

impl Effect for List {
    type Output = Result<Value, Failure>;
}

pub(super) struct Get(pub(super) String);

impl Effect for Get {
    type Output = Result<Value, Failure>;
}

pub(super) fn list(host: &impl Handler<List>, args: &[u8]) -> Result<Value, Failure> {
    let ContactsPage { after, offset, limit } = decode(args)?;
    if let Some(after) = &after {
        bounded(after, "after", MAX_ID_BYTES)?;
    }
    let start = Start {
        after,
        offset: offset.unwrap_or_default() as usize,
    };
    host.handle(List {
        start,
        limit: limit.map(|limit| limit as usize),
    })
}

pub(super) fn get(host: &impl Handler<Get>, args: &[u8]) -> Result<Value, Failure> {
    let ContactId { id } = decode(args)?;
    bounded(&id, "id", MAX_ID_BYTES)?;
    Ok(json!({ "contact": host.handle(Get(id))? }))
}
