//! Read macOS privacy grants without prompting, and link to the panes that change them.

use std::sync::{Arc, Mutex};

use block2::RcBlock;
use objc2::{MainThreadMarker, rc::Retained, runtime::Bool};
use objc2_app_kit::NSApplication;
use objc2_event_kit::{EKAuthorizationStatus, EKEntityType, EKEventStore};
use objc2_foundation::{NSBundle, NSError, NSOperationQueue, NSString};

use dupin_host_services::{OsAccess, OsPermission};

use crate::accessibility;

const PRIVACY_SETTINGS_URL: &str = "x-apple.systempreferences:com.apple.preference.security";
const CALENDARS_SETTINGS_URL: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Calendars";
const REMINDERS_SETTINGS_URL: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Reminders";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    Accessibility,
    Calendars,
    Reminders,
    /// Pasting from other apps without the system's prompt: the pasteboard access policy.
    Pasteboard,
}

/// What macOS reports for a permission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Allowed,
    /// Accessibility is untrusted after Dupin previously requested access, or the pasteboard
    /// asks on every read.
    NotAllowed,
    NotDetermined,
    Denied,
    /// A configuration profile or parental controls decide, not the user.
    Restricted,
    /// Calendars or Reminders: Dupin may add but not read them.
    WriteOnly,
    Unknown,
}

impl Permission {
    /// The name System Settings lists it under.
    pub fn name(self) -> &'static str {
        match self {
            Permission::Accessibility => "Accessibility",
            Permission::Calendars => "Calendars",
            Permission::Reminders => "Reminders",
            Permission::Pasteboard => "Paste from Other Apps",
        }
    }

    /// The row in Settings → Permissions an extension capability's OS permission joins.
    pub const fn of(permission: OsPermission) -> Self {
        match permission {
            OsPermission::Calendars => Self::Calendars,
            OsPermission::Reminders => Self::Reminders,
            OsPermission::Pasteboard => Self::Pasteboard,
            OsPermission::Accessibility => Self::Accessibility,
        }
    }

    /// The current state, without asking for access.
    pub fn status(self) -> Access {
        match self {
            Permission::Accessibility if accessibility::is_trusted() => Access::Allowed,
            Permission::Accessibility if accessibility::was_requested() => Access::NotAllowed,
            Permission::Accessibility => Access::NotDetermined,
            Permission::Calendars => event_kit_access(authorization(EventKit::Events).0),
            Permission::Reminders => event_kit_access(authorization(EventKit::Reminders).0),
            Permission::Pasteboard => crate::clipboard::policy_access(),
        }
    }

    /// The System Settings pane that grants this permission.
    pub fn settings_url(self) -> &'static str {
        match self {
            Permission::Accessibility => accessibility::SETTINGS_URL,
            Permission::Calendars => CALENDARS_SETTINGS_URL,
            Permission::Reminders => REMINDERS_SETTINGS_URL,
            // The per-app pasteboard list has no documented anchor.
            Permission::Pasteboard => PRIVACY_SETTINGS_URL,
        }
    }

    /// Open Privacy & Security at this permission's list.
    pub fn open_settings(self) -> bool {
        crate::workspace::open_url(self.settings_url())
    }
}

impl Access {
    /// What the extension broker is told. Anything short of allowed that only System
    /// Settings can change counts as denied, so the broker never offers a prompt for it.
    pub fn os_access(self) -> OsAccess {
        match self {
            Access::Allowed => OsAccess::Allowed,
            Access::NotDetermined => OsAccess::NotDetermined,
            Access::Restricted => OsAccess::Restricted,
            Access::NotAllowed | Access::Denied | Access::WriteOnly | Access::Unknown => OsAccess::Denied,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionStatus {
    Access(Access),
    Requesting,
    RequestIncomplete,
    Unavailable,
}

impl PermissionStatus {
    /// What the extension broker is told. A request in flight or unfinished is still
    /// undetermined; an unavailable request can't be granted from this build.
    pub fn os_access(self) -> OsAccess {
        match self {
            PermissionStatus::Access(access) => access.os_access(),
            PermissionStatus::Requesting | PermissionStatus::RequestIncomplete => OsAccess::NotDetermined,
            PermissionStatus::Unavailable => OsAccess::Restricted,
        }
    }
}

#[derive(Clone, Copy, Default)]
enum Prompt {
    #[default]
    Ready,
    Pending,
    Finished,
    Unavailable,
}

impl Prompt {
    fn status(self, access: Access) -> PermissionStatus {
        if access != Access::NotDetermined {
            return PermissionStatus::Access(access);
        }
        match self {
            Self::Ready => PermissionStatus::Access(access),
            Self::Pending => PermissionStatus::Requesting,
            Self::Finished => PermissionStatus::RequestIncomplete,
            Self::Unavailable => PermissionStatus::Unavailable,
        }
    }
}

/// What EventKit keeps, each behind a macOS permission of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKit {
    Events,
    Reminders,
}

impl EventKit {
    pub const fn permission(self) -> Permission {
        match self {
            Self::Events => Permission::Calendars,
            Self::Reminders => Permission::Reminders,
        }
    }

    fn entity(self) -> EKEntityType {
        match self {
            Self::Events => EKEntityType::Event,
            Self::Reminders => EKEntityType::Reminder,
        }
    }

    /// The Info.plist key without which macOS refuses to ask.
    fn usage_key(self) -> &'static str {
        match self {
            Self::Events => "NSCalendarsFullAccessUsageDescription",
            Self::Reminders => "NSRemindersFullAccessUsageDescription",
        }
    }
}

struct EventKitAccessInner {
    /// Calendars' prompt, then Reminders'.
    prompts: Mutex<[Prompt; 2]>,
    changed: Box<dyn Fn() + Send + Sync>,
}

/// Coordinates the Calendars and Reminders prompts across the launcher and Settings.
#[derive(Clone)]
pub struct EventKitAccess(Arc<EventKitAccessInner>);

impl EventKitAccess {
    pub fn new(changed: impl Fn() + Send + Sync + 'static) -> Self {
        Self(Arc::new(EventKitAccessInner {
            prompts: Mutex::default(),
            changed: Box::new(changed),
        }))
    }

    pub fn status(&self, kind: EventKit) -> PermissionStatus {
        self.0.prompts.lock().unwrap()[kind as usize].status(kind.permission().status())
    }

    /// Request full access after an explicit press in Settings.
    pub fn request(&self, kind: EventKit) {
        self.start(kind, true, || kind.permission().status(), queue_request);
    }

    /// Requests access the first time a feature that needs it is used, if macOS hasn't been
    /// asked, and otherwise only reads the status.
    pub fn request_on_use(&self, kind: EventKit) -> PermissionStatus {
        self.start(kind, false, || kind.permission().status(), queue_request)
    }

    fn start(
        &self,
        kind: EventKit,
        explicit: bool,
        status: impl FnOnce() -> Access,
        request: impl FnOnce(Self, EventKit) -> bool,
    ) -> PermissionStatus {
        let mut prompts = self.0.prompts.lock().unwrap();
        let prompt = &mut prompts[kind as usize];
        let status = prompt.status(status());
        if status != PermissionStatus::Access(Access::NotDetermined)
            && !(explicit && status == PermissionStatus::RequestIncomplete)
        {
            return status;
        }
        *prompt = Prompt::Pending;
        drop(prompts);
        if request(self.clone(), kind) {
            PermissionStatus::Requesting
        } else {
            self.finish(kind, Prompt::Unavailable);
            PermissionStatus::Unavailable
        }
    }

    fn finish(&self, kind: EventKit, prompt: Prompt) {
        self.0.prompts.lock().unwrap()[kind as usize] = prompt;
        (self.0.changed)();
    }
}

fn queue_request(access: EventKitAccess, kind: EventKit) -> bool {
    if NSBundle::mainBundle()
        .objectForInfoDictionaryKey(&NSString::from_str(kind.usage_key()))
        .is_none()
    {
        return false;
    }

    let request = RcBlock::new(move || {
        if kind.permission().status() != Access::NotDetermined {
            access.finish(kind, Prompt::Finished);
            return;
        }
        // The launcher panel can be key while another app is active.
        let main = MainThreadMarker::new().expect("NSOperationQueue.mainQueue runs on the main thread");
        let app = NSApplication::sharedApplication(main);
        if !app.isActive() {
            app.activate();
        }
        let access = access.clone();
        let completion = RcBlock::new(move |_: Bool, _: *mut NSError| {
            access.finish(kind, Prompt::Finished);
        });
        thread_local! {
            static REQUEST_STORE: Retained<EKEventStore> = unsafe { EKEventStore::new() };
        }
        // EventKit copies the completion block. Keep the store on the main thread for its lifetime.
        REQUEST_STORE.with(|store| unsafe {
            match kind {
                EventKit::Events => {
                    store.requestFullAccessToEventsWithCompletion(RcBlock::as_ptr(&completion));
                }
                EventKit::Reminders => {
                    store.requestFullAccessToRemindersWithCompletion(RcBlock::as_ptr(&completion));
                }
            }
        });
    });
    // SAFETY: The copied block only captures thread-safe state.
    unsafe { NSOperationQueue::mainQueue().addOperationWithBlock(&request) };
    true
}

pub(crate) fn authorization(kind: EventKit) -> EKAuthorizationStatus {
    // SAFETY: This status query neither requests access nor reads events or reminders.
    unsafe { EKEventStore::authorizationStatusForEntityType(kind.entity()) }
}

/// `EKAuthorizationStatus`; macOS 14 renamed `authorized` (3) to `fullAccess` and added
/// `writeOnly` (4).
fn event_kit_access(raw: isize) -> Access {
    match raw {
        0 => Access::NotDetermined,
        1 => Access::Restricted,
        2 => Access::Denied,
        3 => Access::Allowed,
        4 => Access::WriteOnly,
        _ => Access::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn calendar_requests_are_shared_and_only_an_explicit_press_retries() {
        let notifications = Arc::new(AtomicUsize::new(0));
        let access = EventKitAccess::new({
            let notifications = notifications.clone();
            move || {
                notifications.fetch_add(1, Ordering::Relaxed);
            }
        });
        let status = Cell::new(Access::NotDetermined);
        let pending = Cell::new(None);
        let request = |access, kind| {
            assert_eq!(kind, EventKit::Events);
            assert!(pending.replace(Some(access)).is_none());
            true
        };
        let events = EventKit::Events;

        assert_eq!(
            access.start(events, false, || status.get(), request),
            PermissionStatus::Requesting
        );
        assert_eq!(
            access.clone().start(events, true, || status.get(), request),
            PermissionStatus::Requesting
        );
        pending.take().unwrap().finish(events, Prompt::Finished);
        assert_eq!(notifications.load(Ordering::Relaxed), 1);
        assert_eq!(
            access.start(
                events,
                false,
                || status.get(),
                |_, _| panic!("search retried the request")
            ),
            PermissionStatus::RequestIncomplete
        );
        assert_eq!(
            access.start(events, true, || status.get(), request),
            PermissionStatus::Requesting
        );
        status.set(Access::Allowed);
        pending.take().unwrap().finish(events, Prompt::Finished);
        assert_eq!(notifications.load(Ordering::Relaxed), 2);
        assert_eq!(
            access.start(
                events,
                false,
                || status.get(),
                |_, _| panic!("asked after full access")
            ),
            PermissionStatus::Access(Access::Allowed)
        );
    }

    #[test]
    fn a_calendar_request_leaves_the_reminders_prompt_alone() {
        let access = EventKitAccess::new(|| {});
        let undetermined = || Access::NotDetermined;
        assert_eq!(
            access.start(EventKit::Events, true, undetermined, |_, _| true),
            PermissionStatus::Requesting
        );
        assert_eq!(
            access.start(EventKit::Reminders, false, undetermined, |_, kind| {
                assert_eq!(kind, EventKit::Reminders);
                true
            }),
            PermissionStatus::Requesting,
            "Reminders hasn't been asked, whatever Calendars is waiting for"
        );
        access.finish(EventKit::Reminders, Prompt::Finished);
        assert_eq!(
            access.start(EventKit::Events, true, undetermined, |_, _| panic!(
                "asked again while waiting"
            )),
            PermissionStatus::Requesting
        );
        assert_eq!(
            access.start(EventKit::Reminders, false, undetermined, |_, _| panic!(
                "asked again on use"
            )),
            PermissionStatus::RequestIncomplete
        );
    }

    #[test]
    fn settled_event_kit_permissions_never_start_a_request() {
        let access = EventKitAccess::new(|| {});
        for kind in [EventKit::Events, EventKit::Reminders] {
            for status in [
                Access::Allowed,
                Access::Denied,
                Access::Restricted,
                Access::WriteOnly,
            ] {
                for explicit in [false, true] {
                    assert_eq!(
                        access.start(
                            kind,
                            explicit,
                            || status,
                            |_, _| panic!("asked after macOS decided")
                        ),
                        PermissionStatus::Access(status)
                    );
                }
            }
        }
    }

    #[test]
    fn calendar_request_unavailable_does_not_leave_a_pending_prompt() {
        let access = EventKitAccess::new(|| {});
        let events = EventKit::Events;
        assert_eq!(
            access.start(events, false, || Access::NotDetermined, |_, _| false),
            PermissionStatus::Unavailable
        );
        assert_eq!(
            access.start(
                events,
                true,
                || Access::NotDetermined,
                |_, _| panic!("retried unavailable request")
            ),
            PermissionStatus::Unavailable
        );
    }

    #[test]
    fn event_kit_statuses_map_to_access() {
        assert_eq!(event_kit_access(0), Access::NotDetermined);
        assert_eq!(event_kit_access(2), Access::Denied);
        assert_eq!(event_kit_access(3), Access::Allowed);
        assert_eq!(event_kit_access(4), Access::WriteOnly);
        assert_eq!(event_kit_access(9), Access::Unknown);
    }

    #[test]
    fn each_permission_links_to_its_privacy_pane() {
        for (permission, anchor) in [
            (Permission::Accessibility, "Privacy_Accessibility"),
            (Permission::Calendars, "?Privacy_Calendars"),
            (Permission::Reminders, "?Privacy_Reminders"),
            (Permission::Pasteboard, "com.apple.preference.security"),
        ] {
            let url = permission.settings_url();
            assert!(url.starts_with("x-apple.systempreferences:com.apple.preference.security"));
            assert!(url.ends_with(anchor), "{url}");
        }
    }

    #[test]
    fn extension_permissions_join_their_settings_rows() {
        assert_eq!(Permission::of(OsPermission::Calendars), Permission::Calendars);
        assert_eq!(Permission::of(OsPermission::Reminders), Permission::Reminders);
        assert_eq!(Permission::of(OsPermission::Pasteboard), Permission::Pasteboard);
        assert_eq!(
            Permission::of(OsPermission::Accessibility),
            Permission::Accessibility
        );
        for permission in OsPermission::ALL {
            assert_eq!(Permission::of(permission).name(), permission.name());
        }
    }

    #[test]
    fn only_allowed_access_reaches_the_broker_as_allowed() {
        for (status, expected) in [
            (PermissionStatus::Access(Access::Allowed), OsAccess::Allowed),
            (
                PermissionStatus::Access(Access::NotDetermined),
                OsAccess::NotDetermined,
            ),
            (PermissionStatus::Requesting, OsAccess::NotDetermined),
            (PermissionStatus::RequestIncomplete, OsAccess::NotDetermined),
            (PermissionStatus::Access(Access::Restricted), OsAccess::Restricted),
            (PermissionStatus::Unavailable, OsAccess::Restricted),
            (PermissionStatus::Access(Access::Denied), OsAccess::Denied),
            (PermissionStatus::Access(Access::WriteOnly), OsAccess::Denied),
            (PermissionStatus::Access(Access::NotAllowed), OsAccess::Denied),
            (PermissionStatus::Access(Access::Unknown), OsAccess::Denied),
        ] {
            assert_eq!(status.os_access(), expected, "{status:?}");
        }
    }
}
