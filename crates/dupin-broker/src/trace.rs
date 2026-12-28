use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::{Decision, PackageId, Request, ScopeKey};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum TraceAction {
    Start { package: PackageId },
    Show,
    Stop,
}

#[derive(Clone, Serialize)]
struct Event {
    unix_ms: u64,
    capability: String,
    decision: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<&'static str>,
}

pub(crate) struct Trace {
    package: PackageId,
    events: Mutex<VecDeque<Event>>,
}

impl Trace {
    pub(crate) fn new(package: PackageId) -> Self {
        Self {
            package,
            events: Mutex::default(),
        }
    }

    pub(crate) fn record(&self, id: &PackageId, request: &Request, decision: &Decision) {
        if id != &self.package {
            return;
        }
        let mut events = self.events.lock().unwrap_or_else(|error| error.into_inner());
        if events.len() == 128 {
            events.pop_front();
        }
        let (decision, code) = match decision {
            Decision::Allow(_) => ("allowed", None),
            Decision::Deny(denial) => ("denied", Some(denial.code())),
            Decision::NeedsConsent(_) => ("needs_consent", None),
        };
        events.push_back(Event {
            unix_ms: SystemTime::UNIX_EPOCH.elapsed().unwrap_or_default().as_millis() as u64,
            capability: capability(request),
            decision,
            code,
        });
    }

    pub(crate) fn snapshot(&self) -> serde_json::Value {
        let events = self.events.lock().unwrap_or_else(|error| error.into_inner());
        serde_json::json!({"active": true, "package": self.package.as_str(), "events": *events})
    }
}

fn capability(request: &Request) -> String {
    match request {
        Request::Http { method, .. } => format!("http:{}", method.as_str()),
        Request::Files { .. } => "files".into(),
        Request::Exec { .. } => "exec".into(),
        Request::Script { .. } => "script".into(),
        Request::Storage { .. } => "storage".into(),
        Request::StorageSync => "storage:sync".into(),
        Request::Clipboard(access) => ScopeKey::Clipboard(*access).to_string(),
        Request::DictionaryLookup => "dictionary".into(),
        Request::CalculatorEvaluate => "calculator".into(),
        Request::SnippetsWrite => "snippets".into(),
        Request::CalendarRead { .. } => "calendar".into(),
        Request::Windows(access) => ScopeKey::Windows(*access).to_string(),
        Request::Context(access) => ScopeKey::Context(*access).to_string(),
        Request::Apps(access) => ScopeKey::Apps(*access).to_string(),
        Request::Audio(access) => ScopeKey::Audio(*access).to_string(),
        Request::Contacts(access) => ScopeKey::Contacts(*access).to_string(),
        Request::Bluetooth(access) => ScopeKey::Bluetooth(*access).to_string(),
        Request::Extensions(access) => ScopeKey::Extensions(*access).to_string(),
        Request::RemindersRead { .. } => "reminders:read".into(),
        Request::RemindersComplete => "reminders:complete".into(),
        Request::Rows { kind, .. } => ScopeKey::Rows(*kind).to_string(),
        Request::Query => "query".into(),
    }
}
