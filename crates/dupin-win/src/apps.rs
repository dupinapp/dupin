use std::collections::HashMap;
use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use crate::shortcut;
use dupin_core::filter::SourceFilters;
use dupin_core::kind::Kinds;
use dupin_core::{Item, Provider, ProviderError, Request};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const MAX_DEPTH: usize = 12;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct App {
    pub name: String,
    pub shortcut: PathBuf,
    pub icon: PathBuf,
}

pub struct AppsProvider {
    roots: Vec<PathBuf>,
    filters: SourceFilters,
    kinds: Kinds,
    apps: RwLock<Option<Vec<App>>>,
    pinned: RwLock<Vec<PathBuf>>,
}

pub type AppsWatcher = ();

impl AppsProvider {
    pub fn standard(rows: crate::kinds::Rows) -> Self {
        let roots = ["ProgramData", "APPDATA"]
            .into_iter()
            .filter_map(std::env::var_os)
            .map(PathBuf::from)
            .map(|root| root.join("Microsoft/Windows/Start Menu/Programs"))
            .collect();
        Self::with_roots(roots, rows)
    }

    pub fn with_roots(roots: Vec<PathBuf>, rows: crate::kinds::Rows) -> Self {
        Self {
            roots,
            filters: rows.filters,
            kinds: rows.kinds,
            apps: RwLock::new(None),
            pinned: RwLock::new(Vec::new()),
        }
    }

    pub fn pinned(&self) -> Vec<PathBuf> {
        self.pinned
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    pub fn set_pinned(&self, pinned: Vec<PathBuf>) -> bool {
        let mut current = self
            .pinned
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if *current == pinned {
            return false;
        }
        *current = pinned;
        true
    }

    pub fn watch(&self, _: impl Fn() + Send + Sync + 'static) -> Result<AppsWatcher, &'static str> {
        Err("watching Windows Start Menu changes is not implemented")
    }

    pub fn warm(&self) {
        drop(self.apps());
    }

    pub(crate) fn catalog_items(&self) -> HashMap<PathBuf, Item> {
        self.apps()
            .into_iter()
            .map(|app| {
                let item = Item {
                    icon: Some(dupin_core::Icon::File(app.icon.clone())),
                    ..self.kinds.app(app.shortcut.clone(), app.name, Vec::new())
                };
                (app.shortcut, item)
            })
            .collect()
    }

    fn apps(&self) -> Vec<App> {
        let mut current = self.apps.write().unwrap_or_else(|poisoned| poisoned.into_inner());
        current
            .get_or_insert_with(|| discover_from(self.roots.clone()).unwrap_or_default())
            .clone()
    }
}

impl Provider for AppsProvider {
    fn search(&self, request: &Request, emit: &mut dyn FnMut(Vec<Item>)) -> Result<(), ProviderError> {
        let matcher = self.filters.current().matcher;
        let mut matches: Vec<_> = self
            .apps()
            .into_iter()
            .filter_map(|app| {
                if request.is_cancelled() {
                    return None;
                }
                matcher.score(&request.query, &app.name).map(|score| {
                    (
                        score.score,
                        Item {
                            icon: Some(dupin_core::Icon::File(app.icon.clone())),
                            ..self.kinds.app(app.shortcut, app.name, score.positions)
                        },
                    )
                })
            })
            .collect();
        matches.sort_by(|left, right| {
            right
                .0
                .cmp(&left.0)
                .then_with(|| left.1.display_title().cmp(right.1.display_title()))
        });
        if !request.is_cancelled() {
            emit(
                matches
                    .into_iter()
                    .take(request.limit)
                    .map(|(_, item)| item)
                    .collect(),
            );
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LaunchError {
    code: usize,
}

impl LaunchError {
    pub fn code(self) -> usize {
        self.code
    }
}

impl std::fmt::Display for LaunchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ShellExecuteW failed with code {}", self.code)
    }
}

impl std::error::Error for LaunchError {}

pub fn discover() -> io::Result<Vec<App>> {
    let roots = [
        std::env::var_os("ProgramData").map(PathBuf::from),
        std::env::var_os("APPDATA").map(PathBuf::from),
    ]
    .into_iter()
    .flatten()
    .map(|root| root.join("Microsoft/Windows/Start Menu/Programs"));

    discover_from(roots)
}

pub fn discover_from(roots: impl IntoIterator<Item = PathBuf>) -> io::Result<Vec<App>> {
    let mut apps = Vec::new();
    let mut seen = HashSet::new();

    for root in roots {
        visit(&root, 0, &mut seen, &mut apps)?;
    }

    apps.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.shortcut.cmp(&right.shortcut))
    });
    resolve_icons(&mut apps);
    Ok(apps)
}

fn resolve_icons(apps: &mut [App]) {
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let Some(_com) = shortcut::Com::start() else {
                return;
            };
            for app in apps.iter_mut() {
                if let Some(target) = shortcut::target(&app.shortcut) {
                    app.icon = target;
                }
            }
        });
    });
}

impl App {
    pub fn launch(&self) -> Result<(), LaunchError> {
        let operation: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
        let path: Vec<u16> = self.shortcut.as_os_str().encode_wide().chain(Some(0)).collect();
        // SAFETY: Both strings are NUL-terminated and live through the call; unused arguments are null.
        let result = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                operation.as_ptr(),
                path.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        let code = result as usize;
        if code <= 32 {
            Err(LaunchError { code })
        } else {
            Ok(())
        }
    }
}

fn visit(directory: &Path, depth: usize, seen: &mut HashSet<String>, apps: &mut Vec<App>) -> io::Result<()> {
    if depth > MAX_DEPTH {
        return Ok(());
    }

    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };

    for entry in entries {
        let entry = entry?;
        let kind = entry.file_type()?;
        let path = entry.path();
        if kind.is_dir() {
            let _ = visit(&path, depth + 1, seen, apps);
        } else if kind.is_file()
            && path
                .extension()
                .is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("lnk"))
        {
            let key = path.to_string_lossy().to_lowercase();
            if seen.insert(key) {
                if let Some(name) = path.file_stem().and_then(OsStr::to_str) {
                    apps.push(App {
                        name: name.to_owned(),
                        icon: path.clone(),
                        shortcut: path,
                    });
                }
            }
        }
    }

    Ok(())
}
