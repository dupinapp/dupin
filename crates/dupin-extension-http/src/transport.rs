use std::io::{self, Read, Write};
use std::net::IpAddr;
#[cfg(unix)]
use std::os::fd::{OwnedFd, RawFd};
use std::process::ExitStatus;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use dupin_spawn::{Child, Command, Stdio};

use crate::url::{Host, Url};
use crate::{CancelToken, HttpError, Limits, Method};

const POLL: Duration = Duration::from_millis(20);
const STDERR_CAP: usize = 4096;

#[cfg(unix)]
const CONFIG_FD: RawFd = 3;
#[cfg(unix)]
const HEADERS_FD: RawFd = 4;
#[cfg(unix)]
const NULL_DEVICE: &str = "/dev/null";
#[cfg(windows)]
const NULL_DEVICE: &str = "NUL";

pub(crate) struct Exchange<'a> {
    pub(crate) curl: &'a std::path::Path,
    pub(crate) user_agent: &'a str,
    pub(crate) limits: &'a Limits,
    pub(crate) deadline: Instant,
    pub(crate) cancel: &'a CancelToken,
    pub(crate) url: &'a Url,
    pub(crate) addresses: &'a [IpAddr],
    pub(crate) method: Method,
    pub(crate) headers: &'a [(String, String)],
    pub(crate) body: Option<&'a [u8]>,
}

pub(crate) struct Raw {
    pub(crate) status: u16,
    pub(crate) headers: Vec<(String, String)>,
    pub(crate) body: Vec<u8>,
}

struct Curl(Child);

impl Curl {
    #[cfg(unix)]
    fn wait(&mut self) -> io::Result<ExitStatus> {
        self.0.wait()
    }

    #[cfg(windows)]
    fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.0.try_wait()
    }
}

impl Drop for Curl {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[derive(Default)]
struct Config(String);

impl Config {
    fn flag(&mut self, name: &str) {
        self.0.push_str(name);
        self.0.push('\n');
    }

    fn header(&mut self, name: &str, value: &str) {
        if value.is_empty() {
            self.option("header", &format!("{name};"));
        } else {
            self.option("header", &format!("{name}: {value}"));
        }
    }

    fn drop_header(&mut self, name: &str) {
        self.option("header", &format!("{name}:"));
    }

    fn option(&mut self, name: &str, value: &str) {
        self.0.push_str(name);
        self.0.push_str(" = \"");
        for c in value.chars() {
            match c {
                '\\' => self.0.push_str("\\\\"),
                '"' => self.0.push_str("\\\""),
                c => self.0.push(c),
            }
        }
        self.0.push_str("\"\n");
    }
}

impl Exchange<'_> {
    fn arguments(config: &str) -> [String; 3] {
        ["--disable".to_owned(), "--config".to_owned(), config.to_owned()]
    }

    fn config(&self, remaining: Duration, headers_target: &str, body_target: &str) -> String {
        let limits = self.limits;
        let mut config = Config::default();
        for flag in ["silent", "show-error", "no-buffer", "globoff"] {
            config.flag(flag);
        }
        config.option("noproxy", "*");
        config.option("max-redirs", "0");
        config.option("proto", self.protocols());
        config.option("connect-timeout", &seconds(limits.connect_time.min(remaining)));
        config.option("max-time", &seconds(remaining));
        config.option("user-agent", self.user_agent);
        config.option("dump-header", headers_target);
        match self.method {
            Method::Head => {
                config.flag("head");
                config.option("output", NULL_DEVICE);
            }
            method => {
                config.option("max-filesize", &limits.max_response_bytes.to_string());
                if method != Method::Get {
                    config.option("request", method.as_str());
                }
            }
        }
        config.drop_header("Expect");
        for (name, value) in self.headers {
            config.header(name, value);
        }
        if self.body.is_some() {
            if !self
                .headers
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case("content-type"))
            {
                config.drop_header("Content-Type");
            }
            config.option("data-binary", body_target);
        }
        if let Host::Domain(name) = &self.url.origin.host {
            let pinned: Vec<String> = self
                .addresses
                .iter()
                .map(|ip| match ip {
                    IpAddr::V4(ip) => ip.to_string(),
                    IpAddr::V6(ip) => format!("[{ip}]"),
                })
                .collect();
            config.option(
                "resolve",
                &format!("{name}:{}:{}", self.url.origin.port, pinned.join(",")),
            );
        }
        config.option("url", &self.url.to_string());
        config.0
    }

    fn protocols(&self) -> &'static str {
        #[cfg(test)]
        if self.url.origin.scheme == crate::url::Scheme::Http {
            return "=http";
        }
        "=https"
    }

    pub(crate) fn run(self) -> Result<Raw, HttpError> {
        #[cfg(unix)]
        return self.run_unix();
        #[cfg(windows)]
        return self.run_windows();
    }

    #[cfg(unix)]
    fn run_unix(self) -> Result<Raw, HttpError> {
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(HttpError::Timeout);
        }
        let start_failed =
            |e: io::Error| HttpError::Network(format!("couldn't start {}: {e}", self.curl.display()));
        let (stdin, body_writer) = match self.body {
            Some(_) => {
                let (reader, writer) = io::pipe().map_err(start_failed)?;
                (Stdio::from(OwnedFd::from(reader)), Some(writer))
            }
            None => (Stdio::null(), None),
        };
        let (stdout, stdout_writer) = io::pipe().map_err(start_failed)?;
        let (stderr, stderr_writer) = io::pipe().map_err(start_failed)?;
        let (config_reader, mut config_writer) = io::pipe().map_err(start_failed)?;
        let (headers_reader, headers_writer) = io::pipe().map_err(start_failed)?;
        let mut child = Curl(
            Command::new(self.curl)
                .args(Self::arguments(&format!("/dev/fd/{CONFIG_FD}")))
                .env_clear()
                .stdin(stdin)
                .stdout(OwnedFd::from(stdout_writer))
                .stderr(OwnedFd::from(stderr_writer))
                .fd(CONFIG_FD, config_reader)
                .fd(HEADERS_FD, headers_writer)
                .spawn()
                .map_err(start_failed)?,
        );

        let config = self.config(remaining, &format!("/dev/fd/{HEADERS_FD}"), "@-");
        thread::spawn(move || {
            let _ = config_writer.write_all(config.as_bytes());
        });
        if let (Some(mut body_writer), Some(body)) = (body_writer, self.body) {
            let body = body.to_vec();
            thread::spawn(move || {
                let _ = body_writer.write_all(&body);
            });
        }

        let (chunks, received) = mpsc::sync_channel::<Chunk>(4);
        let head_chunks = chunks.clone();
        thread::spawn(move || pump(headers_reader, Chunk::Head, head_chunks));
        thread::spawn(move || pump(stdout, Chunk::Body, chunks));
        let errors = thread::spawn(move || {
            let mut text = Vec::new();
            let _ = stderr.take(STDERR_CAP as u64).read_to_end(&mut text);
            String::from_utf8_lossy(&text).trim().to_owned()
        });

        let mut parser = Parser::new(self.limits);
        loop {
            if self.cancel.is_cancelled() {
                return Err(HttpError::Cancelled);
            }
            let now = Instant::now();
            if now >= self.deadline {
                return Err(HttpError::Timeout);
            }
            match received.recv_timeout(POLL.min(self.deadline - now)) {
                Ok(chunk) => parser.feed(chunk)?,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        let status = child.wait().map_err(|e| HttpError::Network(e.to_string()))?;
        let stderr = errors.join().unwrap_or_default();
        match status.code() {
            Some(0) => parser.finish(),
            Some(code) => Err(curl_error(code, stderr, self.limits)),
            None => Err(HttpError::Network(format!("curl was stopped by {status}"))),
        }
    }

    #[cfg(windows)]
    fn run_windows(self) -> Result<Raw, HttpError> {
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(HttpError::Timeout);
        }
        let start_failed =
            |error: io::Error| HttpError::Network(format!("couldn't start {}: {error}", self.curl.display()));
        let headers_file = tempfile::NamedTempFile::new().map_err(start_failed)?;
        let headers_path = headers_file.into_temp_path();
        let body_file = match self.body {
            Some(body) => {
                let mut file = tempfile::NamedTempFile::new().map_err(start_failed)?;
                file.write_all(body).map_err(start_failed)?;
                Some(file.into_temp_path())
            }
            None => None,
        };
        let headers_path_text = headers_path.as_os_str().to_string_lossy();
        let body_path = body_file
            .as_ref()
            .map(|path| format!("@{}", path.as_os_str().to_string_lossy()))
            .unwrap_or_else(|| "@-".to_owned());
        if headers_path_text.contains(['\r', '\n']) || body_path.contains(['\r', '\n']) {
            return Err(HttpError::Network(
                "the temporary HTTP path contains a line break".into(),
            ));
        }
        let config = self.config(remaining, &headers_path_text, &body_path);
        let mut child = Curl(
            Command::new(self.curl)
                .args(Self::arguments("-"))
                .env_clear()
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(start_failed)?,
        );
        let mut config_stdin = child
            .0
            .stdin
            .take()
            .ok_or_else(|| HttpError::Network("curl stdin pipe was not created".into()))?;
        let config_writer = thread::spawn(move || config_stdin.write_all(config.as_bytes()));
        let stdout = child
            .0
            .stdout
            .take()
            .ok_or_else(|| HttpError::Network("curl stdout pipe was not created".into()))?;
        let stderr = child
            .0
            .stderr
            .take()
            .ok_or_else(|| HttpError::Network("curl stderr pipe was not created".into()))?;
        let (chunks, received) = mpsc::sync_channel::<Chunk>(4);
        thread::spawn(move || pump(stdout, Chunk::Body, chunks));
        let errors = thread::spawn(move || {
            let mut text = Vec::new();
            let _ = stderr.take(STDERR_CAP as u64).read_to_end(&mut text);
            String::from_utf8_lossy(&text).trim().to_owned()
        });
        let mut parser = Parser::new(self.limits);
        let mut status = None;
        loop {
            if self.cancel.is_cancelled() {
                return Err(HttpError::Cancelled);
            }
            let now = Instant::now();
            if now >= self.deadline {
                return Err(HttpError::Timeout);
            }
            if status.is_none() {
                status = child
                    .try_wait()
                    .map_err(|error| HttpError::Network(error.to_string()))?;
            }
            match received.recv_timeout(POLL.min(self.deadline - now)) {
                Ok(chunk) => parser.feed(chunk)?,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) if status.is_some() => break,
                Err(mpsc::RecvTimeoutError::Disconnected) => {}
            }
        }
        let status = status.ok_or_else(|| HttpError::Network("curl exited without a status".into()))?;
        let _ = config_writer.join();
        let stderr = errors.join().unwrap_or_default();
        let mut header_bytes = Vec::new();
        std::fs::File::open(&headers_path)
            .map_err(|error| HttpError::Network(error.to_string()))?
            .take(self.limits.max_header_bytes as u64 + 1)
            .read_to_end(&mut header_bytes)
            .map_err(|error| HttpError::Network(error.to_string()))?;
        parser.feed(Chunk::Head(header_bytes))?;
        match status.code() {
            Some(0) => parser.finish(),
            Some(code) => Err(curl_error(code, stderr, self.limits)),
            None => Err(HttpError::Network(format!("curl was stopped by {status}"))),
        }
    }
}

enum Chunk {
    Head(Vec<u8>),
    Body(Vec<u8>),
}

fn pump(mut from: impl Read, tag: fn(Vec<u8>) -> Chunk, chunks: mpsc::SyncSender<Chunk>) {
    let mut buffer = vec![0; 16 * 1024];
    loop {
        match from.read(&mut buffer) {
            Ok(0) | Err(_) => return,
            Ok(n) => {
                if chunks.send(tag(buffer[..n].to_vec())).is_err() {
                    return;
                }
            }
        }
    }
}

fn seconds(duration: Duration) -> String {
    format!("{:.3}", duration.as_secs_f64().max(0.001))
}

fn curl_error(code: i32, stderr: String, limits: &Limits) -> HttpError {
    match code {
        6 => HttpError::Dns(stderr),
        7 => HttpError::Connect(stderr),
        28 => HttpError::Timeout,
        63 => HttpError::ResponseTooLarge(limits.max_response_bytes),
        35 | 51 | 53 | 54 | 58 | 59 | 60 | 64 | 66 | 77 | 80 | 82 | 83 | 90 | 91 => HttpError::Tls(stderr),
        _ => HttpError::Network(if stderr.is_empty() {
            format!("curl exited with {code}")
        } else {
            stderr
        }),
    }
}

struct Parser<'a> {
    limits: &'a Limits,
    head: Vec<u8>,
    body: Vec<u8>,
}

impl<'a> Parser<'a> {
    fn new(limits: &'a Limits) -> Self {
        Self {
            limits,
            head: Vec::new(),
            body: Vec::new(),
        }
    }

    fn feed(&mut self, chunk: Chunk) -> Result<(), HttpError> {
        match chunk {
            Chunk::Head(bytes) => {
                if self.head.len() + bytes.len() > self.limits.max_header_bytes {
                    return Err(HttpError::HeadersTooLarge(self.limits.max_header_bytes));
                }
                self.head.extend_from_slice(&bytes);
            }
            Chunk::Body(bytes) => {
                if self.body.len() + bytes.len() > self.limits.max_response_bytes {
                    return Err(HttpError::ResponseTooLarge(self.limits.max_response_bytes));
                }
                self.body.extend_from_slice(&bytes);
            }
        }
        Ok(())
    }

    fn finish(self) -> Result<Raw, HttpError> {
        let (status, headers) = final_head(&self.head)?;
        Ok(Raw {
            status,
            headers,
            body: self.body,
        })
    }
}

fn final_head(mut stream: &[u8]) -> Result<(u16, Vec<(String, String)>), HttpError> {
    while let Some(end) = find_blank_line(stream) {
        let (status, headers) = parse_head(&stream[..end])?;
        if !(100..200).contains(&status) {
            return Ok((status, headers));
        }
        stream = &stream[end..];
    }
    Err(HttpError::InvalidResponse(
        "the response ended inside its headers".to_owned(),
    ))
}

fn find_blank_line(bytes: &[u8]) -> Option<usize> {
    let crlf = bytes.windows(4).position(|w| w == b"\r\n\r\n").map(|i| i + 4);
    let lf = bytes.windows(2).position(|w| w == b"\n\n").map(|i| i + 2);
    match (crlf, lf) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

fn parse_head(block: &[u8]) -> Result<(u16, Vec<(String, String)>), HttpError> {
    let text = String::from_utf8_lossy(block);
    let mut lines = text.split('\n').map(|line| line.trim_suffix('\r'));
    let status_line = lines.next().unwrap_or_default();
    let status = status_line
        .strip_prefix("HTTP/")
        .and_then(|rest| rest.split(' ').nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .filter(|code| (100..1000).contains(code))
        .ok_or_else(|| HttpError::InvalidResponse(format!("bad status line `{status_line}`")))?;
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        if line.starts_with([' ', '\t']) {
            if let Some((_, value)) = headers.last_mut() {
                value.push(' ');
                value.push_str(line.trim());
            }
            continue;
        }
        if let Some((name, value)) = line.split_once(':') {
            headers.push((name.trim().to_ascii_lowercase(), value.trim().to_owned()));
        }
    }
    Ok((status, headers))
}
