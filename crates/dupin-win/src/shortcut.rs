use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    IPersistFile, STGM_READ,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::core::{Interface, PCWSTR};

const MAX_PATH: usize = 260;

pub(crate) struct Com;

impl Com {
    pub(crate) fn start() -> Option<Self> {
        // SAFETY: Initializes COM for the calling thread; `Drop` balances a successful call.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok().ok()?;
        Some(Self)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: Balances the successful `CoInitializeEx` in `start`.
        unsafe { CoUninitialize() };
    }
}

pub(crate) fn target(shortcut: &Path) -> Option<PathBuf> {
    let name: Vec<u16> = shortcut.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut buffer = [0u16; MAX_PATH];
    // SAFETY: COM is initialized on this thread by `Com`; `name` is NUL-terminated and outlives
    // `Load`, and `buffer` is a writable MAX_PATH buffer.
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = link.cast().ok()?;
        file.Load(PCWSTR(name.as_ptr()), STGM_READ).ok()?;
        link.GetPath(&mut buffer, std::ptr::null_mut(), 0).ok()?;
    }
    let length = buffer.iter().position(|&unit| unit == 0)?;
    let target = PathBuf::from(OsString::from_wide(&buffer[..length]));
    target.is_file().then_some(target)
}
