use std::ptr::{self, NonNull};
use std::sync::Arc;
use std::time::Instant;

use dupin_host_services::windows::{Catalogue, Choice, Listing, Target};
use dupin_host_services::{Authority, ServiceError};
use objc2::MainThreadMarker;
use objc2::rc::{Retained, autoreleasepool};
use objc2_app_kit::{NSApplicationActivationPolicy, NSRunningApplication, NSWorkspace};
use objc2_core_foundation::{CFArray, CFBoolean, CFRetained, CFString, CFType};

use super::{Front, Windows};
use crate::accessibility::{self, attribute};

const AX_CANNOT_COMPLETE: i32 = -25204;
const MAX_ROWS: usize = 1024;
const MAX_NODES: usize = 8192;
const MAX_DEPTH: usize = 13;

type Element = CFRetained<CFType>;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXUIElementCopyActionNames(element: &CFType, names: &mut *mut CFArray<CFType>) -> i32;
    fn AXUIElementPerformAction(element: &CFType, action: &CFString) -> i32;
    fn AXUIElementGetPid(element: &CFType, pid: &mut i32) -> i32;
}

fn require_worker() -> Result<(), ServiceError> {
    if MainThreadMarker::new().is_some() {
        return Err(ServiceError::Unsupported(
            "Window search requires a worker thread.".into(),
        ));
    }
    Ok(())
}

fn stale() -> ServiceError {
    ServiceError::NotFound("The selection changed. Search again.".into())
}

fn owned(element: &CFType, pid: i32) -> bool {
    let mut owner = 0;
    accessibility::set_timeout(element, 0.05)
        && unsafe { AXUIElementGetPid(element, &mut owner) == 0 }
        && pid == owner
}

fn valid_label(value: &str, limit: usize) -> bool {
    !value.trim().is_empty()
        && !value.contains(|c: char| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
        && value.len() <= limit
}

fn action(kind: Catalogue) -> &'static str {
    match kind {
        Catalogue::Windows => "AXRaise",
        Catalogue::Menu => "AXPress",
    }
}

fn supports(element: &HeldElement, kind: Catalogue) -> bool {
    let mut names = ptr::null_mut();
    if unsafe { AXUIElementCopyActionNames(&element.0, &mut names) } != 0 {
        return false;
    }
    let Some(names) = NonNull::new(names) else {
        return false;
    };
    let names = unsafe { CFRetained::from_raw(names) };
    offers(&names, kind)
}

fn offers(names: &CFArray<CFType>, kind: Catalogue) -> bool {
    let expected = CFString::from_str(action(kind));
    (0..names.len().min(64)).any(|i| {
        names
            .get(i)
            .is_some_and(|name| name.downcast_ref::<CFString>() == Some(&*expected))
    })
}

fn text(value: Result<Element, i32>) -> Option<String> {
    let value = value.ok()?.downcast::<CFString>().ok()?.to_string();
    valid_label(&value, 512).then_some(value)
}

fn flag(value: Result<Element, i32>) -> Option<bool> {
    Some(value.ok()?.downcast::<CFBoolean>().ok()?.as_bool())
}

fn elements(value: Result<Element, i32>) -> Option<Vec<Element>> {
    match value {
        Ok(value) => {
            let array = value.downcast_ref::<CFArray>()?;
            let array = unsafe { array.cast_unchecked::<CFType>() };
            Some(
                (0..array.len().min(MAX_NODES + 1))
                    .filter_map(|i| array.get(i))
                    .collect(),
            )
        }
        Err(accessibility::AX_NO_VALUE | super::AX_ATTRIBUTE_UNSUPPORTED) => Some(Vec::new()),
        Err(_) => None,
    }
}

#[derive(Clone)]
struct Opening {
    front: Arc<Front>,
    session: Arc<()>,
    pid: i32,
    app: Retained<NSRunningApplication>,
    name: String,
    kind: Catalogue,
}

impl Opening {
    fn current(&self) -> bool {
        if !self.front.is_session(&self.session) || !accessibility::is_trusted() {
            return false;
        }
        let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(self.pid) else {
            return false;
        };
        if app != self.app
            || app.isTerminated()
            || app
                .localizedName()
                .is_none_or(|name| name.to_string() != self.name)
        {
            return false;
        }
        match self.kind {
            Catalogue::Windows => app.activationPolicy() == NSApplicationActivationPolicy::Regular,
            Catalogue::Menu => app.isActive() || NSRunningApplication::currentApplication().isActive(),
        }
    }

    fn root(&self) -> Option<Element> {
        let app = accessibility::application(self.pid)?;
        if !owned(&app, self.pid) {
            return None;
        }
        match self.kind {
            Catalogue::Windows => Some(app),
            Catalogue::Menu => {
                let bar = attribute(&app, "AXMenuBar").ok()?;
                (owned(&bar, self.pid) && text(attribute(&bar, "AXRole"))? == "AXMenuBar").then_some(bar)
            }
        }
    }
}

struct HeldElement(Element);

unsafe impl Send for HeldElement {}

struct Selection {
    opening: Opening,
    element: HeldElement,
    path: Vec<usize>,
    labels: Vec<String>,
}

struct Node {
    label: String,
    children: Vec<Element>,
}

fn read(element: &CFType, kind: Catalogue, path: &[usize]) -> Option<Node> {
    match kind {
        Catalogue::Windows => {
            let [role, subrole, docked, title] =
                accessibility::attributes(element, ["AXRole", "AXSubrole", "AXMinimized", "AXTitle"])?;
            (text(role)? == "AXWindow" && text(subrole)? == "AXStandardWindow" && flag(docked) == Some(false))
                .then_some(Node {
                    label: text(title)?,
                    children: Vec::new(),
                })
        }
        Catalogue::Menu => {
            let [role, enabled, title, identifier, children] = accessibility::attributes(
                element,
                ["AXRole", "AXEnabled", "AXTitle", "AXIdentifier", "AXChildren"],
            )?;
            let (role, enabled) = (text(role)?, flag(enabled));
            let label = match role.as_str() {
                "AXMenu" if path.len().is_multiple_of(2) && enabled != Some(false) => String::new(),
                "AXMenuBarItem" if path.len() == 1 && enabled == Some(true) => {
                    text(title).filter(|title| !is_apple_menu(path[0], title))?
                }
                "AXMenuItem"
                    if path.len() > 1
                        && !path.len().is_multiple_of(2)
                        && enabled == Some(true)
                        && !text(identifier).is_some_and(|name| is_system_command(&name)) =>
                {
                    text(title)?
                }
                _ => return None,
            };
            Some(Node {
                label,
                children: elements(children)?,
            })
        }
    }
}

fn is_apple_menu(index: usize, title: &str) -> bool {
    index == 0 || title == "Apple"
}

fn is_system_command(identifier: &str) -> bool {
    identifier.starts_with('_') && identifier.ends_with("Requested:")
}

fn top_level(root: &CFType, kind: Catalogue) -> Option<Vec<Element>> {
    elements(match kind {
        Catalogue::Windows => Ok(attribute(root, "AXWindows").ok()?),
        Catalogue::Menu => attribute(root, "AXChildren"),
    })
}

impl Selection {
    fn disclose(self) -> Option<Choice> {
        let (title, parents) = self.labels.split_last()?;
        let subtitle = std::iter::once(&self.opening.name)
            .chain(parents.iter().filter(|s| !s.is_empty()))
            .cloned()
            .collect::<Vec<_>>()
            .join(" › ");
        let title = title.clone();
        (subtitle.len() <= 2048).then(|| Choice {
            title,
            subtitle,
            target: Box::new(self),
        })
    }

    fn resolve(&self) -> Option<&CFType> {
        let kind = self.opening.kind;
        let mut siblings = top_level(&*self.opening.root()?, kind)?;
        let mut found = None;
        for (depth, (&index, expected)) in self.path.iter().zip(&self.labels).enumerate() {
            let element = siblings.get(index)?.clone();
            if !owned(&element, self.opening.pid) {
                return None;
            }
            let node = read(&element, kind, &self.path[..=depth])?;
            if node.label != *expected {
                return None;
            }
            siblings = node.children;
            found = Some(element);
        }
        (siblings.is_empty() && *found? == *self.element.0 && supports(&self.element, kind))
            .then_some(&self.element.0)
    }

    fn still_listed(&self) -> bool {
        let Some(root) = self.opening.root() else {
            return false;
        };
        top_level(&root, Catalogue::Windows).is_some_and(|nodes| {
            nodes.into_iter().any(|node| {
                *node == *self.element.0
                    && owned(&node, self.opening.pid)
                    && read(&node, Catalogue::Windows, &self.path)
                        .map(|node| node.label)
                        .as_ref()
                        == self.labels.first()
            })
        })
    }
}

impl Target for Selection {
    fn activate(self: Box<Self>, authority: Authority<'_>) -> Result<(), ServiceError> {
        super::trusted(self.perform(authority))
    }
}

impl Selection {
    fn perform(&self, authority: Authority<'_>) -> Result<(), ServiceError> {
        require_worker()?;
        autoreleasepool(|_| {
            authority.check()?;
            if !self.opening.current() {
                return Err(stale());
            }
            let node = self.resolve().ok_or_else(stale)?;
            let action = CFString::from_str(action(self.opening.kind));
            if !accessibility::set_timeout(node, super::MESSAGING_TIMEOUT_SECONDS) || !self.opening.current()
            {
                return Err(stale());
            }
            authority.check()?;
            let answered = match unsafe { AXUIElementPerformAction(node, &action) } {
                0 => true,
                AX_CANNOT_COMPLETE => false,
                _ => return Err(ServiceError::Failed("The app declined the action.".into())),
            };
            if self.opening.kind == Catalogue::Windows {
                let app = &self.opening.app;
                authority.check()?;
                if !self.still_listed() || !self.opening.current() {
                    return Err(if answered {
                        stale()
                    } else {
                        ServiceError::Failed("The app didn't answer. Try again when it responds.".into())
                    });
                }
                authority.check()?;
                if !app.activateWithOptions(objc2_app_kit::NSApplicationActivationOptions::empty()) {
                    return Err(ServiceError::Failed("Could not activate the app.".into()));
                }
            }
            Ok(())
        })
    }
}

fn live_rows<T>(
    kind: Catalogue,
    batches: impl IntoIterator<Item = (bool, Vec<T>)>,
) -> Result<Vec<T>, ServiceError> {
    let mut rows = Vec::new();
    for (current, choices) in batches {
        if current {
            rows.extend(choices);
        } else if kind == Catalogue::Menu {
            return Err(stale());
        }
    }
    Ok(rows)
}

struct Scan<'a> {
    stop: &'a dyn Fn() -> bool,
    until: Instant,
    visited: usize,
    rows: usize,
    truncated: bool,
    selections: Vec<Selection>,
}

impl Scan<'_> {
    fn continues(&mut self) -> bool {
        self.truncated |= self.visited >= MAX_NODES || self.rows >= MAX_ROWS || Instant::now() >= self.until;
        !self.truncated && !(self.stop)()
    }

    fn visit(
        &mut self,
        opening: &Opening,
        elements: Vec<Element>,
        path: &mut Vec<usize>,
        labels: &mut Vec<String>,
    ) {
        for (index, element) in elements.into_iter().enumerate() {
            if !self.continues() {
                return;
            }
            self.visited += 1;
            if !owned(&element, opening.pid) {
                continue;
            }
            path.push(index);
            let Some(node) = read(&element, opening.kind, path) else {
                path.pop();
                continue;
            };
            labels.push(node.label);
            if !node.children.is_empty() {
                if path.len() < MAX_DEPTH {
                    self.visit(opening, node.children, path, labels);
                } else {
                    self.truncated = true;
                }
            } else if labels.last().is_some_and(|label| !label.is_empty())
                && (opening.kind == Catalogue::Windows || path.len() >= 3)
            {
                let element = HeldElement(element);
                if supports(&element, opening.kind) {
                    self.rows += 1;
                    self.selections.push(Selection {
                        opening: opening.clone(),
                        element,
                        path: path.clone(),
                        labels: labels.clone(),
                    });
                }
            }
            path.pop();
            labels.pop();
        }
    }
}

impl Windows {
    pub(super) fn list(
        &self,
        kind: Catalogue,
        until: Instant,
        stop: &dyn Fn() -> bool,
    ) -> Result<Listing, ServiceError> {
        require_worker()?;
        autoreleasepool(|_| {
            let captured = self.0.lock().clone();
            let session = captured.session.ok_or_else(stale)?;
            if stop() {
                return Err(stale());
            }
            let stopped = || stop() || !self.0.is_session(&session);
            let mut scan = Scan {
                stop: &stopped,
                until,
                visited: 0,
                rows: 0,
                truncated: false,
                selections: Vec::new(),
            };
            let applications: Vec<_> = match kind {
                Catalogue::Menu => captured.application.into_iter().collect(),
                Catalogue::Windows => NSWorkspace::sharedWorkspace()
                    .runningApplications()
                    .iter()
                    .collect(),
            };
            let mut batches = Vec::new();
            for app in applications {
                if !scan.continues() {
                    break;
                }
                let pid = app.processIdentifier();
                if pid <= 0 || pid.cast_unsigned() == std::process::id() {
                    continue;
                }
                let Some(name) = app
                    .localizedName()
                    .map(|s| s.to_string())
                    .filter(|s| valid_label(s, 256))
                else {
                    continue;
                };
                let opening = Opening {
                    front: self.0.clone(),
                    session: session.clone(),
                    pid,
                    app,
                    name,
                    kind,
                };
                if !opening.current() {
                    if kind == Catalogue::Menu {
                        return Err(stale());
                    }
                    continue;
                }
                let Some(root) = opening.root() else {
                    continue;
                };
                let Some(nodes) = top_level(&root, kind) else {
                    continue;
                };
                scan.visit(&opening, nodes, &mut Vec::new(), &mut Vec::new());
                let choices = scan
                    .selections
                    .drain(..)
                    .filter_map(Selection::disclose)
                    .collect();
                batches.push((opening, choices));
            }
            let choices = live_rows(
                kind,
                batches
                    .into_iter()
                    .map(|(opening, choices)| (opening.current(), choices)),
            )?;
            if stopped() || !accessibility::is_trusted() {
                return Err(stale());
            }
            Ok(Listing {
                choices,
                truncated: scan.truncated,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn losing_one_window_owner_preserves_other_apps_but_losing_the_menu_owner_aborts() {
        let apps = [
            (true, vec!["Editor"]),
            (false, vec!["Browser", "Browser"]),
            (true, vec!["Mail"]),
        ];
        assert_eq!(live_rows(Catalogue::Windows, apps).unwrap(), ["Editor", "Mail"]);
        assert!(live_rows(Catalogue::Menu, [(false, vec!["Save"])]).is_err());
    }

    #[test]
    fn the_apple_menu_and_its_commands_are_refused_wherever_they_appear() {
        assert!(is_apple_menu(0, "Anything"));
        assert!(is_apple_menu(3, "Apple"));
        assert!(!is_apple_menu(1, "File"));
        for name in [
            "_restartNowRequested:",
            "_forceQuitPanelRequested:",
            "_logOutRequested:",
        ] {
            assert!(is_system_command(name));
        }
        for name in ["_NS:838", "closeAll:", "NewWindow"] {
            assert!(!is_system_command(name));
        }
    }

    #[test]
    fn action_names_must_match_the_kind_and_be_strings() {
        let press: Element = CFString::from_str("AXPress").into();
        let raise: Element = CFString::from_str("AXRaise").into();
        let menu = CFArray::<CFType>::from_objects(&[CFBoolean::new(false).as_ref(), &press]);
        assert!(offers(&menu, Catalogue::Menu));
        assert!(!offers(&menu, Catalogue::Windows));
        let window = CFArray::<CFType>::from_objects(&[&raise]);
        assert!(offers(&window, Catalogue::Windows));
        assert!(!offers(&window, Catalogue::Menu));
        assert!(!owned(&press, 1));
    }

    #[test]
    fn ending_a_panel_opening_permanently_expires_its_choices() {
        let front = Front::default();
        let original = Arc::new(());
        front.lock().session = Some(original.clone());
        assert!(front.is_session(&original));
        front.end_search();
        assert!(!front.is_session(&original));
        front.lock().session = Some(Arc::new(()));
        assert!(!front.is_session(&original));
    }

    #[test]
    fn app_and_item_labels_reject_controls_and_observe_byte_limits() {
        for value in ["", "  ", "A\nB", "A\u{85}B", "A\u{2028}B", "A\u{2029}B", "A\0B"] {
            assert!(!valid_label(value, 256));
        }
        let value = "字".repeat(86);
        assert!(!valid_label(&value, 256));
        assert!(valid_label(&value, 512));
    }
}
