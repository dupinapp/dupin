#[cfg(target_os = "macos")]
macro_rules! launcher_wide {
    ($type:ty, $init:expr) => {{
        #[cfg(not(test))]
        {
            static VALUE: std::sync::OnceLock<$type> = std::sync::OnceLock::new();
            VALUE.get_or_init(|| $init)
        }
        #[cfg(test)]
        {
            thread_local! {
                static VALUE: &'static $type = Box::leak(Box::new($init));
            }
            VALUE.with(|value| *value)
        }
    }};
}

#[cfg(target_os = "macos")]
const VERSION: &str = include_str!("../../../VERSION").trim_ascii();

#[cfg(target_os = "macos")]
mod app;
#[cfg(target_os = "macos")]
mod backdrop;
#[cfg(target_os = "macos")]
mod calculator;
#[cfg(target_os = "macos")]
mod catalog_watch;
#[cfg(target_os = "macos")]
mod cli;
#[cfg(target_os = "macos")]
mod clipboard;
#[cfg(target_os = "macos")]
mod commands;
#[cfg(target_os = "macos")]
mod composition;
#[cfg(target_os = "macos")]
mod control;
#[cfg(target_os = "macos")]
mod extension_install;
#[cfg(target_os = "macos")]
mod extensions;
#[cfg(target_os = "macos")]
mod features;
#[cfg(target_os = "macos")]
mod hotkey;
#[cfg(target_os = "macos")]
mod http;
#[cfg(target_os = "macos")]
mod latency;
#[cfg(target_os = "macos")]
mod list_keys;
#[cfg(target_os = "macos")]
mod log;
#[cfg(target_os = "macos")]
mod mcp;
#[cfg(target_os = "macos")]
mod notices;
#[cfg(target_os = "macos")]
mod out;
#[cfg(target_os = "macos")]
mod prefs;
#[cfg(target_os = "macos")]
mod receivers;
#[cfg(target_os = "macos")]
mod recording;
#[cfg(target_os = "macos")]
mod scripts;
#[cfg(target_os = "macos")]
mod settings;
#[cfg(target_os = "macos")]
mod shader;
#[cfg(target_os = "macos")]
mod snapshots;
#[cfg(target_os = "macos")]
mod snippets;
#[cfg(target_os = "macos")]
mod store;
#[cfg(target_os = "macos")]
mod stored;
#[cfg(target_os = "macos")]
mod symbols;
#[cfg(target_os = "macos")]
mod sync;
#[cfg(target_os = "macos")]
mod sync_cli;
#[cfg(target_os = "macos")]
mod synced;
#[cfg(target_os = "macos")]
mod telemetry;
#[cfg(target_os = "macos")]
mod trace;
#[cfg(target_os = "macos")]
mod ui;
#[cfg(target_os = "macos")]
mod update;
#[cfg(target_os = "macos")]
mod view;
#[cfg(target_os = "macos")]
mod wall_clock;
#[cfg(target_os = "macos")]
mod watch_source;
#[cfg(target_os = "macos")]
mod web;

#[cfg(target_os = "macos")]
use dupin_settings::icons;

#[cfg(target_os = "macos")]
fn main() {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == dupin_extension_host::FLAG)
    {
        dupin_extension_host::serve();
    }
    if cli::run() {
        return;
    }
    app::run();
}

#[cfg(target_os = "windows")]
fn main() {
    dupin_windows::run();
}
