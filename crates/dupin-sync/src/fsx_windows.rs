use std::io::{self, Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use cap_std::ambient_authority;
use cap_std::fs::{Dir as CapDir, OpenOptions};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File,
    Dir,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub kind: Kind,
    pub len: u64,
    pub modified: SystemTime,
    pub dataless: bool,
}

#[derive(Debug)]
pub enum Contents {
    Bytes(Vec<u8>),
    Missing,
    Unavailable,
}

#[derive(Debug)]
pub struct Dir {
    inner: CapDir,
    path: std::path::PathBuf,
}

fn name(name: &str) -> io::Result<()> {
    if name.is_empty() || matches!(name, "." | "..") || name.contains(['/', '\\', ':', '\0']) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "not a plain file name",
        ));
    }
    Ok(())
}

impl Dir {
    pub fn open_root(path: &Path) -> io::Result<Self> {
        Ok(Self {
            inner: CapDir::open_ambient_dir(path, ambient_authority())?,
            path: std::fs::canonicalize(path)?,
        })
    }

    pub fn open_dir(&self, child: &str) -> io::Result<Option<Dir>> {
        name(child)?;
        let metadata = match self.inner.symlink_metadata(child) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Ok(None);
        }
        match self.inner.open_dir(child) {
            Ok(inner) => Ok(Some(Self {
                inner,
                path: self.path.join(child),
            })),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub fn create_dir(&self, child: &str) -> io::Result<Dir> {
        name(child)?;
        match self.inner.create_dir(child) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
        self.open_dir(child)?.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{child} in the sync folder is not a directory"),
            )
        })
    }

    pub fn entries(&self) -> io::Result<Vec<Entry>> {
        let mut entries = Vec::new();
        for entry in self.inner.entries()? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Some(entry) = self.stat(&name)? {
                entries.push(entry);
            }
        }
        Ok(entries)
    }

    pub fn stat(&self, child: &str) -> io::Result<Option<Entry>> {
        name(child)?;
        let metadata = match self.inner.symlink_metadata(child) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let kind = if metadata.file_type().is_symlink() {
            Kind::Other
        } else if metadata.is_file() {
            Kind::File
        } else if metadata.is_dir() {
            Kind::Dir
        } else {
            Kind::Other
        };
        Ok(Some(Entry {
            name: child.to_owned(),
            kind,
            len: metadata.len(),
            modified: metadata
                .modified()
                .map(cap_std::time::SystemTime::into_std)
                .unwrap_or(UNIX_EPOCH),
            dataless: false,
        }))
    }

    pub fn read(&self, child: &str, max: u64) -> io::Result<Contents> {
        name(child)?;
        let metadata = match self.inner.symlink_metadata(child) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Contents::Missing),
            Err(error) => return Err(error),
        };
        if metadata.file_type().is_symlink() || !metadata.is_file() || metadata.len() > max {
            return Ok(Contents::Unavailable);
        }
        let mut file = self.inner.open(child)?;
        let opened = file.metadata()?;
        if !opened.is_file() || opened.len() > max {
            return Ok(Contents::Unavailable);
        }
        let mut bytes = Vec::with_capacity(usize::try_from(opened.len()).unwrap_or(usize::MAX));
        (&mut file).take(max.saturating_add(1)).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > max {
            return Ok(Contents::Unavailable);
        }
        Ok(Contents::Bytes(bytes))
    }

    pub fn write_atomic(&self, child: &str, bytes: &[u8], staging: &Dir) -> io::Result<()> {
        name(child)?;
        let temp = temp_name()?;
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        let mut file = staging.inner.open_with(&temp, &options)?;
        let written = file.write_all(bytes).and_then(|()| file.sync_all());
        drop(file);
        if let Err(error) = written {
            let _ = staging.remove(&temp);
            return Err(error);
        }
        match staging.inner.rename(&temp, &self.inner, child) {
            Ok(()) => Ok(()),
            Err(error) => {
                let _ = staging.remove(&temp);
                Err(error)
            }
        }
    }

    pub fn create_new(&self, child: &str, bytes: &[u8], staging: &Dir) -> io::Result<()> {
        name(child)?;
        let temp = temp_name()?;
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        let mut file = staging.inner.open_with(&temp, &options)?;
        let written = file.write_all(bytes).and_then(|()| file.sync_all());
        drop(file);
        if let Err(error) = written {
            let _ = staging.remove(&temp);
            return Err(error);
        }
        let result = staging.inner.hard_link(&temp, &self.inner, child);
        let _ = staging.remove(&temp);
        result
    }

    pub fn remove(&self, child: &str) -> io::Result<()> {
        name(child)?;
        match self.inner.remove_file(child) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    pub fn remove_tree(&self, child: &str) -> io::Result<()> {
        name(child)?;
        if let Some(dir) = self.open_dir(child)? {
            for entry in dir.entries()? {
                match entry.kind {
                    Kind::Dir => dir.remove_tree(&entry.name)?,
                    Kind::File | Kind::Other => dir.remove(&entry.name)?,
                }
            }
            self.inner.remove_dir(child)
        } else {
            self.remove(child)
        }
    }

    pub fn fs_type(&self) -> io::Result<String> {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
        let mut current = self.path.as_path();
        while current.parent().is_some_and(|parent| parent != current) {
            current = current.parent().unwrap();
        }
        let mut root: Vec<u16> = current.as_os_str().encode_wide().collect();
        if !root.ends_with(&[0]) {
            root.push(0);
        }
        let drive_type = unsafe { GetDriveTypeW(root.as_ptr()) };
        Ok(if drive_type == 4 {
            "Remote".into()
        } else {
            "Local".into()
        })
    }
}

fn temp_name() -> io::Result<String> {
    let mut random = [0u8; 16];
    getrandom::fill(&mut random).map_err(io::Error::other)?;
    Ok(format!("{}.tmp", hex(&random)))
}

pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[usize::from(byte >> 4)] as char);
        out.push(DIGITS[usize::from(byte & 0xf)] as char);
    }
    out
}

pub fn unhex<const N: usize>(text: &str) -> Option<[u8; N]> {
    let text = text.as_bytes();
    if text.len() != N * 2 {
        return None;
    }
    let digit = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    };
    let mut out = [0u8; N];
    for (index, pair) in text.as_chunks::<2>().0.iter().enumerate() {
        out[index] = (digit(pair[0])? << 4) | digit(pair[1])?;
    }
    Some(out)
}

pub fn id_name<const N: usize>(name: &str, suffix: &str) -> Option<[u8; N]> {
    unhex::<N>(name.strip_suffix(suffix)?)
}
