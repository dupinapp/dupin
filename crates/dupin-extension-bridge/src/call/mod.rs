mod apps;
mod audio;
mod authority;
mod bluetooth;
mod calendar;
mod clipboard;
mod contacts;
mod context;
mod exec;
mod extensions;
mod files;
mod host;
mod http;
mod lookup;
mod reminders;
mod snippets;
mod storage;
mod windows;

use std::time::Instant;

use dupin_broker::ScopeName;
use dupin_host_services::windows::Catalogue;
use serde::Deserialize;
use serde_json::Value;

use crate::services::Failure;
use crate::{Asker, Session};

pub(crate) use exec::placeholder;
pub use host::choices::SelectedChoice;
pub(crate) use host::choices::{Choices, Chosen};
pub(crate) use host::links::{Held, IssuedLinks};

impl Session {
    pub(crate) fn dispatch(
        &self,
        op: &str,
        args: &[u8],
        deadline: Instant,
        asker: Asker<'_>,
    ) -> Result<Value, Failure> {
        let host = host::Host::new(self, asker, deadline);
        match op {
            "http.fetch" => http::call(&host, args),
            "files.read" => files::read(&host, args),
            "files.list" => files::list(&host, args),
            "files.root" => files::root(&host, args),
            "exec.run" => exec::call(&host, args),
            "storage.put" => storage::put(&host, args),
            "storage.delete" => storage::delete(&host, args),
            "storage.clear" => storage::clear(&host, args),
            "storage.get" => storage::get(&host, args),
            "storage.list" => storage::list(&host, args),
            "storage.changes" => storage::changes(&host, args),
            "storage.readBlob" => storage::read_blob(&host, args),
            "storage.usage" => storage::usage(&host, args),
            "clipboard.read" => clipboard::read(&host, args),
            "clipboard.write" => clipboard::write(&host, args),
            "dictionary.lookup" => lookup::dictionary(&host, args),
            "calculator.evaluate" => lookup::calculator(&host, args),
            "snippets.save" => snippets::save(&host, args),
            "snippets.delete" => snippets::delete(&host, args),
            "calendar.events" => calendar::call(&host, args),
            "contacts.list" => contacts::list(&host, args),
            "contacts.get" => contacts::get(&host, args),
            "reminders.list" => reminders::list(&host, args),
            "reminders.complete" => reminders::complete(&host, args),
            "windows.setFrame" => windows::set_frame(&host, args),
            "windows.displays" => windows::read(&host, args, windows::Read::Displays),
            "windows.focused" => windows::read(&host, args, windows::Read::Focused),
            "windows.list" => windows::list(&host, args, Catalogue::Windows),
            "windows.menu" => windows::list(&host, args, Catalogue::Menu),
            "windows.focus" => windows::select(&host, args, Catalogue::Windows),
            "windows.press" => windows::select(&host, args, Catalogue::Menu),
            "apps.running" => apps::running(&host, args),
            "apps.hide" => apps::hide(&host, args),
            "apps.quit" => apps::quit(&host, args, false),
            "apps.forceQuit" => apps::quit(&host, args, true),
            "audio.devices" => audio::devices(&host, args),
            "audio.setDefault" => audio::set_default(&host, args),
            "audio.setVolume" => audio::set_volume(&host, args),
            "audio.setMuted" => audio::set_muted(&host, args),
            "bluetooth.devices" => bluetooth::devices(&host, args),
            "bluetooth.connect" => bluetooth::set_connected(&host, args, true),
            "bluetooth.disconnect" => bluetooth::set_connected(&host, args, false),
            "extensions.list" => extensions::list(&host, args),
            "extensions.search" => extensions::search(&host, args),
            "extensions.sync" => extensions::sync(&host, args),
            "extensions.install" => extensions::install(&host, args),
            "extensions.update" => extensions::update(&host, args),
            "extensions.remove" => extensions::remove(&host, args),
            "context.frontmost" => context::frontmost(&host, args),
            "context.document" => context::document(&host, args),
            _ => Err(Failure::new(
                "unknown-operation",
                format!(
                    "`{}` isn't a host service",
                    op.chars().take(64).collect::<String>()
                ),
            )),
        }
    }
}

fn decode<'a, T: Deserialize<'a>>(args: &'a [u8]) -> Result<T, Failure> {
    serde_json::from_slice(args).map_err(|error| Failure::invalid(format!("invalid arguments: {error}")))
}

fn bounded(text: &str, name: &str, max: usize) -> Result<(), Failure> {
    if text.len() > max {
        return Err(Failure::invalid(format!("`{name}` is longer than {max} bytes")));
    }
    Ok(())
}

fn blob_handle(text: &str, invalid: &'static str) -> Result<dupin_storage::BlobHandle, Failure> {
    text.parse().map_err(|_| Failure::invalid(invalid))
}

fn scope_name(name: &str) -> Result<ScopeName, Failure> {
    ScopeName::new(name).map_err(|error| Failure::invalid(format!("`{name}`: {error}")))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Nothing {}
