#![expect(
    clippy::disallowed_types,
    reason = "Only runs the test binary. dupin-spawn requires Darwin's posix_spawn extensions."
)]

use std::process::Command;

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_dupin-linux"))
}

#[test]
fn headless_cli() {
    let help = cli().arg("--help").output().unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8(help.stdout).unwrap().contains("Experimental"));
    let smoke = cli().arg("--smoke").output().unwrap();
    assert!(
        smoke.status.success(),
        "{}",
        String::from_utf8_lossy(&smoke.stderr)
    );
    for args in [&["--search"][..], &["--smoke", "extra"], &["--unknown"]] {
        let result = cli().args(args).output().unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
    }
}

#[cfg(unix)]
#[test]
fn rejects_non_utf8_queries_without_panicking() {
    use std::os::unix::ffi::OsStrExt;

    let result = cli()
        .arg("--search")
        .arg(std::ffi::OsStr::from_bytes(&[0xff]))
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
}

#[cfg(target_os = "linux")]
#[test]
fn search_does_not_need_a_display() {
    let result = cli().args(["--search", "gh 日本"]).output().unwrap();
    assert!(result.status.success());
    assert_eq!(
        String::from_utf8(result.stdout).unwrap(),
        "gh\tSearch GitHub for 日本\n"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn file_keyword_finds_nested_files_without_a_display() {
    let home = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let result = cli()
        .env("HOME", home)
        .args(["--search", "file panel.rs"])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        String::from_utf8(result.stdout)
            .unwrap()
            .lines()
            .any(|line| line == format!("{}/src/panel.rs\tpanel.rs", home.display()))
    );
}
