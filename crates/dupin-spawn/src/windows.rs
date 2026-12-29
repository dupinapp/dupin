use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{self, Read};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Output};
use std::thread;

use std::os::windows::io::{AsRawHandle, FromRawHandle, IntoRawHandle, OwnedHandle, RawHandle};
use std::os::windows::process::CommandExt;
use std::os::windows::process::ExitStatusExt;
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, HANDLE, INVALID_HANDLE_VALUE, SetHandleInformation, WAIT_OBJECT_0,
    WAIT_TIMEOUT,
};
use windows_sys::Win32::Security::Isolation::{
    CreateAppContainerProfile, DeriveAppContainerSidFromAppContainerName,
};
use windows_sys::Win32::Security::{FreeSid, SECURITY_ATTRIBUTES, SECURITY_CAPABILITIES};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_ATTRIBUTE_NORMAL, OPEN_EXISTING};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_PROCESS_MEMORY,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject,
    TerminateJobObject,
};
use windows_sys::Win32::System::Pipes::CreatePipe;
use windows_sys::Win32::System::Threading::{
    CREATE_SUSPENDED, CreateProcessW, DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT,
    GetExitCodeProcess, INFINITE, InitializeProcThreadAttributeList, OpenThread,
    PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, PROCESS_INFORMATION,
    ResumeThread, STARTF_USESTDHANDLES, STARTUPINFOEXW, THREAD_SUSPEND_RESUME, TerminateProcess,
    UpdateProcThreadAttribute, WaitForSingleObject,
};

pub use std::os::windows::io::OwnedHandle as OwnedFd;
pub type RawFd = i32;

const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

#[derive(Debug)]
pub struct Command {
    program: OsString,
    args: Vec<OsString>,
    clear_env: bool,
    env: BTreeMap<OsString, Option<OsString>>,
    current_dir: Option<PathBuf>,
    stdin: Option<Stdio>,
    stdout: Option<Stdio>,
    stderr: Option<Stdio>,
    descriptors: Vec<(RawFd, OwnedHandle)>,
    process_group: Option<RawFd>,
    sandboxed: bool,
}

#[derive(Debug)]
pub struct Stdio(Source);

#[derive(Debug)]
enum Source {
    Null,
    Piped,
    Handle(OwnedHandle),
}

impl Stdio {
    pub fn null() -> Self {
        Self(Source::Null)
    }

    pub fn piped() -> Self {
        Self(Source::Piped)
    }

    fn to_process(&self) -> io::Result<std::process::Stdio> {
        match &self.0 {
            Source::Null => Ok(std::process::Stdio::null()),
            Source::Piped => Ok(std::process::Stdio::piped()),
            Source::Handle(handle) => Ok(std::process::Stdio::from(File::from(handle.try_clone()?))),
        }
    }
}

impl From<OwnedHandle> for Stdio {
    fn from(handle: OwnedHandle) -> Self {
        Self(Source::Handle(handle))
    }
}

impl From<File> for Stdio {
    fn from(file: File) -> Self {
        Self(Source::Handle(file.into()))
    }
}

impl Command {
    pub fn new(program: impl AsRef<OsStr>) -> Self {
        Self {
            program: program.as_ref().to_owned(),
            args: Vec::new(),
            clear_env: false,
            env: BTreeMap::new(),
            current_dir: None,
            stdin: None,
            stdout: None,
            stderr: None,
            descriptors: Vec::new(),
            process_group: None,
            sandboxed: false,
        }
    }

    pub fn arg(&mut self, arg: impl AsRef<OsStr>) -> &mut Self {
        self.args.push(arg.as_ref().to_owned());
        self
    }

    pub fn args<I, S>(&mut self, args: I) -> &mut Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.args
            .extend(args.into_iter().map(|arg| arg.as_ref().to_owned()));
        self
    }

    pub fn env(&mut self, key: impl AsRef<OsStr>, value: impl AsRef<OsStr>) -> &mut Self {
        self.env
            .insert(key.as_ref().to_owned(), Some(value.as_ref().to_owned()));
        self
    }

    pub fn envs<I, K, V>(&mut self, vars: I) -> &mut Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<OsStr>,
        V: AsRef<OsStr>,
    {
        for (key, value) in vars {
            self.env(key, value);
        }
        self
    }

    pub fn env_remove(&mut self, key: impl AsRef<OsStr>) -> &mut Self {
        self.env.insert(key.as_ref().to_owned(), None);
        self
    }

    pub fn env_clear(&mut self) -> &mut Self {
        self.clear_env = true;
        self.env.clear();
        self
    }

    pub fn current_dir(&mut self, dir: impl AsRef<Path>) -> &mut Self {
        self.current_dir = Some(dir.as_ref().to_owned());
        self
    }

    pub fn stdin(&mut self, stdin: impl Into<Stdio>) -> &mut Self {
        self.stdin = Some(stdin.into());
        self
    }

    pub fn stdout(&mut self, stdout: impl Into<Stdio>) -> &mut Self {
        self.stdout = Some(stdout.into());
        self
    }

    pub fn stderr(&mut self, stderr: impl Into<Stdio>) -> &mut Self {
        self.stderr = Some(stderr.into());
        self
    }

    pub fn fd(&mut self, target: RawFd, source: impl Into<OwnedFd>) -> &mut Self {
        self.descriptors.retain(|(taken, _)| *taken != target);
        self.descriptors.push((target, source.into()));
        self
    }

    pub fn process_group(&mut self, group: RawFd) -> &mut Self {
        self.process_group = Some(group);
        self
    }

    pub fn sandboxed(&mut self) -> &mut Self {
        self.sandboxed = true;
        self
    }

    pub fn get_program(&self) -> &OsStr {
        &self.program
    }

    pub fn get_args(&self) -> impl Iterator<Item = &OsStr> {
        self.args.iter().map(OsString::as_os_str)
    }

    pub fn get_envs(&self) -> impl Iterator<Item = (&OsStr, Option<&OsStr>)> {
        self.env
            .iter()
            .map(|(key, value)| (key.as_os_str(), value.as_deref()))
    }

    pub fn spawn(&mut self) -> io::Result<Child> {
        self.start(Defaults::Inherit)
    }

    pub fn status(&mut self) -> io::Result<ExitStatus> {
        self.start(Defaults::Inherit)?.wait()
    }

    pub fn output(&mut self) -> io::Result<Output> {
        self.start(Defaults::Capture)?.wait_with_output()
    }

    fn start(&self, defaults: Defaults) -> io::Result<Child> {
        if self.sandboxed {
            return self.start_sandboxed();
        }
        if !self.descriptors.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "inheriting arbitrary handles is not implemented on Windows",
            ));
        }
        if self.process_group.is_some_and(|group| group != 0) {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "joining an existing process group is not implemented on Windows",
            ));
        }
        #[expect(
            clippy::disallowed_types,
            reason = "Rust opens Windows handles uninheritable, so std's children can't leak them"
        )]
        let mut command = std::process::Command::new(&self.program);
        command.args(&self.args);
        if self.clear_env {
            command.env_clear();
        }
        for (key, value) in &self.env {
            match value {
                Some(value) => {
                    command.env(key, value);
                }
                None => {
                    command.env_remove(key);
                }
            }
        }
        if let Some(dir) = &self.current_dir {
            command.current_dir(dir);
        }
        command.stdin(
            self.stdin
                .as_ref()
                .map_or_else(|| Ok(defaults.of(0)), Stdio::to_process)?,
        );
        command.stdout(
            self.stdout
                .as_ref()
                .map_or_else(|| Ok(defaults.of(1)), Stdio::to_process)?,
        );
        command.stderr(
            self.stderr
                .as_ref()
                .map_or_else(|| Ok(defaults.of(2)), Stdio::to_process)?,
        );
        if self.process_group == Some(0) {
            command.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_SUSPENDED);
        }
        let mut child = command.spawn()?;
        let mut process = if self.process_group == Some(0) {
            let job = match create_process_group_job() {
                Ok(job) => job,
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(error);
                }
            };
            // SAFETY: The child handle is live and the job is privately owned by this wrapper.
            if unsafe {
                AssignProcessToJobObject(job.as_raw_handle() as HANDLE, child.as_raw_handle() as HANDLE)
            } == 0
            {
                let error = last_error();
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
            let thread = match suspended_thread(child.id()) {
                Ok(thread) => thread,
                Err(error) => {
                    // SAFETY: The child is still suspended and assigned to this private job.
                    unsafe { TerminateJobObject(job.as_raw_handle() as HANDLE, 1) };
                    let _ = child.wait();
                    return Err(error);
                }
            };
            // SAFETY: Resume only after the suspended child has joined its private job.
            if unsafe { ResumeThread(thread.as_raw_handle() as HANDLE) } == u32::MAX {
                let error = last_error();
                // SAFETY: The child remains assigned to the private job.
                unsafe { TerminateJobObject(job.as_raw_handle() as HANDLE, 1) };
                let _ = child.wait();
                return Err(error);
            }
            Process::Grouped { process: child, job }
        } else {
            Process::Standard(child)
        };
        let (stdin, stdout, stderr) = match &mut process {
            Process::Standard(child) | Process::Grouped { process: child, .. } => {
                (child.stdin.take(), child.stdout.take(), child.stderr.take())
            }
            Process::AppContainer { .. } => unreachable!(),
        };
        Ok(Child {
            process,
            stdin: stdin.map(file_from_child),
            stdout: stdout.map(file_from_child),
            stderr: stderr.map(file_from_child),
        })
    }

    fn start_sandboxed(&self) -> io::Result<Child> {
        if !self.clear_env || !self.env.is_empty() || !self.descriptors.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "the AppContainer launcher requires a cleared environment and no extra handles",
            ));
        }
        if self.process_group.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "the AppContainer launcher owns its process job",
            ));
        }
        let mut stdin_read = invalid_handle();
        let mut stdin_write = invalid_handle();
        let mut stdout_read = invalid_handle();
        let mut stdout_write = invalid_handle();
        let security = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: std::ptr::null_mut(),
            bInheritHandle: 1,
        };
        // SAFETY: All output pointers refer to live handle slots and the attributes stay live for each call.
        if unsafe { CreatePipe(&mut stdin_read, &mut stdin_write, &security, 0) } == 0
            || unsafe { CreatePipe(&mut stdout_read, &mut stdout_write, &security, 0) } == 0
        {
            close_if_valid(stdin_read);
            close_if_valid(stdin_write);
            close_if_valid(stdout_read);
            close_if_valid(stdout_write);
            return Err(last_error());
        }
        let stdin_read = owned(stdin_read);
        let stdin_write = owned(stdin_write);
        let stdout_read = owned(stdout_read);
        let stdout_write = owned(stdout_write);
        // SAFETY: These are the parent-side pipe handles; clearing inheritance prevents leakage to later children.
        if unsafe { SetHandleInformation(stdin_write.as_raw_handle() as HANDLE, 1, 0) } == 0
            || unsafe { SetHandleInformation(stdout_read.as_raw_handle() as HANDLE, 1, 0) } == 0
        {
            return Err(last_error());
        }
        let nul_name: Vec<u16> = OsStr::new("NUL").encode_wide().chain(Some(0)).collect();
        // SAFETY: NUL is a valid terminated device path and security makes the handle inheritable for this spawn only.
        let stderr = unsafe {
            CreateFileW(
                nul_name.as_ptr(),
                0x4000_0000,
                3,
                &security,
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                std::ptr::null_mut(),
            )
        };
        if stderr.is_null() || stderr == invalid_handle() {
            return Err(last_error());
        }
        let stderr = owned(stderr);
        let inherited = [
            stdin_read.as_raw_handle() as HANDLE,
            stdout_write.as_raw_handle() as HANDLE,
            stderr.as_raw_handle() as HANDLE,
        ];
        let sid = app_container_sid()?;
        let mut capabilities = SECURITY_CAPABILITIES {
            AppContainerSid: sid,
            Capabilities: std::ptr::null_mut(),
            CapabilityCount: 0,
            Reserved: 0,
        };
        let job = create_job()?;
        let mut attribute_size = 0usize;
        // SAFETY: The first call asks Windows for the required storage size and writes it to `attribute_size`.
        unsafe { InitializeProcThreadAttributeList(std::ptr::null_mut(), 2, 0, &mut attribute_size) };
        let mut attribute_storage = vec![0usize; attribute_size.div_ceil(std::mem::size_of::<usize>())];
        let attributes = attribute_storage.as_mut_ptr().cast();
        // SAFETY: `attribute_storage` has the size reported by Windows and remains live until the list is deleted.
        if unsafe { InitializeProcThreadAttributeList(attributes, 2, 0, &mut attribute_size) } == 0 {
            unsafe { FreeSid(sid) };
            return Err(last_error());
        }
        // SAFETY: Each value points to initialized storage kept alive through process creation.
        let attributes_ready = unsafe {
            UpdateProcThreadAttribute(
                attributes,
                0,
                PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES as usize,
                (&mut capabilities as *mut SECURITY_CAPABILITIES).cast(),
                std::mem::size_of::<SECURITY_CAPABILITIES>(),
                std::ptr::null_mut(),
                std::ptr::null(),
            ) != 0
                && UpdateProcThreadAttribute(
                    attributes,
                    0,
                    PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                    inherited.as_ptr().cast(),
                    std::mem::size_of_val(&inherited),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                ) != 0
        };
        if !attributes_ready {
            unsafe {
                DeleteProcThreadAttributeList(attributes);
                FreeSid(sid);
            }
            return Err(last_error());
        }
        let mut startup = STARTUPINFOEXW::default();
        startup.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        startup.StartupInfo.hStdInput = inherited[0];
        startup.StartupInfo.hStdOutput = inherited[1];
        startup.StartupInfo.hStdError = inherited[2];
        startup.lpAttributeList = attributes;
        let mut process = PROCESS_INFORMATION::default();
        let mut command_line = command_line(&self.program, &self.args);
        let application: Vec<u16> = self.program.encode_wide().chain(Some(0)).collect();
        let system_root: Vec<u16> = std::env::var_os("SystemRoot")
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "SystemRoot is not set"))?
            .encode_wide()
            .chain(Some(0))
            .collect();
        let env_block = sandbox_environment(&system_root[..system_root.len() - 1]);
        // SAFETY: Process startup structures, handle list, command line and AppContainer attributes remain valid for the call.
        let created = unsafe {
            CreateProcessW(
                application.as_ptr(),
                command_line.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1,
                EXTENDED_STARTUPINFO_PRESENT | CREATE_SUSPENDED | 0x0000_0400,
                env_block.as_ptr().cast(),
                system_root.as_ptr(),
                (&startup as *const STARTUPINFOEXW).cast(),
                &mut process,
            )
        };
        unsafe {
            DeleteProcThreadAttributeList(attributes);
            FreeSid(sid);
        }
        if created == 0 {
            return Err(last_error());
        }
        let process_handle = owned(process.hProcess);
        let thread_handle = owned(process.hThread);
        // SAFETY: The job and process handles are valid, and the process is still suspended.
        if unsafe {
            AssignProcessToJobObject(
                job.as_raw_handle() as HANDLE,
                process_handle.as_raw_handle() as HANDLE,
            )
        } == 0
        {
            // SAFETY: The process is suspended and the handle is owned by this child wrapper.
            unsafe { TerminateProcess(process_handle.as_raw_handle() as HANDLE, 1) };
            return Err(last_error());
        }
        // SAFETY: The primary thread is suspended and resumes only after AppContainer and job setup succeeded.
        if unsafe { ResumeThread(thread_handle.as_raw_handle() as HANDLE) } == u32::MAX {
            unsafe { TerminateJobObject(job.as_raw_handle() as HANDLE, 1) };
            return Err(last_error());
        }
        drop(stdin_read);
        drop(stdout_write);
        drop(stderr);
        Ok(Child {
            process: Process::AppContainer {
                process: process_handle,
                job,
                id: process.dwProcessId,
            },
            stdin: Some(File::from(stdin_write)),
            stdout: Some(File::from(stdout_read)),
            stderr: None,
        })
    }
}

#[derive(Clone, Copy)]
enum Defaults {
    Inherit,
    Capture,
}

impl Defaults {
    fn of(self, target: i32) -> std::process::Stdio {
        match (self, target) {
            (Self::Inherit, _) => std::process::Stdio::inherit(),
            (Self::Capture, 0) => std::process::Stdio::null(),
            (Self::Capture, _) => std::process::Stdio::piped(),
        }
    }
}

#[derive(Debug)]
pub struct Child {
    process: Process,
    pub stdin: Option<File>,
    pub stdout: Option<File>,
    pub stderr: Option<File>,
}

#[derive(Debug)]
enum Process {
    Standard(std::process::Child),
    Grouped {
        process: std::process::Child,
        job: OwnedHandle,
    },
    AppContainer {
        process: OwnedHandle,
        job: OwnedHandle,
        id: u32,
    },
}

impl Child {
    pub fn id(&self) -> u32 {
        match &self.process {
            Process::Standard(process) | Process::Grouped { process, .. } => process.id(),
            Process::AppContainer { id, .. } => *id,
        }
    }

    pub fn kill(&mut self) -> io::Result<()> {
        match &mut self.process {
            Process::Standard(process) => process.kill(),
            Process::Grouped { job, .. } => {
                // SAFETY: The job handle belongs to this child wrapper and contains its process tree.
                if unsafe { TerminateJobObject(job.as_raw_handle() as HANDLE, 1) } == 0 {
                    Err(last_error())
                } else {
                    Ok(())
                }
            }
            Process::AppContainer { job, .. } => {
                // SAFETY: The handle is an owned job created for this process tree.
                if unsafe { TerminateJobObject(job.as_raw_handle() as HANDLE, 1) } == 0 {
                    Err(last_error())
                } else {
                    Ok(())
                }
            }
        }
    }

    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        drop(self.stdin.take());
        wait_process(&mut self.process)
    }

    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        try_wait_process(&mut self.process)
    }

    pub fn wait_with_output(mut self) -> io::Result<Output> {
        drop(self.stdin.take());
        let stdout = self.stdout.take().map(read_stream);
        let stderr = self.stderr.take().map(read_stream);
        let status = self.wait()?;
        Ok(Output {
            status,
            stdout: join_stream(stdout)?,
            stderr: join_stream(stderr)?,
        })
    }
}

fn file_from_child<T: IntoRawHandle>(stream: T) -> File {
    // SAFETY: `into_raw_handle` transfers ownership of the child pipe handle to the file.
    unsafe { File::from_raw_handle(stream.into_raw_handle()) }
}

fn read_stream(mut stream: impl Read + Send + 'static) -> thread::JoinHandle<io::Result<Vec<u8>>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        stream.read_to_end(&mut bytes)?;
        Ok(bytes)
    })
}

fn join_stream(stream: Option<thread::JoinHandle<io::Result<Vec<u8>>>>) -> io::Result<Vec<u8>> {
    match stream {
        Some(stream) => stream
            .join()
            .map_err(|_| io::Error::other("child output reader stopped unexpectedly"))?,
        None => Ok(Vec::new()),
    }
}

fn app_container_sid() -> io::Result<*mut core::ffi::c_void> {
    let name: Vec<u16> = OsStr::new("Dupin.ExtensionHost")
        .encode_wide()
        .chain(Some(0))
        .collect();
    let display: Vec<u16> = OsStr::new("Dupin extension host")
        .encode_wide()
        .chain(Some(0))
        .collect();
    let description: Vec<u16> = OsStr::new("Runs Dupin extensions with no declared capabilities")
        .encode_wide()
        .chain(Some(0))
        .collect();
    let mut sid = std::ptr::null_mut();
    // SAFETY: All strings are NUL-terminated and `sid` receives the API-owned result.
    let status = unsafe {
        CreateAppContainerProfile(
            name.as_ptr(),
            display.as_ptr(),
            description.as_ptr(),
            std::ptr::null(),
            0,
            &mut sid,
        )
    };
    if status < 0 && status != 0x8007_00b7u32 as i32 {
        return Err(io::Error::from_raw_os_error(status));
    }
    if status < 0 {
        // SAFETY: The profile name is valid and the pointer is returned by the matching Windows API.
        let derived = unsafe { DeriveAppContainerSidFromAppContainerName(name.as_ptr(), &mut sid) };
        if derived < 0 {
            return Err(io::Error::from_raw_os_error(derived));
        }
    }
    if sid.is_null() {
        return Err(io::Error::other("Windows returned an empty AppContainer SID"));
    }
    Ok(sid)
}

fn create_job() -> io::Result<OwnedHandle> {
    // SAFETY: A null name and security descriptor request a private unnamed job object.
    let raw = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if raw.is_null() {
        return Err(last_error());
    }
    let job = owned(raw);
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
        | JOB_OBJECT_LIMIT_PROCESS_MEMORY;
    limits.BasicLimitInformation.ActiveProcessLimit = 1;
    limits.ProcessMemoryLimit = 512 * 1024 * 1024;
    // SAFETY: `limits` is the structure required by this information class and lives through the call.
    if unsafe {
        SetInformationJobObject(
            job.as_raw_handle() as HANDLE,
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    } == 0
    {
        return Err(last_error());
    }
    Ok(job)
}

fn create_process_group_job() -> io::Result<OwnedHandle> {
    // SAFETY: A null name and security descriptor request a private unnamed job object.
    let raw = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if raw.is_null() {
        return Err(last_error());
    }
    let job = owned(raw);
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: `limits` is the structure required by this information class and lives through the call.
    if unsafe {
        SetInformationJobObject(
            job.as_raw_handle() as HANDLE,
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    } == 0
    {
        return Err(last_error());
    }
    Ok(job)
}

fn suspended_thread(process_id: u32) -> io::Result<OwnedHandle> {
    // SAFETY: This requests a read-only snapshot of system thread metadata.
    let raw = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    if raw == INVALID_HANDLE_VALUE {
        return Err(last_error());
    }
    let snapshot = owned(raw);
    let mut entry = THREADENTRY32 {
        dwSize: std::mem::size_of::<THREADENTRY32>() as u32,
        ..Default::default()
    };
    // SAFETY: `entry` is initialized with the required size and the snapshot is live.
    let mut found = unsafe { Thread32First(snapshot.as_raw_handle() as HANDLE, &mut entry) };
    while found != 0 {
        if entry.th32OwnerProcessID == process_id {
            // SAFETY: The process is suspended, so the matching primary thread remains alive.
            let thread = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID) };
            if thread.is_null() {
                return Err(last_error());
            }
            return Ok(owned(thread));
        }
        // SAFETY: `entry` remains initialized and the snapshot is live.
        found = unsafe { Thread32Next(snapshot.as_raw_handle() as HANDLE, &mut entry) };
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "the suspended process has no primary thread",
    ))
}

fn command_line(program: &OsStr, args: &[OsString]) -> Vec<u16> {
    let mut result = Vec::new();
    for (index, arg) in std::iter::once(program)
        .chain(args.iter().map(OsString::as_os_str))
        .enumerate()
    {
        if index > 0 {
            result.push(b' ' as u16);
        }
        result.push(b'"' as u16);
        let mut slashes = 0usize;
        for unit in arg.encode_wide() {
            if unit == b'\\' as u16 {
                slashes += 1;
            } else if unit == b'"' as u16 {
                result.extend(std::iter::repeat_n(b'\\' as u16, slashes * 2 + 1));
                result.push(unit);
                slashes = 0;
            } else {
                result.extend(std::iter::repeat_n(b'\\' as u16, slashes));
                result.push(unit);
                slashes = 0;
            }
        }
        result.extend(std::iter::repeat_n(b'\\' as u16, slashes * 2));
        result.push(b'"' as u16);
    }
    result.push(0);
    result
}

fn sandbox_environment(system_root: &[u16]) -> Vec<u16> {
    let mut path = system_root.to_vec();
    path.extend("\\System32".encode_utf16());
    let mut values = vec![
        ("PATH".encode_utf16().collect::<Vec<_>>(), path),
        (
            "SystemRoot".encode_utf16().collect::<Vec<_>>(),
            system_root.to_vec(),
        ),
        ("WINDIR".encode_utf16().collect::<Vec<_>>(), system_root.to_vec()),
    ];
    values.sort_by(|left, right| {
        left.0
            .iter()
            .map(|&unit| {
                if (b'A' as u16..=b'Z' as u16).contains(&unit) {
                    unit + 32
                } else {
                    unit
                }
            })
            .cmp(right.0.iter().map(|&unit| {
                if (b'A' as u16..=b'Z' as u16).contains(&unit) {
                    unit + 32
                } else {
                    unit
                }
            }))
    });
    let mut block = Vec::new();
    for (name, value) in values {
        block.extend(name);
        block.push(b'=' as u16);
        block.extend(value);
        block.push(0);
    }
    block.push(0);
    block
}

fn wait_process(process: &mut Process) -> io::Result<ExitStatus> {
    match process {
        Process::Standard(process) | Process::Grouped { process, .. } => process.wait(),
        Process::AppContainer { process, .. } => {
            // SAFETY: The process handle is valid and owned by this child wrapper.
            if unsafe { WaitForSingleObject(process.as_raw_handle() as HANDLE, INFINITE) } != WAIT_OBJECT_0 {
                return Err(last_error());
            }
            exit_status(process)
        }
    }
}

fn try_wait_process(process: &mut Process) -> io::Result<Option<ExitStatus>> {
    match process {
        Process::Standard(process) | Process::Grouped { process, .. } => process.try_wait(),
        Process::AppContainer { process, .. } => {
            // SAFETY: The process handle is valid and owned by this child wrapper.
            match unsafe { WaitForSingleObject(process.as_raw_handle() as HANDLE, 0) } {
                WAIT_OBJECT_0 => exit_status(process).map(Some),
                WAIT_TIMEOUT => Ok(None),
                _ => Err(last_error()),
            }
        }
    }
}

fn exit_status(process: &OwnedHandle) -> io::Result<ExitStatus> {
    let mut code = 0u32;
    // SAFETY: `code` is a valid output pointer and `process` is an owned process handle.
    if unsafe { GetExitCodeProcess(process.as_raw_handle() as HANDLE, &mut code) } == 0 {
        return Err(last_error());
    }
    Ok(ExitStatus::from_raw(code))
}

fn owned(handle: HANDLE) -> OwnedHandle {
    // SAFETY: The caller passes a fresh handle whose ownership transfers to this value.
    unsafe { OwnedHandle::from_raw_handle(handle as RawHandle) }
}

fn invalid_handle() -> HANDLE {
    -1isize as HANDLE
}

fn close_if_valid(handle: HANDLE) {
    if !handle.is_null() && handle != invalid_handle() {
        // SAFETY: The handle was returned by CreatePipe and has not been wrapped or closed yet.
        unsafe { CloseHandle(handle) };
    }
}

fn last_error() -> io::Error {
    // SAFETY: Reads the calling thread's most recent Windows error value.
    io::Error::from_raw_os_error(unsafe { GetLastError() } as i32)
}
