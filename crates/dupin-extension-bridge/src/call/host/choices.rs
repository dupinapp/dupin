mod issued;

use dupin_broker::{Request, Trigger, WindowsAccess};
use dupin_host_services::effects::Handler;
use dupin_host_services::windows::Catalogue;
use dupin_host_services::{Authority, ServiceError};
pub use issued::SelectedChoice;
pub(crate) use issued::{Choices, Selected};
use serde_json::Value;

use super::{Host, read};
use crate::Failure;
use crate::call::windows;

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
        self.read(source, |windows| {
            let search = access
                .bridge
                .choices()
                .begin(&access.package, access.generation, kind);
            let choices = windows.choices(kind, &|| self.stopped())?;
            access
                .bridge
                .choices()
                .issue(&access.package, &search, kind, choices)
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
        if self.chosen.is_none_or(|row| row.kind != kind || row.id != id) {
            return Err(Failure::new(
                "not-found",
                "The choice changed. Search again, then choose it.",
            ));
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
