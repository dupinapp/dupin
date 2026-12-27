#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub enum Refresh {
    Idle,
    Pending,
    Superseded,
}

impl Refresh {
    #[cfg_attr(verus_keep_ghost, verus_spec(started =>
        ensures
            started == (*old(self) == Refresh::Idle),
            *final(self) == if started { Refresh::Pending } else { *old(self) },
    ))]
    pub fn begin(&mut self) -> bool {
        if !matches!(self, Self::Idle) {
            return false;
        }
        *self = Self::Pending;
        true
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures
            *final(self) != Refresh::Pending,
            (*final(self) == Refresh::Idle) == (*old(self) == Refresh::Idle),
    ))]
    pub fn supersede(&mut self) {
        if matches!(self, Self::Pending) {
            *self = Self::Superseded;
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(accept =>
        ensures accept == (*self == Refresh::Pending && current),
    ))]
    pub fn accepts(&self, current: bool) -> bool {
        matches!(self, Self::Pending) && current
    }
}

#[cfg(verus_keep_ghost)]
verus! {
    fn superseded_answer_is_rejected(current: bool) {
        let mut refresh = Refresh::Idle;
        let started = refresh.begin();
        assert(started);
        refresh.supersede();
        let restarted = refresh.begin();
        assert(!restarted);
        let accepted = refresh.accepts(current);
        assert(!accepted);
    }
}
