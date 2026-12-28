#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(
    not(verus_keep_ghost),
    derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)
)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct Generation(u64);

#[cfg(not(verus_keep_ghost))]
impl Generation {
    pub(crate) fn next() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};

        static LAST: AtomicU64 = AtomicU64::new(0);
        LAST.try_update(Ordering::Relaxed, Ordering::Relaxed, successor)
            .ok()
            .and_then(successor)
            .map(Self)
            .expect("generations exhausted")
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(next =>
    ensures
        next.is_some() == (last < u64::MAX),
        next.is_some() ==> next.unwrap() == last + 1,
))]
fn successor(last: u64) -> Option<u64> {
    last.checked_add(1)
}

impl Generation {
    #[cfg_attr(verus_keep_ghost, verus_spec(accepted =>
        ensures accepted == (self.0 == permit.0 && self.0 == session.0),
    ))]
    pub(crate) fn accepts(&self, permit: &Self, session: &Self) -> bool {
        self.0 == permit.0 && permit.0 == session.0
    }
}

#[cfg(verus_keep_ghost)]
verus! {
    fn stale_authority_stays_invalid(stale: Generation, last: u64, installed: Generation, other: Generation)
        requires stale.0 <= last,
    {
        if let Some(next) = successor(last) {
            if installed.0 >= next {
                let old_permit = installed.accepts(&stale, &other);
                let old_session = installed.accepts(&other, &stale);
                let fresh = installed.accepts(&installed, &installed);
                assert(!old_permit && !old_session && fresh);
            }
        }
    }
}
