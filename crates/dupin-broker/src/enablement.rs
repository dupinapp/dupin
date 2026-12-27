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
        (choice == Some(true)) == (local != Some(false) && base != Some(false)
            && (local == Some(true) || base == Some(true) || bundled == Some(true))),
        (choice == Some(false)) == (local == Some(false) || base == Some(false)
            || (local.is_none() && base.is_none() && bundled == Some(false))),
        choice.is_none() == (local.is_none() && base.is_none() && bundled.is_none()),
))]
pub(crate) fn resolve(local: Option<bool>, base: Option<bool>, bundled: Option<bool>) -> Option<bool> {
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
        local: Option<bool>, bundled: Option<bool>,
    ) {
        let original = for_revision(launch, launch_matches);
        let updated = for_revision(current, current_matches);
        let before = resolve(local, original, bundled);
        let base = base_choice(original, updated);
        let after = resolve(local, base, bundled);
        assert(after == Some(true) ==> before == Some(true));
        assert(launch == Some(false) || current == Some(false) || local == Some(false)
            ==> after == Some(false));
        if local.is_none() && bundled != Some(true) && after == Some(true) {
            assert(launch == Some(true) && launch_matches && current == Some(true) && current_matches);
        }
    }
}
