use dupin_host_services::effects::{Effect, Handler};
use dupin_host_services::extensions::{self, Package};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Nothing, decode};
use crate::services::Failure;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SourceArgs {
    source: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QueryArgs {
    query: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NameArgs {
    name: String,
}

pub(super) struct List;

impl Effect for List {
    type Output = Result<Vec<Package>, Failure>;
}

pub(super) struct Search {
    pub(super) query: String,
}

impl Effect for Search {
    type Output = Result<extensions::Found, Failure>;
}

pub(super) struct Sync;

impl Effect for Sync {
    type Output = Result<extensions::Synced, Failure>;
}

pub(super) enum Change {
    Install { source: String },
    Update { name: String },
}

impl Effect for Change {
    type Output = Result<extensions::Change, Failure>;
}

pub(super) struct Remove {
    pub(super) name: String,
}

impl Effect for Remove {
    type Output = Result<Package, Failure>;
}

pub(super) fn list(host: &impl Handler<List>, args: &[u8]) -> Result<Value, Failure> {
    let Nothing {} = decode(args)?;
    Ok(json!({ "packages": host.handle(List)? }))
}

pub(super) fn search(host: &impl Handler<Search>, args: &[u8]) -> Result<Value, Failure> {
    let QueryArgs { query } = decode(args)?;
    Ok(json!({ "found": host.handle(Search { query })? }))
}

pub(super) fn sync(host: &impl Handler<Sync>, args: &[u8]) -> Result<Value, Failure> {
    let Nothing {} = decode(args)?;
    Ok(json!({ "synced": host.handle(Sync)? }))
}

pub(super) fn install(host: &impl Handler<Change>, args: &[u8]) -> Result<Value, Failure> {
    let SourceArgs { source } = decode(args)?;
    Ok(json!({ "change": host.handle(Change::Install { source })? }))
}

pub(super) fn update(host: &impl Handler<Change>, args: &[u8]) -> Result<Value, Failure> {
    let NameArgs { name } = decode(args)?;
    Ok(json!({ "change": host.handle(Change::Update { name })? }))
}

pub(super) fn remove(host: &impl Handler<Remove>, args: &[u8]) -> Result<Value, Failure> {
    let NameArgs { name } = decode(args)?;
    Ok(json!({ "removed": host.handle(Remove { name })? }))
}
