use dupin_host_services::calendar::{Meeting, Order};
use dupin_host_services::effects::{Effect, Handler};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Op, bounded};
use crate::services::{EventsRead, Failure};

const MAX_EVENTS: usize = 500;
const MAX_QUERY_BYTES: usize = 4 * 1024;
const MAX_DATE_MILLIS: f64 = 8.64e15;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Range {
    from: f64,
    to: f64,
    query: Option<String>,
    limit: Option<u64>,
    order: Option<Order>,
    joinable: Option<bool>,
}

impl Effect for EventsRead<'_> {
    type Output = Result<Value, Failure>;
}

pub(super) fn call(host: &impl for<'a> Handler<EventsRead<'a>>, op: &Op<'_>) -> Result<Value, Failure> {
    if op.method != "events" {
        return Err(op.unknown());
    }
    let Range {
        from,
        to,
        query,
        limit,
        order,
        joinable,
    } = op.decode()?;
    if let Some(query) = &query {
        bounded(query, "query", MAX_QUERY_BYTES)?;
    }
    let (from, to) = (instant(from, "from")?, instant(to, "to")?);
    if to <= from {
        return Err(Failure::invalid("`to` must come after `from`"));
    }
    let limit = limit.map_or(MAX_EVENTS, |limit| (limit as usize).min(MAX_EVENTS));
    let read = EventsRead {
        from,
        to,
        query: query.as_deref(),
        limit,
        order: order.unwrap_or_default(),
        joinable: joinable.unwrap_or(false),
    };
    Ok(json!({ "events": host.handle(read)? }))
}

pub(super) fn hold_meetings(events: &mut Value, hold: impl Fn(String) -> String) {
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

fn instant(value: f64, name: &str) -> Result<i64, Failure> {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < MAX_DATE_MILLIS {
        Ok(value as i64)
    } else {
        Err(Failure::invalid(format!("`{name}` must be a valid date")))
    }
}

pub(super) fn item_links(items: &Value) -> impl Iterator<Item = &str> {
    items
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("link")?.as_str())
}
