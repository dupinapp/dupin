#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_spec(
    requires
        old(kept)@.len() <= limit,
    ensures
        final(kept)@.len() <= limit,
        final(kept)@.len() == if old(kept)@.len() + bytes@.len() <= limit as int {
            old(kept)@.len() + bytes@.len()
        } else {
            limit as nat
        },
        final(kept)@ == old(kept)@
            + bytes@.subrange(0, (final(kept)@.len() - old(kept)@.len()) as int),
        *final(truncated) == (*old(truncated) || bytes@.len() > limit as int - old(kept)@.len()),
))]
pub(crate) fn append(kept: &mut Vec<u8>, truncated: &mut bool, limit: usize, bytes: &[u8]) {
    let room = limit - kept.len();
    *truncated |= bytes.len() > room;
    kept.extend_from_slice(&bytes[..bytes.len().min(room)]);
}

#[cfg(verus_keep_ghost)]
verus! {
    fn split_writes_retain_exact_prefix(first: &[u8], second: &[u8], limit: usize) {
        let mut kept = Vec::new();
        let mut truncated = false;
        append(&mut kept, &mut truncated, limit, first);
        append(&mut kept, &mut truncated, limit, second);
        let ghost all = first@ + second@;
        let ghost end = if all.len() > limit { limit as int } else { all.len() as int };
        assert(kept@ =~= all.take(end));
        assert(truncated == (all.len() > limit));
    }
}
