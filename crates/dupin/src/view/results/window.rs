use std::ops::Range;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
verus! {
    pub open spec fn includes(rows: Range<usize>, i: usize) -> bool {
        rows.start <= i < rows.end
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(pair =>
    ensures
        pair.0.start <= pair.0.end,
        pair.0.end <= pair.1.start,
        pair.1.start <= pair.1.end,
        pair.1.end <= len,
        forall|i: usize| (includes(pair.0, i) || includes(pair.1, i))
            <==> i < len && ((shown.start <= i + radius && i < shown.end + radius)
                || (selected <= i + radius && i <= selected + radius)),
))]
pub(crate) fn icon_ranges(
    len: usize,
    shown: Range<usize>,
    selected: usize,
    radius: usize,
) -> (Range<usize>, Range<usize>) {
    let top = shown.start.saturating_sub(radius).min(len);
    let bottom = shown.end.saturating_add(radius).min(len).max(top);
    let before = selected.saturating_sub(radius).min(len);
    let after = selected.saturating_add(radius).saturating_add(1).min(len);
    if top <= before {
        (top..bottom, bottom.max(before)..bottom.max(after))
    } else {
        (before..after, after.max(top)..after.max(bottom))
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(rows =>
    ensures
        shown.start <= shown.end <= len ==> rows.start <= rows.end <= len,
        forall|i: usize| i < len ==> (includes(rows, i)
            <==> if grows_up { shown.start <= len - 1 - i < shown.end } else { shown.start <= i < shown.end }),
))]
pub(crate) fn result_range(shown: Range<usize>, len: usize, grows_up: bool) -> Range<usize> {
    if grows_up {
        len.saturating_sub(shown.end)..len.saturating_sub(shown.start)
    } else {
        shown
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(index =>
    requires slot < len,
    ensures
        index < len,
        if grows_up { index + slot + 1 == len } else { index == slot },
))]
pub(crate) fn result_index(slot: usize, len: usize, grows_up: bool) -> usize {
    if grows_up { len - 1 - slot } else { slot }
}
