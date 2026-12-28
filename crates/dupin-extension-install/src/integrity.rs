use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::hash::{self, PackageHash, package_hash};
use crate::lock::{Entry, LockStore};

pub struct Integrity {
    lock: Box<dyn LockStore>,
    bundled: BTreeSet<String>,
    verdicts: HashMap<PathBuf, Verdict>,
}

#[derive(PartialEq, Eq)]
struct Verified {
    entry: Entry,
    package: Arc<PackageHash>,
    files: Arc<[hash::File]>,
}

struct Verdict {
    files: Arc<[hash::File]>,
    expected: String,
    package: Result<Arc<PackageHash>, String>,
}

impl Integrity {
    pub fn new(lock: Box<dyn LockStore>, bundled: BTreeSet<String>) -> Self {
        Self {
            lock,
            bundled,
            verdicts: HashMap::new(),
        }
    }

    pub fn check(&mut self, folder: &Path) -> Option<String> {
        self.verify(folder).err()
    }

    pub fn inspect<T>(
        &mut self,
        folder: &Path,
        read: impl FnOnce(Option<(&Entry, &PackageHash)>) -> T,
    ) -> Result<T, String> {
        let identity = || {
            folder
                .metadata()
                .map(|metadata| hash::FileIdentity::from(&metadata))
                .map_err(|error| tampered(&error.to_string()))
        };
        let before = identity()?;
        let pin = self.verify(folder)?;
        let package = read(
            pin.as_ref()
                .map(|verified| (&verified.entry, verified.package.as_ref())),
        );
        if self.verify(folder)? != pin || identity()? != before {
            return Err("disabled: the installation changed while Dupin was loading it".into());
        }
        Ok(package)
    }

    fn verify(&mut self, folder: &Path) -> Result<Option<Verified>, String> {
        let lock = match self.lock.read() {
            Ok(lock) => lock,
            Err(error) => {
                return Err(format!(
                    "disabled: the installed extensions list couldn't be read ({error}). Dupin tries again when the extensions folder changes."
                ));
            }
        };
        let Some(name) = folder.file_name().and_then(|name| name.to_str()) else {
            return Ok(None);
        };
        let Some(entry) = lock.packages.get(name) else {
            return Ok(None);
        };
        if self.bundled.contains(name) {
            return Err(format!(
                "disabled: it was installed from {}, but Dupin now bundles an extension called `{name}`, which an installed package never replaces. Run `dupin ext remove {name}` to use the bundled one.",
                entry.source
            ));
        }
        let files = hash::files(folder).map_err(|error| tampered(&error.to_string()))?;
        let expected = &entry.content_hash;
        let cached = self
            .verdicts
            .get(folder)
            .is_some_and(|verdict| verdict.files.as_ref() == files && &verdict.expected == expected);
        if !cached {
            let package = match package_hash(folder) {
                Ok(actual) if &actual.content == expected => Ok(Arc::new(actual)),
                Ok(_) => Err(tampered("its files differ from what was installed")),
                Err(error) => Err(tampered(&error.to_string())),
            };
            self.verdicts.insert(
                folder.to_owned(),
                Verdict {
                    files: files.into(),
                    expected: expected.clone(),
                    package,
                },
            );
        }
        let verdict = &self.verdicts[folder];
        Ok(Some(Verified {
            entry: entry.clone(),
            package: verdict.package.clone()?,
            files: verdict.files.clone(),
        }))
    }
}

fn tampered(reason: &str) -> String {
    format!(
        "disabled: {reason}, so it doesn't match what `dupin ext install` placed. Run `dupin ext sync` to restore it, or `dupin ext remove` and install it again."
    )
}
