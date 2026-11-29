use rune::Tx;

use super::Ui;

impl Ui {
    /// macOS answered a Calendars or Contacts request.
    pub(crate) fn os_access_changed(&mut self, tx: &mut Tx) {
        // The bundled extensions read calendars and contacts through the broker, which must
        // know first.
        crate::extensions::access::refresh_os_access(&self.extensions.bridge, &self.prompts);
        // What a package read before macOS answered, such as an empty contacts list, is read
        // again, and only a search that shows it, or Calendar's, is searched again with it.
        let current = self.session.command_id().clone();
        let listed = self.extensions.forget_os_consumers_catalogues(&current);
        if listed || current.as_str() == crate::features::calendar::CALENDAR {
            let effects = self.session.refresh();
            self.apply(effects, tx);
        }
    }
}
