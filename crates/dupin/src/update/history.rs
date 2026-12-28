use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Timestamps {
    pub(crate) automatic: Option<u64>,
    pub(crate) manual: Option<u64>,
}

pub(crate) struct UpdateChecks {
    path: Option<PathBuf>,
    timestamps: Mutex<Timestamps>,
}

impl UpdateChecks {
    pub(crate) fn open(path: Option<PathBuf>) -> Self {
        let timestamps = path
            .as_deref()
            .and_then(|path| match std::fs::read(path) {
                Ok(bytes) => match serde_json::from_slice(&bytes) {
                    Ok(timestamps) => Some(timestamps),
                    Err(error) => {
                        crate::log::warn(&format!("couldn't read update check times: {error}"));
                        None
                    }
                },
                Err(error) if error.kind() == io::ErrorKind::NotFound => None,
                Err(error) => {
                    crate::log::warn(&format!("couldn't read update check times: {error}"));
                    None
                }
            })
            .unwrap_or_default();
        Self {
            path,
            timestamps: Mutex::new(timestamps),
        }
    }

    pub(crate) fn timestamps(&self) -> Timestamps {
        *self.timestamps.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub(crate) fn record<T, E>(
        &self,
        automatic: bool,
        manual: bool,
        result: &Result<T, E>,
        timestamp: u64,
    ) -> Result<bool, String> {
        if result.is_err() || (!automatic && !manual) {
            return Ok(false);
        }
        let mut current = self.timestamps.lock().unwrap_or_else(|error| error.into_inner());
        let mut next = *current;
        if automatic {
            next.automatic = Some(timestamp);
        }
        if manual {
            next.manual = Some(timestamp);
        }
        if let Some(path) = &self.path {
            write(path, &next).map_err(|error| error.to_string())?;
        }
        *current = next;
        Ok(true)
    }
}

fn write(path: &Path, timestamps: &Timestamps) -> io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir)?;
    let bytes = serde_json::to_vec(timestamps).map_err(io::Error::other)?;
    let mut staged = tempfile::Builder::new()
        .prefix(".update-checks.")
        .suffix(".tmp")
        .tempfile_in(dir)?;
    staged.write_all(&bytes)?;
    staged.as_file().sync_all()?;
    staged.persist(path).map(drop).map_err(|error| error.error)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_checks(root: &Path) -> UpdateChecks {
        UpdateChecks::open(Some(root.join("update-checks.json")))
    }

    #[test]
    fn successful_checks_update_only_their_own_timestamp() {
        let root = tempfile::tempdir().unwrap();
        let checks = open_checks(root.path());
        let success = Ok::<(), &str>(());

        assert!(checks.record(true, false, &success, 10).unwrap());
        assert_eq!(
            checks.timestamps(),
            Timestamps {
                automatic: Some(10),
                manual: None
            }
        );

        assert!(checks.record(false, true, &success, 20).unwrap());
        assert_eq!(
            checks.timestamps(),
            Timestamps {
                automatic: Some(10),
                manual: Some(20)
            }
        );
    }

    #[test]
    fn failed_checks_leave_both_timestamps_unchanged() {
        let root = tempfile::tempdir().unwrap();
        let checks = open_checks(root.path());
        let success = Ok::<(), &str>(());
        let failure = Err::<(), _>("offline");
        checks.record(true, false, &success, 10).unwrap();

        assert!(!checks.record(true, true, &failure, 20).unwrap());
        assert_eq!(
            checks.timestamps(),
            Timestamps {
                automatic: Some(10),
                manual: None
            }
        );
    }

    #[test]
    fn successful_coalesced_checks_record_both_timestamps() {
        let root = tempfile::tempdir().unwrap();
        let checks = open_checks(root.path());

        assert!(checks.record(true, true, &Ok::<(), &str>(()), 30).unwrap());
        assert_eq!(
            checks.timestamps(),
            Timestamps {
                automatic: Some(30),
                manual: Some(30)
            }
        );
    }

    #[test]
    fn timestamps_persist_when_the_store_is_reopened() {
        let root = tempfile::tempdir().unwrap();
        let checks = open_checks(root.path());
        checks.record(true, false, &Ok::<(), &str>(()), 10).unwrap();
        checks.record(false, true, &Ok::<(), &str>(()), 20).unwrap();
        drop(checks);

        assert_eq!(
            open_checks(root.path()).timestamps(),
            Timestamps {
                automatic: Some(10),
                manual: Some(20)
            }
        );
    }
}
