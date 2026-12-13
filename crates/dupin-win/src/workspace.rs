use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use windows_sys::Win32::UI::Shell::{
    FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, SHFILEOPSTRUCTW,
    SHFileOperationW, ShellExecuteW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{SW_SHOW, SW_SHOWNORMAL};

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Application {
    pub path: PathBuf,
    pub name: String,
    pub default: bool,
}

pub fn run(action: &Action) -> Result<(), String> {
    match action {
        Action::Open(path) => open_with("open", path, None, SW_SHOWNORMAL),
        Action::OpenApp { bundle_id, .. } => application_path(bundle_id)
            .ok_or_else(|| format!("Couldn't find the app “{bundle_id}”."))
            .and_then(|path| open_with("open", &path, None, SW_SHOWNORMAL)),
        Action::Reveal(path) => open_with(
            "open",
            Path::new("explorer.exe"),
            Some(&format!("/select,{}", quote_windows_arg(&path.to_string_lossy()))),
            SW_SHOWNORMAL,
        ),
        Action::OpenUrl(url) => open_with("open", Path::new(url), None, SW_SHOW),
        Action::OpenWith { path, application } => open_with(
            "open",
            application,
            Some(&quote_windows_arg(&path.to_string_lossy())),
            SW_SHOWNORMAL,
        ),
        Action::Trash(path) => trash(path),
    }
}

pub fn application_path(_: &str) -> Option<PathBuf> {
    None
}

pub fn application_name(bundle_id: &str) -> Option<String> {
    application_path(bundle_id)
        .and_then(|path| path.file_stem().map(|name| name.to_string_lossy().into_owned()))
}

pub fn applications_for(path: &Path) -> Result<Vec<Application>, String> {
    if path.exists() {
        Ok(Vec::new())
    } else {
        Err("This item no longer exists.".into())
    }
}

pub fn open(path: &Path) -> bool {
    open_with("open", path, None, SW_SHOWNORMAL).is_ok()
}

fn open_with(verb: &str, path: &Path, parameters: Option<&str>, show: i32) -> Result<(), String> {
    let verb: Vec<u16> = OsStr::new(verb).encode_wide().chain(Some(0)).collect();
    let path: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let parameters =
        parameters.map(|value| OsStr::new(value).encode_wide().chain(Some(0)).collect::<Vec<_>>());
    let parameters = parameters
        .as_ref()
        .map_or(std::ptr::null(), |value| value.as_ptr());
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            path.as_ptr(),
            parameters,
            std::ptr::null(),
            show,
        )
    } as usize;
    if result > 32 {
        Ok(())
    } else {
        Err(format!(
            "Windows could not open the item (ShellExecuteW code {result})."
        ))
    }
}

fn quote_windows_arg(value: &str) -> String {
    let mut quoted = String::from("\"");
    let mut slashes = 0;
    for character in value.chars() {
        match character {
            '\\' => slashes += 1,
            '"' => {
                quoted.extend(std::iter::repeat_n('\\', slashes * 2 + 1));
                quoted.push('"');
                slashes = 0;
            }
            _ => {
                quoted.extend(std::iter::repeat_n('\\', slashes));
                quoted.push(character);
                slashes = 0;
            }
        }
    }
    quoted.extend(std::iter::repeat_n('\\', slashes * 2));
    quoted.push('"');
    quoted
}

fn trash(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("“{}” no longer exists.", path.display()));
    }
    let from: Vec<u16> = path.as_os_str().encode_wide().chain([0, 0]).collect();
    let mut operation = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: from.as_ptr(),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT) as u16,
        ..Default::default()
    };
    let result = unsafe { SHFileOperationW(&mut operation) };
    if result == 0 && operation.fAnyOperationsAborted == 0 {
        Ok(())
    } else {
        Err(format!("Couldn't move “{}” to the Recycle Bin.", path.display()))
    }
}
