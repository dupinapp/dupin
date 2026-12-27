#[cfg(verus_keep_ghost)]
use vstd::math::{max, min};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub const MAX_QUOTA_BYTES: u64 = 64 * 1024 * 1024;
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub const MAX_RETENTION_DAYS: u32 = 3650;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct StorageBounds {
    pub quota_bytes: u64,
    pub retention_days: Option<u32>,
}

impl StorageBounds {
    #[cfg_attr(verus_keep_ghost, verus_spec(allowed =>
        ensures allowed == (requested.quota_bytes <= self.quota_bytes
            && (self.retention_days.is_none() || (requested.retention_days.is_some()
                && requested.retention_days.unwrap() <= self.retention_days.unwrap()))),
    ))]
    pub(crate) fn covers(&self, requested: &Self) -> bool {
        self.quota_bytes >= requested.quota_bytes
            && match (self.retention_days, requested.retention_days) {
                (None, _) => true,
                (Some(_), None) => false,
                (Some(approved), Some(declared)) => approved >= declared,
            }
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(bounds =>
        ensures
            bounds.quota_bytes == min(max(self.quota_bytes as int, 1), 64int * 1024 * 1024),
            bounds.retention_days.is_none() == self.retention_days.is_none(),
            self.retention_days.is_some() ==> bounds.retention_days.unwrap() ==
                min(max(self.retention_days.unwrap() as int, 1), 3650),
    ))]
    pub fn clamped(mut self) -> Self {
        self.quota_bytes = self.quota_bytes.clamp(1, MAX_QUOTA_BYTES);
        if let Some(days) = self.retention_days {
            self.retention_days = Some(days.clamp(1, MAX_RETENTION_DAYS));
        }
        self
    }
}

#[cfg(verus_keep_ghost)]
verus! {
    fn narrower_storage_stays_covered(approved: StorageBounds, declared: StorageBounds) {
        if approved.covers(&declared) {
            let limit = approved.clamped();
            let actual = declared.clamped();
            let covered = limit.covers(&actual);
            assert(covered);
            assert(approved.retention_days.is_some() ==> actual.retention_days.is_some());
        }
    }
}
