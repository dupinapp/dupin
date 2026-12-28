use std::sync::Arc;

use dupin_core::{CommandError, CommandSpec, Config, QueryEligibility};
use dupin_mac::RecentProvider;

use super::{Feature, Source};
use crate::commands::{Configure, Providers, id, presentation};

pub(crate) const RECENT: &str = "recent.items";

pub(crate) const FOLDERS: &str = "recent.folders";

const KEYWORD: &str = "folders";

pub(super) const FEATURE: Feature = Feature {
    configure,
    start,
    sources: &[
        Source {
            name: "recent",
            command: RECENT,
            matcher: None,
            rows: None,
        },
        Source {
            name: "recent.folders",
            command: FOLDERS,
            matcher: None,
            rows: None,
        },
    ],
    ..Feature::EMPTY
};

fn configure(config: &Config, commands: &mut Configure) -> Result<(), CommandError> {
    if config.show_recent {
        let command = id(RECENT);
        commands.registry.register(
            CommandSpec::new(
                command.clone(),
                10,
                presentation("Recent items", None, None, None, false, 0.0),
            )
            .with_query_eligibility(QueryEligibility::EmptyOnly),
        )?;
        commands.defaults.push(command);
        let folders = id(FOLDERS);
        commands.registry.register(
            CommandSpec::new(
                folders.clone(),
                10,
                presentation(
                    "Recent folders",
                    Some("Recent folders"),
                    Some("Filter recent folders"),
                    Some("No recent folders"),
                    true,
                    1.0,
                ),
            )
            .with_query_eligibility(QueryEligibility::Any)
            .with_icon(dupin_core::Icon::Symbol("folder".into())),
        )?;
        let assigned = config.aliases.0.contains_key(KEYWORD)
            || config
                .web_searches
                .as_ref()
                .is_some_and(|searches| searches.contains_key(KEYWORD));
        if assigned {
            commands.keyword_taken(KEYWORD, "Recent folders");
        } else {
            commands.default_keyword(&folders, KEYWORD, "Recent folders")?;
        }
    }
    Ok(())
}

fn start(providers: &mut Providers) {
    let recent = RecentProvider::new(
        providers.apps.clone(),
        providers.registration.session.recent_history(),
        providers.kinds.clone(),
    );
    providers.add_source("recent", Arc::new(recent));
    providers.add_source(
        "recent.folders",
        Arc::new(dupin_mac::RecentFolders {
            history: providers.registration.session.recent_history(),
            kinds: providers.kinds.clone(),
        }),
    );
}
