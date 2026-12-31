#[cfg(unix)]
const FILES_ALREADY_OPEN: libc::rlim_t = 8;

#[cfg(unix)]
pub fn limit_resources() {
    let limits = [
        (libc::RLIMIT_CORE, 0),
        (libc::RLIMIT_FSIZE, 0),
        (libc::RLIMIT_NPROC, 0),
        (libc::RLIMIT_NOFILE, FILES_ALREADY_OPEN),
        #[cfg(target_os = "linux")]
        (libc::RLIMIT_AS, 512 * 1024 * 1024),
    ];
    for (resource, value) in limits {
        let limit = libc::rlimit {
            rlim_cur: value,
            rlim_max: value,
        };
        // SAFETY: `limit` is a valid rlimit for the duration of the call.
        unsafe { libc::setrlimit(resource, &limit) };
    }
}

#[cfg(windows)]
pub fn limit_resources() {}

#[cfg(target_os = "macos")]
mod platform {
    use std::ffi::{CStr, c_char, c_int};

    unsafe extern "C" {
        fn sandbox_init(profile: *const c_char, flags: u64, errorbuf: *mut *mut c_char) -> c_int;
        fn sandbox_free_error(errorbuf: *mut c_char);
        fn sandbox_check(pid: libc::pid_t, operation: *const c_char, kind: c_int, ...) -> c_int;
    }

    pub fn inherited() -> bool {
        // SAFETY: a null operation asks only whether the process is sandboxed, and takes no
        // other arguments.
        unsafe { sandbox_check(libc::getpid(), std::ptr::null(), 0) == 1 }
    }

    pub(super) const PROFILE: &CStr = c"(version 1)\n(deny default)\n";

    pub fn enter() -> Result<(), String> {
        let mut error = std::ptr::null_mut();
        // SAFETY: `PROFILE` is NUL-terminated and static; `error` receives a
        // string that only `sandbox_free_error` releases. Flags 0 means `PROFILE` is SBPL.
        let status = unsafe { sandbox_init(PROFILE.as_ptr(), 0, &mut error) };
        if status == 0 {
            return Ok(());
        }
        let refused = if error.is_null() {
            "the sandbox profile was refused".to_owned()
        } else {
            // SAFETY: a non-null `error` is a NUL-terminated string from sandbox_init.
            let reason = unsafe { CStr::from_ptr(error) }.to_string_lossy().into_owned();
            // SAFETY: `error` came from sandbox_init and is freed once.
            unsafe { sandbox_free_error(error) };
            reason
        };
        if inherited() {
            return Err(format!(
                "Dupin already runs inside another sandbox, which the extension host can't replace ({refused})"
            ));
        }
        Err(refused)
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    #[cfg(windows)]
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    #[cfg(windows)]
    use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TokenIsAppContainer};
    #[cfg(windows)]
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    pub fn inherited() -> bool {
        #[cfg(windows)]
        {
            let mut token: HANDLE = std::ptr::null_mut();
            // SAFETY: The current process pseudohandle is valid and `token` receives the opened query handle.
            if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
                return false;
            }
            let mut value = 0u32;
            let mut returned = 0u32;
            // SAFETY: `value` and `returned` are valid output storage for TokenIsAppContainer.
            let result = unsafe {
                GetTokenInformation(
                    token,
                    TokenIsAppContainer,
                    (&mut value as *mut u32).cast(),
                    std::mem::size_of::<u32>() as u32,
                    &mut returned,
                )
            };
            // SAFETY: `token` was returned by OpenProcessToken and is closed exactly once.
            unsafe { CloseHandle(token) };
            result != 0 && returned >= std::mem::size_of::<u32>() as u32 && value != 0
        }
        #[cfg(not(windows))]
        {
            false
        }
    }

    pub fn enter() -> Result<(), String> {
        if inherited() {
            Ok(())
        } else {
            Err("the extension host wasn't started in a Windows AppContainer".into())
        }
    }
}

pub use platform::{enter, inherited};

#[cfg(target_os = "macos")]
pub const PROFILE_BYTES: &[u8] = platform::PROFILE.to_bytes();
#[cfg(not(target_os = "macos"))]
pub const PROFILE_BYTES: &[u8] = b"unsupported";
