use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::service::{Authority, ServiceError};

const MAX_SOURCE_BYTES: usize = 2048;
const MAX_NAME_BYTES: usize = 64;
const REMOTE_SOURCES: [&str; 2] = ["github:", "https://"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    #[default]
    Installed,
    Missing,
    Modified,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Package {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub keyword: Option<String>,
    pub source: String,
    #[serde(default)]
    pub commit: Option<String>,
    #[serde(default)]
    pub state: State,
    #[serde(default)]
    pub requested: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub package: Package,
    pub changed: bool,
    pub added: Vec<String>,
    pub removed: Vec<String>,
    #[serde(skip)]
    pub fresh: bool,
}

pub trait Packages: Send + Sync {
    fn list(&self) -> Result<Vec<Package>, ServiceError>;
    fn install(
        &self,
        source: &str,
        caller: &str,
        deadline: Instant,
        authority: Authority<'_>,
    ) -> Result<Change, ServiceError>;
    fn update(&self, name: &str, deadline: Instant, authority: Authority<'_>)
    -> Result<Change, ServiceError>;
    fn remove(
        &self,
        name: &str,
        deadline: Instant,
        authority: Authority<'_>,
    ) -> Result<Package, ServiceError>;
}

pub struct Service<P> {
    backend: P,
}

impl<P: Packages> Service<P> {
    pub fn new(backend: P) -> Self {
        Self { backend }
    }

    pub fn list(&self) -> Result<Vec<Package>, ServiceError> {
        self.backend.list()
    }

    pub fn install(
        &self,
        source: &str,
        caller: &str,
        deadline: Instant,
        authority: Authority<'_>,
    ) -> Result<Change, ServiceError> {
        if source.len() > MAX_SOURCE_BYTES {
            return Err(ServiceError::Invalid(format!(
                "the source is longer than {MAX_SOURCE_BYTES} bytes"
            )));
        }
        if !REMOTE_SOURCES.iter().any(|prefix| source.starts_with(prefix)) {
            return Err(ServiceError::Invalid(
                "install from `github:owner/repo` or an https:// Git URL".into(),
            ));
        }
        self.backend.install(source, caller, deadline, authority)
    }

    pub fn update(
        &self,
        name: &str,
        caller: &str,
        deadline: Instant,
        authority: Authority<'_>,
    ) -> Result<Change, ServiceError> {
        other_than(name, caller)?;
        self.backend.update(name, deadline, authority)
    }

    pub fn remove(
        &self,
        name: &str,
        caller: &str,
        deadline: Instant,
        authority: Authority<'_>,
    ) -> Result<Package, ServiceError> {
        other_than(name, caller)?;
        self.backend.remove(name, deadline, authority)
    }
}

fn other_than(name: &str, caller: &str) -> Result<(), ServiceError> {
    let valid = (1..=MAX_NAME_BYTES).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
    if !valid {
        return Err(ServiceError::Invalid(format!(
            "an extension's name is 1 to {MAX_NAME_BYTES} lowercase letters, digits or hyphens"
        )));
    }
    if name == caller {
        return Err(ServiceError::OutOfScope(
            "an extension can't update or remove itself".into(),
        ));
    }
    Ok(())
}

#[derive(Debug, Default)]
pub struct Fixture {
    installed: Mutex<Vec<Package>>,
    available: Vec<Package>,
}

impl Fixture {
    pub fn new(installed: Vec<Package>, available: Vec<Package>) -> Self {
        Self {
            installed: Mutex::new(installed),
            available,
        }
    }

    fn installed(&self) -> MutexGuard<'_, Vec<Package>> {
        self.installed.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn available(&self, source: &str) -> Option<&Package> {
        let source = origin_of(source);
        self.available.iter().find(|package| package.source == source)
    }
}

fn origin_of(source: &str) -> &str {
    let ref_from = if source.starts_with("github:") {
        "github:".len()
    } else if let Some(rest) = source.strip_prefix("https://") {
        match rest.find('/') {
            Some(slash) => "https://".len() + slash,
            None => source.len(),
        }
    } else {
        source.len()
    };
    match source[ref_from..].rfind('@') {
        Some(at) => &source[..ref_from + at],
        None => source,
    }
}

impl Packages for Fixture {
    fn list(&self) -> Result<Vec<Package>, ServiceError> {
        Ok(self.installed().clone())
    }

    fn install(
        &self,
        source: &str,
        caller: &str,
        _deadline: Instant,
        authority: Authority<'_>,
    ) -> Result<Change, ServiceError> {
        let package = self
            .available(source)
            .ok_or_else(|| ServiceError::NotFound(format!("nothing to install at {source}")))?
            .clone();
        if package.name == caller {
            return Err(ServiceError::OutOfScope(
                "an extension can't update or remove itself".into(),
            ));
        }
        let mut installed = self.installed();
        let previous = installed.iter().position(|listed| listed.name == package.name);
        if let Some(index) = previous
            && installed[index].source != package.source
        {
            return Err(ServiceError::Failed(format!(
                "`{}` is already installed from {}",
                package.name, installed[index].source
            )));
        }
        authority.check()?;
        let change = Change {
            changed: previous.is_none_or(|index| installed[index] != package),
            fresh: previous.is_none(),
            added: Vec::new(),
            removed: Vec::new(),
            package: package.clone(),
        };
        match previous {
            Some(index) => installed[index] = package,
            None => installed.push(package),
        }
        Ok(change)
    }

    fn update(
        &self,
        name: &str,
        _deadline: Instant,
        authority: Authority<'_>,
    ) -> Result<Change, ServiceError> {
        let mut installed = self.installed();
        let index = installed
            .iter()
            .position(|listed| listed.name == name)
            .ok_or_else(|| ServiceError::NotFound(format!("`{name}` isn't installed")))?;
        let newest = self.available(&installed[index].source).cloned();
        authority.check()?;
        let package = newest.unwrap_or_else(|| installed[index].clone());
        let change = Change {
            changed: installed[index] != package,
            fresh: false,
            added: Vec::new(),
            removed: Vec::new(),
            package: package.clone(),
        };
        installed[index] = package;
        Ok(change)
    }

    fn remove(
        &self,
        name: &str,
        _deadline: Instant,
        authority: Authority<'_>,
    ) -> Result<Package, ServiceError> {
        let mut installed = self.installed();
        let index = installed
            .iter()
            .position(|listed| listed.name == name)
            .ok_or_else(|| ServiceError::NotFound(format!("`{name}` isn't installed")))?;
        authority.check()?;
        Ok(installed.remove(index))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(name: &str, version: &str) -> Package {
        Package {
            name: name.into(),
            version: version.into(),
            keyword: Some(name.into()),
            source: format!("github:someone/{name}"),
            commit: None,
            state: State::Installed,
            requested: Vec::new(),
        }
    }

    fn service() -> Service<Fixture> {
        Service::new(Fixture::new(
            vec![package("manager", "1.0.0"), package("notes", "1.0.0")],
            vec![package("notes", "1.1.0"), package("word-count", "0.1.0")],
        ))
    }

    #[test]
    fn only_remote_sources_install() {
        let service = service();
        for source in [
            "./word-count",
            "/tmp/word-count",
            "ssh://git@example.com/x.git",
            "file:///x",
        ] {
            assert!(
                matches!(
                    service.install(source, "manager", Instant::now(), Authority::granted()),
                    Err(ServiceError::Invalid(_))
                ),
                "{source}"
            );
        }
        let installed = service
            .install(
                "github:someone/word-count@v0.1.0",
                "manager",
                Instant::now(),
                Authority::granted(),
            )
            .unwrap();
        assert!(installed.fresh && installed.changed);
        assert_eq!(service.list().unwrap().len(), 3);
    }

    #[test]
    fn an_extension_never_changes_itself() {
        let service = service();
        assert!(matches!(
            service.update("manager", "manager", Instant::now(), Authority::granted()),
            Err(ServiceError::OutOfScope(_))
        ));
        assert!(matches!(
            service.remove("manager", "manager", Instant::now(), Authority::granted()),
            Err(ServiceError::OutOfScope(_))
        ));
        for name in ["../outside", "/etc/passwd", "Notes"] {
            assert!(
                matches!(
                    service.remove(name, "manager", Instant::now(), Authority::granted()),
                    Err(ServiceError::Invalid(_))
                ),
                "{name}"
            );
        }
        let updated = service
            .update("notes", "manager", Instant::now(), Authority::granted())
            .unwrap();
        assert_eq!(
            (updated.package.version.as_str(), updated.changed),
            ("1.1.0", true)
        );
        assert_eq!(
            service
                .remove("notes", "manager", Instant::now(), Authority::granted())
                .unwrap()
                .name,
            "notes"
        );
        assert_eq!(service.list().unwrap().len(), 1);
    }
}
