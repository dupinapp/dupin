use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use dupin_core::config::{Address, AliasTarget, HotkeyTarget};
use dupin_core::session::Results;
use dupin_core::{Action, CommandId, Config, Item};
use rune::{PhysicalInput, Shortcut, ShortcutError, Tx};

use super::{ActionScreen, ActionStage, Ui};
use crate::features::{aliases, apps, files, system};
use crate::prefs::shortcut::{ShortcutState, Step};
use crate::ui::control::Saving;

const PATIENCE: Duration = Duration::from_secs(5);

#[derive(Debug, Default)]
pub(in crate::ui) struct Resolution {
    wanted: HashSet<AliasTarget>,
    paths: HashMap<AliasTarget, Option<PathBuf>>,
    running: HashMap<AliasTarget, Instant>,
}

impl Resolution {
    fn begin(&mut self, wanted: HashSet<AliasTarget>, now: Instant) -> Vec<AliasTarget> {
        self.paths.retain(|target, _| wanted.contains(target));
        let idle: Vec<_> = wanted
            .iter()
            .filter(|target| !self.running.contains_key(target))
            .cloned()
            .collect();
        self.running
            .extend(idle.iter().map(|target| (target.clone(), now)));
        self.wanted = wanted;
        idle
    }

    fn resolved(&mut self, target: AliasTarget, path: Option<PathBuf>) {
        self.running.remove(&target);
        if self.wanted.contains(&target) {
            self.paths.insert(target, path);
        }
    }

    fn settled(&self) -> bool {
        self.running
            .iter()
            .all(|(target, started)| !self.wanted.contains(target) || started.elapsed() >= PATIENCE)
    }

    fn path(&self, target: &AliasTarget) -> Option<&PathBuf> {
        self.paths.get(target)?.as_ref()
    }
}

#[derive(Clone, Debug)]
struct Opens {
    written: PathBuf,
    canonical: PathBuf,
}

#[derive(Clone, Debug)]
pub(super) struct Choice {
    pub(super) title: String,
    address: Address,
    opens: Option<Opens>,
    existing: Option<(String, Address)>,
    seen: Box<Config>,
    locked: bool,
}

#[derive(Clone, Debug)]
pub struct Recording {
    choice: Choice,
    origin: CommandId,
    subject: String,
    state: ShortcutState,
    conflict: Option<String>,
    saving: Option<(u64, Option<Shortcut>)>,
}

impl Recording {
    pub fn title(&self) -> String {
        format!("{} · {}", self.choice.title, self.subject)
    }

    pub fn label(&self) -> String {
        format!("Record Global Shortcut · {}", self.subject)
    }

    pub fn value(&self) -> String {
        let keys = self.state.keycaps().join("");
        if !keys.is_empty() {
            return keys;
        }
        self.choice
            .existing
            .as_ref()
            .map_or_else(|| "Not set".into(), |(chord, _)| crate::hotkey::keycaps(chord))
    }

    pub fn refusal(&self) -> Option<String> {
        let error = self.state.error()?;
        Some(
            self.conflict
                .clone()
                .filter(|_| *error == ShortcutError::Conflict)
                .unwrap_or_else(|| rune_kit::shortcut_error_message(error, self.state.refused())),
        )
    }

    pub fn progress(&self) -> String {
        if self.saving.is_some() {
            return "Saving…".into();
        }
        self.state.keycaps().join("")
    }

    fn refuse(&mut self, chord: Option<Shortcut>, problem: String) {
        self.conflict = Some(problem);
        self.state.finish(chord, Err(ShortcutError::Conflict));
    }
}

impl ActionScreen {
    pub fn recording_title(&self, index: usize) -> Option<&str> {
        if index != self.item.actions.len() {
            return None;
        }
        Some(&self.recording.as_ref()?.title)
    }

    pub fn recording_locked(&self) -> bool {
        self.recording.as_ref().is_some_and(|choice| choice.locked)
    }
}

fn address(origin: &str, item: &Item, package: Option<&str>) -> Option<Address> {
    let primary = item.action(item.primary.as_deref()?)?;
    let name = match primary {
        Action::Keyword(_) if origin == "launcher.keywords" => {
            if let Some(id) = item.id.strip_prefix("command:") {
                aliases::binding_name(id)?.to_owned()
            } else {
                item.id.strip_prefix("web:")?;
                item.id.clone()
            }
        }
        Action::Open(path)
            if matches!(
                origin,
                apps::APPS | files::FILES | files::CONTENTS | files::BROWSE | "launcher.keywords"
            ) =>
        {
            format!("file:{}", path.to_str()?)
        }
        Action::System(_) | Action::App(_)
            if matches!(origin, system::SYSTEM | crate::features::app::APP) =>
        {
            let (name, _) = system::ROWS.iter().find(|(_, action)| action == primary)?;
            format!("{}/{name}", system::BINDING_NAME)
        }
        _ => {
            if !item.item_action(item.primary.as_deref()?)?.catalogue_entry {
                return None;
            }
            let package = package?;
            if package == system::BINDING_NAME || aliases::built_in(package).is_some() {
                return None;
            }
            let row = item.id.strip_prefix(&format!("extension:{package}/"))?;
            format!("{package}/{row}")
        }
    };
    Address::parse(&name).ok()
}

impl Opens {
    fn new(written: PathBuf) -> Self {
        let canonical = written.canonicalize().unwrap_or_else(|_| written.clone());
        Self { written, canonical }
    }
}

fn path_targets(config: &Config) -> HashSet<AliasTarget> {
    let bound = config.bindings.values().filter_map(|target| match target {
        HotkeyTarget::Dupin {
            command: Address::Alias(alias),
            query: None,
        } => Some(alias),
        _ => None,
    });
    bound
        .chain(config.aliases.0.values())
        .filter(|target| matches!(target, AliasTarget::App(_) | AliasTarget::File(_)))
        .cloned()
        .collect()
}

fn resolve_path(target: &AliasTarget) -> Option<PathBuf> {
    let path = match target {
        AliasTarget::App(bundle) => dupin_mac::workspace::application_path(bundle)?,
        AliasTarget::File(path) => aliases::expand(path),
        _ => return None,
    };
    path.canonicalize().ok()
}

fn reaches(target: &AliasTarget, opens: &Opens, paths: &Resolution) -> bool {
    if let AliasTarget::File(path) = target {
        let path = aliases::expand(path);
        if path == opens.written || path == opens.canonical {
            return true;
        }
    }
    paths.path(target) == Some(&opens.canonical)
}

fn aliased(config: &Config, opens: &Opens, paths: &Resolution) -> Option<Address> {
    config
        .aliases
        .0
        .values()
        .find(|target| reaches(target, opens, paths))
        .map(|target| Address::Alias(target.clone()))
}

fn existing(
    config: &Config,
    address: &Address,
    opens: Option<&Opens>,
    paths: &Resolution,
) -> Option<(String, Address)> {
    if let Some(chord) = crate::hotkey::command_binding(config, address) {
        return Some((chord, address.clone()));
    }
    let opens = opens?;
    config.bindings.iter().find_map(|(chord, target)| {
        let HotkeyTarget::Dupin { command, query: None } = target else {
            return None;
        };
        let Address::Alias(alias) = command else {
            return None;
        };
        reaches(alias, opens, paths).then(|| (chord.clone(), command.clone()))
    })
}

impl Choice {
    fn new(
        config: &Config,
        address: Address,
        opens: Option<Opens>,
        paths: &Resolution,
        lock_note: Option<&str>,
    ) -> Self {
        let existing = existing(config, &address, opens.as_ref(), paths);
        let mut title = "Record Global Shortcut".to_owned();
        if let Some((chord, _)) = &existing {
            title.push_str(&format!(" · {}", crate::hotkey::keycaps(chord)));
        }
        if let Some(note) = lock_note {
            title.push_str(&format!(" · {note}"));
        }
        Self {
            title,
            address,
            opens,
            existing,
            seen: Box::new(config.clone()),
            locked: lock_note.is_some(),
        }
    }

    fn edited(&self, base: &Config, next: Option<&Shortcut>, paths: &Resolution) -> Result<Config, String> {
        if self.opens.is_some() && !paths.settled() {
            return Err("Still looking up what your shortcuts open. Try again in a moment.".into());
        }
        let bound = |config: &Config| existing(config, &self.address, self.opens.as_ref(), paths);
        let current = bound(base);
        if bound(&self.seen) != current {
            return Err("The shortcut changed. Reopen the actions list.".into());
        }
        let command = current
            .map(|(_, written)| written)
            .or_else(|| self.opens.as_ref().and_then(|opens| aliased(base, opens, paths)))
            .unwrap_or_else(|| self.address.clone());
        let mut desired = base.clone();
        while let Some((chord, _)) = bound(&desired) {
            desired.bindings.remove(&chord);
        }
        let Some(next) = next else {
            return Ok(desired);
        };
        if "cmd+b".parse::<Shortcut>().ok().as_ref() == Some(next) {
            return Err(format!(
                "{} is assigned to the selection.",
                next.keycaps().join("")
            ));
        }
        if let Some(holder) = crate::hotkey::holder(&desired, next, None) {
            return Err(format!("{} is assigned to {holder}.", next.keycaps().join("")));
        }
        desired
            .bindings
            .insert(next.to_string(), HotkeyTarget::Dupin { command, query: None });
        Ok(desired)
    }
}

impl Ui {
    pub(in crate::ui) fn resolve_shortcut_paths(&mut self, config: &Config) {
        for target in self.shortcut_paths.begin(path_targets(config), Instant::now()) {
            let me = self.me.clone();
            std::thread::spawn(move || {
                let path = resolve_path(&target);
                me.update(move |ui, _| ui.shortcut_paths.resolved(target, path));
            });
        }
    }

    pub(super) fn recording_choice(&self, index: usize, item: &Item) -> Option<Choice> {
        let origin = &self.session.origins()[index];
        let address = address(origin.as_str(), item, self.extensions.id_of(origin))?;
        let opens = item
            .primary
            .as_deref()
            .and_then(|primary| match item.action(primary)? {
                Action::Open(path) => Some(Opens::new(path.clone())),
                _ => None,
            });
        let lock_note = self
            .configuration
            .locked_keys
            .contains("bindings")
            .then(|| crate::prefs::config_lock_note(&self.configuration.files));
        Some(Choice::new(
            &self.configuration.values.borrow(),
            address,
            opens,
            &self.shortcut_paths,
            lock_note,
        ))
    }

    pub fn record_shortcut(&mut self, index: usize, tx: &mut Tx) {
        let Some(screen) = &mut self.action_screen else {
            return;
        };
        if !matches!(screen.stage, ActionStage::List) {
            return;
        }
        let Some(row) =
            (0..self.session.items().len()).find(|row| self.session.result_key(*row) == screen.key)
        else {
            return;
        };
        if index != screen.item.actions.len() {
            return;
        }
        let Some(choice) = screen.recording.clone().filter(|choice| !choice.locked) else {
            return;
        };
        let mut state = ShortcutState::default();
        state.begin();
        screen.select(index);
        let opens_path = choice.opens.is_some();
        let subject = screen.item.display_title().to_owned();
        screen.stage = ActionStage::Record(Recording {
            choice,
            origin: self.session.origins()[row].clone(),
            subject,
            state,
            conflict: None,
            saving: None,
        });
        tx.focus("record-shortcut", true);
        if opens_path {
            let config = self.configuration.values.borrow().clone();
            self.resolve_shortcut_paths(&config);
        }
    }

    pub(in crate::ui) fn record_registered_shortcut(&mut self, shortcut: &Shortcut, tx: &mut Tx) -> bool {
        if !matches!(
            self.action_screen.as_ref().map(|screen| &screen.stage),
            Some(ActionStage::Record(_))
        ) {
            return false;
        }
        self.propose_recording(Some(shortcut), tx);
        true
    }

    pub fn record_input(&mut self, event: &PhysicalInput, tx: &mut Tx) -> bool {
        let Some(screen) = &mut self.action_screen else {
            return false;
        };
        let ActionStage::Record(recording) = &mut screen.stage else {
            return false;
        };
        match recording.state.input(event, false) {
            Step::Pass => return false,
            Step::Consumed if !recording.state.is_recording() => {
                self.recorded_key = recording.state.finishing();
                if screen.is_current(&self.session) {
                    self.action_back(tx);
                } else {
                    self.close_recording(tx);
                }
            }
            Step::Consumed => {}
            Step::Propose(next) => self.propose_recording(next.as_ref(), tx),
        }
        true
    }

    pub(in crate::ui) fn repeats_recorded_key(&mut self, tx: &Tx) -> bool {
        if !tx.key_repeat() {
            self.recorded_key = None;
        }
        self.recorded_key.is_some() && tx.physical_key() == self.recorded_key
    }

    fn propose_recording(&mut self, next: Option<&Shortcut>, tx: &mut Tx) {
        let Some(screen) = &self.action_screen else { return };
        let ActionStage::Record(recording) = &screen.stage else {
            return;
        };
        let choice = recording.choice.clone();
        if self.session.results() == Results::Done
            && !self
                .session
                .origins()
                .iter()
                .zip(self.session.items())
                .any(|(origin, row)| *origin == recording.origin && row.id == screen.item.id)
        {
            let gone = format!(
                "No shortcut was recorded: {} is no longer listed.",
                screen.item.display_title()
            );
            self.close_recording(tx);
            self.show_notice(gone, tx);
            return;
        }
        match self.save_recording(&choice, next) {
            Ok(Some(revision)) => {
                if let Some(recording) = self.recording_mut() {
                    recording.saving = Some((revision, next.cloned()));
                }
            }
            Ok(None) => self.close_recording(tx),
            Err(error) => {
                if let Some(recording) = self.recording_mut() {
                    recording.refuse(next.cloned(), error);
                }
            }
        }
    }

    fn save_recording(&mut self, choice: &Choice, next: Option<&Shortcut>) -> Result<Option<u64>, String> {
        if self.pending_save.is_some() {
            return Err("A settings save is pending.".into());
        }
        let base = self.configuration.values.borrow().clone();
        let desired = choice.edited(&base, next, &self.shortcut_paths)?;
        if desired == base {
            return Ok(None);
        }
        if let Some(problem) = next.and_then(|chord| self.configuration.hotkey.used_elsewhere(chord)) {
            return Err(problem);
        }
        let revision = self.save_config(&base, &desired)?;
        self.pending_save = Some((revision, Saving::Recording));
        Ok(Some(revision))
    }

    pub(in crate::ui) fn recording_saved(&mut self, revision: u64, problem: Option<String>, tx: &mut Tx) {
        let Some(recording) = self.recording_mut() else {
            return;
        };
        let Some((_, chord)) = recording.saving.take_if(|(pending, _)| *pending == revision) else {
            return;
        };
        match problem {
            Some(problem) => recording.refuse(chord, problem),
            None => self.close_recording(tx),
        }
    }

    fn recording_mut(&mut self) -> Option<&mut Recording> {
        match &mut self.action_screen.as_mut()?.stage {
            ActionStage::Record(recording) => Some(recording),
            _ => None,
        }
    }

    fn close_recording(&mut self, tx: &mut Tx) {
        if let Some(ActionScreen {
            stage: ActionStage::Record(recording),
            ..
        }) = self.action_screen.take()
        {
            self.recorded_key = recording.state.finishing();
        }
        tx.focus("query", false);
    }
}

#[cfg(test)]
mod tests {
    use rune::Mods;

    use super::*;

    fn resolved(config: &Config) -> Resolution {
        let mut paths = Resolution::default();
        for target in paths.begin(path_targets(config), Instant::now()) {
            let path = resolve_path(&target);
            paths.resolved(target, path);
        }
        paths
    }

    #[test]
    fn recording_refuses_conflicts_and_stale_shortcut_edits() {
        let paths = &Resolution::default();
        let base = Config::default();
        let chord = "ctrl+alt+t".parse().unwrap();
        let row = Address::parse("system/sleep").unwrap();
        let choice = Choice::new(&base, row.clone(), None, paths, None);
        let saved = choice.edited(&base, Some(&chord), paths).unwrap();
        let lock = Address::parse("system/lock-screen").unwrap();
        let other = Choice::new(&saved, lock, None, paths, None);
        assert!(other.edited(&saved, Some(&chord), paths).is_err());
        assert!(choice.edited(&saved, None, paths).is_err());
        let again = Choice::new(&saved, row, None, paths, None);
        assert_eq!(again.edited(&saved, None, paths).unwrap().bindings, base.bindings);
    }

    #[test]
    fn a_path_row_waits_for_the_paths_and_then_edits_the_binding_it_already_has() {
        let app = AliasTarget::App("com.example.viewer".into());
        let binding = HotkeyTarget::Dupin {
            command: Address::Alias(app.clone()),
            query: None,
        };
        let mut config = Config::default();
        config.bindings.insert("ctrl+alt+t".into(), binding.clone());
        let path = PathBuf::from("/Applications/Viewer.app");
        let row = Address::parse("file:/Applications/Viewer.app").unwrap();
        let next = "ctrl+alt+y".parse::<Shortcut>().unwrap();
        let targets = path_targets(&config);
        let now = Instant::now();
        let mut paths = Resolution::default();
        assert_eq!(paths.begin(targets.clone(), now), std::slice::from_ref(&app));
        let choice = Choice::new(&config, row, Some(Opens::new(path.clone())), &paths, None);
        assert!(choice.edited(&config, Some(&next), &paths).is_err());
        assert!(paths.begin(targets.clone(), now).is_empty());

        paths.resolved(app.clone(), Some(path.clone()));
        let edited = choice.edited(&config, Some(&next), &paths).unwrap().bindings;
        assert_eq!(
            edited.into_iter().collect::<Vec<_>>(),
            [(next.to_string(), binding)]
        );

        let mut hung = Resolution::default();
        hung.begin(targets.clone(), now.checked_sub(PATIENCE).unwrap());
        let without_it = choice.edited(&config, Some(&next), &hung).unwrap();
        assert_eq!(without_it.bindings.len(), 2);
        assert!(hung.begin(targets, now).is_empty());

        paths.begin(HashSet::new(), now);
        paths.resolved(app.clone(), Some(path));
        assert!(paths.path(&app).is_none() && paths.settled());
    }

    #[test]
    fn a_new_chord_clears_a_shown_conflict() {
        let row = Address::parse("system/sleep").unwrap();
        let mut state = ShortcutState::default();
        state.begin();
        let mut recording = Recording {
            choice: Choice::new(&Config::default(), row, None, &Resolution::default(), None),
            origin: CommandId::new(system::SYSTEM).unwrap(),
            subject: "Sleep".into(),
            state,
            conflict: None,
            saving: None,
        };
        recording.refuse(Some("alt+space".parse().unwrap()), "Taken.".into());
        assert_eq!(recording.refusal().as_deref(), Some("Taken."));
        let held = Mods {
            ctrl: true,
            ..Mods::default()
        };
        recording.state.input(&PhysicalInput::Modifiers(held), false);
        assert_eq!(recording.refusal(), None);
    }

    #[test]
    fn a_row_keeps_the_address_its_binding_or_alias_was_written_with() {
        let folder = tempfile::tempdir().unwrap();
        let target = folder.path().join("target");
        std::fs::create_dir(&target).unwrap();
        let link = folder.path().join("link");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let next = "ctrl+alt+y".parse::<Shortcut>().unwrap();
        for (written, opens) in [
            (
                "file:~/dupin-absent".to_owned(),
                aliases::expand("~/dupin-absent"),
            ),
            (format!("file:{}", link.display()), target.clone()),
        ] {
            let command = Address::parse(&written).unwrap();
            let binding = HotkeyTarget::Dupin {
                command: command.clone(),
                query: None,
            };
            let row = Address::parse(&format!("file:{}", opens.display())).unwrap();
            let choose = |base: &Config| {
                let opens = Some(Opens::new(opens.clone()));
                Choice::new(base, row.clone(), opens, &resolved(base), None)
            };
            let recorded = |base: &Config| {
                let edited = choose(base)
                    .edited(base, Some(&next), &resolved(base))
                    .unwrap()
                    .bindings;
                edited.into_iter().collect::<Vec<_>>()
            };
            let written_back = [(next.to_string(), binding.clone())];

            let aliased = Config::parse(&serde_json::json!({ "aliases": { "d": written } }).to_string());
            assert_eq!(recorded(&aliased.unwrap()), written_back);

            let mut bound = Config::default();
            bound.bindings.insert("ctrl+alt+t".into(), binding);
            assert_eq!(recorded(&bound), written_back);

            bound.bindings.insert(
                "ctrl+alt+u".into(),
                HotkeyTarget::Dupin {
                    command: row.clone(),
                    query: None,
                },
            );
            let paths = &resolved(&bound);
            let both = choose(&bound);
            let replaced = both.edited(&bound, Some(&next), paths).unwrap();
            assert_eq!(replaced.bindings.len(), 1);
            assert!(both.edited(&bound, None, paths).unwrap().bindings.is_empty());
        }
    }
}
