use std::path::{Path, PathBuf};

use dupin_core::config::{Address, AliasTarget, HotkeyTarget};
use dupin_core::session::Results;
use dupin_core::{Action, CommandId, Config, Item};
use rune::{PhysicalInput, Shortcut, ShortcutError, Tx};

use super::{ActionScreen, ActionStage, Ui};
use crate::features::{aliases, apps, files, system};
use crate::prefs::shortcut::{ShortcutState, Step};
use crate::ui::control::Saving;

#[derive(Clone, Debug)]
pub(super) struct Choice {
    pub(super) title: String,
    address: Address,
    opens: Option<PathBuf>,
    existing: Option<(String, Address)>,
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
        let written = self
            .choice
            .existing
            .as_ref()
            .map_or(&self.choice.address, |(_, written)| written);
        format!("{} · {written}", self.choice.title)
    }

    pub fn label(&self) -> String {
        format!("Global shortcut for {}", self.subject)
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

fn same_file(left: &Path, right: &Path) -> bool {
    let canonical = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_owned());
    left == right || canonical(left) == canonical(right)
}

fn resolves(target: &AliasTarget, opens: &Path) -> bool {
    let path = match target {
        AliasTarget::App(bundle) => dupin_mac::workspace::application_path(bundle),
        AliasTarget::File(path) => Some(aliases::expand(path)),
        _ => None,
    };
    path.is_some_and(|path| same_file(&path, opens))
}

fn aliased(config: &Config, opens: &Path) -> Option<Address> {
    config
        .aliases
        .0
        .values()
        .find(|target| resolves(target, opens))
        .map(|target| Address::Alias(target.clone()))
}

fn existing(config: &Config, address: &Address, opens: Option<&Path>) -> Option<(String, Address)> {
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
        resolves(alias, opens).then(|| (chord.clone(), command.clone()))
    })
}

impl Choice {
    fn new(config: &Config, address: Address, opens: Option<PathBuf>, lock_note: Option<&str>) -> Self {
        let existing = existing(config, &address, opens.as_deref());
        let address = opens
            .as_deref()
            .filter(|_| existing.is_none())
            .and_then(|path| aliased(config, path))
            .unwrap_or(address);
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
            locked: lock_note.is_some(),
        }
    }

    fn edited(&self, base: &Config, next: Option<&Shortcut>) -> Result<Config, String> {
        if existing(base, &self.address, self.opens.as_deref()) != self.existing {
            return Err("The shortcut changed. Reopen the actions list.".into());
        }
        let mut desired = base.clone();
        let mut command = self.address.clone();
        if let Some((chord, written)) = &self.existing {
            desired.bindings.remove(chord);
            command = written.clone();
        }
        let Some(next) = next else {
            while let Some((chord, _)) = existing(&desired, &self.address, self.opens.as_deref()) {
                desired.bindings.remove(&chord);
            }
            return Ok(desired);
        };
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
    pub(super) fn recording_choice(&self, index: usize, item: &Item) -> Option<Choice> {
        let origin = &self.session.origins()[index];
        let address = address(origin.as_str(), item, self.extensions.id_of(origin))?;
        let opens = item
            .primary
            .as_deref()
            .and_then(|primary| match item.action(primary)? {
                Action::Open(path) => Some(path.clone()),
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
        let desired = choice.edited(&base, next)?;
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

    #[test]
    fn recording_refuses_conflicts_and_stale_shortcut_edits() {
        let base = Config::default();
        let chord = "ctrl+alt+t".parse().unwrap();
        let row = Address::parse("system/sleep").unwrap();
        let choice = Choice::new(&base, row.clone(), None, None);
        let saved = choice.edited(&base, Some(&chord)).unwrap();
        let other = Choice::new(&saved, Address::parse("system/lock-screen").unwrap(), None, None);
        assert!(other.edited(&saved, Some(&chord)).is_err());
        assert!(choice.edited(&saved, None).is_err());
        assert_eq!(
            Choice::new(&saved, row, None, None)
                .edited(&saved, None)
                .unwrap()
                .bindings,
            base.bindings
        );
    }

    #[test]
    fn a_new_chord_clears_a_shown_conflict() {
        let row = Address::parse("system/sleep").unwrap();
        let mut state = ShortcutState::default();
        state.begin();
        let mut recording = Recording {
            choice: Choice::new(&Config::default(), row, None, None),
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
            let recorded = |base: &Config| {
                let choice = Choice::new(base, row.clone(), Some(opens.clone()), None);
                let edited = choice.edited(base, Some(&next)).unwrap().bindings;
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
            let choice = Choice::new(&bound, row.clone(), Some(opens.clone()), None);
            assert!(choice.edited(&bound, None).unwrap().bindings.is_empty());
        }
    }
}
