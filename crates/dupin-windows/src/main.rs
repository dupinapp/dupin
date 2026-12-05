#[cfg(target_os = "windows")]
fn main() {
    dupin_windows::run();
}

#[cfg(not(target_os = "windows"))]
fn main() {}
