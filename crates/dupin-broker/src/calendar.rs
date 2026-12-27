#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(not(verus_keep_ghost), derive(Clone, Copy, Debug, PartialEq, Eq))]
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct CalendarBounds {
    pub past_days: u32,
    pub future_days: u32,
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl CalendarBounds {
    #[cfg_attr(verus_keep_ghost, verus_spec(bounds =>
        ensures bounds.past_days == past_days, bounds.future_days == future_days,
    ))]
    pub fn new(past_days: u32, future_days: u32) -> Self {
        Self {
            past_days,
            future_days,
        }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(bounds =>
        ensures
            bounds.is_some() == (-(u32::MAX as int) <= first <= last <= u32::MAX),
            bounds.is_some() ==> bounds.unwrap().past_days == if first < 0 { -first } else { 0 },
            bounds.is_some() ==> bounds.unwrap().future_days == if last > 0 { last as int } else { 0 },
    ))]
    pub fn from_offsets(first: i64, last: i64) -> Option<Self> {
        if first > last || first < -i64::from(u32::MAX) || last > i64::from(u32::MAX) {
            return None;
        }
        Some(Self::new((-first).max(0) as u32, last.max(0) as u32))
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(allowed =>
        ensures allowed == (self.past_days >= requested.past_days && self.future_days >= requested.future_days),
    ))]
    pub fn covers(&self, requested: &Self) -> bool {
        self.past_days >= requested.past_days && self.future_days >= requested.future_days
    }
}

#[cfg(verus_keep_ghost)]
verus! {
    fn approved_days(approved: CalendarBounds, declared: CalendarBounds, first: i64, last: i64) {
        if let Some(requested) = CalendarBounds::from_offsets(first, last) {
            let granted = approved.covers(&declared);
            let allowed = declared.covers(&requested);
            assert(allowed == (-(declared.past_days as int) <= first && last <= declared.future_days));
            if granted && allowed {
                assert(-(approved.past_days as int) <= first <= last <= approved.future_days);
            }
        }
    }
}
