#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(not(verus_keep_ghost), derive(Clone, Copy, Debug, PartialEq, Eq))]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub enum OsAccess {
    Allowed,
    NotDetermined,
    Denied,
    Restricted,
}

impl OsAccess {
    #[cfg_attr(verus_keep_ghost, verus_spec(allowed =>
        ensures allowed == (*self == Self::Allowed),
    ))]
    pub(crate) fn allows(&self) -> bool {
        matches!(self, Self::Allowed)
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(lost =>
        ensures
            *final(self) == next,
            lost == (*old(self) == Self::Allowed && next != Self::Allowed),
    ))]
    pub(crate) fn update(&mut self, next: Self) -> bool {
        let lost = self.allows() && !next.allows();
        *self = next;
        lost
    }
}

#[cfg(verus_keep_ghost)]
verus! {
    fn invalidate_once_per_loss(first: OsAccess, second: OsAccess)
        requires first != OsAccess::Allowed, second != OsAccess::Allowed,
    {
        let mut access = OsAccess::Allowed;
        let lost = access.update(first);
        let allowed = access.allows();
        assert(lost && !allowed);
        let repeated = access.update(second);
        let still_allowed = access.allows();
        assert(!repeated && !still_allowed);
        let restored = access.update(OsAccess::Allowed);
        let allowed_again = access.allows();
        assert(!restored && allowed_again);
    }
}
