mod issued;

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use dupin_broker::{Request, Trigger, WindowsAccess};
use dupin_host_services::effects::Handler;
use dupin_host_services::windows::Catalogue;
use dupin_host_services::{Authority, ServiceError};
pub use issued::SelectedChoice;
use issued::gone;
pub(crate) use issued::{Choices, Chosen};
use serde_json::Value;

use super::{Host, read};
use crate::Failure;
use crate::call::windows;

const LISTING_BUDGET: Duration = Duration::from_secs(1);
const REPLY_MARGIN: Duration = Duration::from_millis(250);

impl Handler<windows::List> for Host<'_> {
    fn handle(&self, windows::List(kind): windows::List) -> Result<Value, Failure> {
        let access = self.access;
        if access.trigger != Trigger::Query {
            return Err(Failure::new(
                "needs-activation",
                "Start a search to list choices.",
            ));
        }
        let source = match kind {
            Catalogue::Windows => read::WINDOW_LIST,
            Catalogue::Menu => read::WINDOW_MENU,
        };
        let now = Instant::now();
        let until = self
            .deadline
            .checked_sub(REPLY_MARGIN)
            .map_or(now, |latest| latest.min(now + LISTING_BUDGET));
        self.read(source, |windows| {
            let search = access
                .bridge
                .choices()
                .begin(&access.package, access.generation, kind);
            let listing = windows.choices(kind, until, &|| self.asker.ended.load(Ordering::Relaxed))?;
            access
                .bridge
                .choices()
                .issue(&access.package, &search, kind, listing)
        })
    }
}

impl Handler<windows::Select> for Host<'_> {
    fn handle(&self, windows::Select { kind, id }: windows::Select) -> Result<Value, Failure> {
        let access = self.access;
        if access.trigger != Trigger::Activation {
            return Err(Failure::new(
                "needs-activation",
                "Choose a window or menu command first.",
            ));
        }
        match self.chosen {
            Some(Chosen::Row(row)) if row.kind == kind && row.id == id => {}
            Some(Chosen::Gone) => return Err(gone()),
            _ => {
                let (title, run) = kind.action();
                return Err(Failure::invalid(format!(
                    "pass the ID of the row the user chose, which must show the choice's title and \
                     subtitle unchanged and have one action: {{ title: '{title}', run: '{run}', data: id }}"
                )));
            }
        }
        let (listed, chosen) = match kind {
            Catalogue::Windows => (WindowsAccess::List, WindowsAccess::Focus),
            Catalogue::Menu => (WindowsAccess::Menu, WindowsAccess::Press),
        };
        let listed = access.permit(&Request::Windows(listed), self.asker)?;
        let chosen = access.permit(&Request::Windows(chosen), self.asker)?;
        let target = access
            .bridge
            .choices()
            .take(&access.package, access.generation, kind, &id)?;
        access.effect(&listed, self.asker, |listed| {
            access.effect(&chosen, self.asker, |chosen| {
                target.activate(Authority::new(&|| {
                    listed.check()?;
                    chosen.check()?;
                    if self.stopped() {
                        return Err(ServiceError::Withdrawn);
                    }
                    Ok(())
                }))?;
                Ok(Value::Null)
            })
        })
    }
}
