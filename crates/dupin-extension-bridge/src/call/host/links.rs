mod held;

use std::collections::HashSet;
use std::sync::Mutex;

use dupin_broker::Request;
use dupin_host_services::calendar::Meeting;
use dupin_host_services::effects::Handler;
pub(crate) use held::Held;
use serde_json::{Value, json};

use super::Host;
use crate::Failure;
use crate::call::{contacts, reminders};
use crate::services::EventsRead;

#[derive(Default)]
pub(crate) struct IssuedLinks(Mutex<HashSet<String>>);

impl IssuedLinks {
    pub(crate) fn contains(&self, url: &str) -> bool {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .contains(url)
    }

    fn issue<'a>(&self, links: impl IntoIterator<Item = &'a str>) {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .extend(links.into_iter().map(str::to_owned));
    }
}

impl Host<'_> {
    fn hold(&self, url: String) -> String {
        let session = self.session;
        let link = session
            .bridge
            .held
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .hold(&session.package, session.generation, url);
        session.links.issue([link.as_str()]);
        link
    }
}

impl Handler<reminders::Read> for Host<'_> {
    fn handle(&self, read: reminders::Read) -> Result<Value, Failure> {
        let listed = self.read_reminders(read)?;
        self.session.links.issue(item_links(&listed));
        Ok(listed)
    }
}

impl Handler<contacts::List> for Host<'_> {
    fn handle(&self, list: contacts::List) -> Result<Value, Failure> {
        let stop = || self.stopped();
        let page = self.read(super::read::CONTACTS, |contacts| {
            contacts.list(&list.start, list.limit, &stop)
        })?;
        if let Some(listed) = page.get("contacts").and_then(Value::as_array) {
            self.session.links.issue(listed.iter().flat_map(contact_links));
        }
        Ok(page)
    }
}

impl Handler<contacts::Get> for Host<'_> {
    fn handle(&self, contacts::Get(id): contacts::Get) -> Result<Value, Failure> {
        let contact = self.read(super::read::CONTACTS, |contacts| contacts.get(&id))?;
        self.session.links.issue(contact_links(&contact));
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
        hold_meetings(&mut events, |url| self.hold(url));
        self.session.links.issue(item_links(&events));
        Ok(events)
    }
}

fn hold_meetings(events: &mut Value, hold: impl Fn(String) -> String) {
    for event in events.as_array_mut().into_iter().flatten() {
        for field in ["title", "location"] {
            if let Some(text) = event.get_mut(field)
                && let Some(removed) = text.as_str().and_then(|text| match Meeting::removed_from(text) {
                    std::borrow::Cow::Owned(removed) => Some(removed),
                    std::borrow::Cow::Borrowed(_) => None,
                })
            {
                *text = Value::String(removed);
            }
        }
        if let Some(url) = event.get_mut("url")
            && url.as_str().is_some_and(Meeting::named_in)
        {
            *url = Value::Null;
        }
        let Some(meeting) = event.get_mut("meeting") else {
            continue;
        };
        let parsed = meeting
            .get("url")
            .and_then(Value::as_str)
            .and_then(|url| Meeting::parse(url).filter(|parsed| parsed.url == url));
        *meeting = match parsed {
            Some(parsed) => json!({
                "provider": parsed.provider,
                "join": hold(parsed.url),
            }),
            None => Value::Null,
        };
    }
}

fn item_links(items: &Value) -> impl Iterator<Item = &str> {
    items
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("link")?.as_str())
}

fn contact_links(contact: &Value) -> impl Iterator<Item = &str> {
    let entries = |field: &'static str| contact.get(field).and_then(Value::as_array).into_iter().flatten();
    contact
        .get("link")
        .into_iter()
        .chain(entries("emails").filter_map(|email| email.get("url")))
        .chain(entries("phones").flat_map(|phone| phone.get("url").into_iter().chain(phone.get("facetime"))))
        .filter_map(Value::as_str)
}
