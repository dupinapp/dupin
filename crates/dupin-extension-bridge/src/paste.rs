use dupin_broker::{ClipboardAccess, PackageId, Permit, Request, Trigger};

use crate::{Bridge, Failure};

#[derive(Debug)]
pub struct PastePermit(Permit);

impl Bridge {
    pub fn permit_paste(&self, id: &PackageId) -> Result<PastePermit, Failure> {
        self.authorize(
            id,
            &Request::Clipboard(ClipboardAccess::Paste),
            Trigger::Activation,
        )
        .map(PastePermit)
    }

    pub fn may_still_paste(&self, PastePermit(permit): &PastePermit) -> bool {
        self.validate(permit)
    }
}
