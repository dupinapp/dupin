use std::ffi::{CStr, CString};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSWorkspace, NSWorkspaceOpenConfiguration};
use objc2_foundation::{
    NSArray, NSData, NSFileManager, NSPropertyListFormat, NSPropertyListMutabilityOptions,
    NSPropertyListSerialization, NSString, NSURL,
};

#[derive(Debug)]
pub enum Action {
    Open(PathBuf),
    OpenApp {
        bundle_id: String,
        hide_if_frontmost: bool,
    },
    Reveal(PathBuf),
    OpenUrl(String),
    OpenWith {
        path: PathBuf,
        application: PathBuf,
    },
    Trash(PathBuf),
}

pub fn run(action: &Action) -> Result<(), String> {
    autoreleasepool(|_| match action {
        Action::Open(path) => open(path)
            .then_some(())
            .ok_or_else(|| format!("Couldn't open “{}”.", path.display())),
        Action::OpenApp {
            bundle_id,
            hide_if_frontmost,
        } => open_app(bundle_id, *hide_if_frontmost),
        Action::OpenUrl(url) => open_url(url)
            .then_some(())
            .ok_or_else(|| "Couldn't open this link.".into()),
        Action::Reveal(path) => {
            if !path.exists() {
                return Err(format!("“{}” no longer exists.", path.display()));
            }
            reveal(path);
            Ok(())
        }
        Action::OpenWith { path, application } => {
            let (sender, receiver) = std::sync::mpsc::channel();
            let completion = block2::RcBlock::new(
                move |app: *mut objc2_app_kit::NSRunningApplication,
                      error: *mut objc2_foundation::NSError| {
                    let result = if let Some(error) = unsafe { error.as_ref() } {
                        Err(error.localizedDescription().to_string())
                    } else if app.is_null() {
                        Err("The application did not open.".into())
                    } else {
                        Ok(())
                    };
                    let _ = sender.send(result);
                },
            );
            let configuration = NSWorkspaceOpenConfiguration::configuration();
            configuration.setActivates(true);
            NSWorkspace::sharedWorkspace().openURLs_withApplicationAtURL_configuration_completionHandler(
                &NSArray::from_retained_slice(&[file_url(path)]),
                &file_url(application),
                &configuration,
                Some(&completion),
            );
            receiver
                .recv()
                .map_err(|_| "The application did not report its result.".to_owned())?
                .map_err(|error| {
                    format!(
                        "Couldn't open “{}” with “{}”: {error}",
                        path.display(),
                        application.display()
                    )
                })
        }
        Action::Trash(path) => NSFileManager::defaultManager()
            .trashItemAtURL_resultingItemURL_error(&file_url(path), None)
            .map_err(|error| error.localizedDescription().to_string()),
    })
}

pub fn application_path(bundle_id: &str) -> Option<PathBuf> {
    autoreleasepool(|_| {
        let url = NSWorkspace::sharedWorkspace()
            .URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle_id))?;
        Some(PathBuf::from(url.path()?.to_string()))
    })
}

pub fn application_name(bundle_id: &str) -> Option<String> {
    application_path(bundle_id).map(|path| display_name(&path))
}

fn display_name(app: &Path) -> String {
    autoreleasepool(|_| {
        NSFileManager::defaultManager()
            .displayNameAtPath(&NSString::from_str(&app.to_string_lossy()))
            .to_string()
            .trim_suffix(".app")
            .to_owned()
    })
}

fn open_app(bundle_id: &str, hide_if_frontmost: bool) -> Result<(), String> {
    let workspace = NSWorkspace::sharedWorkspace();
    let identifier = NSString::from_str(bundle_id);
    if hide_if_frontmost
        && let Some(app) = workspace.frontmostApplication()
        && let Some(frontmost) = app.bundleIdentifier()
        && frontmost.caseInsensitiveCompare(&identifier) == objc2_foundation::NSComparisonResult::Same
    {
        return app
            .hide()
            .then_some(())
            .ok_or_else(|| format!("Couldn't hide “{bundle_id}”."));
    }
    let url = workspace
        .URLForApplicationWithBundleIdentifier(&identifier)
        .ok_or_else(|| format!("Couldn't find the app “{bundle_id}”."))?;
    workspace
        .openURL(&url)
        .then_some(())
        .ok_or_else(|| format!("Couldn't open “{bundle_id}”."))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Application {
    pub path: PathBuf,
    pub name: String,
    pub default: bool,
}

pub fn applications_for(path: &Path) -> Result<Vec<Application>, String> {
    if !path.exists() {
        return Err("This item no longer exists.".into());
    }
    autoreleasepool(|_| {
        let workspace = NSWorkspace::sharedWorkspace();
        let url = file_url(path);
        let default = workspace
            .URLForApplicationToOpenURL(&url)
            .and_then(|url| url.path())
            .map(|path| PathBuf::from(path.to_string()));
        let mut seen = std::collections::HashSet::new();
        let mut apps: Vec<_> = workspace
            .URLsForApplicationsToOpenURL(&url)
            .iter()
            .filter_map(|url| {
                let path = PathBuf::from(url.path()?.to_string());
                if !seen.insert(path.clone()) {
                    return None;
                }
                Some(Application {
                    default: default.as_ref() == Some(&path),
                    name: display_name(&path),
                    path,
                })
            })
            .collect();
        apps.sort_by_key(|app| (!app.default, app.name.to_lowercase(), app.path.clone()));
        Ok(apps)
    })
}

pub(crate) fn encode_url_component(value: &str) -> String {
    use std::fmt::Write;

    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            write!(encoded, "%{byte:02X}").expect("writing to a String cannot fail");
        }
    }
    encoded
}

pub(crate) fn open_url(value: &str) -> bool {
    let Some(url) = NSURL::URLWithString(&NSString::from_str(value)) else {
        return false;
    };
    NSWorkspace::sharedWorkspace().openURL(&url)
}

pub fn open(path: &Path) -> bool {
    NSWorkspace::sharedWorkspace().openURL(&file_url(path))
}

fn reveal(path: &Path) {
    NSWorkspace::sharedWorkspace()
        .activateFileViewerSelectingURLs(&NSArray::from_retained_slice(&[file_url(path)]));
}

fn file_url(path: &Path) -> Retained<NSURL> {
    NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()))
}

const STORED_TAGS: &CStr = c"com.apple.metadata:_kMDItemUserTags";

pub fn set_finder_tag(path: &Path, tag: &str, add: bool) -> Result<(), String> {
    use objc2_foundation::NSURLTagNamesKey;
    static EDIT: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = EDIT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let refused = || "Cannot edit Finder tags on this path.".to_owned();
    if !path.is_absolute() || path.to_str().is_none() || path.is_symlink() {
        return Err(refused());
    }
    let file = CString::new(path.as_os_str().as_bytes()).map_err(|_| refused())?;
    autoreleasepool(|_| {
        let url = file_url(path);
        let mut value = None;
        unsafe { url.getResourceValue_forKey_error(&mut value, NSURLTagNamesKey) }
            .map_err(|error| error.localizedDescription().to_string())?;
        let mut names = match value {
            Some(value) => strings(&value)?,
            None => Vec::new(),
        };
        if names.iter().any(|name| name == tag) == add {
            return Ok(());
        }
        if add {
            names.push(tag.to_owned());
        } else {
            names.retain(|name| name != tag);
        }
        let before = stored_tags(&file)?;
        let tags = string_array(&names);
        unsafe { url.setResourceValue_forKey_error(Some(&tags), NSURLTagNamesKey) }.map_err(|error| {
            format!(
                "Couldn't change the Finder tags of “{}”: {}",
                path.display(),
                error.localizedDescription()
            )
        })?;
        let mut after = stored_tags(&file)?;
        if keep_colours(&before, &mut after) {
            store_tags(&file, &after)?;
        }
        Ok(())
    })
}

fn keep_colours(before: &[String], after: &mut [String]) -> bool {
    let name = |entry: &str| entry.split('\n').next().map(str::to_owned);
    let mut changed = false;
    for entry in after {
        if let Some(original) = before.iter().find(|original| name(original) == name(entry))
            && original != entry
        {
            entry.clone_from(original);
            changed = true;
        }
    }
    changed
}

fn strings(value: &AnyObject) -> Result<Vec<String>, String> {
    let unreadable = || "Could not read the Finder tags.".to_owned();
    value
        .downcast_ref::<NSArray>()
        .ok_or_else(unreadable)?
        .iter()
        .map(|item| {
            item.downcast_ref::<NSString>()
                .map(ToString::to_string)
                .ok_or_else(unreadable)
        })
        .collect()
}

fn string_array(values: &[String]) -> Retained<NSArray<NSString>> {
    let values: Vec<_> = values.iter().map(|value| NSString::from_str(value)).collect();
    NSArray::from_retained_slice(&values)
}

fn stored_tags(file: &CStr) -> Result<Vec<String>, String> {
    let read = |buffer: *mut u8, length: usize| {
        let size = unsafe {
            libc::getxattr(
                file.as_ptr(),
                STORED_TAGS.as_ptr(),
                buffer.cast(),
                length,
                0,
                libc::XATTR_NOFOLLOW,
            )
        };
        usize::try_from(size).map_err(|_| std::io::Error::last_os_error())
    };
    let size = match read(std::ptr::null_mut(), 0) {
        Ok(size) => size,
        Err(error) if error.raw_os_error() == Some(libc::ENOATTR) => return Ok(Vec::new()),
        Err(error) => return Err(format!("Could not read the Finder tags: {error}")),
    };
    let mut bytes = vec![0; size];
    let size = read(bytes.as_mut_ptr(), bytes.len())
        .map_err(|error| format!("Could not read the Finder tags: {error}"))?;
    bytes.truncate(size);
    let plist = unsafe {
        NSPropertyListSerialization::propertyListWithData_options_format_error(
            &NSData::with_bytes(&bytes),
            NSPropertyListMutabilityOptions::Immutable,
            std::ptr::null_mut(),
        )
    }
    .map_err(|error| error.localizedDescription().to_string())?;
    strings(&plist)
}

fn store_tags(file: &CStr, entries: &[String]) -> Result<(), String> {
    let data = unsafe {
        NSPropertyListSerialization::dataWithPropertyList_format_options_error(
            &string_array(entries),
            NSPropertyListFormat::BinaryFormat_v1_0,
            0,
        )
    }
    .map_err(|error| error.localizedDescription().to_string())?
    .to_vec();
    let stored = unsafe {
        libc::setxattr(
            file.as_ptr(),
            STORED_TAGS.as_ptr(),
            data.as_ptr().cast(),
            data.len(),
            0,
            libc::XATTR_NOFOLLOW,
        )
    };
    if stored != 0 {
        return Err(format!(
            "Changed the tag but could not keep the other tags' colours: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}
