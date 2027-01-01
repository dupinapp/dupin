mod change;
pub(super) mod choices;
mod clipboard;
mod exec;
mod extensions;
mod files;
mod http;
pub(super) mod links;
mod read;
mod storage;

use std::cell::Cell;
use std::sync::atomic::Ordering;
use std::time::Instant;

use dupin_broker::{BluetoothAccess, ContextAccess, Request};
use dupin_host_services::effects::Handler;
use dupin_host_services::{Authority, ServiceError};
use serde_json::Value;

use super::lookup::{Evaluate, Lookup};
use super::{apps, audio, bluetooth, context, windows};
use crate::{Asker, Failure, PackageAccess, Session};

pub(super) struct Host<'a> {
    access: &'a PackageAccess,
    links: &'a links::IssuedLinks,
    chosen: Option<&'a choices::Chosen>,
    asker: Asker<'a>,
    deadline: Instant,
}

impl<'a> Host<'a> {
    pub(super) fn new(session: &'a Session, asker: Asker<'a>, deadline: Instant) -> Self {
        Self {
            access: &session.access,
            links: &session.links,
            chosen: session.chosen.as_ref(),
            asker,
            deadline,
        }
    }

    fn stopped(&self) -> bool {
        self.asker.ended.load(Ordering::Relaxed) || Instant::now() >= self.deadline
    }
}

impl Handler<apps::Running> for Host<'_> {
    fn handle(&self, _: apps::Running) -> Result<Value, Failure> {
        self.read(read::APPS, |apps| apps.running())
    }
}

impl Handler<audio::Devices> for Host<'_> {
    fn handle(&self, _: audio::Devices) -> Result<Value, Failure> {
        self.read(read::AUDIO, |audio| audio.devices())
    }
}

impl Handler<bluetooth::Devices> for Host<'_> {
    fn handle(&self, _: bluetooth::Devices) -> Result<Value, Failure> {
        self.read(read::BLUETOOTH, |bluetooth| bluetooth.devices())
    }
}

impl Handler<bluetooth::SetConnected> for Host<'_> {
    fn handle(&self, change: bluetooth::SetConnected) -> Result<Value, Failure> {
        let permit = self
            .access
            .permit(&Request::Bluetooth(BluetoothAccess::Connect), self.asker)?;
        let timed_out = Cell::new(false);
        let outcome = self.access.effect(&permit, self.asker, |authority| {
            let check = || {
                if Instant::now() >= self.deadline {
                    timed_out.set(true);
                    Err(ServiceError::Withdrawn)
                } else {
                    authority.check()
                }
            };
            self.access.bridge.services.bluetooth.set_connected(
                &change.address,
                change.connect,
                Authority::new(&check),
            )
        });
        if timed_out.get() {
            return Err(Failure::new(
                "timeout",
                "the call has no time left to connect or disconnect",
            ));
        }
        outcome
    }
}

impl Handler<Lookup<'_>> for Host<'_> {
    fn handle(&self, Lookup(word): Lookup<'_>) -> Result<Value, Failure> {
        self.read(read::DICTIONARY, |dictionary| dictionary.lookup(word))
    }
}

impl Handler<Evaluate<'_>> for Host<'_> {
    fn handle(&self, Evaluate(expression): Evaluate<'_>) -> Result<Value, Failure> {
        self.read(read::CALCULATOR, |calculator| {
            calculator.evaluate(expression, self.asker.ended)
        })
    }
}

impl Handler<context::Frontmost> for Host<'_> {
    fn handle(&self, _: context::Frontmost) -> Result<Value, Failure> {
        self.read_context(ContextAccess::Frontmost)
    }
}

impl Handler<context::Document> for Host<'_> {
    fn handle(&self, _: context::Document) -> Result<Value, Failure> {
        self.read_context(ContextAccess::Document)
    }
}

impl Handler<windows::Read> for Host<'_> {
    fn handle(&self, read: windows::Read) -> Result<Value, Failure> {
        self.read(read::WINDOWS, |windows| match read {
            windows::Read::Displays => windows.displays(),
            windows::Read::Focused => windows.focused(),
        })
    }
}
