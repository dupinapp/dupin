use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{ChildStderr, ChildStdin, ChildStdout, ExitStatus, Output};
use std::thread;

use std::os::windows::io::OwnedHandle;
use std::os::windows::process::CommandExt;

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
            command.creation_flags(CREATE_NEW_PROCESS_GROUP);
        }
        let mut child = command.spawn()?;
        let stdin = child.stdin.take();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        Ok(Child {
            process: child,
            stdin,
            stdout,
            stderr,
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
    process: std::process::Child,
    pub stdin: Option<ChildStdin>,
    pub stdout: Option<ChildStdout>,
    pub stderr: Option<ChildStderr>,
}

impl Child {
    pub fn id(&self) -> u32 {
        self.process.id()
    }

    pub fn kill(&mut self) -> io::Result<()> {
        self.process.kill()
    }

    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        drop(self.stdin.take());
        self.process.wait()
    }

    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.process.try_wait()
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
