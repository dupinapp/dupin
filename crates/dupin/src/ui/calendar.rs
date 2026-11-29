use rune::Tx;

use super::Ui;

impl Ui {
    pub(crate) fn os_access_changed(&mut self, tx: &mut Tx) {
        // The bundled extensions read calendars and contacts through the broker, which must
        // know first.
        crate::extensions::access::refresh_os_access(&self.extensions.bridge, &self.prompts);
        if self.session.command_id().as_str() == crate::features::calendar::CALENDAR {
            let effects = self.session.refresh();
            self.apply(effects, tx);
        }
    }
}
