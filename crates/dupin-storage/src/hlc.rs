#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
const TICKS_PER_MILLISECOND: u64 = 65_536;

#[cfg_attr(verus_keep_ghost, verus_spec(stamp =>
    ensures stamp == if millis * 65_536 <= u64::MAX { millis * 65_536 } else { u64::MAX as int },
))]
pub(crate) fn from_millis(millis: u64) -> u64 {
    millis.saturating_mul(TICKS_PER_MILLISECOND)
}

#[cfg_attr(verus_keep_ghost, verus_spec(millis =>
    ensures millis * 65_536 <= stamp < (millis + 1) * 65_536,
))]
pub fn millis(stamp: u64) -> u64 {
    stamp / TICKS_PER_MILLISECOND
}

#[cfg_attr(verus_keep_ghost, verus_spec(ahead =>
    ensures ahead == (stamp / 65_536 > now + max_drift_ms),
))]
pub(crate) fn ahead(stamp: u64, now: u64, max_drift_ms: u128) -> bool {
    millis(stamp).saturating_sub(now) as u128 > max_drift_ms
}

#[cfg_attr(verus_keep_ghost, verus_spec(stamp =>
    ensures
        last < u64::MAX ==> stamp > last,
        last == u64::MAX || now * 65_536 > u64::MAX ==> stamp == u64::MAX,
        last < u64::MAX && now * 65_536 <= u64::MAX ==>
            stamp == if now * 65_536 > last { now * 65_536 } else { last + 1 },
))]
pub(crate) fn next(last: u64, now: u64) -> u64 {
    last.saturating_add(1).max(from_millis(now))
}

#[cfg_attr(verus_keep_ghost, verus_spec(update =>
    ensures
        update.is_some() == (received > last),
        update.is_some() ==> update.unwrap() == received,
))]
pub(crate) fn observe(last: u64, received: u64) -> Option<u64> {
    if received > last { Some(received) } else { None }
}

#[cfg(verus_keep_ghost)]
verus! {
    fn write_after_observation(last: u64, received: u64, now: u64)
        requires last < u64::MAX, received < u64::MAX,
    {
        let observed = observe(last, received).unwrap_or(last);
        let stamp = next(observed, now);
        assert(stamp > last && stamp > received);
    }

    fn edit_at_drift_limit(received: u64, now: u64, max_drift_ms: u128)
        requires
            received / 65_536 == now + max_drift_ms,
            received % 65_536 < 65_535,
    {
        let held = ahead(received, now, max_drift_ms);
        assert(!held);
        let edit = next(received, now);
        let reset = ahead(edit, now, max_drift_ms);
        assert(edit > received && !reset);
    }
}
