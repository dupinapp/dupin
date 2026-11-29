use rune::Tx;

use super::Ui;

impl Ui {
    /// macOS answered a Calendars or Contacts request.
    pub(crate) fn os_access_changed(&mut self, tx: &mut Tx) {
        // The bundled extensions read calendars and contacts through the broker, which must
        // know first.
        crate::extensions::access::refresh_os_access(&self.extensions.bridge, &self.prompts);
        // What a package read before macOS answered, such as an empty contacts list, is read
        // again, and whatever the panel shows now is searched again with it.
        self.extensions.forget_os_consumers_catalogues();
        let effects = self.session.refresh();
        self.apply(effects, tx);
    }
}
