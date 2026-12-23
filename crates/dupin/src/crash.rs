use std::backtrace::Backtrace;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const PREFIX: &str = "crash-";
const KEEP: usize = 10;
const LOG_LINES: usize = 20;
const LOG_TAIL_BYTES: u64 = 64 * 1024;

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub fn install() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        previous(info);
        let Some(dir) = crate::log::dir() else {
            return;
        };
        let report = report(info, &recent_log(&dir));
        match write(&dir, unix_seconds(), &report) {
            Ok(path) => crate::log::warn(&format!(
                "Dupin crashed; the report is {}",
                path.file_name().unwrap_or_default().display()
            )),
            Err(e) => eprintln!("dupin: couldn't write the crash report: {e}"),
        }
    }));
}

fn report(info: &PanicHookInfo, recent_log: &str) -> String {
    let thread = std::thread::current();
    let location = info
        .location()
        .map_or_else(|| "unknown".to_owned(), ToString::to_string);
    format!(
        "Dupin {version} crashed\n\
         macOS: {os}\n\
         Thread: {thread}\n\
         Panic: {message}\n\
         At: {location}\n\n\
         Backtrace:\n{backtrace}\n\n\
         Recent {log}:\n{recent_log}\n",
        version = crate::VERSION,
        os = objc2_foundation::NSProcessInfo::processInfo().operatingSystemVersionString(),
        thread = thread.name().unwrap_or("unnamed"),
        message = info.payload_as_str().unwrap_or("unknown"),
        backtrace = Backtrace::force_capture(),
        log = crate::log::FILE,
    )
}

fn recent_log(dir: &Path) -> String {
    let Ok(mut file) = File::open(dir.join(crate::log::FILE)) else {
        return String::new();
    };
    let start = file
        .metadata()
        .map_or(0, |metadata| metadata.len())
        .saturating_sub(LOG_TAIL_BYTES);
    let mut tail = Vec::new();
    if file.seek(SeekFrom::Start(start)).is_err() || file.take(LOG_TAIL_BYTES).read_to_end(&mut tail).is_err()
    {
        return String::new();
    }
    let tail = String::from_utf8_lossy(&tail);
    let lines: Vec<&str> = tail.lines().skip(usize::from(start > 0)).collect();
    lines[lines.len().saturating_sub(LOG_LINES)..].join("\n")
}

fn write(dir: &Path, secs: u64, report: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let path = dir.join(format!("{PREFIX}{secs}-{}-{sequence}.txt", std::process::id()));
    File::create_new(&path)?.write_all(report.as_bytes())?;
    prune(dir);
    Ok(path)
}

fn prune(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut reports: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(PREFIX))
        })
        .collect();
    reports.sort();
    for old in &reports[..reports.len().saturating_sub(KEEP)] {
        let _ = std::fs::remove_file(old);
    }
}

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_newest_reports() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(crate::log::FILE), "").unwrap();
        for secs in 1_700_000_000..1_700_000_012 {
            write(dir.path(), secs, &format!("report {secs}")).unwrap();
        }
        let mut names: Vec<String> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter(|name| name.starts_with(PREFIX))
            .collect();
        names.sort();
        assert_eq!(names.len(), KEEP);
        assert!(names[0].starts_with("crash-1700000002-"));
        assert!(dir.path().join(crate::log::FILE).exists());
    }

    #[test]
    fn keeps_both_reports_written_in_the_same_second() {
        let dir = tempfile::tempdir().unwrap();
        let first = write(dir.path(), 1_700_000_000, "first").unwrap();
        let second = write(dir.path(), 1_700_000_000, "second").unwrap();
        assert_ne!(first, second);
        assert_eq!(std::fs::read_to_string(first).unwrap(), "first");
        assert_eq!(std::fs::read_to_string(second).unwrap(), "second");
    }

    #[test]
    fn reads_only_the_last_lines_of_a_large_log() {
        let dir = tempfile::tempdir().unwrap();
        let log: String = (0..20_000).map(|line| format!("line {line}\n")).collect();
        assert!(log.len() as u64 > LOG_TAIL_BYTES);
        std::fs::write(dir.path().join(crate::log::FILE), log).unwrap();
        let expected: Vec<String> = (19_980..20_000).map(|line| format!("line {line}")).collect();
        assert_eq!(recent_log(dir.path()), expected.join("\n"));
    }
}
