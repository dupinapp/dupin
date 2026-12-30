use std::time::{Duration, Instant};

use dupin_broker::{ExtensionsAccess, PackageId, Request};
use dupin_host_services::Authority;
use dupin_host_services::effects::Handler;
use dupin_host_services::extensions::{self, Package};

use super::{Host, read};
use crate::call::extensions::{Change, List, Remove, Search, Sync};
use crate::{Bridge, Failure, Origin};

const GIT_MARGIN: Duration = Duration::from_millis(500);

impl Handler<List> for Host<'_> {
    fn handle(&self, _: List) -> Result<Vec<Package>, Failure> {
        self.read(read::EXTENSIONS, |extensions| extensions.list())
    }
}

impl Handler<Search> for Host<'_> {
    fn handle(&self, Search { query }: Search) -> Result<extensions::Found, Failure> {
        let deadline = self.fetch_deadline("search GitHub")?;
        self.read(read::EXTENSIONS, |extensions| extensions.search(&query, deadline))
    }
}

impl Handler<Sync> for Host<'_> {
    fn handle(&self, _: Sync) -> Result<extensions::Synced, Failure> {
        let permit = self
            .access
            .permit(&Request::Extensions(ExtensionsAccess::Install), self.asker)?;
        let deadline = self.fetch_deadline("fetch an extension")?;
        let extensions = &self.access.bridge.services.extensions;
        let caller = self.access.package.as_str();
        self.access.effect(&permit, self.asker, |authority| {
            extensions.sync(caller, deadline, authority)
        })
    }
}

impl Handler<Change> for Host<'_> {
    fn handle(&self, change: Change) -> Result<extensions::Change, Failure> {
        let permit = self
            .access
            .permit(&Request::Extensions(ExtensionsAccess::Install), self.asker)?;
        let deadline = self.fetch_deadline("fetch an extension")?;
        let extensions = &self.access.bridge.services.extensions;
        let caller = self.access.package.as_str();
        self.access.effect(&permit, self.asker, |authority| match change {
            Change::Install { source } => {
                let change = extensions.install(&source, caller, deadline, authority)?;
                if change.fresh {
                    self.start_afresh(&change.package.name, authority)?;
                }
                Ok(change)
            }
            Change::Update { name } => extensions.update(&name, caller, deadline, authority),
        })
    }
}

impl Handler<Remove> for Host<'_> {
    fn handle(&self, Remove { name }: Remove) -> Result<Package, Failure> {
        let permit = self
            .access
            .permit(&Request::Extensions(ExtensionsAccess::Remove), self.asker)?;
        let deadline = self.fetch_deadline("fetch an extension")?;
        let extensions = &self.access.bridge.services.extensions;
        let caller = self.access.package.as_str();
        self.access.effect(&permit, self.asker, |authority| {
            let removed = extensions.remove(&name, caller, deadline, authority)?;
            self.forget(&removed.name)?;
            Ok(removed)
        })
    }
}

impl Host<'_> {
    fn fetch_deadline(&self, what: &str) -> Result<Instant, Failure> {
        match self.deadline.checked_sub(GIT_MARGIN) {
            Some(limit) if limit > Instant::now() => Ok(limit),
            _ => Err(Failure::new(
                "timeout",
                format!("the call has no time left to {what}"),
            )),
        }
    }

    fn start_afresh(&self, name: &str, authority: Authority<'_>) -> Result<(), Failure> {
        let Err(failure) = self.forget(name) else {
            return Ok(());
        };
        self.access.bridge.services.extensions.remove(
            name,
            self.access.package.as_str(),
            Instant::now(),
            authority,
        )?;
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
            inner: self.access.bridge.clone(),
        };
        bridge
            .forget_grants(&id)
            .map_err(|error| Failure::new("grants-unsaved", error.to_string()))?;
        bridge.delete_data(&id, Origin::User)
    }
}
