use dupin_broker::ScopeName;
use dupin_host_services::effects::{Effect, Handler};
use serde::Deserialize;
use serde_json::Value;

use super::{Op, bounded, scope_name};
use crate::services::Failure;

const MAX_PATH_BYTES: usize = 4096;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FilesArgs {
    scope: String,
    #[serde(default)]
    path: String,
    limit: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RootArgs {
    scope: String,
}

pub(super) struct Target {
    pub(super) scope: ScopeName,
    pub(super) path: String,
    pub(super) limit: Option<u64>,
}

impl Target {
    fn decode(op: &Op<'_>) -> Result<Self, Failure> {
        let FilesArgs { scope, path, limit } = op.decode()?;
        let scope = scope_name(&scope)?;
        bounded(&path, "path", MAX_PATH_BYTES)?;
        Ok(Self { scope, path, limit })
    }
}

pub(super) enum Query {
    Read(Target),
    List(Target),
    Root(ScopeName),
}

impl Effect for Query {
    type Output = Result<Value, Failure>;
}

pub(super) fn call(host: &impl Handler<Query>, op: &Op<'_>) -> Result<Value, Failure> {
    host.handle(match op.method {
        "read" => Query::Read(Target::decode(op)?),
        "list" => Query::List(Target::decode(op)?),
        "root" => Query::Root(scope_name(&op.decode::<RootArgs>()?.scope)?),
        _ => return Err(op.unknown()),
    })
}
