use rune::Tx;

use super::Ui;

impl Ui {
    pub(crate) fn event_kit_access_changed(&mut self, tx: &mut Tx) {
        // Extensions read calendars and reminders through the broker, which must know first.
        crate::extensions::access::refresh_os_access(&self.extensions.bridge, &self.event_kit);
        if self.session.command_id().as_str() == crate::features::calendar::CALENDAR {
            let effects = self.session.refresh();
            self.apply(effects, tx);
        }
    }
}
