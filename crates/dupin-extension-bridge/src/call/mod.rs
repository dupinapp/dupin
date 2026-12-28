mod apps;
mod audio;
mod authority;
mod bluetooth;
mod calendar;
mod clipboard;
mod contacts;
mod context;
mod exec;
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
use serde::Deserialize;
use serde_json::Value;

use crate::services::Failure;
use crate::{Asker, Session};

pub(crate) use exec::placeholder;
pub(crate) use host::links::{Held, IssuedLinks};

struct Op<'a> {
    name: &'a str,
    args: &'a [u8],
}

impl<'a> Op<'a> {
    fn decode<T: Deserialize<'a>>(&self) -> Result<T, Failure> {
        decode(self.args)
    }

    fn unknown(&self) -> Failure {
        Failure::new(
            "unknown-operation",
            format!(
                "`{}` isn't a host service",
                self.name.chars().take(64).collect::<String>()
            ),
        )
    }
}

impl Session {
    pub(crate) fn dispatch(
        &self,
        op: &str,
        args: &[u8],
        deadline: Instant,
        asker: Asker<'_>,
    ) -> Result<Value, Failure> {
        let op = Op { name: op, args };
        let host = host::Host::new(self, asker, deadline);
        match op.name {
            "http.fetch" => http::call(&host, &op),
            "files.read" => files::read(&host, &op),
            "files.list" => files::list(&host, &op),
            "files.root" => files::root(&host, &op),
            "exec.run" => exec::call(&host, &op),
            "storage.put" => storage::put(&host, &op),
            "storage.delete" => storage::delete(&host, &op),
            "storage.clear" => storage::clear(&host, &op),
            "storage.get" => storage::get(&host, &op),
            "storage.list" => storage::list(&host, &op),
            "storage.changes" => storage::changes(&host, &op),
            "storage.readBlob" => storage::read_blob(&host, &op),
            "storage.usage" => storage::usage(&host, &op),
            "clipboard.read" => clipboard::read(&host, &op),
            "clipboard.write" => clipboard::write(&host, &op),
            "dictionary.lookup" => lookup::dictionary(&host, &op),
            "calculator.evaluate" => lookup::calculator(&host, &op),
            "snippets.save" => snippets::save(&host, &op),
            "snippets.delete" => snippets::delete(&host, &op),
            "calendar.events" => calendar::call(&host, &op),
            "contacts.list" => contacts::list(&host, &op),
            "contacts.get" => contacts::get(&host, &op),
            "reminders.list" => reminders::list(&host, &op),
            "reminders.complete" => reminders::complete(&host, &op),
            "windows.setFrame" => windows::set_frame(&host, &op),
            "windows.displays" => windows::read(&host, &op, windows::Read::Displays),
            "windows.focused" => windows::read(&host, &op, windows::Read::Focused),
            "apps.running" => apps::running(&host, &op),
            "apps.hide" => apps::hide(&host, &op),
            "apps.quit" => apps::quit(&host, &op, false),
            "apps.forceQuit" => apps::quit(&host, &op, true),
            "audio.devices" => audio::devices(&host, &op),
            "audio.setDefault" => audio::set_default(&host, &op),
            "audio.setVolume" => audio::set_volume(&host, &op),
            "audio.setMuted" => audio::set_muted(&host, &op),
            "bluetooth.devices" => bluetooth::devices(&host, &op),
            "bluetooth.connect" => bluetooth::set_connected(&host, &op, true),
            "bluetooth.disconnect" => bluetooth::set_connected(&host, &op, false),
            "context.frontmost" => context::frontmost(&host, &op),
            "context.document" => context::document(&host, &op),
            _ => Err(op.unknown()),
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

fn scope_name(name: &str) -> Result<ScopeName, Failure> {
    ScopeName::new(name).map_err(|error| Failure::invalid(format!("`{name}`: {error}")))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Nothing {}
