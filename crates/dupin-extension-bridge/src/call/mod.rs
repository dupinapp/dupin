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

struct Op<'a> {
    name: &'a str,
    method: &'a str,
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
        let (service, method) = op.split_once('.').unwrap_or((op, ""));
        let op = Op {
            name: op,
            method,
            args,
        };
        let host = host::Host::new(self, asker, deadline);
        match service {
            "http" => http::call(&host, &op),
            "files" => match method {
                "read" => files::read(&host, &op),
                "list" => files::list(&host, &op),
                "root" => files::root(&host, &op),
                _ => Err(op.unknown()),
            },
            "exec" => exec::call(&host, &op),
            "storage" => match method {
                "put" => storage::put(&host, &op),
                "delete" => storage::delete(&host, &op),
                "clear" => storage::clear(&host, &op),
                _ => storage::read(&host, &op),
            },
            "clipboard" => clipboard::call(&host, &op),
            "dictionary" => lookup::dictionary(&host, &op),
            "calculator" => lookup::calculator(&host, &op),
            "snippets" => snippets::call(&host, &op),
            "calendar" => calendar::call(&host, &op),
            "contacts" => contacts::call(&host, &op),
            "reminders" => reminders::call(&host, &op),
            "windows" => windows::call(&host, &op),
            "apps" => apps::call(&host, &op),
            "audio" => audio::call(&host, &op),
            "bluetooth" => bluetooth::call(&host, &op),
            "context" => context::call(&host, &op),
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
