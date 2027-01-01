use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::service::{Authority, ServiceError};

const MAX_SOURCE_BYTES: usize = 2048;
const MAX_NAME_BYTES: usize = 64;
const REMOTE_SOURCES: [&str; 2] = ["github:", "https://"];
const MAX_QUERY_BYTES: usize = 200;
const SEARCH_TTL: Duration = Duration::from_secs(600);
const SEARCH_WINDOW: Duration = Duration::from_secs(60);
const SEARCHES_PER_WINDOW: usize = 10;
const MAX_CACHED_SEARCHES: usize = 50;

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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Found {
    pub total: u64,
    #[serde(default)]
    pub incomplete: bool,
    pub repositories: Vec<Repository>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Repository {
    pub owner: String,
    pub repo: String,
    pub source: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub stars: u64,
    #[serde(default)]
    pub pushed: Option<String>,
    pub default_branch: String,
    #[serde(default)]
    pub package: Option<Manifest>,
    #[serde(default)]
    pub problem: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    pub title: String,
    #[serde(default)]
    pub keyword: Option<String>,
    #[serde(default)]
    pub shaders: Vec<String>,
    #[serde(default)]
    pub requested: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Synced {
    pub restored: Vec<Change>,
    pub failed: Vec<Unsynced>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unsynced {
    pub name: String,
    pub message: String,
}

pub trait Packages: Send + Sync {
    fn list(&self) -> Result<Vec<Package>, ServiceError>;
    fn search(&self, query: &str, deadline: Instant) -> Result<Found, ServiceError>;
    fn sync(&self, caller: &str, deadline: Instant, authority: Authority<'_>)
    -> Result<Synced, ServiceError>;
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
    searches: Mutex<Searches>,
}

impl<P: Packages> Service<P> {
    pub fn new(backend: P) -> Self {
        Self {
            backend,
            searches: Mutex::default(),
        }
    }

    pub fn list(&self) -> Result<Vec<Package>, ServiceError> {
        self.backend.list()
    }

    pub fn search(&self, query: &str, deadline: Instant) -> Result<Found, ServiceError> {
        let terms = search_terms(query)?;
        if let Some(found) = self.searches().cached(&terms, Instant::now()) {
            return Ok(found);
        }
        self.searches().admit(Instant::now())?;
        let found = self.backend.search(&terms, deadline)?;
        self.searches().keep(terms, Instant::now(), found.clone());
        Ok(found)
    }

    pub fn sync(
        &self,
        caller: &str,
        deadline: Instant,
        authority: Authority<'_>,
    ) -> Result<Synced, ServiceError> {
        self.backend.sync(caller, deadline, authority)
    }

    fn searches(&self) -> MutexGuard<'_, Searches> {
        self.searches.lock().unwrap_or_else(PoisonError::into_inner)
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

fn search_terms(query: &str) -> Result<String, ServiceError> {
    if query.len() > MAX_QUERY_BYTES || query.chars().any(char::is_control) {
        return Err(ServiceError::Invalid(format!(
            "a search is at most {MAX_QUERY_BYTES} bytes, without control characters"
        )));
    }
    Ok(query
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase())
}

#[derive(Debug, Default)]
struct Searches {
    cached: VecDeque<(String, Instant, Found)>,
    started: VecDeque<Instant>,
}

impl Searches {
    fn cached(&mut self, terms: &str, now: Instant) -> Option<Found> {
        self.cached
            .retain(|(_, at, _)| now.saturating_duration_since(*at) < SEARCH_TTL);
        self.cached
            .iter()
            .find(|(cached, ..)| cached == terms)
            .map(|(.., found)| found.clone())
    }

    fn admit(&mut self, now: Instant) -> Result<(), ServiceError> {
        while self
            .started
            .front()
            .is_some_and(|at| now.saturating_duration_since(*at) >= SEARCH_WINDOW)
        {
            self.started.pop_front();
        }
        if self.started.len() >= SEARCHES_PER_WINDOW {
            return Err(ServiceError::RateLimited(format!(
                "extensions may search GitHub {SEARCHES_PER_WINDOW} times a minute; \
                 a search repeated within {} minutes is answered from the last one",
                SEARCH_TTL.as_secs() / 60
            )));
        }
        self.started.push_back(now);
        Ok(())
    }

    fn keep(&mut self, terms: String, now: Instant, found: Found) {
        self.cached.retain(|(cached, ..)| *cached != terms);
        if self.cached.len() >= MAX_CACHED_SEARCHES {
            self.cached.pop_front();
        }
        self.cached.push_back((terms, now, found));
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
    found: Vec<Repository>,
}

impl Fixture {
    pub fn new(installed: Vec<Package>, available: Vec<Package>) -> Self {
        Self {
            installed: Mutex::new(installed),
            available,
            found: Vec::new(),
        }
    }

    pub fn with_found(self, found: Vec<Repository>) -> Self {
        Self { found, ..self }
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

fn matches(repository: &Repository, terms: &str) -> bool {
    let package = repository.package.as_ref();
    let text = [
        Some(repository.source.as_str()),
        repository.description.as_deref(),
        package.map(|package| package.name.as_str()),
        package.map(|package| package.title.as_str()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ")
    .to_lowercase();
    terms.split_whitespace().all(|term| text.contains(term))
}

impl Packages for Fixture {
    fn list(&self) -> Result<Vec<Package>, ServiceError> {
        Ok(self.installed().clone())
    }

    fn search(&self, terms: &str, _deadline: Instant) -> Result<Found, ServiceError> {
        let repositories: Vec<Repository> = self
            .found
            .iter()
            .filter(|repository| matches(repository, terms))
            .cloned()
            .collect();
        Ok(Found {
            total: repositories.len() as u64,
            incomplete: false,
            repositories,
        })
    }

    fn sync(
        &self,
        caller: &str,
        _deadline: Instant,
        authority: Authority<'_>,
    ) -> Result<Synced, ServiceError> {
        let mut installed = self.installed();
        let mut restored = Vec::new();
        for package in installed.iter_mut() {
            if package.state == State::Installed || package.name == caller {
                continue;
            }
            authority.check()?;
            package.state = State::Installed;
            restored.push(Change {
                package: package.clone(),
                changed: true,
                added: Vec::new(),
                removed: Vec::new(),
                fresh: false,
            });
        }
        Ok(Synced {
            restored,
            failed: Vec::new(),
        })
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

    fn found(total: u64) -> Found {
        Found {
            total,
            incomplete: false,
            repositories: Vec::new(),
        }
    }

    #[test]
    fn searches_share_a_minute_s_allowance_and_repeat_from_what_was_found() {
        let mut searches = Searches::default();
        let start = Instant::now();
        for _ in 0..SEARCHES_PER_WINDOW {
            searches.admit(start).unwrap();
        }
        assert!(matches!(
            searches.admit(start + Duration::from_secs(59)),
            Err(ServiceError::RateLimited(_))
        ));
        searches.admit(start + SEARCH_WINDOW).unwrap();

        searches.keep("clipboard".into(), start, found(3));
        assert_eq!(
            searches.cached("clipboard", start + SEARCH_TTL - Duration::from_secs(1)),
            Some(found(3))
        );
        assert_eq!(searches.cached("clipboard", start + SEARCH_TTL), None);
        for index in 0..=MAX_CACHED_SEARCHES {
            searches.keep(format!("query {index}"), start, found(index as u64));
        }
        assert_eq!(searches.cached("query 0", start), None);
        assert_eq!(searches.cached("query 1", start), Some(found(1)));
    }

    #[test]
    fn a_search_is_bounded_and_its_terms_folded() {
        let service = service();
        assert!(matches!(
            service.search(&"a".repeat(MAX_QUERY_BYTES + 1), Instant::now()),
            Err(ServiceError::Invalid(_))
        ));
        assert!(matches!(
            service.search("word\ncount", Instant::now()),
            Err(ServiceError::Invalid(_))
        ));
        assert_eq!(search_terms("  Word   Count ").unwrap(), "word count");
    }
}
