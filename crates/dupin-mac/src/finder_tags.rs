use std::collections::BTreeMap;
use std::ffi::CStr;
use std::fs::{File, Metadata, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use dupin_core::same_finder_tag;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::AnyObject;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{
    NSArray, NSData, NSPropertyListFormat, NSPropertyListMutabilityOptions, NSPropertyListSerialization,
    NSString, NSURLTagNamesKey,
};

const TAGS: &CStr = c"com.apple.metadata:_kMDItemUserTags";
const FINDER_INFO: &CStr = c"com.apple.FinderInfo";
const FINDER_INFO_BYTES: usize = 32;
const LABEL_BYTE: usize = 9;
const LABEL_BITS: u8 = 0b1110;
const COLOURS: u8 = 8;
const SYMBOLIC_LINK: &str = "it is a symbolic link";
const NOT_A_FILE: &str = "it is not a file or a folder";

type FileLock = Arc<Mutex<()>>;

#[derive(Debug)]
enum Problem {
    Unchanged(String),
    LabelLeftBehind(String),
}

impl From<String> for Problem {
    fn from(reason: String) -> Self {
        Self::Unchanged(reason)
    }
}

trait Attributes {
    fn get(&self, attribute: &CStr) -> Result<Option<Vec<u8>>, String>;
    fn put(&self, attribute: &CStr, value: &[u8]) -> Result<(), String>;
    fn remove(&self, attribute: &CStr) -> Result<(), String>;
}

struct Tags {
    stored: Option<Vec<u8>>,
    entries: Vec<String>,
}

impl Tags {
    fn read(file: &impl Attributes) -> Result<Self, String> {
        let label = label_in(file.get(FINDER_INFO)?.as_deref());
        let stored = file.get(TAGS)?;
        let mut entries = stored.as_deref().map(decode).transpose()?.unwrap_or_default();
        if entries.is_empty() && label != 0 {
            entries.push(label_entry(label)?);
        }
        Ok(Self { stored, entries })
    }
}

pub fn set(path: &Path, tag: &str, add: bool) -> Result<(), String> {
    autoreleasepool(|_| {
        let (file, metadata) = open(path)?;
        let lock = lock_of(&metadata);
        let _editing = lock.lock().unwrap_or_else(PoisonError::into_inner);
        edit(&file, tag, add, new_entry)
    })
    .map_err(|problem| match problem {
        Problem::Unchanged(reason) => {
            format!(
                "Couldn't change the Finder tags of “{}”: {reason}",
                path.display()
            )
        }
        Problem::LabelLeftBehind(reason) => format!(
            "Changed the Finder tags of “{}”, but not its old Finder label, and couldn't put the tags back: {reason}",
            path.display()
        ),
    })
}

fn lock_of(metadata: &Metadata) -> FileLock {
    static LOCKS: Mutex<BTreeMap<(u64, u64), FileLock>> = Mutex::new(BTreeMap::new());
    let mut locks = LOCKS.lock().unwrap_or_else(PoisonError::into_inner);
    locks.retain(|_, lock| Arc::strong_count(lock) > 1);
    Arc::clone(locks.entry((metadata.dev(), metadata.ino())).or_default())
}

fn edit(
    file: &impl Attributes,
    tag: &str,
    add: bool,
    new_entry: impl Fn(&str) -> Result<String, String>,
) -> Result<(), Problem> {
    let prepared = if add && !holds(&Tags::read(file)?.entries, tag) {
        Some(new_entry(tag)?)
    } else {
        None
    };
    let Tags { stored, mut entries } = Tags::read(file)?;
    let changes = holds(&entries, tag) != add;
    if changes {
        if add {
            entries.push(match prepared {
                Some(entry) => entry,
                None => new_entry(tag)?,
            });
        } else {
            entries.retain(|entry| !same_finder_tag(name(entry), tag));
        }
        let encoded = (!entries.is_empty()).then(|| encode(&entries)).transpose()?;
        store(file, encoded.as_deref())?;
    }
    let wanted = entries
        .iter()
        .rev()
        .map(|entry| colour(entry))
        .find(|colour| *colour != 0)
        .unwrap_or(0);
    if let Err(reason) = set_label(file, wanted) {
        if changes && let Err(restore) = store(file, stored.as_deref()) {
            return Err(Problem::LabelLeftBehind(format!("{reason}; {restore}")));
        }
        return Err(Problem::Unchanged(reason));
    }
    Ok(())
}

fn store(file: &impl Attributes, tags: Option<&[u8]>) -> Result<(), String> {
    match tags {
        Some(tags) => file.put(TAGS, tags),
        None => file.remove(TAGS),
    }
}

fn set_label(file: &impl Attributes, label: u8) -> Result<(), String> {
    let info = file.get(FINDER_INFO)?;
    if label_in(info.as_deref()) == label {
        return Ok(());
    }
    let mut info = info.unwrap_or_default();
    info.resize(FINDER_INFO_BYTES, 0);
    info[LABEL_BYTE] = (info[LABEL_BYTE] & !LABEL_BITS) | (label << 1);
    file.put(FINDER_INFO, &info)
}

fn label_in(info: Option<&[u8]>) -> u8 {
    info.and_then(|info| info.get(LABEL_BYTE))
        .map_or(0, |flags| (flags & LABEL_BITS) >> 1)
}

fn holds(entries: &[String], tag: &str) -> bool {
    entries.iter().any(|entry| same_finder_tag(name(entry), tag))
}

fn name(entry: &str) -> &str {
    entry.split_once('\n').map_or(entry, |(name, _)| name)
}

fn colour(entry: &str) -> u8 {
    entry
        .split_once('\n')
        .and_then(|(_, colour)| colour.parse().ok())
        .filter(|colour| *colour < COLOURS)
        .unwrap_or(0)
}

fn new_entry(tag: &str) -> Result<String, String> {
    let scratch = tempfile::NamedTempFile::new().map_err(|error| error.to_string())?;
    let url = crate::workspace::file_url(scratch.path());
    let tags = NSArray::from_retained_slice(&[NSString::from_str(tag)]);
    // SAFETY: The tag names key is a Foundation constant, and its value is an array of strings.
    unsafe { url.setResourceValue_forKey_error(Some(&tags), NSURLTagNamesKey) }
        .map_err(|error| error.localizedDescription().to_string())?;
    scratch
        .as_file()
        .get(TAGS)?
        .map(|bytes| decode(&bytes))
        .transpose()?
        .and_then(|entries| entries.into_iter().next())
        .ok_or_else(|| "macOS stored no tag.".to_owned())
}

fn label_entry(label: u8) -> Result<String, String> {
    NSWorkspace::sharedWorkspace()
        .fileLabels()
        .iter()
        .nth(usize::from(label))
        .map(|name| format!("{name}\n{label}"))
        .ok_or_else(|| "The Finder label has no name.".to_owned())
}

fn open(path: &Path) -> Result<(File, Metadata), String> {
    let kind = std::fs::symlink_metadata(path)
        .map_err(|error| error.to_string())?
        .file_type();
    if kind.is_symlink() {
        return Err(SYMBOLIC_LINK.to_owned());
    }
    if !kind.is_file() && !kind.is_dir() {
        return Err(NOT_A_FILE.to_owned());
    }
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|error| {
            if error.raw_os_error() == Some(libc::ELOOP) && path.is_symlink() {
                SYMBOLIC_LINK.to_owned()
            } else {
                error.to_string()
            }
        })?;
    let metadata = file.metadata().map_err(|error| error.to_string())?;
    if !metadata.is_file() && !metadata.is_dir() {
        return Err(NOT_A_FILE.to_owned());
    }
    Ok((file, metadata))
}

impl Attributes for File {
    fn get(&self, attribute: &CStr) -> Result<Option<Vec<u8>>, String> {
        let get = |buffer: *mut u8, length: usize| {
            // SAFETY: The descriptor is open, the name is a C string, and the buffer holds `length` bytes or is null with none.
            let size =
                unsafe { libc::fgetxattr(self.as_raw_fd(), attribute.as_ptr(), buffer.cast(), length, 0, 0) };
            usize::try_from(size).map_err(|_| io::Error::last_os_error())
        };
        let size = match get(std::ptr::null_mut(), 0) {
            Ok(size) => size,
            Err(error) if error.raw_os_error() == Some(libc::ENOATTR) => return Ok(None),
            Err(error) => return Err(error.to_string()),
        };
        let mut bytes = vec![0; size];
        let size = get(bytes.as_mut_ptr(), bytes.len()).map_err(|error| error.to_string())?;
        bytes.truncate(size);
        Ok(Some(bytes))
    }

    fn put(&self, attribute: &CStr, value: &[u8]) -> Result<(), String> {
        // SAFETY: The descriptor is open, the name is a C string, and `value` is valid for its length.
        let written = unsafe {
            libc::fsetxattr(
                self.as_raw_fd(),
                attribute.as_ptr(),
                value.as_ptr().cast(),
                value.len(),
                0,
                0,
            )
        };
        if written != 0 {
            return Err(io::Error::last_os_error().to_string());
        }
        Ok(())
    }

    fn remove(&self, attribute: &CStr) -> Result<(), String> {
        // SAFETY: The descriptor is open and the name is a C string.
        let removed = unsafe { libc::fremovexattr(self.as_raw_fd(), attribute.as_ptr(), 0) };
        let error = io::Error::last_os_error();
        if removed != 0 && error.raw_os_error() != Some(libc::ENOATTR) {
            return Err(error.to_string());
        }
        Ok(())
    }
}

fn decode(bytes: &[u8]) -> Result<Vec<String>, String> {
    let unreadable = || "the stored tags can't be read".to_owned();
    // SAFETY: The data is valid for the call, and a null format pointer is allowed.
    let plist: Retained<AnyObject> = unsafe {
        NSPropertyListSerialization::propertyListWithData_options_format_error(
            &NSData::with_bytes(bytes),
            NSPropertyListMutabilityOptions::Immutable,
            std::ptr::null_mut(),
        )
    }
    .map_err(|_| unreadable())?;
    plist
        .downcast_ref::<NSArray>()
        .ok_or_else(unreadable)?
        .iter()
        .map(|entry| {
            entry
                .downcast_ref::<NSString>()
                .map(ToString::to_string)
                .ok_or_else(unreadable)
        })
        .collect()
}

fn encode(entries: &[String]) -> Result<Vec<u8>, String> {
    let entries: Vec<_> = entries.iter().map(|entry| NSString::from_str(entry)).collect();
    // SAFETY: An array of strings is a property list, and binary plists take no write options.
    unsafe {
        NSPropertyListSerialization::dataWithPropertyList_format_options_error(
            &NSArray::from_retained_slice(&entries),
            NSPropertyListFormat::BinaryFormat_v1_0,
            0,
        )
    }
    .map(|data| data.to_vec())
    .map_err(|error| error.localizedDescription().to_string())
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    struct Failing {
        file: File,
        tag_writes: Cell<usize>,
    }

    impl Failing {
        fn tag_write(&self) -> Result<(), String> {
            let left = self.tag_writes.get().checked_sub(1).ok_or("tags refused")?;
            self.tag_writes.set(left);
            Ok(())
        }
    }

    impl Attributes for Failing {
        fn get(&self, attribute: &CStr) -> Result<Option<Vec<u8>>, String> {
            self.file.get(attribute)
        }

        fn put(&self, attribute: &CStr, value: &[u8]) -> Result<(), String> {
            if attribute == FINDER_INFO {
                return Err("label refused".to_owned());
            }
            self.tag_write()?;
            self.file.put(attribute, value)
        }

        fn remove(&self, attribute: &CStr) -> Result<(), String> {
            self.tag_write()?;
            self.file.remove(attribute)
        }
    }

    fn red(_: &str) -> Result<String, String> {
        Ok("Red\n6".to_owned())
    }

    fn tagged(entries: &[&str]) -> (tempfile::NamedTempFile, Option<Vec<u8>>) {
        let file = tempfile::NamedTempFile::new().unwrap();
        if !entries.is_empty() {
            let entries: Vec<_> = entries.iter().map(|entry| (*entry).to_owned()).collect();
            file.as_file().put(TAGS, &encode(&entries).unwrap()).unwrap();
        }
        let stored = file.as_file().get(TAGS).unwrap();
        (file, stored)
    }

    fn failing(file: &tempfile::NamedTempFile, tag_writes: usize) -> Failing {
        Failing {
            file: file.reopen().unwrap(),
            tag_writes: Cell::new(tag_writes),
        }
    }

    #[test]
    fn a_label_that_cant_be_written_puts_the_tags_back() {
        for entries in [&["Kept\n0"][..], &[]] {
            let (file, before) = tagged(entries);
            let problem = edit(&failing(&file, 2), "Red", true, red).unwrap_err();
            assert!(matches!(problem, Problem::Unchanged(reason) if reason == "label refused"));
            assert_eq!(file.as_file().get(TAGS).unwrap(), before, "{entries:?}");
        }

        let (file, before) = tagged(&["Kept\n0"]);
        let problem = edit(&failing(&file, 1), "Red", true, red).unwrap_err();
        assert!(
            matches!(problem, Problem::LabelLeftBehind(reason) if reason == "label refused; tags refused")
        );
        assert_ne!(file.as_file().get(TAGS).unwrap(), before);
    }

    #[test]
    fn a_repeat_run_repairs_the_label_and_the_last_tag_takes_the_attribute_with_it() {
        let (file, before) = tagged(&["Red\n6"]);
        edit(file.as_file(), "Red", true, red).unwrap();
        assert_eq!(label_in(file.as_file().get(FINDER_INFO).unwrap().as_deref()), 6);
        assert_eq!(file.as_file().get(TAGS).unwrap(), before);

        edit(file.as_file(), "Red", false, red).unwrap();
        assert_eq!(label_in(file.as_file().get(FINDER_INFO).unwrap().as_deref()), 0);
        assert_eq!(file.as_file().get(TAGS).unwrap(), None);
    }

    #[test]
    fn links_and_special_files_are_refused_untouched() {
        let root = tempfile::tempdir().unwrap();
        let [target, link, pipe] = ["target", "link", "pipe"].map(|name| root.path().join(name));
        std::fs::write(&target, "").unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let name = std::ffi::CString::new(pipe.as_os_str().as_encoded_bytes()).unwrap();
        // SAFETY: `name` is a C string naming a new entry in the test's own folder.
        assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);

        assert!(set(&link, "Red", true).unwrap_err().ends_with(SYMBOLIC_LINK));
        assert!(set(&pipe, "Red", true).unwrap_err().ends_with(NOT_A_FILE));
        assert_eq!(File::open(&target).unwrap().get(TAGS).unwrap(), None);
    }
}
