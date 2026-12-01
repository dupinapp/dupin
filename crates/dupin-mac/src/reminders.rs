use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use block2::RcBlock;
use dupin_host_services::calendar::Millis;
use dupin_host_services::reminders::{self as service, Due, Labels, List, Priority, Reminders};
use dupin_host_services::{OsAccess, ServiceError};
use objc2::rc::{Retained, autoreleasepool};
use objc2::{Message as _, msg_send};
use objc2_event_kit::{EKAuthorizationStatus, EKEventStore, EKReminder};
use objc2_foundation::{
    NSArray, NSCalendar, NSCalendarIdentifierGregorian, NSCalendarOptions, NSCalendarUnit, NSDate,
    NSDateComponentUndefined, NSDateComponents, NSDateFormatter, NSLocale, NSPredicate, NSString,
};

use crate::calendar::{Days, color, date, millis};
use crate::privacy::{Permission, Prompts, reminders_authorization};

/// How long a read waits for EventKit, which answers a fetch of reminders on a queue of its own.
const FETCH_WAIT: Duration = Duration::from_secs(5);
/// How often a read waiting for EventKit checks whether its caller has gone.
const POLL: Duration = Duration::from_millis(10);
const LINK: &str = "x-apple-reminderkit://REMCDReminder/";

thread_local! {
    /// Each thread's own store for reminders, apart from the one calendar reads events with: a
    /// store made before macOS allowed what it reads keeps answering with nothing, and the
    /// service makes this one only once Reminders access is allowed.
    static STORE: Retained<EKEventStore> = unsafe { EKEventStore::new() };
}

/// Reminders for the extension `reminders` service, as EventKit keeps them. It only reads
/// Reminders access, never requests it: the app asks on a deliberate action.
pub struct ReminderStore(Prompts);

impl ReminderStore {
    pub fn new(access: Prompts) -> Self {
        Self(access)
    }
}

impl Reminders for ReminderStore {
    fn access(&self) -> OsAccess {
        self.0.status(Permission::Reminders).os_access()
    }

    fn since(&self, days: u32) -> Result<Millis, ServiceError> {
        autoreleasepool(|_| {
            let calendar = NSCalendar::currentCalendar();
            let today = calendar.startOfDayForDate(&NSDate::date());
            let back = -isize::try_from(days.saturating_sub(1)).unwrap_or(isize::MAX);
            calendar
                .dateByAddingUnit_value_toDate_options(
                    NSCalendarUnit::Day,
                    back,
                    &today,
                    NSCalendarOptions::empty(),
                )
                .map(|start| millis(&start))
                .ok_or_else(|| ServiceError::Failed("couldn't work out when that day started".into()))
        })
    }

    fn reminders(
        &self,
        completed_since: Option<Millis>,
        stop: &dyn Fn() -> bool,
    ) -> Result<Vec<service::Reminder>, ServiceError> {
        autoreleasepool(|_| {
            let mut reminders = STORE.with(|store| {
                // SAFETY: Neither predicate names a calendar, so each reads every list.
                let incomplete = unsafe {
                    store
                        .predicateForIncompleteRemindersWithDueDateStarting_ending_calendars(None, None, None)
                };
                fetch(store, &incomplete, stop)
            })?;
            if let Some(since) = completed_since {
                if stop() {
                    return Err(given_up());
                }
                let completed = STORE.with(|store| {
                    let since = date(since);
                    // SAFETY: As above, with a start and no end.
                    let completed = unsafe {
                        store.predicateForCompletedRemindersWithCompletionDateStarting_ending_calendars(
                            Some(&since),
                            None,
                            None,
                        )
                    };
                    fetch(store, &completed, stop)
                })?;
                reminders.extend(completed);
            }
            // EventKit answers with no reminders when access was taken away meanwhile.
            if reminders_authorization() != EKAuthorizationStatus::FullAccess {
                return Err(ServiceError::PermissionDenied(service::PERMISSION));
            }
            Ok(reminders)
        })
    }

    fn describe(&self, reminders: &mut [service::Reminder]) {
        if reminders.iter().all(|reminder| reminder.due.is_none()) {
            return;
        }
        autoreleasepool(|_| {
            let now = NSDate::date();
            let calendar = NSCalendar::currentCalendar();
            let key = format!(
                "{} {} {}",
                calendar.timeZone().name(),
                NSLocale::currentLocale().localeIdentifier(),
                calendar.calendarIdentifier()
            );
            WRITER.with_borrow_mut(|kept| {
                let writer = match kept {
                    Some(writer) if writer.key == key => {
                        writer.at(&now);
                        writer
                    }
                    _ => kept.insert(Writer::new(key, &now, &calendar, None)),
                };
                for due in reminders.iter_mut().filter_map(|reminder| reminder.due.as_mut()) {
                    due.labels = writer.labels(due);
                }
            });
        })
    }

    fn complete(&self, id: &str) -> Result<bool, ServiceError> {
        autoreleasepool(|_| {
            STORE.with(|store| {
                // SAFETY: The identifier is a string, as the method takes.
                let item = unsafe { store.calendarItemWithIdentifier(&NSString::from_str(id)) };
                // An event's identifier finds the event, which this never changes.
                let Some(reminder) = item.and_then(|item| item.downcast::<EKReminder>().ok()) else {
                    return Ok(false);
                };
                // SAFETY: Each is a plain property of a reminder this thread's store read.
                unsafe {
                    if !reminder.isCompleted() {
                        reminder.setCompleted(true);
                        store
                            .saveReminder_commit_error(&reminder, true)
                            .map_err(|error| {
                                ServiceError::Failed(error.localizedDescription().to_string())
                            })?;
                    }
                }
                if reminders_authorization() != EKAuthorizationStatus::FullAccess {
                    return Err(ServiceError::PermissionDenied(service::PERMISSION));
                }
                Ok(true)
            })
        })
    }
}

/// The reminders `predicate` matches, read into the service's shape on EventKit's queue, since
/// its reminders are only theirs to read until the completion returns. Once `stop` says the
/// caller has gone, or [`FETCH_WAIT`] passes, the fetch is cancelled and nothing more is read.
fn fetch(
    store: &EKEventStore,
    predicate: &NSPredicate,
    stop: &dyn Fn() -> bool,
) -> Result<Vec<service::Reminder>, ServiceError> {
    let (sender, received) = mpsc::channel();
    let abandoned = Arc::new(AtomicBool::new(false));
    let completion = RcBlock::new({
        let abandoned = abandoned.clone();
        move |reminders: *mut NSArray<EKReminder>| {
            autoreleasepool(|_| {
                let calendar = due_calendar();
                // SAFETY: EventKit hands the completion an array of reminders, or nil.
                let reminders = unsafe { reminders.as_ref() };
                // Cancelling can't stop a completion already running, so it stops itself.
                let read = reminders
                    .into_iter()
                    .flat_map(|reminders| reminders.iter())
                    .map(|reminder| (!abandoned.load(Ordering::Acquire)).then(|| read(&reminder, &calendar)))
                    .collect::<Option<Vec<_>>>();
                if let Some(read) = read {
                    let _ = sender.send(read);
                }
            });
        }
    });
    // SAFETY: EventKit copies the completion block and calls it once.
    let fetching = unsafe { store.fetchRemindersMatchingPredicate_completion(predicate, &completion) };
    let started = Instant::now();
    loop {
        match received.recv_timeout(POLL) {
            Ok(read) => return Ok(read),
            Err(mpsc::RecvTimeoutError::Timeout) if !stop() && started.elapsed() < FETCH_WAIT => {}
            Err(_) => break,
        }
    }
    abandoned.store(true, Ordering::Release);
    // SAFETY: `fetching` is the value the fetch returned, as cancelling takes.
    unsafe { store.cancelFetchRequest(&fetching) };
    Err(match stop() {
        true => given_up(),
        false => ServiceError::Failed("Reminders didn't answer in time".into()),
    })
}

fn given_up() -> ServiceError {
    ServiceError::Failed("the search ended before Reminders answered".into())
}

fn read(reminder: &EKReminder, calendar: &NSCalendar) -> service::Reminder {
    // SAFETY: Each is a property of a reminder EventKit just handed over, read as declared; the
    // title is read as optional, since EventKit may leave it nil.
    unsafe {
        let id = reminder.calendarItemIdentifier().to_string();
        let title: Option<Retained<NSString>> = msg_send![reminder, title];
        let list = reminder.calendar();
        service::Reminder {
            title: title.map_or_else(String::new, |title| title.to_string()),
            list: List {
                color: list.as_deref().and_then(color),
                name: list.map_or_else(|| "Reminders".into(), |list| list.title().to_string()),
            },
            due: reminder
                .dueDateComponents()
                .and_then(|components| due(&components, calendar)),
            priority: Priority::of(reminder.priority()),
            // A completed reminder with no date counts as completed long ago.
            completed: reminder
                .isCompleted()
                .then(|| reminder.completionDate().map_or(0, |at| millis(&at))),
            link: Some(link(&id)),
            id,
        }
    }
}

/// What due-date components are read in: EventKit's are always Gregorian, whatever calendar
/// the user's is, in the user's time zone unless they name one of their own.
fn due_calendar() -> Retained<NSCalendar> {
    // SAFETY: The identifier is Foundation's own constant.
    let gregorian = NSCalendar::calendarWithIdentifier(unsafe { NSCalendarIdentifierGregorian })
        .expect("Foundation knows the Gregorian calendar");
    gregorian.setTimeZone(&NSCalendar::currentCalendar().timeZone());
    gregorian
}

/// When the components say a reminder is due: at a time, or on a day when they name no hour.
fn due(components: &NSDateComponents, calendar: &NSCalendar) -> Option<Due> {
    let at = calendar.dateFromComponents(components)?;
    Some(Due {
        at: millis(&at),
        all_day: components.hour() == NSDateComponentUndefined,
        labels: Labels::default(),
    })
}

fn link(id: &str) -> String {
    format!("{LINK}{}", crate::workspace::encode_url_component(id))
}

/// What `describe` writes due dates with, kept for as long as the time zone, locale and
/// calendar stay the same: building a date formatter takes far longer than using it.
struct Writer {
    key: String,
    days: Days,
    calendar: Retained<NSCalendar>,
    year: isize,
    time: Retained<NSDateFormatter>,
    /// The date alone, then with the time, each in this year and in another.
    dates: [Retained<NSDateFormatter>; 4],
}

thread_local! {
    static WRITER: std::cell::RefCell<Option<Writer>> = const { std::cell::RefCell::new(None) };
}

impl Writer {
    /// Writes in `calendar`'s time zone and `locale`, or the user's locale.
    fn new(key: String, now: &NSDate, calendar: &NSCalendar, locale: Option<&NSLocale>) -> Self {
        let zone = calendar.timeZone();
        let formatter = |template: &str| {
            let formatter = NSDateFormatter::new();
            formatter.setTimeZone(Some(&zone));
            formatter.setCalendar(Some(calendar));
            if let Some(locale) = locale {
                formatter.setLocale(Some(locale));
            }
            formatter.setLocalizedDateFormatFromTemplate(&NSString::from_str(template));
            formatter
        };
        Self {
            key,
            days: Days::new(now, calendar, locale),
            calendar: calendar.retain(),
            year: calendar.component_fromDate(NSCalendarUnit::Year, now),
            time: formatter("jmm"),
            dates: ["dMMM", "dMMMy", "dMMMjmm", "dMMMyjmm"].map(formatter),
        }
    }

    fn at(&mut self, now: &NSDate) {
        self.days.at(now);
        self.year = self.calendar.component_fromDate(NSCalendarUnit::Year, now);
    }

    fn labels(&self, due: &Due) -> Labels {
        let at = date(due.at);
        let other_year = self.calendar.component_fromDate(NSCalendarUnit::Year, &at) != self.year;
        let date = &self.dates[usize::from(!due.all_day) * 2 + usize::from(other_year)];
        Labels {
            day: self.days.date(&at),
            time: (!due.all_day).then(|| self.time.stringFromDate(&at).to_string()),
            date: date.stringFromDate(&at).to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use objc2_foundation::NSTimeZone;

    use super::*;
    use crate::calendar::FIXTURE_CLOCK;

    /// Labels written in en_GB at the fixture clock, in a zone `offset` seconds from GMT.
    fn labels(offset: isize, due: Due) -> Labels {
        let now = date(FIXTURE_CLOCK);
        let calendar = NSCalendar::currentCalendar();
        calendar.setTimeZone(&NSTimeZone::timeZoneForSecondsFromGMT(offset));
        let locale = NSLocale::localeWithLocaleIdentifier(&NSString::from_str("en_GB"));
        let mut writer = Writer::new(String::new(), &now, &calendar, Some(&locale));
        writer.at(&now);
        writer.labels(&due)
    }

    const HOUR: Millis = 3_600_000;

    #[test]
    fn a_due_time_is_written_in_the_users_zone_and_a_due_day_has_no_time() {
        let at = |at| Due {
            at,
            all_day: false,
            labels: Labels::default(),
        };
        let timed = labels(0, at(FIXTURE_CLOCK + 2 * HOUR));
        assert_eq!(timed.time.as_deref(), Some("10:00"));
        assert!(
            timed.day.contains("Monday") && timed.day.contains("23 November"),
            "{timed:?}"
        );
        assert!(
            timed.date.contains("23 Nov") && timed.date.contains("10:00") && !timed.date.contains("2026"),
            "{timed:?}"
        );
        assert_eq!(
            labels(3600, at(FIXTURE_CLOCK + 2 * HOUR)).time.as_deref(),
            Some("11:00")
        );

        let day = labels(
            0,
            Due {
                all_day: true,
                ..at(FIXTURE_CLOCK - 8 * HOUR)
            },
        );
        assert_eq!(day.time, None);
        assert!(day.date.contains("23 Nov") && !day.date.contains(':'), "{day:?}");

        let next_year = labels(0, at(FIXTURE_CLOCK + 365 * 24 * HOUR));
        assert!(
            next_year.date.contains("2027") && next_year.day.contains("2027"),
            "{next_year:?}"
        );
    }

    #[test]
    fn components_are_read_as_gregorian_and_without_an_hour_are_due_on_their_day() {
        let calendar = due_calendar();
        assert_eq!(
            calendar.calendarIdentifier().to_string(),
            "gregorian",
            "whatever calendar the user's is"
        );
        calendar.setTimeZone(&NSTimeZone::timeZoneForSecondsFromGMT(0));
        let components = NSDateComponents::new();
        components.setYear(2026);
        components.setMonth(11);
        components.setDay(25);
        let day = due(&components, &calendar).unwrap();
        assert!(day.all_day);
        assert_eq!(day.at, FIXTURE_CLOCK - 8 * HOUR + 2 * 24 * HOUR);
        components.setHour(9);
        components.setMinute(30);
        let timed = due(&components, &calendar).unwrap();
        assert!(!timed.all_day);
        assert_eq!(timed.at, day.at + 9 * HOUR + HOUR / 2);
        components.setTimeZone(Some(&NSTimeZone::timeZoneForSecondsFromGMT(3600)));
        assert_eq!(
            due(&components, &calendar).unwrap().at,
            timed.at - HOUR,
            "a time zone of its own wins"
        );
    }

    #[test]
    fn links_name_the_reminder_in_reminders() {
        assert_eq!(
            link("5E3B9C1A-4F2D-4C1B-9E7A-2B6D8F0C1A3E"),
            "x-apple-reminderkit://REMCDReminder/5E3B9C1A-4F2D-4C1B-9E7A-2B6D8F0C1A3E"
        );
        assert_eq!(link("a/b?"), "x-apple-reminderkit://REMCDReminder/a%2Fb%3F");
    }
}
