use dupin_broker::{AppsAccess, Request};
use dupin_host_services::Authority;
use dupin_host_services::effects::{Effect, Handler};
use serde_json::Value;

use super::apps;
use crate::{Asker, Failure, Services, Session};

pub(super) struct Host<'a> {
    session: &'a Session,
    asker: Asker<'a>,
}

impl<'a> Host<'a> {
    pub(super) fn new(session: &'a Session, asker: Asker<'a>) -> Self {
        Self { session, asker }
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
