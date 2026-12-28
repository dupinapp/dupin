#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_spec(choice =>
    ensures
        (choice == Some(false)) == (enabled == Some(false)),
        (choice == Some(true)) == (enabled == Some(true) && revision_matches),
))]
pub(crate) fn for_revision(enabled: Option<bool>, revision_matches: bool) -> Option<bool> {
    match enabled {
        Some(true) if !revision_matches => None,
        other => other,
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(choice =>
    ensures
        (choice == Some(false)) == (launch == Some(false) || current == Some(false)),
        (choice == Some(true)) == (launch == Some(true) && current == Some(true)),
))]
pub(crate) fn base_choice(launch: Option<bool>, current: Option<bool>) -> Option<bool> {
    match (launch, current) {
        (Some(false), _) | (_, Some(false)) => Some(false),
        (Some(true), Some(true)) => Some(true),
        _ => None,
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(choice =>
    ensures
        (choice == Some(false)) == (!blocked || local == Some(false)),
        choice.is_none() == (blocked && local != Some(false)),
))]
pub(crate) fn after_block_change(local: Option<bool>, blocked: bool) -> Option<bool> {
    if blocked && !matches!(local, Some(false)) {
        None
    } else {
        Some(false)
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(choice =>
    ensures
        (choice == Some(true)) == (!blocked && local != Some(false) && base != Some(false)
            && (local == Some(true) || base == Some(true) || bundled == Some(true))),
        (choice == Some(false)) == (blocked || local == Some(false) || base == Some(false)
            || (local.is_none() && base.is_none() && bundled == Some(false))),
        choice.is_none() == (!blocked && local.is_none() && base.is_none() && bundled.is_none()),
))]
pub(crate) fn resolve(
    local: Option<bool>,
    base: Option<bool>,
    bundled: Option<bool>,
    blocked: bool,
) -> Option<bool> {
    if blocked {
        return Some(false);
    }
    match (local, base) {
        (Some(false), _) | (_, Some(false)) => Some(false),
        (Some(true), _) | (_, Some(true)) => Some(true),
        (None, None) => bundled,
    }
}

#[cfg(verus_keep_ghost)]
verus! {
    fn reload_respects_launch_choice(
        launch: Option<bool>, current: Option<bool>, launch_matches: bool, current_matches: bool,
        local: Option<bool>, bundled: Option<bool>, blocked: bool,
    ) {
        let original = for_revision(launch, launch_matches);
        let updated = for_revision(current, current_matches);
        let before = resolve(local, original, bundled, blocked);
        let base = base_choice(original, updated);
        let after = resolve(local, base, bundled, blocked);
        assert(after == Some(true) ==> before == Some(true));
        assert(launch == Some(false) || current == Some(false) || local == Some(false)
            ==> after == Some(false));
        if local.is_none() && bundled != Some(true) && after == Some(true) {
            assert(launch == Some(true) && launch_matches && current == Some(true) && current_matches);
        }
    }

    fn unblocking_never_reactivates(local: Option<bool>, base: Option<bool>, bundled: Option<bool>) {
        let blocked = resolve(local, base, bundled, true);
        let retained = after_block_change(local, true);
        let unblocked = after_block_change(retained, false);
        let after = resolve(unblocked, base, bundled, false);
        assert(blocked == Some(false) && after == Some(false));
        assert(local == Some(false) ==> retained == Some(false));
        assert(local != Some(false) ==> retained.is_none());
    }
}
