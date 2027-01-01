use dupin_broker::{
    AppsAccess, AudioAccess, BluetoothAccess, ClipboardAccess, ContactsAccess, ContextAccess,
    ExtensionsAccess, Request, WindowsAccess,
};
use dupin_host_services::reminders::MAX_REMINDERS;
use serde_json::Value;

use super::Host;
use crate::call::reminders;
use crate::services::{
    Apps, Audio, Bluetooth, Calculator, Clipboard, Contacts, Context, Dictionary, Extensions, Reminders,
    Windows,
};
use crate::{Failure, Services};

pub(super) struct Source<S: ?Sized>(Request, fn(&Services) -> &S);

pub(super) const APPS: Source<dyn Apps> = Source(Request::Apps(AppsAccess::Read), |s| &*s.apps);
pub(super) const AUDIO: Source<dyn Audio> = Source(Request::Audio(AudioAccess::Read), |s| &*s.audio);
pub(super) const BLUETOOTH: Source<dyn Bluetooth> =
    Source(Request::Bluetooth(BluetoothAccess::Read), |s| &*s.bluetooth);
pub(super) const CALCULATOR: Source<dyn Calculator> = Source(Request::CalculatorEvaluate, |s| &*s.calculator);
pub(super) const CLIPBOARD: Source<dyn Clipboard> =
    Source(Request::Clipboard(ClipboardAccess::Read), |s| &*s.clipboard);
pub(super) const CONTACTS: Source<dyn Contacts> =
    Source(Request::Contacts(ContactsAccess::Read), |s| &*s.contacts);
pub(super) const DICTIONARY: Source<dyn Dictionary> = Source(Request::DictionaryLookup, |s| &*s.dictionary);
pub(super) const EXTENSIONS: Source<dyn Extensions> =
    Source(Request::Extensions(ExtensionsAccess::Read), |s| &*s.extensions);
pub(super) const WINDOWS: Source<dyn Windows> =
    Source(Request::Windows(WindowsAccess::Read), |s| &*s.windows);
pub(super) const WINDOW_LIST: Source<dyn Windows> =
    Source(Request::Windows(WindowsAccess::List), |s| &*s.windows);
pub(super) const WINDOW_MENU: Source<dyn Windows> =
    Source(Request::Windows(WindowsAccess::Menu), |s| &*s.windows);

impl Host<'_> {
    pub(super) fn read<S: ?Sized, T>(
        &self,
        Source(request, select): Source<S>,
        read: impl FnOnce(&S) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        let permit = self.access.permit(&request, self.asker)?;
        let value = read(select(&self.access.bridge.services))?;
        self.access.release(&permit, self.asker)?;
        Ok(value)
    }

    pub(super) fn read_context(&self, access: ContextAccess) -> Result<Value, Failure> {
        let source = Source::<dyn Context>(Request::Context(access), |s| &*s.context);
        self.read(source, |context| match access {
            ContextAccess::Frontmost => context.frontmost(),
            ContextAccess::Document => context.document(),
        })
    }

    pub(super) fn read_reminders(&self, read: reminders::Read) -> Result<Value, Failure> {
        let completed_days = read.completed_days.unwrap_or(0);
        let source = Source::<dyn Reminders>(Request::RemindersRead { completed_days }, |s| &*s.reminders);
        self.read(source, |reminders| {
            let limit = read
                .limit
                .map_or(MAX_REMINDERS, |limit| (limit as usize).min(MAX_REMINDERS));
            reminders.list(read.query.as_deref(), completed_days, limit, &|| self.stopped())
        })
    }
}
