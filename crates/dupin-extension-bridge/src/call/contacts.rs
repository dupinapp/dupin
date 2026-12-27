use dupin_host_services::contacts::{MAX_ID_BYTES, Start};
use dupin_host_services::effects::{Effect, Handler};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Op, bounded};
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

pub(super) fn call(host: &(impl Handler<List> + Handler<Get>), op: &Op<'_>) -> Result<Value, Failure> {
    match op.method {
        "list" => {
            let ContactsPage { after, offset, limit } = op.decode()?;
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
        "get" => {
            let ContactId { id } = op.decode()?;
            bounded(&id, "id", MAX_ID_BYTES)?;
            Ok(json!({ "contact": host.handle(Get(id))? }))
        }
        _ => Err(op.unknown()),
    }
}

pub(super) fn contact_links(contact: &Value) -> impl Iterator<Item = &str> {
    let entries = |field: &'static str| contact.get(field).and_then(Value::as_array).into_iter().flatten();
    contact
        .get("link")
        .into_iter()
        .chain(entries("emails").filter_map(|email| email.get("url")))
        .chain(entries("phones").flat_map(|phone| phone.get("url").into_iter().chain(phone.get("facetime"))))
        .filter_map(Value::as_str)
}
