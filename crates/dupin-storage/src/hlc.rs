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

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) struct AgeLimit {
    synced: bool,
    cutoff: u64,
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl AgeLimit {
    #[cfg_attr(verus_keep_ghost, verus_spec(limit =>
        ensures
            limit.synced == synced,
            limit.cutoff == if now > age_ms { now - age_ms } else { 0 },
    ))]
    pub(crate) fn new(synced: bool, now: u64, age_ms: u128) -> Self {
        let cutoff = now.saturating_sub(u64::try_from(age_ms).unwrap_or(u64::MAX));
        Self { synced, cutoff }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(expired =>
        ensures expired == (if self.synced { stamp / 65_536 } else { created_at } < self.cutoff),
    ))]
    pub(crate) fn expired(&self, created_at: u64, stamp: u64) -> bool {
        let start = if self.synced { millis(stamp) } else { created_at };
        start < self.cutoff
    }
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

#[cfg_attr(
    not(verus_keep_ghost),
    derive(Clone, Copy, Debug, serde::Deserialize, serde::Serialize)
)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) struct Carry {
    stamp: u64,
    origin: u64,
}

#[cfg_attr(verus_keep_ghost, verus_spec(source =>
    ensures source == if carry.is_some() && carry.unwrap().stamp == stamp && carry.unwrap().origin < stamp {
        carry.unwrap().origin
    } else { stamp },
))]
pub(crate) fn drift_source(stamp: u64, carry: Option<Carry>) -> u64 {
    match carry {
        Some(carry) if carry.stamp == stamp && carry.origin < stamp => carry.origin,
        _ => stamp,
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(carry =>
    ensures
        carry.is_some() == (stamp / 65_536 > source / 65_536 && stamp / 65_536 > now),
        carry.is_some() ==> carry.unwrap().stamp == stamp,
        carry.is_some() ==> carry.unwrap().origin == if source > now * 65_536 { source as int } else { now * 65_536 },
))]
pub(crate) fn carry_for(stamp: u64, source: u64, now: u64) -> Option<Carry> {
    let origin = source.max(from_millis(now));
    if millis(stamp) > millis(origin) {
        Some(Carry { stamp, origin })
    } else {
        None
    }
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
    fn retention_by_age(synced: bool, now: u64, age_ms: u128, created_at: u64, stamp: u64) {
        let limit = AgeLimit::new(synced, now, age_ms);
        let expired = limit.expired(created_at, stamp);
        assert(expired == if synced { now > stamp / 65_536 + age_ms } else { now > created_at + age_ms });
    }

    fn write_after_observation(last: u64, received: u64, now: u64)
        requires last < u64::MAX, received < u64::MAX,
    {
        let observed = observe(last, received).unwrap_or(last);
        let stamp = next(observed, now);
        assert(stamp > last && stamp > received);
    }

    fn writing_preserves_drift(last: u64, previous: Option<Carry>, now: u64, max_drift_ms: u128) {
        let source = drift_source(last, previous);
        let before = ahead(source, now, max_drift_ms);
        let stamp = next(last, now);
        let carry = carry_for(stamp, source, now);
        let after = ahead(drift_source(stamp, carry), now, max_drift_ms);
        assert(before == after);
    }

    fn edit_at_drift_limit(received: u64, now: u64, max_drift_ms: u128)
        requires
            received / 65_536 == now + max_drift_ms,
            received < u64::MAX,
    {
        let held = ahead(received, now, max_drift_ms);
        assert(!held);
        let edit = next(received, now);
        let carry = carry_for(edit, received, now);
        let source = drift_source(edit, carry);
        let reset = ahead(source, now, max_drift_ms);
        assert(edit > received && !reset);
        assert(source / 65_536 == received / 65_536);
    }
}
