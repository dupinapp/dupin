use super::{Action, Effect, Item, Session};

impl Session {
    pub fn set_history_exclusions(&mut self, paths: &[String]) -> bool {
        if self.excluded == paths {
            return false;
        }
        self.excluded = paths.to_vec();
        self.rerank();
        true
    }

    pub fn private_search(&self) -> bool {
        self.private_search
    }

    pub fn private_results(&self) -> bool {
        self.private_search || self.command().private_results
    }

    pub(super) fn can_learn(&self, item: &Item) -> bool {
        item.record_usage && !self.private_results() && !self.excluded.contains(&item.id)
    }

    pub fn prepare_history_actions(&self, item: &mut Item) {
        if self.command().private_results || !self.own.contains(&item.id) {
            item.actions.retain(|action| action.action != Action::ForgetUsage);
        }
    }

    pub fn forget_usage(&mut self) -> Vec<Effect> {
        let Some(item) = self.selected_item().filter(|_| !self.command().private_results) else {
            return Vec::new();
        };
        let id = item.id.clone();
        let mut effects = Vec::new();
        if self.own.forget(&id) {
            self.forgotten.push(id);
            effects.push(Effect::SaveHistory);
        }
        self.rerank();
        effects.extend(self.refresh());
        effects
    }

    pub fn start_private_search(&mut self) -> Vec<Effect> {
        self.private_search = true;
        self.search_main("")
    }

    pub fn end_private_search(&mut self) -> Vec<Effect> {
        if !self.private_search {
            return Vec::new();
        }
        let unrecorded = !self.query().is_empty()
            || self.search.explicit
            || self.page().is_some()
            || self.destination.is_some();
        let effects = if unrecorded { self.reset() } else { Vec::new() };
        self.private_search = false;
        effects
    }
}
