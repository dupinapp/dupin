use dupin_core::{Backdrop, Config, DisplaySelection};
use rune::Tx;

use super::Ui;
use super::control::Saving;

impl Ui {
    pub fn apply_config(&mut self, config: &Config, tx: &mut Tx) {
        self.collection.clear();
        self.resolve_shortcut_paths(config);
        if self.theme.panel_width != config.theme.panel_width {
            tx.resize_window_instant((config.theme.panel_width as f32, crate::app::HEADER_HEIGHT));
        }
        self.theme = config.theme.clone();
        let pins_changed = self
            .apps_provider
            .set_pinned(config.pinned_apps.iter().map(std::path::PathBuf::from).collect())
            | (self.pins_shown != config.show_recent)
            | self.session.set_history_exclusions(&config.history_excluded_apps);
        self.pins_shown = config.show_recent;
        let previous_limit = self.session.command().result_limit;
        let mut registration =
            crate::commands::configured(config).expect("built-in command registration is valid");
        let recomposed = self.composition.apply(&config.advanced);
        if recomposed.kinds {
            self.extensions.forget_catalogues();
        }
        let feature_changed = crate::features::reload(self, config, &mut registration) || recomposed.any();
        crate::hotkey::mark_shortcuts(config, &mut registration.registry);
        let sources = registration.registry.ids();
        self.prefs
            .update(move |prefs, _| prefs.snapshots.set_sources(sources));
        let effects = self
            .session
            .set_commands(registration.registry)
            .expect("built-in command registration is valid");
        self.registration_notice = registration.notice;
        let bound = (
            config.bindings.clone(),
            self.session.command_ids(),
            self.extensions.settled(),
            config.system_automation,
            self.bound_web_searches(config),
        );
        if self.bound_against.as_ref() != Some(&bound) {
            self.bound_against = Some(bound);
            self.refresh_hotkeys_unless_saving();
        }
        if !effects.is_empty() {
            self.apply(effects, tx);
        } else if feature_changed || pins_changed || self.session.command().result_limit != previous_limit {
            self.discard_action_screen();
            let effects = self.session.refresh();
            self.apply(effects, tx);
        }
        self.configured_position = config.position;
        self.rows = config.rows;
        self.display = config.display;
        if self.display != DisplaySelection::Active {
            self.display_notice = None;
        }
        if self.shown {
            self.place_panel(tx);
        } else {
            self.fit_list();
        }
        self.input_source = config.input_source.clone();
        self.updater.set_enabled(config.auto_update);
        if let Some(telemetry) = crate::telemetry::get() {
            telemetry.set_enabled(config.telemetry);
        }
        self.sync.apply(&config.sync);
        if self.backdrop_pick != config.backdrop {
            self.backdrop = backdrop_source(&config.backdrop);
            self.backdrop_pick = config.backdrop.clone();
        }
    }

    pub fn reload_config(&mut self, update: crate::settings::Update, tx: &mut Tx) {
        if update.revision != self.configuration.files.revision() {
            return self.superseded_save(update, tx);
        }
        if let Some(locked_keys) = update.locked_keys {
            self.configuration.locked_keys = locked_keys;
        }
        let previous = self.configuration.values.borrow().clone();
        let readable = update.result.is_ok();
        let (snapshot, read_problem) = reconcile_snapshot(
            update.result,
            &self.acknowledged_config,
            update.save_problem.as_deref(),
        );
        let accepted = snapshot.and_then(|config| {
            self.apply_hotkeys(&config, &previous).map_err(|error| {
                format!("{error} Check the configuration files. Keeping the previous configuration.")
            })?;
            Ok(config)
        });
        let problem = match accepted {
            Ok(config) => {
                self.acknowledged_config = config.clone();
                if *self.configuration.values.borrow() != config {
                    *self.configuration.values.borrow_mut() = config.clone();
                    self.apply_config(&config, tx);
                    crate::trace::config_applied(config.position);
                }
                None
            }
            Err(error) => {
                if self.pending_save.is_some() {
                    self.configuration.hotkey.discard_reservations();
                    self.refresh_hotkeys();
                }
                Some(error)
            }
        };
        let save_error = pending_problem(
            problem.clone(),
            update.save_problem.as_deref(),
            self.save_written,
            readable,
        );
        let problems: Vec<_> = [
            problem,
            read_problem,
            update.unknown_fields,
            update.save_problem,
            update.watch_problem,
            update.save_notice,
        ]
        .into_iter()
        .flatten()
        .collect();
        let problem = (!problems.is_empty()).then(|| problems.join("; "));
        if self.config_problem != problem
            && let Some(problem) = &problem
        {
            crate::log::warn(problem);
        }
        self.config_problem = problem.clone();
        self.finish_save(update.revision, save_error, tx);
        let config = self.configuration.values.borrow().clone();
        let locked_keys = self.configuration.locked_keys.clone();
        self.prefs.update(move |prefs, _| {
            prefs.reflect_config(update.revision, config, locked_keys, problem);
        });
    }

    fn superseded_save(&mut self, update: crate::settings::Update, tx: &mut Tx) {
        let ours = self
            .pending_save
            .as_ref()
            .is_some_and(|(pending, _)| *pending <= update.revision);
        if !ours || self.save_written {
            return;
        }
        match overtaken_problem(update.save_problem, update.result) {
            Some(problem) => {
                self.configuration.hotkey.discard_reservations();
                self.finish_save(update.revision, Some(problem), tx);
            }
            None => self.save_written = true,
        }
    }

    fn finish_save(&mut self, revision: u64, problem: Option<String>, tx: &mut Tx) {
        let Some((pending, saving)) = self.pending_save.take_if(|(pending, _)| *pending <= revision) else {
            return;
        };
        self.save_written = false;
        match saving {
            Saving::Control(call) => call.finish(match problem {
                Some(error) => Err(error),
                None => serde_json::to_value(&*self.configuration.values.borrow())
                    .map_err(|_| "could not encode settings".into()),
            }),
            Saving::Recording => self.recording_saved(pending, problem, tx),
        }
    }
}

pub(super) fn backdrop_source(pick: &Backdrop) -> crate::shader::Source {
    let source = crate::shader::Source::new(pick);
    if let Some(problem) = source.problem() {
        crate::log::warn(problem);
    }
    source
}

fn overtaken_problem(save_problem: Option<String>, result: Result<Config, String>) -> Option<String> {
    save_problem.or_else(|| result.err())
}

fn pending_problem(
    problem: Option<String>,
    later_save_problem: Option<&str>,
    written: bool,
    readable: bool,
) -> Option<String> {
    problem.or_else(|| {
        later_save_problem
            .filter(|_| !(written && readable))
            .map(str::to_owned)
    })
}

fn reconcile_snapshot(
    snapshot: Result<Config, String>,
    acknowledged: &Config,
    save_problem: Option<&str>,
) -> (Result<Config, String>, Option<String>) {
    match snapshot {
        Err(error) if save_problem.is_some() => {
            let unreported = (save_problem != Some(error.as_str())).then_some(error);
            (Ok(acknowledged.clone()), unreported)
        }
        snapshot => (snapshot, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dupin_core::{Effect, History, Session};

    #[test]
    fn cosmetic_configuration_retains_query_selection_history_and_pending_search() {
        let base = Config::default();
        let mut session = Session::new(
            History::default(),
            crate::commands::configured(&base).unwrap().registry,
        )
        .unwrap();
        let effects = session.set_query("example");
        let (origin, generation) = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::Search {
                    command, generation, ..
                } => Some((command.clone(), *generation)),
                _ => None,
            })
            .unwrap();
        let before = (
            session.query().to_owned(),
            session.selected(),
            session.history().clone(),
        );
        let mut themed = base;
        themed.theme.row_height = 100;
        themed.theme.light.accent = Some("#123456".into());
        session
            .set_commands(crate::commands::configured(&themed).unwrap().registry)
            .unwrap();
        assert_eq!(
            (
                session.query().to_owned(),
                session.selected(),
                session.history().clone()
            ),
            before
        );
        assert!(session.pending(&origin, generation));
        let invalid = Config::parse(r#"{ "theme": { "panel_width": "wide" } }"#).map_err(|e| e.to_string());
        let (retained, problem) = reconcile_snapshot(invalid, &themed, Some("write failed"));
        assert_eq!(retained.unwrap(), themed);
        assert!(problem.is_some());
    }

    #[test]
    fn a_save_overtaken_by_another_is_answered_with_what_became_of_it() {
        let unreadable = Some("unreadable".to_owned());
        assert_eq!(
            overtaken_problem(None, Err("unreadable".into())),
            unreadable,
            "its file could not be read back"
        );
        assert_eq!(
            overtaken_problem(None, Ok(Config::default())),
            None,
            "it was written"
        );

        let later = Some("unreadable");
        assert_eq!(pending_problem(None, later, true, true), None);
        assert_eq!(
            pending_problem(None, later, true, false),
            unreadable,
            "the old configuration is restored, so what was written is unbound"
        );
        assert_eq!(pending_problem(None, later, false, true), unreadable);
    }

    #[test]
    fn a_failed_save_and_invalid_snapshot_restore_acknowledged_values() {
        let acknowledged = Config::default();
        let invalid = || Err("invalid JSON".to_owned());
        let (restored, problem) = reconcile_snapshot(invalid(), &acknowledged, Some("write failed"));
        assert_eq!(restored, Ok(acknowledged.clone()));
        assert_eq!(problem.as_deref(), Some("invalid JSON"));
        assert_eq!(
            reconcile_snapshot(invalid(), &acknowledged, Some("invalid JSON")),
            (Ok(acknowledged.clone()), None)
        );
        let disk = Config {
            file_limit: 30,
            ..acknowledged.clone()
        };
        assert_eq!(
            reconcile_snapshot(Ok(disk.clone()), &acknowledged, Some("write failed")),
            (Ok(disk), None)
        );
        assert!(reconcile_snapshot(invalid(), &acknowledged, None).0.is_err());
    }
}
