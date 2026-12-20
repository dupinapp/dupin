use std::time::{Duration, Instant};

use dupin_broker::{ExtensionsAccess, PackageId, Request};
use dupin_host_services::Authority;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Nothing, Op};
use crate::services::Failure;
use crate::{Bridge, Origin, Session};

const GIT_MARGIN: Duration = Duration::from_millis(500);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    source: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Name {
    name: String,
}

impl Session {
    pub(super) fn extensions(&self, op: &Op<'_>) -> Result<Value, Failure> {
        let extensions = &self.bridge.services.extensions;
        let caller = self.package.as_str();
        match op.method {
            "list" => {
                let Nothing {} = op.decode()?;
                let permit = self.permit(&Request::Extensions(ExtensionsAccess::Read), op.asker)?;
                let packages = extensions.list()?;
                self.release(&permit, op.asker)?;
                Ok(json!({ "packages": packages }))
            }
            "install" => {
                let Source { source } = op.decode()?;
                let permit = self.permit(&Request::Extensions(ExtensionsAccess::Install), op.asker)?;
                let deadline = deadline_of(op.deadline)?;
                let change = self.effect(&permit, op.asker, |authority| {
                    let change = extensions.install(&source, caller, deadline, authority)?;
                    if change.fresh {
                        self.start_afresh(&change.package.name, authority)?;
                    }
                    Ok(change)
                })?;
                Ok(json!({ "change": change }))
            }
            "update" => {
                let Name { name } = op.decode()?;
                let permit = self.permit(&Request::Extensions(ExtensionsAccess::Install), op.asker)?;
                let deadline = deadline_of(op.deadline)?;
                let change = self.effect(&permit, op.asker, |authority| {
                    extensions.update(&name, caller, deadline, authority)
                })?;
                Ok(json!({ "change": change }))
            }
            "remove" => {
                let Name { name } = op.decode()?;
                let permit = self.permit(&Request::Extensions(ExtensionsAccess::Remove), op.asker)?;
                let deadline = deadline_of(op.deadline)?;
                let removed = self.effect(&permit, op.asker, |authority| {
                    let removed = extensions.remove(&name, caller, deadline, authority)?;
                    self.forget(&removed.name)?;
                    Ok(removed)
                })?;
                Ok(json!({ "removed": removed }))
            }
            _ => Err(op.unknown()),
        }
    }

    fn start_afresh(&self, name: &str, authority: Authority<'_>) -> Result<(), Failure> {
        let Err(failure) = self.forget(name) else {
            return Ok(());
        };
        self.bridge
            .services
            .extensions
            .remove(name, self.package.as_str(), Instant::now(), authority)?;
        Err(Failure::new(
            failure.code(),
            format!(
                "didn't install {name}, because what an earlier package of that name was \
                 allowed or stored must be forgotten first: {}",
                failure.message
            ),
        ))
    }

    fn forget(&self, name: &str) -> Result<(), Failure> {
        let Ok(id) = PackageId::new(name) else {
            return Ok(());
        };
        let bridge = Bridge {
            inner: self.bridge.clone(),
        };
        bridge
            .forget_grants(&id)
            .map_err(|error| Failure::new("grants-unsaved", error.to_string()))?;
        bridge.delete_data(&id, Origin::User)
    }
}

fn deadline_of(deadline: Instant) -> Result<Instant, Failure> {
    match deadline.checked_sub(GIT_MARGIN) {
        Some(limit) if limit > Instant::now() => Ok(limit),
        _ => Err(Failure::new(
            "timeout",
            "the call has no time left to fetch an extension",
        )),
    }
}
