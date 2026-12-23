use std::backtrace::Backtrace;
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const PREFIX: &str = "crash-";
const KEEP: usize = 10;
const LOG_LINES: usize = 20;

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
    let log = std::fs::read_to_string(dir.join(crate::log::FILE)).unwrap_or_default();
    let lines: Vec<&str> = log.lines().collect();
    lines[lines.len().saturating_sub(LOG_LINES)..].join("\n")
}

fn write(dir: &Path, secs: u64, report: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(format!("{PREFIX}{secs}-{}.txt", std::process::id()));
    std::fs::write(&path, report)?;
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
}
