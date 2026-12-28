mod change;
mod clipboard;
mod exec;
mod files;
mod http;
mod read;
mod storage;

use std::cell::Cell;
use std::sync::atomic::Ordering;
use std::time::Instant;

use dupin_broker::{BluetoothAccess, Request};
use dupin_host_services::effects::Handler;
use dupin_host_services::reminders::MAX_REMINDERS;
use dupin_host_services::{Authority, ServiceError};
use serde_json::Value;

use super::calendar::item_links;
use super::lookup::{Evaluate, Lookup};
use super::{apps, audio, bluetooth, calendar, contacts, context, reminders, windows};
use crate::services::EventsRead;
use crate::{Asker, Failure, Session};

pub(super) struct Host<'a> {
    session: &'a Session,
    asker: Asker<'a>,
    deadline: Instant,
}

impl<'a> Host<'a> {
    pub(super) fn new(session: &'a Session, asker: Asker<'a>, deadline: Instant) -> Self {
        Self {
            session,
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
            .session
            .permit(&Request::Bluetooth(BluetoothAccess::Connect), self.asker)?;
        let timed_out = Cell::new(false);
        let outcome = self.session.effect(&permit, self.asker, |authority| {
            let check = || {
                if Instant::now() >= self.deadline {
                    timed_out.set(true);
                    Err(ServiceError::Withdrawn)
                } else {
                    authority.check()
                }
            };
            self.session.bridge.services.bluetooth.set_connected(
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
        self.read(read::FRONTMOST, |context| context.frontmost())
    }
}

impl Handler<context::Document> for Host<'_> {
    fn handle(&self, _: context::Document) -> Result<Value, Failure> {
        self.read(read::DOCUMENT, |context| context.document())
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

impl Handler<reminders::Read> for Host<'_> {
    fn handle(&self, read: reminders::Read) -> Result<Value, Failure> {
        let completed_days = read.completed_days.unwrap_or(0);
        let listed = self.read(read::reminders(completed_days), |reminders| {
            let limit = read
                .limit
                .map_or(MAX_REMINDERS, |limit| (limit as usize).min(MAX_REMINDERS));
            reminders.list(read.query.as_deref(), completed_days, limit, &|| self.stopped())
        })?;
        self.session.issue_links(item_links(&listed));
        Ok(listed)
    }
}

impl Handler<contacts::List> for Host<'_> {
    fn handle(&self, list: contacts::List) -> Result<Value, Failure> {
        let stop = || self.stopped();
        let page = self.read(read::CONTACTS, |contacts| {
            contacts.list(&list.start, list.limit, &stop)
        })?;
        if let Some(listed) = page.get("contacts").and_then(Value::as_array) {
            self.session
                .issue_links(listed.iter().flat_map(contacts::contact_links));
        }
        Ok(page)
    }
}

impl Handler<contacts::Get> for Host<'_> {
    fn handle(&self, contacts::Get(id): contacts::Get) -> Result<Value, Failure> {
        let contact = self.read(read::CONTACTS, |contacts| contacts.get(&id))?;
        self.session.issue_links(contacts::contact_links(&contact));
        Ok(contact)
    }
}

impl Handler<EventsRead<'_>> for Host<'_> {
    fn handle(&self, read: EventsRead<'_>) -> Result<Value, Failure> {
        let calendar = &self.session.bridge.services.calendar;
        let (past_days, future_days) = calendar.window(read.from, read.to)?;
        let permit = self.session.permit(
            &Request::CalendarRead {
                past_days,
                future_days,
            },
            self.asker,
        )?;
        let mut events = calendar.events(&read, permit.scope())?;
        self.session.release(&permit, self.asker)?;
        calendar::hold_meetings(&mut events, |url| self.session.hold(url));
        self.session.issue_links(item_links(&events));
        Ok(events)
    }
}
