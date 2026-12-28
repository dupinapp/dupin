#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub const EXEC_OUTPUT_BYTES: u32 = 64 * 1024;
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub const MAX_EXEC_OUTPUT_BYTES: u32 = 1024 * 1024;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) struct ExecAccess {
    pub output: bool,
    pub background: bool,
    pub ssh_agent: bool,
    pub output_bytes: Option<u32>,
}

impl ExecAccess {
    #[cfg_attr(verus_keep_ghost, verus_spec(limit =>
        ensures limit == self.output_bytes.unwrap_or(65_536),
    ))]
    fn limit(&self) -> u32 {
        self.output_bytes.unwrap_or(EXEC_OUTPUT_BYTES)
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(covered =>
        ensures covered == ((requested.output ==> self.output)
            && (requested.background ==> self.background)
            && (requested.ssh_agent ==> self.ssh_agent)
            && requested.output_bytes.unwrap_or(65_536) <= self.output_bytes.unwrap_or(65_536)),
    ))]
    pub(crate) fn covers(&self, requested: &Self) -> bool {
        (self.output || !requested.output)
            && (self.background || !requested.background)
            && (self.ssh_agent || !requested.ssh_agent)
            && self.limit() >= requested.limit()
    }
}

#[cfg(verus_keep_ghost)]
verus! {
    fn repeated_edits_stay_within_grant(approved: ExecAccess, current: ExecAccess, next: ExecAccess) {
        assert(0 < EXEC_OUTPUT_BYTES <= MAX_EXEC_OUTPUT_BYTES == 1_048_576);
        if approved.covers(&current) && current.covers(&next) {
            let covered = approved.covers(&next);
            assert(covered);
            let before = if approved.output { approved.limit() } else { 0 };
            let after = if next.output { next.limit() } else { 0 };
            assert(after <= before);
            assert(before <= MAX_EXEC_OUTPUT_BYTES ==> after <= 1_048_576);
        }
    }
}
