use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use cap_std::fs::{Dir, OpenOptions, OpenOptionsExt};
use std::os::windows::fs::MetadataExt as StdMetadataExt;
use std::os::windows::fs::OpenOptionsExt as StdOpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_ID_INFO,
    FILE_SHARE_READ, FILE_SHARE_WRITE, FileIdInfo, GetFileInformationByHandleEx,
};

pub const DEFAULT_READ_BYTES: usize = 256 * 1024;
pub const MAX_READ_BYTES: usize = 4 * 1024 * 1024;
pub const DEFAULT_LIST_ENTRIES: usize = 200;
pub const MAX_LIST_ENTRIES: usize = 1000;
const MAX_DEPTH: usize = 64;
const MAX_PATH_BYTES: usize = 4096;
const MAX_COMPONENT_BYTES: usize = 255;
const MAX_SCOPE_NAME_BYTES: usize = 64;
const MAX_HANDLES: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeKind {
    File,
    Directory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Directory,
    Symlink,
    Other,
}

#[derive(Debug)]
pub enum FileError {
    InvalidScopeName,
    UnknownScope(String),
    InvalidPath(&'static str),
    NotFound,
    Symlink,
    NotADirectory,
    NotAFile,
    ScopeChanged,
    Escaped,
    UnknownHandle,
    StaleHandle,
    Io(io::Error),
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidScopeName => {
                f.write_str("Scope names use 1–64 lowercase letters, digits, hyphens or underscores.")
            }
            Self::UnknownScope(name) => write!(f, "No file access was granted for {name:?}."),
            Self::InvalidPath(problem) => write!(f, "Invalid path: {problem}."),
            Self::NotFound => f.write_str("Not found."),
            Self::Symlink => f.write_str("Symbolic links aren't followed inside a file scope."),
            Self::NotADirectory => f.write_str("Not a folder."),
            Self::NotAFile => f.write_str("Not a regular file."),
            Self::ScopeChanged => {
                f.write_str("The granted file or folder was moved or replaced. Choose it again in Settings.")
            }
            Self::Escaped => f.write_str("The entry moved outside the granted scope."),
            Self::UnknownHandle => f.write_str("Unknown file reference."),
            Self::StaleHandle => f.write_str("The referenced file was moved or replaced."),
            Self::Io(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for FileError {}

impl From<io::Error> for FileError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound => Self::NotFound,
            io::ErrorKind::PermissionDenied => Self::Escaped,
            _ => Self::Io(error),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Identity {
    volume: u64,
    index: [u8; 16],
}

impl Identity {
    fn of(file: &std::fs::File) -> Result<Self, FileError> {
        let mut info = std::mem::MaybeUninit::<FILE_ID_INFO>::zeroed();
        let result = unsafe {
            GetFileInformationByHandleEx(
                file.as_raw_handle().cast(),
                FileIdInfo,
                info.as_mut_ptr().cast(),
                std::mem::size_of::<FILE_ID_INFO>() as u32,
            )
        };
        if result == 0 {
            return Err(FileError::Io(io::Error::last_os_error()));
        }
        let info = unsafe { info.assume_init() };
        Ok(Self {
            volume: info.VolumeSerialNumber,
            index: info.FileId.Identifier,
        })
    }
}

fn kind(metadata: &std::fs::Metadata) -> EntryKind {
    let ty = metadata.file_type();
    if ty.is_symlink() {
        EntryKind::Symlink
    } else if ty.is_file() {
        EntryKind::File
    } else if ty.is_dir() {
        EntryKind::Directory
    } else {
        EntryKind::Other
    }
}

fn cap_kind(metadata: &cap_std::fs::Metadata) -> EntryKind {
    if metadata.file_type().is_symlink() {
        EntryKind::Symlink
    } else if metadata.is_file() {
        EntryKind::File
    } else if metadata.is_dir() {
        EntryKind::Directory
    } else {
        EntryKind::Other
    }
}

fn open_anchor_dir(path: &Path) -> Result<Dir, FileError> {
    let mut options = std::fs::OpenOptions::new();
    options
        .read(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS);
    let file = options.open(path)?;
    let metadata = file.metadata()?;
    if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(FileError::Symlink);
    }
    if !metadata.is_dir() {
        return Err(FileError::NotADirectory);
    }
    Ok(Dir::from_std_file(file))
}

fn components(path: &str) -> Result<Vec<String>, FileError> {
    if path.len() > MAX_PATH_BYTES {
        return Err(FileError::InvalidPath("longer than 4 KiB"));
    }
    if path.starts_with(['/', '\\']) || path.contains(':') {
        return Err(FileError::InvalidPath("must be relative to the scope"));
    }
    let mut names = Vec::new();
    for part in path.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => return Err(FileError::InvalidPath("cannot contain ..")),
            _ if part.len() > MAX_COMPONENT_BYTES => {
                return Err(FileError::InvalidPath("a name is longer than 255 bytes"));
            }
            _ if part.contains('\0') => return Err(FileError::InvalidPath("contains NUL")),
            _ => names.push(part.to_owned()),
        }
    }
    if names.len() > MAX_DEPTH {
        return Err(FileError::InvalidPath("nested more than 64 levels"));
    }
    Ok(names)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scope {
    name: String,
    kind: ScopeKind,
    path: PathBuf,
    anchor_path: PathBuf,
    anchor: Identity,
}

impl Scope {
    pub fn pick(name: &str, kind: ScopeKind, picked: &Path) -> Result<Self, FileError> {
        let valid = (1..=MAX_SCOPE_NAME_BYTES).contains(&name.len())
            && name.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
            });
        if !valid {
            return Err(FileError::InvalidScopeName);
        }
        let path = std::fs::canonicalize(picked)?;
        let metadata = std::fs::symlink_metadata(&path)?;
        let anchor_path = match kind {
            ScopeKind::Directory if !metadata.is_dir() => return Err(FileError::NotADirectory),
            ScopeKind::File if !metadata.is_file() => return Err(FileError::NotAFile),
            ScopeKind::Directory => path.clone(),
            ScopeKind::File => path.parent().ok_or(FileError::NotAFile)?.to_path_buf(),
        };
        let anchor_dir = open_anchor_dir(&anchor_path)?;
        let anchor = Identity::of(&anchor_dir.try_clone()?.into_std_file())?;
        Ok(Self {
            name: name.into(),
            kind,
            path,
            anchor_path,
            anchor,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn kind(&self) -> ScopeKind {
        self.kind
    }
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn describe(&self) -> String {
        let path = crate::display_path(&self.path);
        match self.kind {
            ScopeKind::File => format!("Read the file {path}."),
            ScopeKind::Directory => format!(
                "Read and list everything inside the folder {path}, without following symbolic links."
            ),
        }
    }

    fn open_anchor(&self) -> Result<Dir, FileError> {
        let dir = open_anchor_dir(&self.anchor_path).map_err(|error| match error {
            FileError::Io(io_error)
                if matches!(
                    io_error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied
                ) =>
            {
                FileError::ScopeChanged
            }
            FileError::NotFound | FileError::Symlink | FileError::NotADirectory => FileError::ScopeChanged,
            other => other,
        })?;
        let identity = Identity::of(&dir.try_clone()?.into_std_file())?;
        if identity != self.anchor {
            return Err(FileError::ScopeChanged);
        }
        Ok(dir)
    }

    fn names(&self, relative: Vec<String>) -> Result<Vec<String>, FileError> {
        match self.kind {
            ScopeKind::Directory => Ok(relative),
            ScopeKind::File if relative.is_empty() => Ok(vec![
                self.path
                    .file_name()
                    .ok_or(FileError::NotAFile)?
                    .to_string_lossy()
                    .into_owned(),
            ]),
            ScopeKind::File => Err(FileError::NotADirectory),
        }
    }

    fn walk(&self, names: &[String], directory: bool) -> Result<Walk, FileError> {
        let mut dirs = vec![self.open_anchor()?];
        let mut file = None;
        for (index, name) in names.iter().enumerate() {
            let last = index + 1 == names.len();
            let named = dirs[index].symlink_metadata(name)?;
            if named.file_type().is_symlink() {
                return Err(FileError::Symlink);
            }
            let mut options = OpenOptions::new();
            options
                .read(true)
                .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
                .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS);
            let opened = dirs[index].open_with(name, &options)?.into_std();
            let metadata = opened.metadata()?;
            if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                return Err(FileError::Symlink);
            }
            if !last || directory || metadata.is_dir() {
                if !metadata.is_dir() {
                    return Err(FileError::NotADirectory);
                }
                dirs.push(Dir::from_std_file(opened));
            } else {
                if !metadata.is_file() {
                    return Err(FileError::NotAFile);
                }
                file = Some(cap_std::fs::File::from_std(opened));
            }
        }
        Ok(Walk { dirs, file })
    }
}

struct Walk {
    dirs: Vec<Dir>,
    file: Option<cap_std::fs::File>,
}

impl Walk {
    fn metadata(&self, directory: bool) -> Result<std::fs::Metadata, FileError> {
        if directory || self.file.is_none() {
            let file = self
                .dirs
                .last()
                .ok_or(FileError::NotADirectory)?
                .try_clone()?
                .into_std_file();
            Ok(file.metadata()?)
        } else {
            Ok(self
                .file
                .as_ref()
                .ok_or(FileError::NotAFile)?
                .try_clone()?
                .into_std()
                .metadata()?)
        }
    }

    fn identity(&self, directory: bool) -> Result<Identity, FileError> {
        let file = if directory || self.file.is_none() {
            self.dirs
                .last()
                .ok_or(FileError::NotADirectory)?
                .try_clone()?
                .into_std_file()
        } else {
            self.file
                .as_ref()
                .ok_or(FileError::NotAFile)?
                .try_clone()?
                .into_std()
        };
        Identity::of(&file)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Handle {
    table: u64,
    id: u64,
}

impl Handle {
    pub fn parse(token: &str) -> Option<Self> {
        let (table, id) = token.split_once('.')?;
        let number = |text: &str| {
            (!text.is_empty() && text.bytes().all(|byte| byte.is_ascii_hexdigit()))
                .then(|| u64::from_str_radix(text, 16).ok())
                .flatten()
        };
        Some(Self {
            table: number(table)?,
            id: number(id)?,
        })
    }
}

impl fmt::Display for Handle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:x}.{:x}", self.table, self.id)
    }
}

struct Record {
    scope: String,
    names: Vec<String>,
    identity: Identity,
}
pub enum Target<'a> {
    Path { scope: &'a str, path: &'a str },
    Handle(Handle),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub kind: EntryKind,
    pub size: Option<u64>,
    pub handle: Option<Handle>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listing {
    pub handle: Handle,
    pub entries: Vec<Entry>,
    pub truncated: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contents {
    pub handle: Handle,
    pub bytes: Vec<u8>,
    pub size: u64,
    pub truncated: bool,
}
#[derive(Debug)]
pub struct Opened {
    pub descriptor: File,
    pub kind: EntryKind,
    pub path: PathBuf,
}

pub struct Files {
    table: u64,
    next: u64,
    scopes: BTreeMap<String, Scope>,
    records: BTreeMap<u64, Record>,
    index: HashMap<(String, Vec<String>), u64>,
}

impl Default for Files {
    fn default() -> Self {
        Self::new()
    }
}

impl Files {
    pub fn new() -> Self {
        static TABLES: AtomicU64 = AtomicU64::new(1);
        Self {
            table: TABLES.fetch_add(1, Ordering::Relaxed),
            next: 1,
            scopes: BTreeMap::new(),
            records: BTreeMap::new(),
            index: HashMap::new(),
        }
    }
    pub fn grant(&mut self, scope: Scope) {
        self.forget(&scope.name);
        self.scopes.insert(scope.name.clone(), scope);
    }
    pub fn revoke(&mut self, name: &str) {
        self.forget(name);
        self.scopes.remove(name);
    }
    pub fn scopes(&self) -> impl Iterator<Item = &Scope> {
        self.scopes.values()
    }

    pub fn list(&mut self, target: Target<'_>, limit: usize) -> Result<Listing, FileError> {
        let limit = limit.min(MAX_LIST_ENTRIES);
        let (scope, names, expected) = self.locate(target)?;
        let scope = scope.clone();
        let walk = scope.walk(&names, true)?;
        let metadata = walk.metadata(true)?;
        let identity = walk.identity(true)?;
        if expected.is_some_and(|expected| expected != identity) {
            return Err(FileError::StaleHandle);
        }
        if !metadata.is_dir() {
            return Err(FileError::NotADirectory);
        }
        let directory = walk.dirs.last().ok_or(FileError::NotADirectory)?;
        let mut children = Vec::new();
        let mut truncated = false;
        for entry in directory.entries()? {
            let entry = entry?;
            if children.len() == limit {
                truncated = true;
                break;
            }
            children.push(entry.file_name().to_string_lossy().into_owned());
        }
        children.sort();
        let scope_name = scope.name.clone();
        let handle = self.issue(&scope_name, names.clone(), identity);
        let mut entries = Vec::with_capacity(children.len());
        for child in children {
            let mut path = names.clone();
            path.push(child.clone());
            let Ok(child_walk) = scope.walk(&path, false) else {
                let named = directory.symlink_metadata(&child)?;
                entries.push(Entry {
                    name: child,
                    kind: cap_kind(&named),
                    size: None,
                    handle: None,
                });
                continue;
            };
            let metadata = child_walk.metadata(false)?;
            let kind = kind(&metadata);
            let child_handle = matches!(kind, EntryKind::File | EntryKind::Directory)
                .then(|| {
                    child_walk
                        .identity(kind == EntryKind::Directory)
                        .map(|identity| self.issue(&scope_name, path, identity))
                })
                .transpose()?;
            entries.push(Entry {
                name: child,
                kind,
                size: (kind == EntryKind::File).then_some(metadata.len()),
                handle: child_handle,
            });
        }
        Ok(Listing {
            handle,
            entries,
            truncated,
        })
    }

    pub fn read(&mut self, target: Target<'_>, limit: usize) -> Result<Contents, FileError> {
        let limit = limit.min(MAX_READ_BYTES);
        let (scope, names, expected) = self.locate(target)?;
        let walk = scope.walk(&names, false)?;
        let file = walk.file.as_ref().ok_or(FileError::NotAFile)?;
        let metadata = file.try_clone()?.into_std().metadata()?;
        let identity = walk.identity(false)?;
        if expected.is_some_and(|expected| expected != identity) {
            return Err(FileError::StaleHandle);
        }
        if !metadata.is_file() {
            return Err(FileError::NotAFile);
        }
        let size = metadata.len();
        let mut bytes = Vec::with_capacity(limit.min(usize::try_from(size).unwrap_or(usize::MAX)));
        file.try_clone()?.take(limit as u64 + 1).read_to_end(&mut bytes)?;
        let truncated = bytes.len() > limit;
        bytes.truncate(limit);
        let scope_name = scope.name.clone();
        let handle = self.issue(&scope_name, names, identity);
        Ok(Contents {
            handle,
            bytes,
            size,
            truncated,
        })
    }

    pub fn open(&self, handle: Handle) -> Result<Opened, FileError> {
        let (scope, names, expected) = self.locate(Target::Handle(handle))?;
        let walk = scope.walk(&names, false)?;
        let is_directory = walk.file.is_none();
        let metadata = walk.metadata(is_directory)?;
        if expected.is_some_and(|expected| walk.identity(is_directory).ok() != Some(expected)) {
            return Err(FileError::StaleHandle);
        }
        let descriptor = match walk.file {
            Some(file) => file.into_std(),
            None => walk
                .dirs
                .last()
                .ok_or(FileError::NotADirectory)?
                .try_clone()?
                .into_std_file(),
        };
        let path = names
            .iter()
            .fold(scope.anchor_path.clone(), |path, name| path.join(name));
        Ok(Opened {
            descriptor,
            kind: kind(&metadata),
            path,
        })
    }

    fn locate(&self, target: Target<'_>) -> Result<(&Scope, Vec<String>, Option<Identity>), FileError> {
        match target {
            Target::Path { scope, path } => {
                let found = self
                    .scopes
                    .get(scope)
                    .ok_or_else(|| FileError::UnknownScope(scope.into()))?;
                Ok((found, found.names(components(path)?)?, None))
            }
            Target::Handle(handle) => {
                let record = (handle.table == self.table)
                    .then(|| self.records.get(&handle.id))
                    .flatten()
                    .ok_or(FileError::UnknownHandle)?;
                let scope = self.scopes.get(&record.scope).ok_or(FileError::UnknownHandle)?;
                Ok((scope, record.names.clone(), Some(record.identity)))
            }
        }
    }

    fn issue(&mut self, scope: &str, names: Vec<String>, identity: Identity) -> Handle {
        let key = (scope.to_owned(), names);
        if let Some(&id) = self.index.get(&key) {
            if self.records[&id].identity == identity {
                return Handle {
                    table: self.table,
                    id,
                };
            }
            self.records.remove(&id);
        }
        while self.records.len() >= MAX_HANDLES {
            let (_, oldest) = self.records.pop_first().unwrap();
            self.index.remove(&(oldest.scope, oldest.names));
        }
        let id = self.next;
        self.next += 1;
        self.records.insert(
            id,
            Record {
                scope: key.0.clone(),
                names: key.1.clone(),
                identity,
            },
        );
        self.index.insert(key, id);
        Handle {
            table: self.table,
            id,
        }
    }

    fn forget(&mut self, scope: &str) {
        self.records.retain(|_, record| record.scope != scope);
        self.index.retain(|(name, _), _| name != scope);
    }
}

#[cfg(test)]
#[path = "files/tests.rs"]
mod tests;
