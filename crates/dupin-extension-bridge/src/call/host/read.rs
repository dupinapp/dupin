use dupin_broker::{
    AppsAccess, AudioAccess, BluetoothAccess, ClipboardAccess, ContactsAccess, ContextAccess, Request,
    WindowsAccess,
};

use super::Host;
use crate::services::{
    Apps, Audio, Bluetooth, Calculator, Clipboard, Contacts, Context, Dictionary, Reminders, Windows,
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
pub(super) const DOCUMENT: Source<dyn Context> =
    Source(Request::Context(ContextAccess::Document), |s| &*s.context);
pub(super) const FRONTMOST: Source<dyn Context> =
    Source(Request::Context(ContextAccess::Frontmost), |s| &*s.context);
pub(super) const WINDOWS: Source<dyn Windows> =
    Source(Request::Windows(WindowsAccess::Read), |s| &*s.windows);

pub(super) fn reminders(completed_days: u32) -> Source<dyn Reminders> {
    Source(Request::RemindersRead { completed_days }, |s| &*s.reminders)
}

impl Host<'_> {
    pub(super) fn read<S: ?Sized, T>(
        &self,
        Source(request, select): Source<S>,
        read: impl FnOnce(&S) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        let permit = self.session.permit(&request, self.asker)?;
        let value = read(select(&self.session.bridge.services))?;
        self.session.release(&permit, self.asker)?;
        Ok(value)
    }
}
