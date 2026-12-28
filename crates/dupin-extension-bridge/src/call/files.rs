use dupin_broker::ScopeName;
use dupin_host_services::effects::{Effect, Handler};
use serde::Deserialize;
use serde_json::Value;

use super::{bounded, decode, scope_name};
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
    fn decode(args: &[u8]) -> Result<Self, Failure> {
        let FilesArgs { scope, path, limit } = decode(args)?;
        let scope = scope_name(&scope)?;
        bounded(&path, "path", MAX_PATH_BYTES)?;
        Ok(Self { scope, path, limit })
    }
}

pub(super) struct Read(pub(super) Target);

impl Effect for Read {
    type Output = Result<Value, Failure>;
}

pub(super) struct List(pub(super) Target);

impl Effect for List {
    type Output = Result<Value, Failure>;
}

pub(super) struct Root(pub(super) ScopeName);

impl Effect for Root {
    type Output = Result<Value, Failure>;
}

pub(super) fn read(host: &impl Handler<Read>, args: &[u8]) -> Result<Value, Failure> {
    host.handle(Read(Target::decode(args)?))
}

pub(super) fn list(host: &impl Handler<List>, args: &[u8]) -> Result<Value, Failure> {
    host.handle(List(Target::decode(args)?))
}

pub(super) fn root(host: &impl Handler<Root>, args: &[u8]) -> Result<Value, Failure> {
    let RootArgs { scope } = decode(args)?;
    host.handle(Root(scope_name(&scope)?))
}
