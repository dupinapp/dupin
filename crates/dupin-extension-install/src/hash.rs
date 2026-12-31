use std::collections::BTreeMap;
use std::io;
use std::path::Path;

const PREFIX: &str = "blake3:";

#[cfg(unix)]
#[derive(PartialEq, Eq)]
pub struct FileIdentity {
    device: u64,
    inode: u64,
    len: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

#[cfg(unix)]
impl From<&std::fs::Metadata> for FileIdentity {
    fn from(metadata: &std::fs::Metadata) -> Self {
        use std::os::unix::fs::MetadataExt;
        Self {
            device: metadata.dev(),
            inode: metadata.ino(),
            len: metadata.len(),
            modified: (metadata.mtime(), metadata.mtime_nsec()),
            changed: (metadata.ctime(), metadata.ctime_nsec()),
        }
    }
}

#[cfg(windows)]
#[derive(PartialEq, Eq)]
pub struct FileIdentity {
    len: u64,
    created: u64,
    modified: u64,
}

#[cfg(windows)]
impl From<&std::fs::Metadata> for FileIdentity {
    fn from(metadata: &std::fs::Metadata) -> Self {
        use std::os::windows::fs::MetadataExt;
        Self {
            len: metadata.file_size(),
            created: metadata.creation_time(),
            modified: metadata.last_write_time(),
        }
    }
}

#[derive(PartialEq, Eq)]
pub(crate) struct File {
    pub path: String,
    pub executable: bool,
    identity: FileIdentity,
}

pub(crate) fn files(folder: &Path) -> io::Result<Vec<File>> {
    let mut files = Vec::new();
    walk(folder, "", &mut files)?;
    files.sort_by(|a, b| a.path.cmp(&b.path));
    if let Some(modes) = mode_manifest(folder)? {
        if modes.len() != files.len() || files.iter().any(|file| !modes.contains_key(&file.path)) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "package executable-mode metadata does not match its files",
            ));
        }
        for file in &mut files {
            file.executable = modes[&file.path];
        }
    }
    Ok(files)
}

pub(crate) fn mode_manifest(folder: &Path) -> io::Result<Option<BTreeMap<String, bool>>> {
    let path = folder.join(crate::tree::MODE_MANIFEST);
    let metadata = match path.symlink_metadata() {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "package executable-mode metadata is not a regular file",
        ));
    }
    let modes: BTreeMap<String, bool> = serde_json::from_slice(&std::fs::read(path)?)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    for name in modes.keys() {
        crate::tree::check_path(name)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
    }
    Ok(Some(modes))
}

fn walk(dir: &Path, prefix: &str, files: &mut Vec<File>) -> io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "a file name isn't UTF-8"))?;
        if prefix.is_empty() && name == crate::tree::MODE_MANIFEST {
            continue;
        }
        let path = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        let metadata = entry.path().symlink_metadata()?;
        if metadata.is_dir() {
            walk(&entry.path(), &path, files)?;
        } else if metadata.is_file() {
            files.push(File {
                path,
                executable: executable(&entry.path()),
                identity: FileIdentity::from(&metadata),
            });
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{path} is not a regular file"),
            ));
        }
    }
    Ok(())
}

#[cfg(unix)]
fn executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).is_ok_and(|metadata| metadata.permissions().mode() & 0o111 != 0)
}

#[cfg(windows)]
fn executable(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(std::ffi::OsStr::to_str)
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("exe" | "com" | "bat" | "cmd" | "ps1")
    )
}

#[derive(PartialEq, Eq)]
pub struct PackageHash {
    pub content: String,
    files: BTreeMap<String, blake3::Hash>,
}

impl PackageHash {
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }

    pub fn matches(&self, name: &str, bytes: &[u8]) -> bool {
        self.files
            .get(name)
            .is_some_and(|digest| *digest == blake3::hash(bytes))
    }
}

pub fn content_hash(folder: &Path) -> io::Result<String> {
    hash_package(folder, |_, _| {})
}

pub fn package_hash(folder: &Path) -> io::Result<PackageHash> {
    let mut files = BTreeMap::new();
    let content = hash_package(folder, |name, bytes| {
        files.insert(name, blake3::hash(bytes));
    })?;
    Ok(PackageHash { content, files })
}

fn hash_package(folder: &Path, mut record: impl FnMut(String, &[u8])) -> io::Result<String> {
    let mut hasher = blake3::Hasher::new();
    for file in files(folder)? {
        let bytes = std::fs::read(folder.join(&file.path))?;
        hasher.update(&(file.path.len() as u64).to_le_bytes());
        hasher.update(file.path.as_bytes());
        hasher.update(&[u8::from(file.executable)]);
        hasher.update(&(bytes.len() as u64).to_le_bytes());
        hasher.update(&bytes);
        record(file.path, &bytes);
    }
    Ok(format!("{PREFIX}{}", hasher.finalize().to_hex()))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn the_hash_follows_paths_bytes_and_modes() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("lib")).unwrap();
        std::fs::write(dir.path().join("main.js"), "export {}").unwrap();
        std::fs::write(dir.path().join("lib/a.js"), "a").unwrap();
        let first = content_hash(dir.path()).unwrap();
        assert!(first.starts_with(PREFIX));
        assert_eq!(content_hash(dir.path()).unwrap(), first);

        std::fs::write(dir.path().join("lib/a.js"), "b").unwrap();
        let edited = content_hash(dir.path()).unwrap();
        assert_ne!(edited, first);

        std::fs::set_permissions(
            dir.path().join("lib/a.js"),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();
        assert_ne!(content_hash(dir.path()).unwrap(), edited);

        std::os::unix::fs::symlink("/etc/hosts", dir.path().join("link")).unwrap();
        assert!(content_hash(dir.path()).is_err());
    }
}
