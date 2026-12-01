//! The `reminders` capability: reading the reminders not yet completed, and those completed
//! within the days the package declares, and marking one completed.
//!
//! Both need macOS Reminders access. The service only reads its status, which never prompts:
//! while macOS hasn't been asked, a call fails with [`ServiceError::NeedsPermission`], and only
//! the app asks, from a deliberate action such as Request Access.

use std::sync::{Mutex, MutexGuard, PoisonError};

use dupin_broker::{OsAccess, OsPermission};
use serde::{Deserialize, Serialize};

use crate::calendar::Millis;
use crate::service::{ServiceError, bounded, one_line};

pub const DEFAULT_REMINDERS: usize = 100;
pub const MAX_REMINDERS: usize = 500;
pub const MAX_QUERY_CHARS: usize = 200;
/// A longer ID than EventKit's could not be handed back to complete the reminder, so a
/// reminder with one is left out rather than cut.
pub const MAX_ID_BYTES: usize = 1024;
/// Each list name.
pub const MAX_TEXT_BYTES: usize = 1024;
/// What an extension's row title holds, so a reminder's title fits its row as it comes.
pub const MAX_TITLE_BYTES: usize = 512;
pub const MAX_URL_BYTES: usize = 2048;

pub const PERMISSION: OsPermission = OsPermission::Reminders;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Reminder {
    /// This Mac's ID for the reminder, which [`Service::complete`] takes back. A full sync of
    /// its account can change it.
    pub id: String,
    /// One line, up to [`MAX_TITLE_BYTES`].
    pub title: String,
    pub list: List,
    #[serde(default)]
    pub due: Option<Due>,
    #[serde(default)]
    pub priority: Option<Priority>,
    /// When it was completed, or none while it isn't.
    #[serde(default)]
    pub completed: Option<Millis>,
    /// Shows the reminder in the Mac's Reminders.
    #[serde(default)]
    pub link: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct List {
    pub name: String,
    /// `#rrggbb` in sRGB.
    #[serde(default)]
    pub color: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Due {
    /// The time it is due, or the start of the day it is due when it has no time.
    pub at: Millis,
    /// Due on a day, at no particular time.
    pub all_day: bool,
    #[serde(default)]
    pub labels: Labels,
}

/// When a reminder is due, as this Mac's locale writes it in its time zone, which a guest
/// without `Intl` can't do itself.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Labels {
    /// The day, such as “Wednesday 25 November”, with the year when it isn't this year.
    pub day: String,
    /// Only the time, such as “10:00”, or none when it is due on a day.
    #[serde(default)]
    pub time: Option<String>,
    /// The date and any time, such as “25 Nov, 10:00”, with the year when it isn't this year.
    pub date: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    High,
    Medium,
    Low,
}

impl Priority {
    /// EventKit's priority, which follows iCalendar's: 1–4 high, 5 medium, 6–9 low, and 0 none.
    pub fn of(priority: usize) -> Option<Self> {
        match priority {
            1..=4 => Some(Self::High),
            5 => Some(Self::Medium),
            6..=9 => Some(Self::Low),
            _ => None,
        }
    }
}

/// A validated read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query {
    terms: Vec<String>,
    completed_days: u32,
    limit: usize,
}

impl Query {
    /// The reminders not yet completed and, when `completed_days` isn't 0, those completed
    /// today and the `completed_days - 1` days before it, whose title or list holds every word
    /// of `query`: at most `limit`.
    pub fn new(query: Option<&str>, completed_days: u32, limit: Option<usize>) -> Result<Self, ServiceError> {
        let query = query.unwrap_or_default();
        if query.chars().count() > MAX_QUERY_CHARS {
            return Err(ServiceError::Invalid(format!(
                "a query is at most {MAX_QUERY_CHARS} characters"
            )));
        }
        let limit = limit.unwrap_or(DEFAULT_REMINDERS);
        if !(1..=MAX_REMINDERS).contains(&limit) {
            return Err(ServiceError::Invalid(format!("the limit is 1–{MAX_REMINDERS}")));
        }
        Ok(Self {
            terms: query
                .to_lowercase()
                .split_whitespace()
                .map(str::to_owned)
                .collect(),
            completed_days,
            limit,
        })
    }
}

/// Where reminders come from: EventKit on macOS, [`Fixture`] in tests.
pub trait Reminders: Send + Sync {
    /// macOS's answer for Reminders access, read without prompting.
    fn access(&self) -> OsAccess;
    /// When the day `days - 1` days before today started, in the user's calendar and time
    /// zone: the earliest completion a read of `days` reaches. `days` is at least 1.
    fn since(&self, days: u32) -> Result<Millis, ServiceError>;
    /// The reminders not yet completed and, with `completed_since`, those completed since then,
    /// in any order. A reminder read twice, as one completed between two reads is, is listed
    /// twice, the later reading last. It gives up once `stop` says the caller has gone.
    fn reminders(
        &self,
        completed_since: Option<Millis>,
        stop: &dyn Fn() -> bool,
    ) -> Result<Vec<Reminder>, ServiceError>;
    /// Fills in the `labels` of the reminders a read returns, once the rest are left out,
    /// since writing dates takes far longer than matching them.
    fn describe(&self, reminders: &mut [Reminder]) {
        let _ = reminders;
    }
    /// Marks reminder `id` completed, and says whether a reminder has that ID.
    fn complete(&self, id: &str) -> Result<bool, ServiceError>;
}

pub struct Service<R> {
    backend: R,
}

impl<R: Reminders> Service<R> {
    pub fn new(backend: R) -> Self {
        Self { backend }
    }

    fn allowed(&self) -> Result<(), ServiceError> {
        match ServiceError::from_access(PERMISSION, self.backend.access()) {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    /// The reminders the query matches: those not yet completed, soonest due first and those
    /// with no due date after them, then the completed ones, the latest completed first. `stop`
    /// says the caller has gone, so the read is given up.
    pub fn list(&self, query: &Query, stop: &dyn Fn() -> bool) -> Result<Vec<Reminder>, ServiceError> {
        self.allowed()?;
        let since = match query.completed_days {
            0 => None,
            days => Some(self.backend.since(days)?),
        };
        let mut reminders: Vec<Reminder> = latest(self.backend.reminders(since, stop)?)
            .into_iter()
            .filter(|reminder| reminder.id.len() <= MAX_ID_BYTES)
            .filter(|reminder| match reminder.completed {
                None => true,
                Some(at) => since.is_some_and(|since| at >= since),
            })
            .filter(|reminder| {
                let title = reminder.title.to_lowercase();
                let list = reminder.list.name.to_lowercase();
                query
                    .terms
                    .iter()
                    .all(|term| title.contains(term) || list.contains(term))
            })
            .collect();
        reminders.sort_by(order);
        reminders.truncate(query.limit);
        self.backend.describe(&mut reminders);
        Ok(reminders.into_iter().map(Reminder::bounded).collect())
    }

    /// Marks reminder `id` completed, and says whether a reminder has that ID. Completing one
    /// already completed changes nothing. It hands back nothing of the reminder, since
    /// completing one never lets a package read it.
    pub fn complete(&self, id: &str) -> Result<bool, ServiceError> {
        if id.is_empty() || id.len() > MAX_ID_BYTES || id.chars().any(char::is_control) {
            return Err(ServiceError::Invalid(format!(
                "an ID is 1–{MAX_ID_BYTES} bytes without control characters"
            )));
        }
        self.allowed()?;
        self.backend.complete(id)
    }
}

/// Each reminder once, as its last reading has it.
fn latest(reminders: Vec<Reminder>) -> Vec<Reminder> {
    let mut seen = std::collections::HashSet::new();
    let mut kept: Vec<Reminder> = reminders
        .into_iter()
        .rev()
        .filter(|reminder| seen.insert(reminder.id.clone()))
        .collect();
    kept.reverse();
    kept
}

fn order(a: &Reminder, b: &Reminder) -> std::cmp::Ordering {
    let due = |reminder: &Reminder| reminder.due.as_ref().map(|due| due.at);
    let priority = |reminder: &Reminder| reminder.priority.map_or(3, |priority| priority as u8);
    match (a.completed, b.completed) {
        (None, Some(_)) => std::cmp::Ordering::Less,
        (Some(_), None) => std::cmp::Ordering::Greater,
        (Some(a_at), Some(b_at)) => b_at.cmp(&a_at),
        (None, None) => match (due(a), due(b)) {
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (a_due, b_due) => a_due.cmp(&b_due),
        }
        .then_with(|| priority(a).cmp(&priority(b))),
    }
    .then_with(|| a.title.cmp(&b.title))
    .then_with(|| a.id.cmp(&b.id))
}

impl Reminder {
    fn bounded(self) -> Self {
        Self {
            title: bounded(one_line(&self.title), MAX_TITLE_BYTES),
            list: List {
                name: bounded(one_line(&self.list.name), MAX_TEXT_BYTES),
                color: self
                    .list
                    .color
                    .filter(|color| crate::calendar::is_hex_color(color)),
            },
            due: self.due.map(|due| Due {
                labels: Labels {
                    day: bounded(due.labels.day, MAX_TEXT_BYTES),
                    time: due.labels.time.map(|time| bounded(time, MAX_TEXT_BYTES)),
                    date: bounded(due.labels.date, MAX_TEXT_BYTES),
                },
                ..due
            }),
            link: self.link.filter(|link| link.len() <= MAX_URL_BYTES),
            ..self
        }
    }
}

const DAY: Millis = 86_400_000;

/// Fixed reminders in UTC at `now`: completing one marks it completed at `now`.
#[derive(Debug)]
pub struct Fixture {
    access: OsAccess,
    now: Millis,
    reminders: Mutex<Vec<Reminder>>,
}

impl Fixture {
    pub fn new(access: OsAccess, now: Millis, reminders: Vec<Reminder>) -> Self {
        Self {
            access,
            now,
            reminders: Mutex::new(reminders),
        }
    }

    fn reminders(&self) -> MutexGuard<'_, Vec<Reminder>> {
        self.reminders.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Reminders for Fixture {
    fn access(&self) -> OsAccess {
        self.access
    }

    fn since(&self, days: u32) -> Result<Millis, ServiceError> {
        let today = self.now.div_euclid(DAY) * DAY;
        Ok(today - Millis::from(days.saturating_sub(1)) * DAY)
    }

    fn reminders(
        &self,
        completed_since: Option<Millis>,
        _stop: &dyn Fn() -> bool,
    ) -> Result<Vec<Reminder>, ServiceError> {
        Ok(self
            .reminders()
            .iter()
            .filter(|reminder| {
                reminder
                    .completed
                    .is_none_or(|at| completed_since.is_some_and(|since| at >= since))
            })
            .cloned()
            .collect())
    }

    fn complete(&self, id: &str) -> Result<bool, ServiceError> {
        let mut reminders = self.reminders();
        let Some(reminder) = reminders.iter_mut().find(|reminder| reminder.id == id) else {
            return Ok(false);
        };
        reminder.completed.get_or_insert(self.now);
        Ok(true)
    }
}

#[cfg(test)]
mod tests;
