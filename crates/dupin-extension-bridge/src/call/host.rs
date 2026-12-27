mod clipboard;
mod exec;
mod http;
mod storage;

use std::cell::Cell;
use std::sync::atomic::Ordering;
use std::time::Instant;

use dupin_broker::{
    AppsAccess, AudioAccess, BluetoothAccess, ContactsAccess, ContextAccess, Request, WindowsAccess,
};
use dupin_host_services::effects::{Effect, Handler};
use dupin_host_services::reminders::MAX_REMINDERS;
use dupin_host_services::{Authority, ServiceError};
use serde_json::Value;

use super::calendar::item_links;
use super::lookup::{Evaluate, Lookup};
use super::{apps, audio, bluetooth, calendar, contacts, context, files, reminders, snippets, windows};
use crate::services::EventsRead;
use crate::{Asker, Failure, Services, Session};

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

    fn read<T>(
        &self,
        request: Request,
        read: impl FnOnce(&Services) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        let permit = self.session.permit(&request, self.asker)?;
        let value = read(&self.session.bridge.services)?;
        self.session.release(&permit, self.asker)?;
        Ok(value)
    }
}

trait Change: Effect {
    const REQUEST: Request;

    fn apply(self, services: &Services, authority: Authority<'_>) -> Self::Output;
}

impl<T, C: Change<Output = Result<T, Failure>>> Handler<C> for Host<'_> {
    fn handle(&self, change: C) -> C::Output {
        let permit = self.session.permit(&C::REQUEST, self.asker)?;
        self.session.effect(&permit, self.asker, |authority| {
            change.apply(&self.session.bridge.services, authority)
        })
    }
}

impl Handler<apps::Running> for Host<'_> {
    fn handle(&self, _: apps::Running) -> Result<Value, Failure> {
        self.read(Request::Apps(AppsAccess::Read), |services| {
            services.apps.running()
        })
    }
}

impl Change for apps::Control {
    const REQUEST: Request = Request::Apps(AppsAccess::Control);

    fn apply(self, services: &Services, authority: Authority<'_>) -> Self::Output {
        match self {
            Self::Hide(target) => services.apps.hide(&target, authority),
            Self::Quit { target, force } => services.apps.quit(&target, force, authority),
        }
    }
}

impl Handler<audio::Devices> for Host<'_> {
    fn handle(&self, _: audio::Devices) -> Result<Value, Failure> {
        self.read(Request::Audio(AudioAccess::Read), |services| {
            services.audio.devices()
        })
    }
}

impl Change for audio::Control {
    const REQUEST: Request = Request::Audio(AudioAccess::Control);

    fn apply(self, services: &Services, authority: Authority<'_>) -> Self::Output {
        let audio = &services.audio;
        match self.setting {
            audio::Setting::Default(direction) => audio.set_default(direction, &self.id, authority),
            audio::Setting::Volume(volume) => audio.set_volume(&self.id, volume, authority),
            audio::Setting::Muted(muted) => audio.set_muted(&self.id, muted, authority),
        }
    }
}

impl Handler<bluetooth::Devices> for Host<'_> {
    fn handle(&self, _: bluetooth::Devices) -> Result<Value, Failure> {
        self.read(Request::Bluetooth(BluetoothAccess::Read), |services| {
            services.bluetooth.devices()
        })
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
        self.read(Request::DictionaryLookup, |services| {
            services.dictionary.lookup(word)
        })
    }
}

impl Handler<Evaluate<'_>> for Host<'_> {
    fn handle(&self, Evaluate(expression): Evaluate<'_>) -> Result<Value, Failure> {
        self.read(Request::CalculatorEvaluate, |services| {
            services.calculator.evaluate(expression, self.asker.ended)
        })
    }
}

impl Handler<context::Frontmost> for Host<'_> {
    fn handle(&self, _: context::Frontmost) -> Result<Value, Failure> {
        self.read(Request::Context(ContextAccess::Frontmost), |services| {
            services.context.frontmost()
        })
    }
}

impl Handler<context::Document> for Host<'_> {
    fn handle(&self, _: context::Document) -> Result<Value, Failure> {
        self.read(Request::Context(ContextAccess::Document), |services| {
            services.context.document()
        })
    }
}

impl Handler<windows::Read> for Host<'_> {
    fn handle(&self, read: windows::Read) -> Result<Value, Failure> {
        self.read(Request::Windows(WindowsAccess::Read), |services| match read {
            windows::Read::Displays => services.windows.displays(),
            windows::Read::Focused => services.windows.focused(),
        })
    }
}

impl Change for windows::SetFrame {
    const REQUEST: Request = Request::Windows(WindowsAccess::Arrange);

    fn apply(self, services: &Services, authority: Authority<'_>) -> Self::Output {
        services.windows.set_frame(self.0, authority)
    }
}

impl Handler<reminders::Read> for Host<'_> {
    fn handle(&self, read: reminders::Read) -> Result<Value, Failure> {
        let completed_days = read.completed_days.unwrap_or(0);
        let listed = self.read(Request::RemindersRead { completed_days }, |services| {
            let limit = read
                .limit
                .map_or(MAX_REMINDERS, |limit| (limit as usize).min(MAX_REMINDERS));
            services
                .reminders
                .list(read.query.as_deref(), completed_days, limit, &|| self.stopped())
        })?;
        self.session.issue_links(item_links(&listed));
        Ok(listed)
    }
}

impl Change for reminders::Complete {
    const REQUEST: Request = Request::RemindersComplete;

    fn apply(self, services: &Services, authority: Authority<'_>) -> Self::Output {
        services.reminders.complete(&self.0, authority)
    }
}

impl Handler<contacts::List> for Host<'_> {
    fn handle(&self, list: contacts::List) -> Result<Value, Failure> {
        let stop = || self.stopped();
        let page = self.read(Request::Contacts(ContactsAccess::Read), |services| {
            services.contacts.list(&list.start, list.limit, &stop)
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
        let contact = self.read(Request::Contacts(ContactsAccess::Read), |services| {
            services.contacts.get(&id)
        })?;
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

impl Change for snippets::Save {
    const REQUEST: Request = Request::SnippetsWrite;

    fn apply(self, services: &Services, authority: Authority<'_>) -> Self::Output {
        services
            .snippets
            .save(self.draft, self.replaces.as_deref(), authority)
    }
}

impl Change for snippets::Delete {
    const REQUEST: Request = Request::SnippetsWrite;

    fn apply(self, services: &Services, authority: Authority<'_>) -> Self::Output {
        services.snippets.delete(&self.0, authority)
    }
}

impl Handler<files::Query> for Host<'_> {
    fn handle(&self, query: files::Query) -> Result<Value, Failure> {
        self.session.files(query, self.asker)
    }
}
