use std::ffi::CStr;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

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

pub fn set(path: &Path, tag: &str, add: bool) -> Result<(), String> {
    static EDIT: Mutex<()> = Mutex::new(());
    let _guard = EDIT.lock().unwrap_or_else(PoisonError::into_inner);
    autoreleasepool(|_| edit(path, tag, add)).map_err(|problem| {
        format!(
            "Couldn't change the Finder tags of “{}”: {problem}",
            path.display()
        )
    })
}

fn edit(path: &Path, tag: &str, add: bool) -> Result<(), String> {
    let new = add.then(|| new_entry(tag)).transpose()?;
    let file = open(path)?;
    let info = read(&file, FINDER_INFO)?;
    let label = info
        .as_deref()
        .and_then(|info| info.get(LABEL_BYTE))
        .map_or(0, |flags| (flags & LABEL_BITS) >> 1);
    let mut entries = match read(&file, TAGS)? {
        Some(bytes) => decode(&bytes)?,
        None => Vec::new(),
    };
    if entries.is_empty() && label != 0 {
        entries.push(label_entry(label)?);
    }
    if entries.iter().any(|entry| same_finder_tag(name(entry), tag)) == add {
        return Ok(());
    }
    match new {
        Some(entry) => entries.push(entry),
        None => entries.retain(|entry| !same_finder_tag(name(entry), tag)),
    }
    write(&file, TAGS, &encode(&entries)?)?;
    let wanted = entries
        .iter()
        .rev()
        .map(|entry| colour(entry))
        .find(|colour| *colour != 0)
        .unwrap_or(0);
    if wanted != label {
        let mut info = info.unwrap_or_default();
        info.resize(FINDER_INFO_BYTES, 0);
        info[LABEL_BYTE] = (info[LABEL_BYTE] & !LABEL_BITS) | (wanted << 1);
        write(&file, FINDER_INFO, &info)?;
    }
    Ok(())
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
    unsafe { url.setResourceValue_forKey_error(Some(&tags), NSURLTagNamesKey) }
        .map_err(|error| error.localizedDescription().to_string())?;
    read(scratch.as_file(), TAGS)?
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

fn open(path: &Path) -> Result<File, String> {
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|error| {
            if error.raw_os_error() == Some(libc::ELOOP) {
                "it is a symbolic link".to_owned()
            } else {
                error.to_string()
            }
        })
}

fn read(file: &File, attribute: &CStr) -> Result<Option<Vec<u8>>, String> {
    let get = |buffer: *mut u8, length: usize| {
        let size =
            unsafe { libc::fgetxattr(file.as_raw_fd(), attribute.as_ptr(), buffer.cast(), length, 0, 0) };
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

fn write(file: &File, attribute: &CStr, value: &[u8]) -> Result<(), String> {
    let written = unsafe {
        libc::fsetxattr(
            file.as_raw_fd(),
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

fn decode(bytes: &[u8]) -> Result<Vec<String>, String> {
    let unreadable = || "the stored tags can't be read".to_owned();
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
