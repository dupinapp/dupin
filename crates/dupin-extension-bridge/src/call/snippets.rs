use dupin_host_services::effects::{Effect, Handler};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Op, bounded};
use crate::services::{Failure, SnippetDraft};

const MAX_FIELD_BYTES: usize = 1024;
const MAX_TEXT_BYTES: usize = 128 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SnippetArgs {
    keyword: String,
    name: Option<String>,
    text: String,
    replaces: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Keyword {
    keyword: String,
}

pub(super) struct Save {
    pub(super) draft: SnippetDraft,
    pub(super) replaces: Option<String>,
}

impl Effect for Save {
    type Output = Result<Value, Failure>;
}

pub(super) struct Delete(pub(super) String);

impl Effect for Delete {
    type Output = Result<bool, Failure>;
}

pub(super) fn call(host: &(impl Handler<Save> + Handler<Delete>), op: &Op<'_>) -> Result<Value, Failure> {
    match op.method {
        "save" => {
            let SnippetArgs {
                keyword,
                name,
                text,
                replaces,
            } = op.decode()?;
            bounded(&keyword, "keyword", MAX_FIELD_BYTES)?;
            bounded(name.as_deref().unwrap_or_default(), "name", MAX_FIELD_BYTES)?;
            bounded(&text, "text", MAX_TEXT_BYTES)?;
            bounded(
                replaces.as_deref().unwrap_or_default(),
                "replaces",
                MAX_FIELD_BYTES,
            )?;
            host.handle(Save {
                draft: SnippetDraft { keyword, name, text },
                replaces,
            })
        }
        "delete" => {
            let Keyword { keyword } = op.decode()?;
            bounded(&keyword, "keyword", MAX_FIELD_BYTES)?;
            Ok(json!({ "deleted": host.handle(Delete(keyword))? }))
        }
        _ => Err(op.unknown()),
    }
}
