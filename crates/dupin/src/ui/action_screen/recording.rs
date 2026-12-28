use dupin_core::config::{Address, HotkeyTarget};
use dupin_core::{Action, Config, Item};
use rune::{PhysicalInput, Shortcut, Tx};

use super::{ActionScreen, ActionStage, Ui};
use crate::features::{aliases, apps, files, system};
use crate::prefs::shortcut::{ShortcutState, Step};

#[derive(Clone, Debug)]
pub(super) struct Choice {
    pub(super) title: String,
    address: Address,
    existing: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Recording {
    choice: Choice,
    state: ShortcutState,
    problem: Option<String>,
}

impl Recording {
    pub fn title(&self) -> String {
        format!("{} · {}", self.choice.title, self.choice.address)
    }

    pub fn prompt(&self) -> String {
        if let Some(problem) = &self.problem {
            return problem.clone();
        }
        if let Some(error) = self.state.error() {
            return rune_kit::shortcut_error_message(error, self.state.refused());
        }
        self.state.keycaps().join("")
    }
}

impl ActionScreen {
    pub fn recording_title(&self, index: usize) -> Option<&str> {
        if index != self.item.actions.len() {
            return None;
        }
        Some(&self.recording.as_ref()?.title)
    }
}

fn address(origin: &str, item: &Item) -> Option<Address> {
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
                apps::APPS | files::FILES | files::CONTENTS | "launcher.keywords"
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
            let package = origin.strip_prefix("extension.")?;
            if package == system::BINDING_NAME || aliases::built_in(package).is_some() {
                return None;
            }
            let row = item.id.strip_prefix(&format!("extension:{package}/"))?;
            format!("{package}/{row}")
        }
    };
    Address::parse(&name).ok()
}

impl Choice {
    fn new(config: &Config, address: Address) -> Self {
        let existing = crate::hotkey::command_binding(config, &address);
        let mut title = "Record Global Shortcut".to_owned();
        if let Some(chord) = &existing {
            title.push_str(&format!(" · {}", crate::hotkey::keycaps(chord)));
        }
        Self {
            title,
            address,
            existing,
        }
    }

    fn edited(&self, base: &Config, next: Option<&Shortcut>) -> Result<Config, String> {
        if crate::hotkey::command_binding(base, &self.address) != self.existing {
            return Err("The shortcut changed. Reopen the actions list.".into());
        }
        let mut desired = base.clone();
        let target = HotkeyTarget::Dupin {
            command: self.address.clone(),
            query: None,
        };
        if let Some(existing) = &self.existing {
            desired.bindings.remove(existing);
        }
        if let Some(next) = next {
            if let Some(holder) = crate::hotkey::holder(&desired, next, None) {
                return Err(format!("{} is assigned to {holder}.", next.keycaps().join("")));
            }
            desired.bindings.insert(next.to_string(), target);
        }
        Ok(desired)
    }
}

impl Ui {
    pub(super) fn recording_choice(&self, index: usize, item: &Item) -> Option<Choice> {
        let address = address(self.session.origins()[index].as_str(), item)?;
        Some(Choice::new(&self.configuration.values.borrow(), address))
    }

    pub fn record_shortcut(&mut self, index: usize, tx: &mut Tx) {
        let Some(screen) = &mut self.action_screen else {
            return;
        };
        if !matches!(screen.stage, ActionStage::List) || !screen.is_current(&self.session) {
            return;
        }
        if index != screen.item.actions.len() {
            return;
        }
        let Some(choice) = screen.recording.clone() else {
            return;
        };
        let mut state = ShortcutState::default();
        state.begin();
        screen.select(index);
        screen.stage = ActionStage::Record(Recording {
            choice,
            state,
            problem: None,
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
            Step::Consumed if !recording.state.is_recording() => self.action_back(tx),
            Step::Consumed => {
                if recording.state.error().is_some() {
                    recording.problem = None;
                }
            }
            Step::Propose(next) => self.propose_recording(next.as_ref(), tx),
        }
        true
    }

    fn propose_recording(&mut self, next: Option<&Shortcut>, tx: &mut Tx) {
        let Some(screen) = &self.action_screen else { return };
        let ActionStage::Record(recording) = &screen.stage else {
            return;
        };
        let choice = recording.choice.clone();
        if !screen.is_current(&self.session) {
            self.action_screen = None;
            return;
        }
        match self.save_recording(&choice, next) {
            Ok(()) => {
                self.action_screen = None;
                tx.focus("query", false);
            }
            Err(error) => {
                if let Some(ActionScreen {
                    stage: ActionStage::Record(recording),
                    ..
                }) = &mut self.action_screen
                {
                    recording.problem = Some(error);
                }
            }
        }
    }

    fn save_recording(&self, choice: &Choice, next: Option<&Shortcut>) -> Result<(), String> {
        if self.control_save.is_some() {
            return Err("A settings save is pending.".into());
        }
        let base = self.configuration.values.borrow();
        let desired = choice.edited(&base, next)?;
        if desired == *base {
            return Ok(());
        }
        crate::settings::check_locked(&base, &desired, &self.configuration.locked_keys)?;
        if let Some(problem) = next.and_then(|chord| self.configuration.hotkey.used_elsewhere(chord)) {
            return Err(problem);
        }
        self.configuration.files.save(&base, &desired)?;
        Ok(())
    }
}

#[test]
fn recording_refuses_conflicts_and_stale_shortcut_edits() {
    let base = Config::default();
    let chord = "ctrl+alt+t".parse().unwrap();
    let row = Address::parse("system/sleep").unwrap();
    let choice = Choice::new(&base, row.clone());
    let saved = choice.edited(&base, Some(&chord)).unwrap();
    let other = Choice::new(&saved, Address::parse("system/lock-screen").unwrap());
    assert!(other.edited(&saved, Some(&chord)).is_err());
    assert!(choice.edited(&saved, None).is_err());
    assert_eq!(
        Choice::new(&saved, row).edited(&saved, None).unwrap().bindings,
        base.bindings
    );
}
