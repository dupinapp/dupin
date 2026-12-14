use std::collections::HashMap;
use std::fmt;
use std::sync::Mutex;

use dupin_core::Config;
use dupin_core::config::{Address, HotkeyTarget};
use dupin_mac::system_hotkey;
use rune::{AppHandle, DoublePress, Shortcut, ShortcutError, ShortcutId, ShortcutModifier, Tx};

use crate::{scripts::catalog::Catalog, ui::Ui};

pub struct Binding<R: Registrar = AppHandle<Ui>> {
    registrar: R,
    state: Mutex<State<R::Id>>,
}

pub trait Registrar {
    type Id: Copy;

    fn register(&self, trigger: &Trigger) -> Result<Self::Id, ShortcutError>;
    fn unregister(&self, id: Self::Id) -> Result<(), ShortcutError>;
    fn owner(&self, shortcut: &Shortcut) -> Option<String>;
    fn notice(&self, message: String);
}

pub trait Hotkeys {
    fn launch_problem(&self, kind: LauncherShortcut, current: Option<&Trigger>) -> Option<LaunchProblem>;
    fn refresh_launch_conflict(&self, kind: LauncherShortcut) -> bool;
    fn replace(&self, kind: LauncherShortcut, next: Option<&Shortcut>) -> Result<(), ShortcutError>;
    fn recorder_conflict(
        &self,
        kind: LauncherShortcut,
        shortcut: &Shortcut,
        config: &Config,
    ) -> Option<String>;
    fn used_elsewhere(&self, shortcut: &Shortcut) -> Option<String>;
}

impl Registrar for AppHandle<Ui> {
    type Id = ShortcutId;

    fn register(&self, trigger: &Trigger) -> Result<ShortcutId, ShortcutError> {
        let fired = trigger.clone();
        let activate = move |ui: &mut Ui, tx: &mut Tx| ui.activate_hotkey(&fired, tx);
        match trigger {
            Trigger::Chord(shortcut) => self.register_shortcut(shortcut.clone(), activate),
            Trigger::DoublePress(double) => self.register_double_press(*double, activate),
        }
    }

    fn unregister(&self, id: ShortcutId) -> Result<(), ShortcutError> {
        self.unregister_shortcut(id)
    }

    fn owner(&self, shortcut: &Shortcut) -> Option<String> {
        self.shortcut_owner(shortcut)
    }

    fn notice(&self, message: String) {
        self.update(move |ui, tx| ui.show_notice(message, tx));
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Trigger {
    Chord(Shortcut),
    DoublePress(DoublePress),
}

impl Trigger {
    pub fn chord(&self) -> Option<&Shortcut> {
        match self {
            Self::Chord(shortcut) => Some(shortcut),
            Self::DoublePress(_) => None,
        }
    }

    pub fn keycaps(&self) -> Vec<String> {
        use ShortcutModifier::*;
        let double = match self {
            Self::Chord(shortcut) => return shortcut.keycaps(),
            Self::DoublePress(double) => double,
        };
        let (side, key) = match double.modifier() {
            Ctrl => ("", "⌃"),
            LeftCtrl => ("Left ", "⌃"),
            RightCtrl => ("Right ", "⌃"),
            Alt => ("", "⌥"),
            LeftAlt => ("Left ", "⌥"),
            RightAlt => ("Right ", "⌥"),
            Shift => ("", "⇧"),
            LeftShift => ("Left ", "⇧"),
            RightShift => ("Right ", "⇧"),
            Super => ("", "⌘"),
            LeftSuper => ("Left ", "⌘"),
            RightSuper => ("Right ", "⌘"),
        };
        vec![format!("{side}{key}"), key.to_owned()]
    }

    fn overlaps(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Chord(a), Self::Chord(b)) => a == b,
            (Self::DoublePress(a), Self::DoublePress(b)) => a.modifier().conflicts_with(b.modifier()),
            _ => false,
        }
    }
}

impl fmt::Display for Trigger {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Chord(shortcut) => write!(f, "{shortcut}"),
            Self::DoublePress(double) => write!(f, "{double}"),
        }
    }
}

#[derive(Clone)]
pub enum Target {
    Launcher(LauncherShortcut),
    Configured(HotkeyTarget),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LauncherShortcut {
    Panel,
    Selection,
}

impl LauncherShortcut {
    pub const ALL: [Self; 2] = [Self::Panel, Self::Selection];

    pub fn accelerator(self, config: &Config) -> &str {
        match self {
            Self::Panel => &config.hotkey,
            Self::Selection => &config.selection_hotkey,
        }
    }

    pub fn set(self, config: &mut Config, shortcut: Option<&Shortcut>) {
        let field = match self {
            Self::Panel => &mut config.hotkey,
            Self::Selection => &mut config.selection_hotkey,
        };
        *field = shortcut.map(ToString::to_string).unwrap_or_default();
    }

    fn name(self) -> &'static str {
        match self {
            Self::Panel => "panel",
            Self::Selection => "selection",
        }
    }
}

struct State<Id> {
    ids: HashMap<Trigger, Id>,
    targets: HashMap<Trigger, Target>,
    launch_failures: [Option<LaunchFailure>; 2],
}

impl<Id> Default for State<Id> {
    fn default() -> Self {
        Self {
            ids: HashMap::new(),
            targets: HashMap::new(),
            launch_failures: Default::default(),
        }
    }
}

impl<Id> State<Id> {
    fn forget_lost(&mut self, error: &ShortcutError) {
        let State {
            ids,
            targets,
            launch_failures,
        } = self;
        targets.retain(|trigger, target| {
            if ids.contains_key(trigger) {
                return true;
            }
            if let Target::Launcher(kind) = target {
                launch_failures[*kind as usize] = Some(LaunchFailure {
                    trigger: Some(trigger.clone()),
                    problem: LaunchProblem::Registration(error.clone()),
                });
            }
            false
        });
    }
}

struct LaunchFailure {
    trigger: Option<Trigger>,
    problem: LaunchProblem,
}

#[derive(Clone)]
pub enum LaunchProblem {
    Occupied(String),
    Registration(ShortcutError),
    AssignedToPanel,
    SharesKeyWithPanel,
}

impl LaunchProblem {
    fn reason(&self) -> String {
        match self {
            Self::Occupied(owner) => format!("{owner} already uses it"),
            Self::Registration(ShortcutError::Conflict) => "another app already uses it".into(),
            Self::Registration(error) => error.to_string(),
            Self::AssignedToPanel => "already assigned to the panel".into(),
            Self::SharesKeyWithPanel => "the panel hotkey uses the same modifier".into(),
        }
    }
}

impl<R: Registrar> Binding<R> {
    pub fn new(registrar: R) -> Self {
        Binding {
            registrar,
            state: Mutex::default(),
        }
    }

    pub fn register_at_launch(&self, config: &Config, announce: bool) {
        let problems: Vec<_> = LauncherShortcut::ALL
            .into_iter()
            .filter_map(|kind| {
                let accelerator = kind.accelerator(config);
                let failure = self.register_launcher(kind, accelerator).err()?;
                let reason = failure.problem.reason();
                self.state
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .launch_failures[kind as usize] = Some(failure);
                Some(format!(
                    "Couldn't register the {} hotkey ({}): {reason}.",
                    kind.name(),
                    keycaps(accelerator)
                ))
            })
            .collect();
        if !problems.is_empty() {
            let message = format!(
                "{} Free the shortcut in the app that holds it, or pick another in Settings (⌘,).",
                problems.join(" ")
            );
            crate::log::warn(&message);
            if announce {
                notify(&message);
                self.registrar.notice(message);
            }
        }
    }

    fn register_launcher(&self, kind: LauncherShortcut, accelerator: &str) -> Result<(), LaunchFailure> {
        let Some(trigger) = parse_trigger(accelerator).map_err(|error| LaunchFailure {
            trigger: None,
            problem: LaunchProblem::Registration(error),
        })?
        else {
            return Ok(());
        };
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(held) = state.ids.keys().find(|held| held.overlaps(&trigger)) {
            let problem = if *held == trigger {
                LaunchProblem::AssignedToPanel
            } else {
                LaunchProblem::SharesKeyWithPanel
            };
            return Err(LaunchFailure {
                trigger: Some(trigger),
                problem,
            });
        }
        let unreported_owner = self.owner(&trigger);
        let problem = match self.registrar.register(&trigger) {
            Ok(id) => {
                state.ids.insert(trigger.clone(), id);
                state.targets.insert(trigger.clone(), Target::Launcher(kind));
                crate::trace::registered(accelerator);
                let Some(owner) = unreported_owner else {
                    return Ok(());
                };
                LaunchProblem::Occupied(owner)
            }
            Err(ShortcutError::Conflict) => unreported_owner.or_else(|| self.owner(&trigger)).map_or(
                LaunchProblem::Registration(ShortcutError::Conflict),
                LaunchProblem::Occupied,
            ),
            Err(error) => LaunchProblem::Registration(error),
        };
        Err(LaunchFailure {
            trigger: Some(trigger),
            problem,
        })
    }

    pub fn apply_config(
        &self,
        config: &Config,
        previous: &Config,
        scripts: Option<&Catalog>,
        commands: Commands,
    ) -> Result<Option<String>, String> {
        self.configure(config, previous, (scripts, commands), Change::Apply)
    }

    pub fn reserve_for_save(
        &self,
        config: &Config,
        previous: &Config,
        scripts: Option<&Catalog>,
        commands: Commands,
    ) -> Result<(), String> {
        self.configure(config, previous, (scripts, commands), Change::ReserveForSave)
            .map(|_| ())
    }

    pub fn discard_reservations(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let targets = state.targets.clone();
        if let Err((trigger, error)) = self.update_registrations(&mut state, &targets) {
            crate::log::warn(&format!(
                "Couldn't discard the hotkey reservations ({trigger}: {error})."
            ));
            state.forget_lost(&error);
        }
    }

    fn configure(
        &self,
        config: &Config,
        previous: &Config,
        (scripts, commands): (Option<&Catalog>, Commands),
        change: Change,
    ) -> Result<Option<String>, String> {
        let mut targets = configured_targets(config)?;
        let mut problems = filter_unavailable(&mut targets, scripts, commands);
        let previous_bindings = binding_targets(previous);
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let mut keep_unavailable = [false; 2];
        let mut retrying = Vec::new();
        for kind in LauncherShortcut::ALL {
            let index = kind as usize;
            if state.launch_failures[index].is_none() {
                continue;
            }
            let next = parse_trigger(kind.accelerator(config)).ok().flatten();
            if next != parse_trigger(kind.accelerator(previous)).ok().flatten() {
                continue;
            }
            let Some(trigger) = next else { continue };
            keep_unavailable[index] = true;
            if !state.ids.contains_key(&trigger) {
                retrying.push((index, trigger));
            }
        }
        if change == Change::ReserveForSave {
            let kept: Vec<_> = state
                .targets
                .iter()
                .filter(|(held, _)| !targets.keys().any(|next| next != *held && next.overlaps(held)))
                .map(|(held, target)| (held.clone(), target.clone()))
                .collect();
            targets.extend(kept);
        }
        let register = |trigger: &Trigger| self.claim(trigger);
        let unregister = |id| self.registrar.unregister(id);
        let skip = |trigger: &Trigger, error: &ShortcutError| {
            if retrying.iter().any(|(_, retried)| retried == trigger) {
                return true;
            }
            if *error != ShortcutError::Conflict || !unchanged_binding(trigger, &targets, &previous_bindings)
            {
                return false;
            }
            problems.push(format!(
                "Couldn't register the {} binding: {}.",
                trigger.keycaps().join(""),
                self.why(trigger, error),
            ));
            true
        };
        let State {
            ids, targets: active, ..
        } = &mut *state;
        if let Err((trigger, error)) = sync_transaction(ids, active, &targets, register, unregister, skip) {
            state.forget_lost(&error);
            return Err(format!(
                "Couldn't apply {}: {}.",
                trigger.keycaps().join(""),
                self.why(&trigger, &error)
            ));
        }
        if change == Change::Apply {
            for (index, trigger) in &retrying {
                if state.ids.contains_key(trigger) {
                    keep_unavailable[*index] = false;
                }
            }
            targets.retain(|trigger, _| state.ids.contains_key(trigger));
            state.targets = targets;
            for (failure, keep) in state.launch_failures.iter_mut().zip(keep_unavailable) {
                if !keep {
                    *failure = None;
                }
            }
        }
        problems.sort_unstable();
        Ok((!problems.is_empty()).then(|| problems.join(" ")))
    }

    pub fn target(&self, trigger: &Trigger) -> Option<Target> {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .targets
            .get(trigger)
            .cloned()
    }

    fn update_registrations(
        &self,
        state: &mut State<R::Id>,
        targets: &HashMap<Trigger, Target>,
    ) -> Result<(), (Trigger, ShortcutError)> {
        let register = |trigger: &Trigger| self.claim(trigger);
        let unregister = |id| self.registrar.unregister(id);
        update_registrations(&mut state.ids, &state.targets, targets, register, unregister)
    }

    fn claim(&self, trigger: &Trigger) -> Result<R::Id, ShortcutError> {
        if self.owner(trigger).is_some() {
            return Err(ShortcutError::Conflict);
        }
        self.registrar.register(trigger)
    }

    fn owner(&self, trigger: &Trigger) -> Option<String> {
        trigger
            .chord()
            .and_then(|shortcut| self.registrar.owner(shortcut))
    }

    fn why(&self, trigger: &Trigger, error: &ShortcutError) -> String {
        match (error, self.owner(trigger), trigger) {
            (ShortcutError::Conflict, Some(owner), _) => format!("{owner} already uses it"),
            (ShortcutError::Conflict, None, Trigger::DoublePress(_)) => {
                "another of Dupin's shortcuts already uses that key".to_owned()
            }
            (ShortcutError::Conflict, None, Trigger::Chord(_)) => "another app already uses it".to_owned(),
            (e, _, _) => e.to_string(),
        }
    }
}

impl<R: Registrar> Hotkeys for Binding<R> {
    fn launch_problem(&self, kind: LauncherShortcut, current: Option<&Trigger>) -> Option<LaunchProblem> {
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let failure = state.launch_failures[kind as usize].as_ref()?;
        (failure.trigger.as_ref() == current).then(|| failure.problem.clone())
    }

    fn refresh_launch_conflict(&self, kind: LauncherShortcut) -> bool {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let installed = state.targets.iter().find_map(|(trigger, target)| {
            matches!(target, Target::Launcher(found) if *found == kind).then(|| trigger.clone())
        });
        refresh_system_conflict(
            &mut state.launch_failures[kind as usize],
            installed.as_ref(),
            system_hotkey::owner,
        )
    }

    fn replace(&self, kind: LauncherShortcut, next: Option<&Shortcut>) -> Result<(), ShortcutError> {
        let next = next.cloned().map(Trigger::Chord);
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let targets = replacement_targets(&state, kind, next.as_ref(), |shortcut| {
            system_hotkey::owner(shortcut).is_some()
        })?;
        if let Err((_, error)) = self.update_registrations(&mut state, &targets) {
            state.forget_lost(&error);
            return Err(error);
        }
        state.targets = targets;
        state.launch_failures[kind as usize] = None;
        Ok(())
    }

    fn recorder_conflict(
        &self,
        kind: LauncherShortcut,
        shortcut: &Shortcut,
        config: &Config,
    ) -> Option<String> {
        if let Some(key) = crate::list_keys::holding(config, shortcut) {
            return Some(format!(
                "{} is assigned to the {}.",
                shortcut.keycaps().join(""),
                key.name()
            ));
        }
        let trigger = Trigger::Chord(shortcut.clone());
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if matches!(state.targets.get(&trigger), Some(Target::Configured(_)))
            || binding_targets(config).contains_key(shortcut)
        {
            return Some(format!(
                "{} is assigned to a binding in config.jsonc.",
                shortcut.keycaps().join("")
            ));
        }
        if let Some(Target::Launcher(other)) = state.targets.get(&trigger) {
            let keys = shortcut.keycaps().join("");
            return Some(if *other == kind {
                let owner = system_hotkey::owner(shortcut)?;
                format!("{keys} is used by {owner}.")
            } else {
                format!("{keys} is assigned to the {} shortcut.", other.name())
            });
        }
        self.registrar
            .owner(shortcut)
            .map(|owner| format!("{} is used by {owner}.", shortcut.keycaps().join("")))
    }

    fn used_elsewhere(&self, shortcut: &Shortcut) -> Option<String> {
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.ids.contains_key(&Trigger::Chord(shortcut.clone())) {
            return None;
        }
        drop(state);
        self.registrar
            .owner(shortcut)
            .map(|owner| format!("{} is used by {owner}.", shortcut.keycaps().join("")))
    }
}

fn refresh_system_conflict(
    failure: &mut Option<LaunchFailure>,
    installed: Option<&Trigger>,
    owner_at: impl FnOnce(&Shortcut) -> Option<&'static str>,
) -> bool {
    let Some(LaunchFailure {
        trigger: Some(Trigger::Chord(shortcut)),
        problem: LaunchProblem::Occupied(owner),
    }) = failure
    else {
        return false;
    };
    if installed.and_then(Trigger::chord) != Some(&*shortcut) {
        return false;
    }
    if let Some(current_owner) = owner_at(shortcut) {
        *owner = current_owner.to_owned();
        false
    } else {
        *failure = None;
        true
    }
}

fn replacement_targets<Id>(
    state: &State<Id>,
    kind: LauncherShortcut,
    next: Option<&Trigger>,
    system_owns: impl FnOnce(&Shortcut) -> bool,
) -> Result<HashMap<Trigger, Target>, ShortcutError> {
    let matches_kind = |target: &Target| matches!(target, Target::Launcher(found) if *found == kind);
    if state.launch_failures[kind as usize].is_some()
        && let Some(trigger) = next
        && state.targets.get(trigger).is_some_and(matches_kind)
        && trigger.chord().is_some_and(system_owns)
    {
        return Err(ShortcutError::Conflict);
    }
    let mut targets = state.targets.clone();
    targets.retain(|_, target| !matches_kind(target));
    if let Some(next) = next {
        if targets.keys().any(|held| held.overlaps(next)) {
            return Err(ShortcutError::Conflict);
        }
        targets.insert(next.clone(), Target::Launcher(kind));
    }
    Ok(targets)
}

pub fn binding_targets(config: &Config) -> HashMap<Shortcut, &HotkeyTarget> {
    config
        .bindings
        .iter()
        .filter_map(|(accelerator, target)| Some((accelerator.parse().ok()?, target)))
        .collect()
}

pub fn mark_shortcuts(config: &Config, registry: &mut dupin_core::CommandRegistry) {
    let registered = registry.ids();
    for (accelerator, target) in &config.bindings {
        let HotkeyTarget::Dupin { command, query: None } = target else {
            continue;
        };
        let Some(command) = command.command() else {
            continue;
        };
        let (Ok(shortcut), Ok(command)) = (
            accelerator.parse::<Shortcut>(),
            crate::features::aliases::command(command, &registered),
        ) else {
            continue;
        };
        _ = registry.set_shortcut(&command, shortcut.keycaps().join(""));
    }
}

pub fn holder(config: &Config, shortcut: &Shortcut, except: Option<&str>) -> Option<String> {
    if let Some(kind) = LauncherShortcut::ALL.into_iter().find(|kind| {
        parse_trigger(kind.accelerator(config))
            .ok()
            .flatten()
            .as_ref()
            .and_then(Trigger::chord)
            == Some(shortcut)
    }) {
        return Some(format!("the {} shortcut", kind.name()));
    }
    if let Some(key) = crate::list_keys::holding(config, shortcut) {
        return Some(format!("the {}", key.name()));
    }
    let (_, target) = config.bindings.iter().find(|(accelerator, _)| {
        Some(accelerator.as_str()) != except
            && accelerator.parse::<Shortcut>().ok().as_ref() == Some(shortcut)
    })?;
    Some(match target {
        HotkeyTarget::App { bundle_id, .. } => format!("the binding for {bundle_id}"),
        HotkeyTarget::Command { .. } => "a command binding".to_owned(),
        HotkeyTarget::Script { script, .. } => format!("the binding for {script}"),
        HotkeyTarget::Dupin { command, .. } => format!("the binding for {command}"),
    })
}

fn unchanged_binding(
    trigger: &Trigger,
    targets: &HashMap<Trigger, Target>,
    previous: &HashMap<Shortcut, &HotkeyTarget>,
) -> bool {
    let Some(shortcut) = trigger.chord() else {
        return false;
    };
    matches!(targets.get(trigger), Some(Target::Configured(target)) if previous.get(shortcut) == Some(&target))
}

fn configured_targets(config: &Config) -> Result<HashMap<Trigger, Target>, String> {
    let mut targets = HashMap::new();
    for kind in LauncherShortcut::ALL {
        let accelerator = kind.accelerator(config);
        if let Some(trigger) =
            parse_trigger(accelerator).map_err(|_| format!("The {} shortcut is invalid.", kind.name()))?
        {
            insert_target(&mut targets, trigger, Target::Launcher(kind))?;
        }
    }
    for (accelerator, target) in &config.bindings {
        let shortcut = accelerator
            .parse::<Shortcut>()
            .map_err(|_| "A shortcut in bindings is invalid.")?;
        let problem = match target {
            HotkeyTarget::App { bundle_id, .. }
                if bundle_id.is_empty() || bundle_id.contains(char::is_whitespace) =>
            {
                Some("an app bundle identifier")
            }
            HotkeyTarget::Command { command } if command.trim().is_empty() => Some("a shell command"),
            HotkeyTarget::Dupin {
                command,
                query: Some(_),
            } if !command.takes_query() => Some("a command or a web search to type its query into"),
            HotkeyTarget::App { .. }
            | HotkeyTarget::Command { .. }
            | HotkeyTarget::Script { .. }
            | HotkeyTarget::Dupin { .. } => None,
        };
        if let Some(required) = problem {
            return Err(format!("{} needs {required}.", shortcut.keycaps().join("")));
        }
        insert_target(
            &mut targets,
            Trigger::Chord(shortcut),
            Target::Configured(target.clone()),
        )?;
    }
    Ok(targets)
}

fn insert_target(
    targets: &mut HashMap<Trigger, Target>,
    trigger: Trigger,
    target: Target,
) -> Result<(), String> {
    let keys = trigger.keycaps().join("");
    match targets.keys().find(|held| held.overlaps(&trigger)) {
        Some(held) if *held == trigger => Err(format!("{keys} is assigned more than once.")),
        Some(held) => Err(format!("{} and {keys} share a key.", held.keycaps().join(""))),
        None => {
            targets.insert(trigger, target);
            Ok(())
        }
    }
}

pub type Commands<'a> = &'a dyn Fn(&Address) -> Result<(), Option<String>>;

fn filter_unavailable(
    targets: &mut HashMap<Trigger, Target>,
    scripts: Option<&Catalog>,
    commands: Commands,
) -> Vec<String> {
    let mut problems = Vec::new();
    targets.retain(|trigger, target| {
        let problem = match target {
            Target::Configured(HotkeyTarget::Script { script, args }) => {
                let Some(scripts) = scripts else {
                    return false;
                };
                match scripts.bound_script(script, args) {
                    Ok(_) => return true,
                    Err(problem) => format!(
                        "Couldn't register the {} binding for {script:?}. {problem}.",
                        trigger.keycaps().join("")
                    ),
                }
            }
            Target::Configured(HotkeyTarget::Dupin { command, .. }) => match commands(command) {
                Ok(()) => return true,
                Err(None) => return false,
                Err(Some(problem)) => format!(
                    "Couldn't register the {} binding: it {problem}.",
                    trigger.keycaps().join("")
                ),
            },
            _ => return true,
        };
        problems.push(problem);
        false
    });
    problems
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Change {
    Apply,
    ReserveForSave,
}

fn sync<Id: Copy>(
    ids: &mut HashMap<Trigger, Id>,
    targets: &HashMap<Trigger, Target>,
    register: impl Fn(&Trigger) -> Result<Id, ShortcutError>,
    unregister: impl Fn(Id) -> Result<(), ShortcutError>,
    skip: impl FnMut(&Trigger, &ShortcutError) -> bool,
) -> Result<(), (Trigger, ShortcutError)> {
    acquire(ids, targets, register, &unregister, skip)?;
    release(ids, |held| !targets.contains_key(held), unregister)
}

fn acquire<Id: Copy>(
    ids: &mut HashMap<Trigger, Id>,
    targets: &HashMap<Trigger, Target>,
    register: impl Fn(&Trigger) -> Result<Id, ShortcutError>,
    unregister: impl Fn(Id) -> Result<(), ShortcutError>,
    mut skip: impl FnMut(&Trigger, &ShortcutError) -> bool,
) -> Result<(), (Trigger, ShortcutError)> {
    for trigger in targets.keys() {
        if ids.contains_key(trigger) {
            continue;
        }
        release(
            ids,
            |held| !targets.contains_key(held) && held.overlaps(trigger),
            &unregister,
        )
        .map_err(|(_, error)| (trigger.clone(), error))?;
        match register(trigger) {
            Ok(id) => {
                ids.insert(trigger.clone(), id);
            }
            Err(error) if skip(trigger, &error) => {}
            Err(error) => return Err((trigger.clone(), error)),
        }
    }
    Ok(())
}

fn release<Id: Copy>(
    ids: &mut HashMap<Trigger, Id>,
    released: impl Fn(&Trigger) -> bool,
    unregister: impl Fn(Id) -> Result<(), ShortcutError>,
) -> Result<(), (Trigger, ShortcutError)> {
    let removed: Vec<_> = ids.keys().filter(|held| released(held)).cloned().collect();
    for trigger in removed {
        unregister(ids[&trigger]).map_err(|error| (trigger.clone(), error))?;
        ids.remove(&trigger);
    }
    Ok(())
}

fn update_registrations<Id: Copy>(
    ids: &mut HashMap<Trigger, Id>,
    previous: &HashMap<Trigger, Target>,
    targets: &HashMap<Trigger, Target>,
    register: impl Fn(&Trigger) -> Result<Id, ShortcutError>,
    unregister: impl Fn(Id) -> Result<(), ShortcutError>,
) -> Result<(), (Trigger, ShortcutError)> {
    sync_transaction(ids, previous, targets, register, unregister, |_, _| false)
}

fn sync_transaction<Id: Copy>(
    ids: &mut HashMap<Trigger, Id>,
    previous: &HashMap<Trigger, Target>,
    targets: &HashMap<Trigger, Target>,
    register: impl Fn(&Trigger) -> Result<Id, ShortcutError>,
    unregister: impl Fn(Id) -> Result<(), ShortcutError>,
    skip: impl FnMut(&Trigger, &ShortcutError) -> bool,
) -> Result<(), (Trigger, ShortcutError)> {
    let Err(error) = sync(ids, targets, &register, &unregister, skip) else {
        return Ok(());
    };
    let restore = sync(ids, previous, register, unregister, |trigger, error| {
        crate::log::warn(&format!("Couldn't restore the {trigger} shortcut: {error}."));
        true
    });
    if let Err((trigger, error)) = restore {
        crate::log::warn(&format!("Couldn't release the {trigger} shortcut: {error}."));
    }
    Err(error)
}

pub fn parse(accelerator: &str) -> Result<Option<Shortcut>, ShortcutError> {
    if accelerator.trim().is_empty() {
        Ok(None)
    } else {
        accelerator.parse().map(Some)
    }
}

pub fn parse_trigger(accelerator: &str) -> Result<Option<Trigger>, ShortcutError> {
    let accelerator = accelerator.trim();
    let tapped = accelerator
        .get(.."double-".len())
        .filter(|prefix| prefix.eq_ignore_ascii_case("double-"))
        .and_then(|_| accelerator["double-".len()..].parse::<ShortcutModifier>().ok());
    match tapped {
        Some(modifier) => Ok(Some(Trigger::DoublePress(DoublePress::new(modifier)))),
        None => parse(accelerator).map(|chord| chord.map(Trigger::Chord)),
    }
}

fn notify(message: &str) {
    if rune_notify::available() {
        rune_notify::post(
            &rune_notify::Notification::new("hotkey", "Dupin hotkey unavailable").body(message),
        );
    }
}

pub fn keycaps(accelerator: &str) -> String {
    if let Ok(Some(double @ Trigger::DoublePress(_))) = parse_trigger(accelerator) {
        return double.keycaps().join("");
    }
    let mut out = String::new();
    for part in accelerator.split('+').map(str::trim) {
        out.push_str(match part.to_ascii_lowercase().as_str() {
            "cmd" | "command" | "super" | "mod" => "⌘",
            "alt" | "option" | "opt" => "⌥",
            "ctrl" | "control" => "⌃",
            "shift" => "⇧",
            "space" => "Space",
            _ => {
                out.push_str(&part.to_uppercase());
                continue;
            }
        });
    }
    out
}

#[cfg(test)]
type Refusal = Box<dyn Fn(&Trigger) -> Option<ShortcutError> + Send + Sync>;

#[cfg(test)]
#[derive(Clone)]
pub(crate) struct Fake {
    refusal: std::sync::Arc<Mutex<Refusal>>,
    held: std::sync::Arc<Mutex<HashMap<u32, Trigger>>>,
    next: std::sync::Arc<std::sync::atomic::AtomicU32>,
    notices: std::sync::Arc<Mutex<Vec<String>>>,
}

#[cfg(test)]
impl Fake {
    pub(crate) fn refusing(
        refusal: impl Fn(&Trigger) -> Option<ShortcutError> + Send + Sync + 'static,
    ) -> Self {
        Fake {
            refusal: std::sync::Arc::new(Mutex::new(Box::new(refusal))),
            held: Default::default(),
            next: Default::default(),
            notices: Default::default(),
        }
    }

    pub(crate) fn refuse(&self, refusal: impl Fn(&Trigger) -> Option<ShortcutError> + Send + Sync + 'static) {
        *self.refusal.lock().unwrap() = Box::new(refusal);
    }

    pub(crate) fn held(&self) -> std::collections::HashSet<Trigger> {
        self.held.lock().unwrap().values().cloned().collect()
    }

    fn notices(&self) -> Vec<String> {
        self.notices.lock().unwrap().clone()
    }
}

#[cfg(test)]
impl Registrar for Fake {
    type Id = u32;

    fn register(&self, trigger: &Trigger) -> Result<u32, ShortcutError> {
        let mut held = self.held.lock().unwrap();
        if let Some(error) = (self.refusal.lock().unwrap())(trigger) {
            return Err(error);
        }
        if held.values().any(|other| other.overlaps(trigger)) {
            return Err(ShortcutError::Conflict);
        }
        let id = self.next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        held.insert(id, trigger.clone());
        Ok(id)
    }

    fn unregister(&self, id: u32) -> Result<(), ShortcutError> {
        self.held
            .lock()
            .unwrap()
            .remove(&id)
            .map(drop)
            .ok_or(ShortcutError::UnknownId)
    }

    fn owner(&self, _: &Shortcut) -> Option<String> {
        None
    }

    fn notice(&self, message: String) {
        self.notices.lock().unwrap().push(message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::collections::HashSet;

    fn chord(accelerator: &str) -> Trigger {
        Trigger::Chord(accelerator.parse().unwrap())
    }

    fn trigger(accelerator: &str) -> Trigger {
        parse_trigger(accelerator).unwrap().unwrap()
    }

    fn with_hotkey(config: &Config, hotkey: &str) -> Config {
        Config {
            hotkey: hotkey.into(),
            ..config.clone()
        }
    }

    #[test]
    fn releasing_a_system_reservation_clears_the_warning_for_an_installed_chord() {
        let shortcut = chord("cmd+space");
        let mut failure = Some(LaunchFailure {
            trigger: Some(shortcut.clone()),
            problem: LaunchProblem::Occupied("Spotlight".into()),
        });

        assert!(!refresh_system_conflict(&mut failure, None, |_| panic!(
            "no registration"
        )));
        assert!(!refresh_system_conflict(
            &mut failure,
            Some(&shortcut),
            |installed| {
                assert_eq!(Some(installed), shortcut.chord());
                Some("macOS")
            }
        ));
        assert!(
            matches!(&failure, Some(LaunchFailure { problem: LaunchProblem::Occupied(owner), .. }) if owner == "macOS")
        );
        assert!(refresh_system_conflict(&mut failure, Some(&shortcut), |_| None));
        assert!(failure.is_none());
    }

    #[test]
    fn a_modifier_tapped_twice_is_a_launcher_trigger_but_not_a_chord() {
        for (accelerator, modifier, keys) in [
            ("double-ctrl", ShortcutModifier::Ctrl, "⌃⌃"),
            (" double-right_alt ", ShortcutModifier::RightAlt, "Right ⌥⌥"),
            ("double-cmd", ShortcutModifier::Super, "⌘⌘"),
            ("double-left-shift", ShortcutModifier::LeftShift, "Left ⇧⇧"),
            ("Double-Ctrl", ShortcutModifier::Ctrl, "⌃⌃"),
        ] {
            let double = Trigger::DoublePress(DoublePress::new(modifier));
            assert_eq!(parse_trigger(accelerator), Ok(Some(double)));
            assert_eq!(keycaps(accelerator), keys);
        }
        assert_eq!(parse_trigger("ctrl+space"), Ok(Some(chord("ctrl+space"))));
        assert!(parse_trigger("double-space").is_err());

        let binding = Binding::new(Fake::refusing(|_| None));
        let mut bound = Config::default();
        bound.bindings.insert("double-ctrl".into(), app());
        assert_eq!(
            binding.apply_config(&bound, &Config::default(), None, &|_| Ok(())),
            Err("A shortcut in bindings is invalid.".into())
        );
    }

    #[test]
    fn launcher_double_presses_on_the_same_key_are_refused_before_registering() {
        let binding = Binding::new(Fake::refusing(|_| None));
        let previous = Config::default();
        binding.register_at_launch(&previous, false);
        let shared = Config {
            hotkey: "double-ctrl".into(),
            selection_hotkey: "double-left_ctrl".into(),
            ..previous.clone()
        };

        assert_eq!(
            binding.apply_config(&shared, &previous, None, &|_| Ok(())),
            Err("⌃⌃ and Left ⌃⌃ share a key.".into())
        );
        assert_eq!(
            binding.registrar.held(),
            HashSet::from([trigger(&previous.hotkey)])
        );
    }

    #[test]
    fn a_launcher_that_shared_a_key_at_launch_registers_once_the_panel_lets_go_of_it() {
        let launched = Config {
            hotkey: "double-ctrl".into(),
            selection_hotkey: "double-left_ctrl".into(),
            ..Config::default()
        };
        let binding = Binding::new(Fake::refusing(|_| None));
        binding.register_at_launch(&launched, true);
        let selection = trigger("double-left_ctrl");
        assert_eq!(binding.registrar.held(), HashSet::from([trigger("double-ctrl")]));
        let notices = binding.registrar.notices();
        assert_eq!(notices.len(), 1);
        assert!(
            notices[0].starts_with(
                "Couldn't register the selection hotkey (Left ⌃⌃): the panel hotkey uses the same modifier."
            ),
            "{notices:?}"
        );
        assert!(
            binding
                .launch_problem(LauncherShortcut::Selection, Some(&selection))
                .is_some()
        );

        let freed = with_hotkey(&launched, "cmd+space");
        assert_eq!(
            binding.apply_config(&freed, &launched, None, &|_| Ok(())),
            Ok(None)
        );
        assert_eq!(
            binding.registrar.held(),
            HashSet::from([chord("cmd+space"), selection.clone()])
        );
        assert!(matches!(
            binding.target(&selection),
            Some(Target::Launcher(LauncherShortcut::Selection))
        ));
        assert!(
            binding
                .launch_problem(LauncherShortcut::Selection, Some(&selection))
                .is_none()
        );
    }

    #[test]
    fn a_double_press_lost_in_a_failed_move_is_reported_releases_the_rest_and_comes_back() {
        let binding = Binding::new(Fake::refusing(|_| None));
        let ctrl = with_hotkey(&Config::default(), "double-ctrl");
        binding.register_at_launch(&ctrl, false);
        let attempts = std::sync::atomic::AtomicUsize::new(0);
        binding.registrar.refuse(move |_| {
            (attempts.fetch_add(1, std::sync::atomic::Ordering::Relaxed) >= 2)
                .then(|| ShortcutError::Backend("no monitor".into()))
        });
        let panel = trigger("double-ctrl");

        let mut left = with_hotkey(&ctrl, "double-left_ctrl");
        left.bindings.insert("ctrl+alt+c".into(), app());
        left.bindings.insert("ctrl+alt+d".into(), app());
        assert!(binding.apply_config(&left, &ctrl, None, &|_| Ok(())).is_err());
        assert!(binding.registrar.held().is_empty());
        assert!(
            binding
                .launch_problem(LauncherShortcut::Panel, Some(&panel))
                .is_some()
        );

        binding.registrar.refuse(|_| None);
        assert_eq!(binding.apply_config(&ctrl, &ctrl, None, &|_| Ok(())), Ok(None));
        assert_eq!(binding.registrar.held(), HashSet::from([panel.clone()]));
        assert!(
            binding
                .launch_problem(LauncherShortcut::Panel, Some(&panel))
                .is_none()
        );
    }

    #[test]
    fn a_double_press_that_fails_to_register_keeps_the_chord_it_replaces() {
        let binding = Binding::new(Fake::refusing(|trigger| {
            matches!(trigger, Trigger::DoublePress(_)).then_some(ShortcutError::Unsupported)
        }));
        let previous = Config::default();
        binding.register_at_launch(&previous, false);
        let panel = trigger(&previous.hotkey);
        assert_eq!(binding.registrar.held(), HashSet::from([panel.clone()]));

        let error = binding
            .apply_config(&with_hotkey(&previous, "double-ctrl"), &previous, None, &|_| {
                Ok(())
            })
            .unwrap_err();
        assert!(error.starts_with("Couldn't apply ⌃⌃: "), "{error}");
        assert_eq!(binding.registrar.held(), HashSet::from([panel.clone()]));
        assert!(matches!(
            binding.target(&panel),
            Some(Target::Launcher(LauncherShortcut::Panel))
        ));
    }

    #[test]
    fn a_double_press_moves_to_another_on_the_same_key_and_stays_when_the_next_is_refused() {
        let binding = Binding::new(Fake::refusing(|refused| {
            (*refused == trigger("double-right_ctrl")).then_some(ShortcutError::Conflict)
        }));
        let ctrl = with_hotkey(&Config::default(), "double-ctrl");
        binding.register_at_launch(&ctrl, false);

        let right = with_hotkey(&ctrl, "double-right_ctrl");
        assert!(binding.apply_config(&right, &ctrl, None, &|_| Ok(())).is_err());
        assert_eq!(binding.registrar.held(), HashSet::from([trigger("double-ctrl")]));
        assert!(matches!(
            binding.target(&trigger("double-ctrl")),
            Some(Target::Launcher(LauncherShortcut::Panel))
        ));

        let left = with_hotkey(&ctrl, "double-left_ctrl");
        assert_eq!(binding.apply_config(&left, &ctrl, None, &|_| Ok(())), Ok(None));
        assert_eq!(
            binding.registrar.held(),
            HashSet::from([trigger("double-left_ctrl")])
        );
    }

    #[test]
    fn a_save_reserves_its_double_press_before_writing_and_is_refused_when_it_cant() {
        let binding = Binding::new(Fake::refusing(|refused| {
            (*refused == trigger("double-alt")).then_some(ShortcutError::Unsupported)
        }));
        let previous = Config::default();
        binding.register_at_launch(&previous, false);
        let panel = trigger(&previous.hotkey);

        assert!(
            binding
                .reserve_for_save(
                    &with_hotkey(&previous, "double-alt"),
                    &previous,
                    None,
                    &|_| Ok(())
                )
                .is_err()
        );
        assert_eq!(binding.registrar.held(), HashSet::from([panel.clone()]));

        binding
            .reserve_for_save(&with_hotkey(&previous, "double-ctrl"), &previous, None, &|_| {
                Ok(())
            })
            .unwrap();
        assert_eq!(
            binding.registrar.held(),
            HashSet::from([panel.clone(), trigger("double-ctrl")])
        );
        binding.discard_reservations();
        assert_eq!(binding.registrar.held(), HashSet::from([panel]));
    }

    #[test]
    fn a_save_that_moves_a_double_press_to_the_same_key_tries_it_before_writing() {
        let binding = Binding::new(Fake::refusing(|refused| {
            (*refused == trigger("double-left_ctrl")).then_some(ShortcutError::Unsupported)
        }));
        let ctrl = with_hotkey(&Config::default(), "double-ctrl");
        binding.register_at_launch(&ctrl, false);
        let (panel, moved) = (trigger("double-ctrl"), trigger("double-left_ctrl"));
        let left = with_hotkey(&ctrl, "double-left_ctrl");

        assert!(binding.reserve_for_save(&left, &ctrl, None, &|_| Ok(())).is_err());
        assert_eq!(binding.registrar.held(), HashSet::from([panel.clone()]));

        binding.registrar.refuse(|_| None);
        binding.reserve_for_save(&left, &ctrl, None, &|_| Ok(())).unwrap();
        assert_eq!(binding.registrar.held(), HashSet::from([moved.clone()]));
        binding.discard_reservations();
        assert_eq!(binding.registrar.held(), HashSet::from([panel.clone()]));

        binding.reserve_for_save(&left, &ctrl, None, &|_| Ok(())).unwrap();
        assert_eq!(binding.apply_config(&left, &ctrl, None, &|_| Ok(())), Ok(None));
        assert_eq!(binding.registrar.held(), HashSet::from([moved.clone()]));
        assert!(matches!(
            binding.target(&moved),
            Some(Target::Launcher(LauncherShortcut::Panel))
        ));
    }

    fn app() -> HotkeyTarget {
        HotkeyTarget::App {
            bundle_id: "com.apple.calculator".into(),
            hide_if_frontmost: true,
        }
    }

    fn dupin(address: &str, query: Option<&str>) -> HotkeyTarget {
        HotkeyTarget::Dupin {
            command: Address::parse(address).unwrap(),
            query: query.map(str::to_owned),
        }
    }

    #[test]
    fn a_query_goes_only_with_a_command_or_a_web_search() {
        for (address, takes) in [
            ("clipboard", true),
            ("web:g", true),
            ("system/sleep", false),
            ("running-apps/com.apple.Safari", false),
            ("app:com.apple.calculator", false),
            ("file:~/Downloads", false),
        ] {
            let mut config = Config::default();
            config
                .bindings
                .insert("alt+cmd+q".into(), dupin(address, Some("x")));
            match configured_targets(&config) {
                Ok(_) => assert!(takes, "{address}"),
                Err(problem) => {
                    assert!(!takes, "{address}");
                    assert_eq!(
                        problem,
                        "⌥⌘Q needs a command or a web search to type its query into."
                    );
                }
            }
            config.bindings.insert("alt+cmd+q".into(), dupin(address, None));
            assert!(configured_targets(&config).is_ok(), "{address}");
        }
    }

    #[test]
    fn a_binding_to_a_row_is_skipped_with_the_reason_it_cant_run() {
        let mut config = Config::default();
        config
            .bindings
            .insert("alt+cmd+s".into(), dupin("system/shut-down", None));
        config
            .bindings
            .insert("alt+cmd+l".into(), dupin("system/sleep", None));
        let mut targets = configured_targets(&config).unwrap();
        let automation_off = |address: &Address| match address {
            Address::Row { command, row } if command == "system" => {
                crate::features::system::unavailable(row, false, true)
                    .map_or(Ok(()), |problem| Err(Some(problem)))
            }
            _ => Ok(()),
        };
        assert_eq!(
            filter_unavailable(&mut targets, None, &automation_off),
            [
                "Couldn't register the ⌥⌘S binding: it names `system/shut-down`, which runs only with System Command Automation on."
            ]
        );
        assert!(targets.contains_key(&chord("alt+cmd+l")));
        assert_eq!(
            holder(&config, &"alt+cmd+l".parse().unwrap(), None).as_deref(),
            Some("the binding for system/sleep")
        );
    }

    #[test]
    fn rejects_aliases_of_the_panel_or_another_binding() {
        let mut config = Config::default();
        config.bindings.insert("Command+Space".into(), app());
        assert!(configured_targets(&config).is_err());
        config.hotkey.clear();
        config.bindings.insert(
            "cmd+space".into(),
            HotkeyTarget::Command {
                command: "true".into(),
            },
        );
        assert!(configured_targets(&config).is_err());
    }

    #[test]
    fn a_command_binding_needs_a_non_blank_command() {
        let mut config = Config::default();
        for command in ["", " \t\n", "true"] {
            let target = HotkeyTarget::Command {
                command: command.into(),
            };
            config.bindings.insert("alt+cmd+g".into(), target.clone());
            if command.trim().is_empty() {
                assert_eq!(
                    configured_targets(&config).err().unwrap(),
                    "⌥⌘G needs a shell command."
                );
            } else {
                let targets = configured_targets(&config).unwrap();
                assert!(
                    matches!(&targets[&chord("alt+cmd+g")], Target::Configured(actual) if actual == &target)
                );
            }
        }
    }

    #[test]
    fn script_binding_is_skipped_until_its_catalogue_entry_is_available() {
        let mut config = Config::default();
        config.bindings.insert("ctrl+alt+c".into(), app());
        config.bindings.insert(
            "alt+cmd+t".into(),
            HotkeyTarget::Script {
                script: "fixture.sh".into(),
                args: Vec::new(),
            },
        );
        let shortcut = chord("alt+cmd+t");
        let configured = configured_targets(&config).unwrap();
        let mut targets = configured.clone();

        assert!(filter_unavailable(&mut targets, None, &|_| Ok(())).is_empty());
        assert!(!targets.contains_key(&shortcut));

        let mut catalog = Catalog::default();
        let mut targets = configured.clone();
        let problems = filter_unavailable(&mut targets, Some(&catalog), &|_| Ok(()));
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("⌥⌘T") && problems[0].contains("fixture.sh"));
        assert!(!targets.contains_key(&shortcut));
        assert_eq!(targets.len(), 2);

        let path = std::path::PathBuf::from("scripts/fixture.sh");
        let (header, _) = dupin_core::script::Header::parse(b"#!/bin/sh\n", "fixture").unwrap();
        catalog
            .scripts
            .insert(path.clone(), crate::scripts::catalog::Script { path, header });
        let mut targets = configured;
        assert!(filter_unavailable(&mut targets, Some(&catalog), &|_| Ok(())).is_empty());
        assert!(targets.contains_key(&shortcut));
        assert_eq!(targets.len(), 3);
    }

    #[test]
    fn a_dupin_binding_waits_for_its_command_and_names_one_that_is_missing() {
        let mut config = Config::default();
        config.bindings.insert("ctrl+alt+c".into(), app());
        for (chord, command) in [("cmd+shift+v", "clipboard"), ("alt+cmd+w", "word-count")] {
            config.bindings.insert(chord.into(), dupin(command, None));
        }
        let configured = configured_targets(&config).unwrap();
        let clipboard = chord("cmd+shift+v");
        let words = chord("alt+cmd+w");

        let mut targets = configured.clone();
        let loading = |address: &Address| {
            if address.command() == Some("clipboard") {
                Ok(())
            } else {
                Err(None)
            }
        };
        assert!(filter_unavailable(&mut targets, None, &loading).is_empty());
        assert!(targets.contains_key(&clipboard) && !targets.contains_key(&words));

        let mut targets = configured;
        let off = |address: &Address| Err(Some(format!("names `{address}`, which is off")));
        let problems = filter_unavailable(&mut targets, None, &off);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(
            problems
                .iter()
                .any(|problem| problem
                    == "Couldn't register the ⇧⌘V binding: it names `clipboard`, which is off."),
            "{problems:?}"
        );
        assert_eq!(targets.len(), 2, "the panel and the app binding stay");
    }

    #[test]
    fn a_dupin_binding_clashes_like_any_other() {
        let mut config = Config::default();
        config
            .bindings
            .insert("Command+Space".into(), dupin("clipboard", None));
        assert_eq!(
            configured_targets(&config).err().unwrap(),
            "⌘Space is assigned more than once."
        );
        let shortcut: Shortcut = "cmd+space".parse().unwrap();
        assert_eq!(
            holder(&config, &shortcut, None).as_deref(),
            Some("the panel shortcut")
        );
    }

    #[test]
    fn selection_shares_the_panel_and_app_binding_namespace() {
        let mut config = Config {
            selection_hotkey: "Command+Space".into(),
            ..Config::default()
        };
        assert!(configured_targets(&config).is_err());

        config.selection_hotkey = "ctrl+alt+c".into();
        assert!(matches!(
            configured_targets(&config).unwrap().get(&chord("ctrl+alt+c")),
            Some(Target::Launcher(LauncherShortcut::Selection))
        ));
        config.bindings.insert("Control+Option+C".into(), app());
        assert!(configured_targets(&config).is_err());
    }

    #[test]
    fn rerecording_an_installed_launcher_only_refuses_a_chord_macos_still_uses() {
        let kind = LauncherShortcut::Panel;
        let shortcut = chord("cmd+space");
        let state = State::<u32> {
            targets: HashMap::from([(shortcut.clone(), Target::Launcher(kind))]),
            launch_failures: [
                Some(LaunchFailure {
                    trigger: Some(shortcut.clone()),
                    problem: LaunchProblem::Occupied("Spotlight".into()),
                }),
                None,
            ],
            ..State::default()
        };
        assert!(matches!(
            replacement_targets(&state, kind, Some(&shortcut), |_| true),
            Err(ShortcutError::Conflict)
        ));
        let targets = replacement_targets(&state, kind, Some(&shortcut), |_| false).unwrap();
        assert!(matches!(
            targets.get(&shortcut),
            Some(Target::Launcher(LauncherShortcut::Panel))
        ));
    }

    #[test]
    fn can_reassign_an_installed_chord_and_release_a_removed_chord() {
        let panel = chord("cmd+space");
        let app_key = chord("ctrl+alt+c");
        let mut ids = HashMap::from([(panel.clone(), 1), (app_key.clone(), 2)]);
        let previous = HashMap::from([
            (panel.clone(), Target::Launcher(LauncherShortcut::Panel)),
            (app_key, Target::Configured(app())),
        ]);
        let next = HashMap::from([(panel.clone(), Target::Configured(app()))]);

        update_registrations(
            &mut ids,
            &previous,
            &next,
            |_| panic!("already registered"),
            |id| {
                assert_eq!(id, 2);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(ids, HashMap::from([(panel, 1)]));
    }

    #[test]
    fn a_conflict_releases_partially_registered_shortcuts() {
        let config = Config::default();
        let previous = configured_targets(&config).unwrap();
        let panel = trigger(&config.hotkey);
        let mut ids = HashMap::from([(panel.clone(), 1)]);
        let next = HashMap::from([
            (chord("ctrl+alt+c"), Target::Configured(app())),
            (chord("ctrl+alt+d"), Target::Configured(app())),
        ]);
        let attempted = Cell::new(false);
        let release = Cell::new(None);
        let error = update_registrations(
            &mut ids,
            &previous,
            &next,
            |_| {
                if attempted.replace(true) {
                    Err(ShortcutError::Conflict)
                } else {
                    Ok(2)
                }
            },
            |id| {
                assert_eq!(release.replace(Some(id)), None);
                Ok(())
            },
        )
        .unwrap_err();
        assert_eq!(error.1, ShortcutError::Conflict);
        assert_eq!(release.get(), Some(2));
        assert_eq!(ids, HashMap::from([(panel, 1)]));
    }

    #[test]
    fn an_unavailable_unchanged_binding_leaves_other_shortcuts_active() {
        let mut previous = Config::default();
        previous.bindings.insert("Control+Option+C".into(), app());
        let blocked = chord("ctrl+alt+c");
        let available = chord("ctrl+alt+d");
        let panel = trigger(&previous.hotkey);
        let active = configured_targets(&Config::default()).unwrap();
        let mut config = previous.clone();
        config.bindings.remove("Control+Option+C");
        config.bindings.insert("ctrl+alt+c".into(), app());
        config.bindings.insert("ctrl+alt+d".into(), app());
        let targets = configured_targets(&config).unwrap();
        let previous_bindings = binding_targets(&previous);
        let mut ids = HashMap::from([(panel.clone(), 1)]);

        sync_transaction(
            &mut ids,
            &active,
            &targets,
            |trigger| {
                if trigger == &blocked {
                    Err(ShortcutError::Conflict)
                } else {
                    Ok(2)
                }
            },
            |_| panic!("keep the active panel shortcut"),
            |trigger, error| {
                *error == ShortcutError::Conflict && unchanged_binding(trigger, &targets, &previous_bindings)
            },
        )
        .unwrap();
        assert_eq!(ids, HashMap::from([(panel, 1), (available, 2)]));
    }

    #[test]
    fn an_empty_hotkey_disables_registration() {
        assert_eq!(super::parse(""), Ok(None));
        assert_eq!(super::parse("  "), Ok(None));
        assert!(super::parse("cmd+not-a-key").is_err());
        assert!(super::parse("cmd+space").unwrap().is_some());
    }

    #[test]
    fn equivalent_spellings_describe_the_same_hotkey() {
        assert_eq!(super::parse("cmd+space"), super::parse("Command+Space"));
    }

    #[test]
    fn a_recorded_shortcut_is_saved_in_a_form_that_reads_back() {
        for accelerator in ["cmd+space", "ctrl+space", "ctrl+alt+k", "shift+cmd+p"] {
            let shortcut: rune::Shortcut = accelerator.parse().unwrap();
            let saved = shortcut.to_string();
            assert_eq!(
                saved.parse::<rune::Shortcut>().unwrap(),
                shortcut,
                "{accelerator} saved as {saved}"
            );
        }
    }

    #[test]
    fn writes_modifiers_as_macos_glyphs() {
        assert_eq!(super::keycaps("cmd+space"), "⌘Space");
        assert_eq!(super::keycaps("ctrl+alt+k"), "⌃⌥K");
    }
}
