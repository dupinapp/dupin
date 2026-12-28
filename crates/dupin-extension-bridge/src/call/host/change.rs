use dupin_broker::{AppsAccess, AudioAccess, Request, WindowsAccess};
use dupin_host_services::Authority;
use dupin_host_services::effects::{Effect, Handler};

use super::Host;
use crate::call::{apps, audio, reminders, snippets, windows};
use crate::services::{Apps, Audio, Reminders, Snippets, Windows};
use crate::{Failure, Services};

trait Controlled {
    const REQUEST: Request;

    fn select(services: &Services) -> &Self;
}

trait Change: Effect {
    type Service: Controlled + ?Sized;

    fn apply(self, service: &Self::Service, authority: Authority<'_>) -> Self::Output;
}

impl<T, C: Change<Output = Result<T, Failure>>> Handler<C> for Host<'_> {
    fn handle(&self, change: C) -> C::Output {
        let permit = self.session.permit(&C::Service::REQUEST, self.asker)?;
        let service = C::Service::select(&self.session.bridge.services);
        self.session
            .effect(&permit, self.asker, |authority| change.apply(service, authority))
    }
}

impl Controlled for dyn Apps {
    const REQUEST: Request = Request::Apps(AppsAccess::Control);

    fn select(services: &Services) -> &Self {
        services.apps.as_ref()
    }
}

impl Change for apps::Control {
    type Service = dyn Apps;

    fn apply(self, apps: &Self::Service, authority: Authority<'_>) -> Self::Output {
        match self {
            Self::Hide(target) => apps.hide(&target, authority),
            Self::Quit { target, force } => apps.quit(&target, force, authority),
        }
    }
}

impl Controlled for dyn Audio {
    const REQUEST: Request = Request::Audio(AudioAccess::Control);

    fn select(services: &Services) -> &Self {
        services.audio.as_ref()
    }
}

impl Change for audio::Control {
    type Service = dyn Audio;

    fn apply(self, audio: &Self::Service, authority: Authority<'_>) -> Self::Output {
        match self.setting {
            audio::Setting::Default(direction) => audio.set_default(direction, &self.id, authority),
            audio::Setting::Volume(volume) => audio.set_volume(&self.id, volume, authority),
            audio::Setting::Muted(muted) => audio.set_muted(&self.id, muted, authority),
        }
    }
}

impl Controlled for dyn Windows {
    const REQUEST: Request = Request::Windows(WindowsAccess::Arrange);

    fn select(services: &Services) -> &Self {
        services.windows.as_ref()
    }
}

impl Change for windows::SetFrame {
    type Service = dyn Windows;

    fn apply(self, windows: &Self::Service, authority: Authority<'_>) -> Self::Output {
        windows.set_frame(self.0, authority)
    }
}

impl Controlled for dyn Reminders {
    const REQUEST: Request = Request::RemindersComplete;

    fn select(services: &Services) -> &Self {
        services.reminders.as_ref()
    }
}

impl Change for reminders::Complete {
    type Service = dyn Reminders;

    fn apply(self, reminders: &Self::Service, authority: Authority<'_>) -> Self::Output {
        reminders.complete(&self.0, authority)
    }
}

impl Controlled for dyn Snippets {
    const REQUEST: Request = Request::SnippetsWrite;

    fn select(services: &Services) -> &Self {
        services.snippets.as_ref()
    }
}

impl Change for snippets::Save {
    type Service = dyn Snippets;

    fn apply(self, snippets: &Self::Service, authority: Authority<'_>) -> Self::Output {
        snippets.save(self.draft, self.replaces.as_deref(), authority)
    }
}

impl Change for snippets::Delete {
    type Service = dyn Snippets;

    fn apply(self, snippets: &Self::Service, authority: Authority<'_>) -> Self::Output {
        snippets.delete(&self.0, authority)
    }
}
