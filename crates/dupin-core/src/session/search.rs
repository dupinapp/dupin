use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use crate::file_query::{FileKind, FileQuery};
use crate::form::Form;
use crate::searcher::Delivery;
use crate::{Accessory, Batch, CommandId, CommandSpec, Detail, Item};

use super::{Effect, Results, SearchState, Session, keywords};

#[derive(Debug)]
pub(super) struct ProviderState {
    pub(super) items: Vec<Item>,
    ids: HashSet<String>,
    pub(super) phase: ProviderPhase,
    pub(super) fallback: bool,
    candidate_limit: usize,
    pub(super) result_limit: usize,
    pub(super) empty_text: Option<String>,
}

#[derive(Debug)]
pub(super) struct Presentation {
    pub(super) section: Option<Arc<str>>,
    pub(super) detail: Option<Arc<Detail>>,
    pub(super) detail_when_selected: bool,
    pub(super) accessories: Vec<Accessory>,
    pub(super) form: Option<Arc<Form>>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum ProviderPhase {
    Pending,
    Done,
    Failed,
    Expired,
}

impl SearchState {
    fn locate(&self, matches: impl Fn(&CommandId, &Item) -> bool) -> Option<(CommandId, String)> {
        self.providers.iter().find_map(|(origin, state)| {
            state
                .items
                .iter()
                .find(|item| matches(origin, item))
                .map(|item| (origin.clone(), item.id.clone()))
        })
    }

    fn replace(&mut self, row: &str, mut item: Item) -> bool {
        let matches = |origin: &CommandId, item: &Item| format!("{origin}:{}", item.id) == row;
        let visible = self
            .origins
            .iter()
            .zip(&self.items)
            .position(|(origin, item)| matches(origin, item));
        let Some((origin, id)) = visible
            .map(|index| (self.origins[index].clone(), self.items[index].id.clone()))
            .or_else(|| self.locate(matches))
        else {
            return false;
        };

        if let Some((selected_origin, selected_id)) = &mut self.refresh_selection
            && *selected_origin == origin
            && *selected_id == id
        {
            selected_id.clone_from(&item.id);
        }

        if let Some(index) = visible {
            item.score = self.items[index].score;
        }
        if let Some(provider) = self.providers.get_mut(&origin) {
            provider.ids.insert(id.clone());
            if id != item.id && provider.items.iter().any(|row| row.id == item.id) {
                self.remove(&origin, &id);
                return true;
            }
            if let Some(candidate) = provider.items.iter_mut().find(|row| row.id == id) {
                item.score = candidate.score;
                provider.ids.insert(item.id.clone());
                *candidate = item.clone();
            }
        }
        if let Some(index) = visible {
            self.items[index] = item;
        }
        true
    }

    fn forget(&mut self, key: &str) -> bool {
        let generation = self.generation;
        let Some((origin, id)) =
            self.locate(|origin, item| format!("{generation}:{origin}:{}", item.id) == key)
        else {
            return false;
        };
        self.remove(&origin, &id);
        true
    }

    fn remove(&mut self, origin: &CommandId, id: &str) {
        if let Some(provider) = self.providers.get_mut(origin) {
            provider.items.retain(|row| row.id != id);
        }
        self.remove_visible(id, |id| id == origin);
    }

    fn forget_rows(&mut self, origin: &CommandId, forget: &dyn Fn(&Item) -> bool) {
        let candidates = self
            .providers
            .get(origin)
            .into_iter()
            .flat_map(|provider| &provider.items);
        let visible = self
            .origins
            .iter()
            .zip(&self.items)
            .filter(|(shown, _)| *shown == origin)
            .map(|(_, item)| item);
        let ids: HashSet<String> = candidates
            .chain(visible)
            .filter(|item| forget(item))
            .map(|item| item.id.clone())
            .collect();
        for id in ids {
            self.remove(origin, &id);
        }
    }

    fn forget_path(&mut self, id: &str) {
        for provider in self.providers.values_mut() {
            provider.items.retain(|row| row.id != id);
            provider.ids.insert(id.to_owned());
        }
        self.remove_visible(id, |_| true);
    }
}

impl Session {
    pub(crate) fn provider_ids(&self) -> Vec<CommandId> {
        if self.page().is_some() {
            return vec![self.search.command.clone()];
        }
        let candidates = if self.search.explicit {
            vec![self.search.command.clone()]
        } else {
            self.commands.providers(&self.search.command)
        };
        candidates
            .into_iter()
            .filter(|id| {
                self.commands
                    .command(id)
                    .is_some_and(|spec| spec.query_eligibility.allows(&self.search.query))
            })
            .collect()
    }

    pub fn failures(&self) -> impl Iterator<Item = (&CommandId, &'static str)> {
        self.search
            .providers
            .iter()
            .filter_map(|(id, state)| match state.phase {
                ProviderPhase::Failed => Some((id, "Search unavailable")),
                ProviderPhase::Expired => Some((id, "Search took too long")),
                _ => None,
            })
    }

    pub fn pending(&self, origin: &CommandId, generation: u64) -> bool {
        generation == self.search.generation
            && self
                .search
                .providers
                .get(origin)
                .is_some_and(|s| s.phase == ProviderPhase::Pending)
    }

    pub fn replace(&mut self, row: &str, item: Item) -> bool {
        let search = self
            .destination
            .as_mut()
            .map_or(&mut self.search, |destination| &mut destination.original);
        search.replace(row, item)
    }

    pub fn forget(&mut self, key: &str) -> bool {
        let search = self
            .destination
            .as_mut()
            .map_or(&mut self.search, |destination| &mut destination.original);
        search.forget(key)
    }

    pub fn forget_rows(&mut self, origin: &CommandId, forget: impl Fn(&Item) -> bool) {
        self.search.forget_rows(origin, &forget);
        if let Some(destination) = &mut self.destination {
            destination.original.forget_rows(origin, &forget);
        }
    }

    pub fn forget_path(&mut self, path: &Path) {
        let id = path.to_string_lossy();
        self.search.forget_path(&id);
        if let Some(destination) = &mut self.destination {
            destination.original.forget_path(&id);
        }
    }

    pub fn deliver_from(&mut self, origin: CommandId, delivery: Delivery) -> bool {
        if !self.pending(&origin, delivery.generation()) {
            return false;
        }
        let selected = self.held_selection();
        self.take_delivery(&origin, delivery);
        let pending = self
            .search
            .providers
            .values()
            .any(|s| s.phase == ProviderPhase::Pending);
        let show_fallback = self
            .search
            .providers
            .values()
            .filter(|state| !state.fallback)
            .all(|state| state.phase != ProviderPhase::Pending && state.items.is_empty());
        let mut rows = self.merged_rows(show_fallback);
        if rows.is_empty() && pending && matches!(self.search.results, Results::Searching { replaced: false })
        {
            self.keep_rows_still_pending();
            return true;
        }
        let keyword_origin = keywords::origin();
        let unchanged = matches!(self.search.results, Results::Searching { replaced: true })
            && self.search.suggestions.is_empty()
            && rows
                .iter()
                .copied()
                .eq(self.search.items.iter().zip(&self.search.origins));
        if !unchanged {
            self.insert_suggestions(&mut rows, &keyword_origin);
            (self.search.items, self.search.origins) = rows
                .into_iter()
                .map(|(item, origin)| (item.clone(), origin.clone()))
                .unzip();
        }
        self.prune_presentations(&keyword_origin);
        self.restore_selection(selected, show_fallback);
        self.search.results = if pending {
            Results::Searching { replaced: true }
        } else {
            Results::Done
        };
        true
    }

    fn take_delivery(&mut self, origin: &CommandId, delivery: Delivery) {
        let private = self.command().private_results
            || self
                .commands
                .command(origin)
                .is_some_and(|spec| spec.private_results);
        let state = self.search.providers.get_mut(origin).unwrap();
        let limit = state.candidate_limit;
        let batch = match delivery {
            Delivery::Batch { items, .. } => Batch::from(items),
            Delivery::Presented { batch, .. } => batch,
            Delivery::Done { .. } => {
                state.phase = ProviderPhase::Done;
                Batch::default()
            }
            Delivery::Failed { .. } => {
                state.phase = ProviderPhase::Failed;
                state.items.clear();
                state.ids.clear();
                Batch::default()
            }
            Delivery::Expired { .. } => {
                state.phase = ProviderPhase::Expired;
                Batch::default()
            }
        };
        state.ids.retain(|id| !batch.withdrawn.contains(id));
        state.items.retain(|item| !batch.withdrawn.contains(&item.id));
        if batch.empty_text.is_some() {
            state.empty_text.clone_from(&batch.empty_text);
        }
        if !batch.items.is_empty() {
            let Batch {
                items,
                section,
                mut details,
                details_when_selected,
                mut accessories,
                empty_text: _,
                form,
                withdrawn: _,
            } = batch;
            let section: Option<Arc<str>> = section.map(Into::into);
            let shown = self.search.presentations.entry(origin.clone()).or_default();
            for mut item in items {
                if private {
                    item.record_usage = false;
                }
                if state.items.len() >= limit {
                    break;
                }
                if state.ids.insert(item.id.clone()) {
                    let detail = details.remove(&item.id);
                    let accessories = accessories.remove(&item.id).unwrap_or_default();
                    let form = form.clone().filter(|_| state.items.is_empty());
                    if section.is_some() || detail.is_some() || !accessories.is_empty() || form.is_some() {
                        let presentation = Presentation {
                            section: section.clone(),
                            detail,
                            detail_when_selected: details_when_selected,
                            accessories,
                            form,
                        };
                        shown.insert(item.id.clone(), presentation);
                    } else {
                        shown.remove(&item.id);
                    }
                    state.items.push(item);
                }
            }
            self.history
                .read()
                .unwrap()
                .rerank(&mut state.items, &self.search.query, (self.clock)());
        }
    }

    fn merged_rows(&self, show_fallback: bool) -> Vec<(&Item, &CommandId)> {
        let limit = self.search.active_limit;
        let mut rows = Vec::new();
        let mut blended_at = None;
        let mut blended = Vec::new();
        for id in &self.search.active_order {
            let state = &self.search.providers[id];
            if state.fallback && !show_fallback {
                continue;
            }
            let pinned = self.search.active_pin.as_ref() == Some(id);
            let count = if pinned {
                state.result_limit.min(1)
            } else {
                state.result_limit
            };
            let candidates = state.items.iter().take(count);
            if !pinned
                && self.commands.command(id).is_some_and(CommandSpec::is_blended)
                && candidates.clone().all(|item| item.score.is_some())
            {
                blended_at.get_or_insert(rows.len());
                blended.extend(candidates.map(|item| (item, id)));
            } else {
                rows.extend(candidates.take(limit - rows.len()).map(|item| (item, id)));
            }
        }
        if let Some(at) = blended_at {
            let history = self.history.read().unwrap();
            let now = (self.clock)();
            blended.sort_by_cached_key(|(item, _)| {
                std::cmp::Reverse(history.rank(item, &self.search.query, now))
            });
            drop(history);
            rows.splice(at..at, blended.into_iter().take(limit - at));
            rows.truncate(limit);
        }
        rows
    }

    fn keep_rows_still_pending(&mut self) {
        let previous_items = std::mem::take(&mut self.search.items);
        let previous_origins = std::mem::take(&mut self.search.origins);
        let previous_selection = self.search.selected;
        self.search.selected = 0;
        for (index, (item, origin)) in previous_items.into_iter().zip(previous_origins).enumerate() {
            if self
                .search
                .providers
                .get(&origin)
                .is_some_and(|state| state.phase == ProviderPhase::Pending)
            {
                if index == previous_selection {
                    self.search.selected = self.search.items.len();
                }
                self.search.items.push(item);
                self.search.origins.push(origin);
            }
        }
    }

    fn insert_suggestions<'a>(&'a self, rows: &mut Vec<(&'a Item, &'a CommandId)>, origin: &'a CommandId) {
        if self.search.suggestions.is_empty() {
            return;
        }
        let mut providers_own_rows = HashMap::new();
        rows.retain(|&(item, _)| {
            if self.search.suggestions.iter().any(|row| row.id == item.id) {
                providers_own_rows.insert(item.id.as_str(), item);
                false
            } else {
                true
            }
        });
        let after = self.search.leading + usize::from(!rows.is_empty());
        for (index, item) in self.search.suggestions.iter().enumerate() {
            let at = if index < self.search.leading {
                index
            } else {
                after + index - self.search.leading
            };
            let item = providers_own_rows.remove(item.id.as_str()).unwrap_or(item);
            rows.insert(at.min(rows.len()), (item, origin));
        }
        rows.truncate(self.search.active_limit);
    }

    fn prune_presentations(&mut self, keyword_origin: &CommandId) {
        let providers = &self.search.providers;
        let suggestions = &self.search.suggestions;
        self.search.presentations.retain(|origin, rows| {
            if origin == keyword_origin {
                rows.retain(|id, _| suggestions.iter().any(|item| item.id == *id));
                return !rows.is_empty();
            }
            providers.get(origin).is_some_and(|state| {
                rows.retain(|id, _| state.ids.contains(id));
                !rows.is_empty()
            })
        });
    }

    pub(super) fn search(&mut self) -> Vec<Effect> {
        self.search.refresh_selection = None;
        self.search.selection_held = false;
        let provider_ids = self.provider_ids();
        if provider_ids.is_empty() {
            let was_searching = matches!(self.search.results, Results::Searching { .. });
            self.clear_results();
            return if was_searching {
                vec![Effect::CancelSearch]
            } else {
                Vec::new()
            };
        }
        let query = if self.destination.is_some()
            && !FileQuery::parse(self.search.query.trim())
                .is_ok_and(|parsed| parsed.kind == Some(FileKind::Folder))
        {
            format!("kind:folder {}", self.search.query)
        } else {
            self.search.query.clone()
        };
        self.advance_generation();
        if self
            .search
            .origins
            .iter()
            .all(|origin| !provider_ids.contains(origin))
        {
            self.search.items.clear();
            self.search.origins.clear();
            self.search.selected = 0;
        }
        self.search.results = Results::Searching { replaced: false };
        self.search.active_order.clone_from(&provider_ids);
        self.search.active_pin = self
            .commands
            .pinned()
            .filter(|pin| !self.search.explicit && provider_ids.contains(pin))
            .cloned();
        if let Some(pin) = &self.search.active_pin {
            self.search.active_order.sort_by_key(|id| id != pin);
        }
        self.search.active_limit = self.command().result_limit;
        self.search.providers = self
            .search
            .active_order
            .iter()
            .map(|id| {
                (
                    id.clone(),
                    ProviderState {
                        items: Vec::new(),
                        ids: HashSet::new(),
                        phase: ProviderPhase::Pending,
                        fallback: !self.search.explicit && self.commands.command(id).unwrap().is_fallback(),
                        candidate_limit: self.commands.command(id).unwrap().candidate_limit(),
                        result_limit: self.commands.command(id).unwrap().result_limit,
                        empty_text: None,
                    },
                )
            })
            .collect();
        self.suggest();
        provider_ids
            .into_iter()
            .map(|command| Effect::Search {
                command,
                generation: self.search.generation,
                query: query.clone(),
                folder: self.folder().map(Path::to_path_buf),
                page: self.page().cloned(),
            })
            .collect()
    }

    pub(super) fn advance_generation(&mut self) {
        self.last_generation += 1;
        self.search.generation = self.last_generation;
    }

    pub(super) fn clear_results(&mut self) {
        self.search.selection_held = false;
        self.advance_generation();
        self.search.items.clear();
        self.search.origins.clear();
        self.search.presentations.clear();
        self.search.providers.clear();
        self.search.suggestions.clear();
        self.search.leading = 0;
        self.search.selected = 0;
        self.search.results = Results::Idle;
    }
}
