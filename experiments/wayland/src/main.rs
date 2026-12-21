#[cfg(target_os = "linux")]
mod panel;

use std::path::PathBuf;

use dupin_core::catalogue::{Catalogue, Change, Entry, Limits, Matching};
use dupin_core::kind::Kinds;
use dupin_core::{
    Action, CommandId, CommandRegistry, CommandSpec, Delivery, Effect, History, Intent, QueryEligibility,
    QueryPresentation, Session,
};

const ROWS: usize = 8;
const PLACEHOLDER: &str = "Search applications";

struct Search {
    session: Session,
    apps: Catalogue,
}

impl Search {
    fn new(apps: impl IntoIterator<Item = (PathBuf, String)>) -> Self {
        let kinds = Kinds::native(Vec::new());
        let mut entries: Vec<_> = apps
            .into_iter()
            .map(|(id, name)| Entry {
                item: kinds.app(id, name, Vec::new()),
                aliases: Vec::new(),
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
        entries.sort_by(|a, b| a.item.display_title().cmp(b.item.display_title()));
        let limits = Limits {
            rows: entries.len(),
            bytes: usize::MAX,
        };
        let mut apps = Catalogue::new(Matching::Fuzzy);
        apps.apply(Change::Reset(entries), limits)
            .expect("unique desktop IDs");

        let id = CommandId::new("apps.search").unwrap();
        let mut commands = CommandRegistry::new(id.clone(), None);
        let presentation = QueryPresentation {
            placeholder: PLACEHOLDER.into(),
            chip: None,
            empty_hint: None,
            no_results_hint: None,
            show_searching: false,
            backdrop: 0.0,
        };
        commands
            .register(
                CommandSpec::new(id.clone(), ROWS, presentation)
                    .with_query_eligibility(QueryEligibility::Any),
            )
            .unwrap();
        let mut session = Session::new(History::default(), commands).unwrap();
        let effects = session.enter_command(&id, "").unwrap();
        let mut search = Self { session, apps };
        search.deliver(effects);
        search
    }

    fn edit(&mut self, text: &str) {
        let effects = self.session.set_query(text);
        self.deliver(effects);
    }

    fn deliver(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            if let Effect::Search {
                command,
                generation,
                query,
                ..
            } = effect
            {
                let limit = self.session.provider_spec(&command).unwrap().candidate_limit();
                for batch in self.apps.search(&query, limit, 0) {
                    self.session
                        .deliver_from(command.clone(), Delivery::Presented { generation, batch });
                }
                self.session.deliver_from(command, Delivery::Done { generation });
            }
        }
    }

    fn open(&mut self) -> Option<PathBuf> {
        self.session
            .intent(Intent::Open)?
            .into_iter()
            .find_map(|effect| match effect {
                Effect::Run(Action::Open(id)) => Some(id),
                _ => None,
            })
    }
}

fn smoke() {
    let mut search = Search::new([
        ("calendar.desktop".into(), "Calendar".into()),
        ("calc.desktop".into(), "Calculator".into()),
        ("notes.desktop".into(), "日本語メモ".into()),
    ]);
    assert_eq!(search.session.items().len(), 3);
    search.edit("no such app");
    assert_eq!(search.open(), None);
    search.edit("cal");
    assert_eq!(search.session.items().len(), 2);
    search.session.intent(Intent::Down);
    assert_eq!(search.session.selected(), 1);
    search.session.intent(Intent::Up);
    assert_eq!(search.session.selected(), 0);
    search.edit("日本");
    assert_eq!(search.open(), Some("notes.desktop".into()));
    println!("Search, selection and open passed");
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--smoke" => smoke(),
        #[cfg(target_os = "linux")]
        [] => panel::run(),
        #[cfg(target_os = "linux")]
        [flag, query] if flag == "--search" => panel::print_matches(query),
        _ => {
            eprintln!("Usage: dupin-wayland [--smoke | --search QUERY] (panel and --search require Linux)");
            std::process::exit(2);
        }
    }
}
