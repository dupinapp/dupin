#![cfg(target_os = "windows")]

pub mod apps;
pub mod hotkey;
pub mod kinds;
pub mod recent;
mod shortcut;
pub mod workspace;

pub use apps::AppsProvider;
pub use apps::AppsWatcher;
pub use recent::RecentProvider;
