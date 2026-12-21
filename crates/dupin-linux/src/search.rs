use std::path::PathBuf;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use dupin_core::catalogue::{Catalogue, Change, Entry, Limits, Matching};
use dupin_core::session::Results;
use dupin_core::{
    Action, CommandId, CommandRegistry, CommandSpec, Delivery, Effect, History, Intent, Item, ItemAction,
    Payload, QueryEligibility, QueryPresentation, Searcher, Session, View,
};
use dupin_plugin_protocol::web_search::{MAX_TEMPLATE_BYTES, percent_encode};

use crate::files::Files;

const APPS: &str = "apps.search";
const FILES: &str = "files.browse";
const PICK: &str = "picker.choose";
const HELP: &str = "dupin.help";
const WEB: &str = "web.all";
const SITES: [(&str, &str, &str); 4] = [
    ("g", "Google", "https://www.google.com/search?q="),
    ("gh", "GitHub", "https://github.com/search?q="),
    ("maps", "Apple Maps", "https://maps.apple.com/?q="),
    ("yt", "YouTube", "https://www.youtube.com/results?search_query="),
];

pub fn row(id: String, title: String, verb: &str, action: Action) -> Item {
    Item {
        id,
        view: View::Text {
            title,
            subtitle: String::new(),
        },
        payload: Payload::default(),
        record_usage: false,
        icon: None,
        matched: Vec::new(),
        completion: None,
        score: None,
        primary: Some("default".into()),
        alternate: None,
        actions: vec![ItemAction::new("default", verb, action)],
    }
}

fn links(command: &str, query: &str) -> Vec<Item> {
    if command == HELP {
        let query = query.to_lowercase();
        return [
            ("Using Dupin", "https://dupin.app/docs/"),
            (
                "Settings and config.jsonc",
                "https://dupin.app/docs/configuration/",
            ),
            ("Extensions", "https://dupin.app/docs/features/extensions/"),
            ("Report a problem", "https://github.com/dupinapp/dupin/issues/new"),
            ("Source code", "https://github.com/dupinapp/dupin"),
            ("Website", "https://dupin.app"),
        ]
        .into_iter()
        .filter(|(title, _)| {
            let title = title.to_lowercase();
            query.split_whitespace().all(|word| title.contains(word))
        })
        .map(|(title, url)| {
            row(
                url.into(),
                title.into(),
                "Open in Browser",
                Action::OpenUrl(url.into()),
            )
        })
        .collect();
    }
    let query = query.trim();
    let encoded = percent_encode(query);
    SITES
        .iter()
        .filter_map(|&(alias, name, prefix)| {
            if command != WEB && command.strip_prefix("web.") != Some(alias) {
                return None;
            }
            if prefix.len() + encoded.len() > MAX_TEMPLATE_BYTES || (alias == "maps" && query.is_empty()) {
                return None;
            }
            let title = if query.is_empty() {
                format!("Search {name}")
            } else {
                format!("Search {name} for {query}")
            };
            Some(row(
                alias.into(),
                title,
                "Open in Browser",
                Action::OpenUrl(format!("{prefix}{encoded}")),
            ))
        })
        .collect()
}

fn command(id: &str, title: &str, limit: usize) -> CommandSpec {
    let presentation = QueryPresentation {
        placeholder: title.into(),
        chip: None,
        empty_hint: None,
        no_results_hint: None,
        show_searching: false,
        backdrop: 0.0,
    };
    CommandSpec::new(CommandId::new(id).unwrap(), limit, presentation)
        .with_query_eligibility(QueryEligibility::Any)
}

fn launcher() -> CommandRegistry {
    let files = CommandId::new(FILES).unwrap();
    let mut commands = CommandRegistry::new(CommandId::new(APPS).unwrap(), Some(files.clone()));
    commands
        .register(command(APPS, "Search applications or type ?", 8))
        .unwrap();
    commands.register(command(FILES, "Files", 200)).unwrap();
    commands.add_keyword(&files, "file").unwrap();
    commands
        .set_browser(files, |path| path.is_dir().then(|| path.to_path_buf()))
        .unwrap();
    for (id, keyword, title) in [(WEB, "web", "Web Search"), (HELP, "help", "Dupin Help")] {
        commands.register(command(id, title, 8)).unwrap();
        commands
            .add_keyword(&CommandId::new(id).unwrap(), keyword)
            .unwrap();
    }
    for (alias, name, _) in SITES {
        let id = format!("web.{alias}");
        commands
            .register(command(&id, &format!("Search {name}"), 8))
            .unwrap();
        commands.add_keyword(&CommandId::new(id).unwrap(), alias).unwrap();
    }
    commands
}

struct Worker {
    searcher: Searcher,
    results: mpsc::Receiver<Delivery>,
}

impl Worker {
    fn start() -> Self {
        let (sender, results) = mpsc::channel();
        let searcher = Searcher::spawn("files", Arc::new(Files), move |result| {
            let _ = sender.send(result);
        });
        Self { searcher, results }
    }
}

pub struct Search {
    pub session: Session,
    catalogue: Catalogue,
    files: Option<Worker>,
    pub action: Option<usize>,
}

impl Search {
    pub fn apps(apps: impl IntoIterator<Item = (PathBuf, String)>) -> Result<Self, String> {
        let mut items: Vec<_> = apps
            .into_iter()
            .map(|(id, title)| row(id.display().to_string(), title, "Open", Action::Open(id)))
            .collect();
        items.sort_by(|a, b| a.display_title().cmp(b.display_title()).then(a.id.cmp(&b.id)));
        Self::new(launcher(), items)
    }

    pub fn picker(input: &str) -> Result<Self, String> {
        let mut commands = CommandRegistry::new(CommandId::new(PICK).unwrap(), None);
        commands.register(command(PICK, "Pick a value", 200)).unwrap();
        let mut items = Vec::new();
        for (index, line) in input.lines().enumerate() {
            if index >= 10_000 || line.contains('\0') || line.len() > 16_384 {
                return Err("pick expects up to 10000 lines of at most 16 KiB without NUL".into());
            }
            if !line.trim().is_empty() {
                items.push(row(
                    index.to_string(),
                    line.into(),
                    "Choose",
                    Action::Copy(line.into()),
                ));
            }
        }
        if items.is_empty() {
            return Err("pick requires at least one nonblank value".into());
        }
        Self::new(commands, items)
    }

    fn new(commands: CommandRegistry, items: Vec<Item>) -> Result<Self, String> {
        let limits = Limits {
            rows: items.len(),
            bytes: usize::MAX,
        };
        let entries = items
            .into_iter()
            .map(|item| Entry {
                aliases: item
                    .id
                    .strip_suffix(".desktop")
                    .map(String::from)
                    .into_iter()
                    .collect(),
                item,
                keywords: Vec::new(),
                section: None,
                detail: None,
                web_search: None,
                match_text: None,
                time: None,
                file: None,
                file_actions: Vec::new(),
                accessories: Vec::new(),
            })
            .collect();
        let mut catalogue = Catalogue::new(Matching::Fuzzy);
        catalogue
            .apply(Change::Reset(entries), limits)
            .map_err(|e| e.to_string())?;
        let session = Session::new(History::default(), commands).unwrap();
        let mut search = Self {
            session,
            catalogue,
            files: None,
            action: None,
        };
        let effects = search.session.reset();
        search.deliver(effects);
        Ok(search)
    }

    pub fn edit(&mut self, text: &str) {
        self.action = None;
        let effects =
            if text == " " && self.session.command_id().as_str() == APPS && self.session.query().is_empty() {
                self.session.intent(Intent::Space).unwrap_or_default()
            } else {
                self.session.set_query(text)
            };
        self.deliver(effects);
    }

    pub fn intent(&mut self, intent: Intent) {
        if self.busy() && !matches!(intent, Intent::Backspace) {
            return;
        }
        if intent == Intent::Actions {
            self.action = if self.action.is_none() && self.session.selected_item().is_some() {
                Some(0)
            } else {
                None
            };
            return;
        }
        if let Some(index) = self.action
            && let Some(item) = self.session.selected_item()
        {
            let n = item.actions.len();
            self.action = match intent {
                Intent::Up => Some((index + n - 1) % n),
                Intent::Down => Some((index + 1) % n),
                _ => None,
            };
            return;
        }
        if intent == Intent::Up
            && self.session.query().is_empty()
            && self.session.selected() == 0
            && let Some(last) = self.session.items().len().checked_sub(1)
        {
            self.session.select_key(&self.session.result_key(last));
            return;
        }
        if let Some(effects) = self.session.intent(intent) {
            self.deliver(effects);
        }
    }

    pub fn activate(&mut self, alternate: bool) -> Option<Action> {
        if self.busy() {
            return None;
        }
        let item = self.session.selected_item()?;
        let id = if alternate {
            item.alternate.as_deref()?
        } else if let Some(index) = self.action {
            &item.actions.get(index)?.id
        } else {
            item.primary.as_deref()?
        };
        match item.action(id)? {
            Action::Browse(_) | Action::Keyword(_) => {
                self.action = None;
                self.intent(Intent::Complete);
                None
            }
            action => Some(action.clone()),
        }
    }

    fn deliver(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            let Effect::Search {
                command,
                generation,
                query,
                folder,
                ..
            } = effect
            else {
                continue;
            };
            if command.as_str() != FILES
                && let Some(worker) = &self.files
            {
                worker.searcher.cancel();
            }
            let limit = self.session.command().result_limit;
            match command.as_str() {
                FILES => {
                    let worker = self.files.get_or_insert_with(Worker::start);
                    worker.searcher.search(generation, query, folder, None, limit);
                    continue;
                }
                APPS | PICK => {
                    for batch in self.catalogue.search(&query, limit, 0) {
                        self.session
                            .deliver_from(command.clone(), Delivery::Presented { generation, batch });
                    }
                }
                site => {
                    let items = links(site, &query);
                    self.session
                        .deliver_from(command.clone(), Delivery::Batch { generation, items });
                }
            }
            self.session.deliver_from(command, Delivery::Done { generation });
        }
    }

    pub fn wait(&mut self) -> Result<(), String> {
        while self.busy() {
            match self.receive(Duration::from_secs(5)) {
                Ok(()) | Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(error) => return Err(error.to_string()),
            }
        }
        if let Some((_, error)) = self.session.failures().next() {
            return Err(error.into());
        }
        Ok(())
    }

    pub fn busy(&self) -> bool {
        matches!(self.session.results(), Results::Searching { .. })
    }

    pub fn receive(&mut self, timeout: Duration) -> Result<(), mpsc::RecvTimeoutError> {
        if let Some(worker) = &self.files {
            let delivery = worker.results.recv_timeout(timeout)?;
            self.session
                .deliver_from(CommandId::new(FILES).unwrap(), delivery);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_path_components_stay_in_the_folder_filter() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        for filter in ["missing/child", "Cargo.toml/child"] {
            let mut search = Search::apps([]).unwrap();
            search.edit(&format!("{}/{filter}", root.display()));
            search.wait().unwrap();
            assert_eq!(search.session.folder(), Some(root.as_path()));
            assert_eq!(search.session.query(), filter);
        }
    }

    #[test]
    fn browsing_ignores_stale_rows_and_restores_the_parent() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let mut search = Search::apps([]).unwrap();
        search.edit(&format!("{}/src", root.display()));
        search.wait().unwrap();
        assert_eq!(search.activate(false), Some(Action::Open(root.join("src"))));
        search.intent(Intent::Actions);
        search.intent(Intent::Down);
        assert_eq!(search.activate(false), None);
        assert_eq!(search.session.folder(), Some(root.join("src").as_path()));
        search.edit("main.rs");
        assert_eq!(search.activate(false), None);
        search.wait().unwrap();
        assert_eq!(
            search.activate(false),
            Some(Action::Open(root.join("src/main.rs")))
        );
        assert_eq!(search.activate(true), Some(Action::Open(root.join("src"))));
        search.edit("");
        search.intent(Intent::Backspace);
        search.wait().unwrap();
        assert_eq!(search.session.query(), "src");
        assert_eq!(search.activate(false), Some(Action::Open(root.join("src"))));
    }

    #[test]
    fn a_failed_launch_can_retry_the_same_row_or_move_on() {
        let mut search = Search::apps([
            ("first.desktop".into(), "One".into()),
            ("second.desktop".into(), "Two".into()),
        ])
        .unwrap();
        search.intent(Intent::Up);
        let action = search.activate(false);
        assert_eq!(action, Some(Action::Open("second.desktop".into())));
        assert_eq!(search.activate(false), action);
        search.intent(Intent::Down);
        assert_eq!(search.activate(false), Some(Action::Open("first.desktop".into())));
        search.edit("second");
        assert_eq!(search.activate(false), action);
        search.edit("no matches");
        search.intent(Intent::Actions);
        assert!(search.action.is_none());
        assert_eq!(search.activate(false), None);
    }

    #[test]
    fn picker_values_are_literal_even_when_they_look_like_commands() {
        let mut search = Search::picker("/tmp/file\n?\ngh rust\n  gh rust  \n").unwrap();
        for line in ["/tmp/file", "?", "gh rust"] {
            search.edit(line);
            assert_eq!(search.activate(false), Some(Action::Copy(line.into())));
        }
        search.intent(Intent::Down);
        assert_eq!(search.activate(false), Some(Action::Copy("  gh rust  ".into())));
        assert!(Search::picker("bad\0line").is_err());
        assert!(Search::picker("\n").is_err());
    }
}
