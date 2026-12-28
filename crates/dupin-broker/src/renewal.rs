#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) enum Renewal {
    Drop,
    Review,
    Keep,
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub(crate) struct GrantMatch {
    pub same_revision: bool,
    pub covered: bool,
}

impl GrantMatch {
    #[cfg_attr(verus_keep_ghost, verus_spec(applies =>
        ensures applies == (self.same_revision && self.covered),
    ))]
    pub(crate) fn applies(&self) -> bool {
        self.same_revision && self.covered
    }

    #[cfg_attr(verus_keep_ghost, verus_spec(action =>
        ensures
            (action == Renewal::Drop) == !same_context,
            (action == Renewal::Keep) == (same_context && self.covered
                && (self.same_revision || !requires_review)),
    ))]
    pub(crate) fn renewal(&self, same_context: bool, requires_review: bool) -> Renewal {
        if !same_context {
            Renewal::Drop
        } else if self.applies() || (self.covered && !requires_review) {
            Renewal::Keep
        } else {
            Renewal::Review
        }
    }
}

#[cfg(verus_keep_ghost)]
verus! {
    fn review_withholds_authority(grant: GrantMatch, same_context: bool, requires_review: bool) {
        let action = grant.renewal(same_context, !grant.same_revision && requires_review);
        let applies = grant.applies();
        assert(action == Renewal::Review ==> !applies);
        assert(action == Renewal::Keep && !applies
            ==> same_context && grant.covered && !requires_review);
        assert(same_context && requires_review ==> (action == Renewal::Keep) == applies);
        assert(!same_context ==> action == Renewal::Drop);
    }
}
