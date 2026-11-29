//! Clipboard exclusions use the same policy for history and extensions.

use dupin_core::config::DEFAULT_IGNORED_CLIPBOARD_APPS;
use rune::El;
use rune_kit::{Button, ButtonVariant, Kit, Switch};

use super::Prefs;
use super::controls::{card, setting, setting_with_lock};
use crate::icons;

pub(super) fn exclusions(s: &Prefs, k: &Kit) -> El {
    let locked = s.locked("clipboard");
    let mut rows = vec![setting_with_lock(
        k,
        &icons::SHIELD,
        "Clipboard exclusions",
        Some("Copies from these apps aren't recorded. Existing history is unchanged."),
        Button::new("Add App…")
            .disabled(locked)
            .on_press(add_app)
            .build(k)
            .key("clipboard-add-app"),
        s.lock_note(locked),
    )];

    let ignored = s.config.clipboard.ignored_apps();
    for &(id, name) in DEFAULT_IGNORED_CLIPBOARD_APPS {
        let excluded = ignored.iter().any(|app| app == id);
        let switch = Switch::new(excluded)
            .label(format!("Exclude {name}"))
            .hide_label()
            .disabled(locked)
            .on_toggle(move |s: &mut Prefs| set_ignored(s, id, !excluded))
            .build(k)
            .key(format!("clipboard-exclude-{id}"));
        rows.push(setting(k, &icons::SHIELD, name, None, switch));
    }

    let mut seen = std::collections::HashSet::new();
    for id in ignored.iter().filter(|id| {
        !DEFAULT_IGNORED_CLIPBOARD_APPS
            .iter()
            .any(|(built_in, _)| id.as_str() == *built_in)
            && seen.insert(id.as_str())
    }) {
        let app = id.clone();
        let button = Button::new("Remove")
            .disabled(locked)
            .on_press(move |s: &mut Prefs| set_ignored(s, &app, false))
            .build(k)
            .key(format!("clipboard-unexclude-{id}"))
            .label(format!("Remove clipboard exclusion for {id}"));
        rows.push(setting(k, &icons::SHIELD, id, None, button));
    }
    card(k, rows).key("clipboard-exclusions")
}

fn add_app(s: &mut Prefs) {
    if s.locked("clipboard") {
        return;
    }
    let Some(path) = super::extensions::pick(
        dupin_mac::pick::Kind::Application,
        "Choose an app whose copies Dupin should ignore",
    ) else {
        return;
    };
    if let Some(id) = dupin_mac::pick::application_id(&path) {
        set_ignored(s, &id, true);
    } else {
        s.set_problem(Some("The selected app has no bundle identifier.".into()));
    }
}

fn set_ignored(s: &mut Prefs, id: &str, ignored: bool) {
    if !s.locked("clipboard") {
        s.set(|config| config.clipboard.set_app_ignored(id, ignored));
    }
}

#[derive(Default)]
pub(super) struct HistoryControls {
    pub(super) active_folder: Option<std::path::PathBuf>,
    notice: Option<String>,
    turn_off_pending: bool,
}

impl HistoryControls {
    pub(super) fn new(active_folder: Option<std::path::PathBuf>) -> Self {
        Self {
            active_folder,
            ..Self::default()
        }
    }
}

pub(super) fn recording(s: &Prefs, k: &Kit) -> El {
    let locked = s.locked("clipboard");
    let enabled = s.config.clipboard.enabled;
    let switch = Switch::new(enabled)
        .label("Clipboard history")
        .hide_label()
        .disabled(locked)
        .on_toggle(|s: &mut Prefs| {
            if s.locked("clipboard") {
                return;
            }
            if s.config.clipboard.enabled {
                s.clipboard_history.turn_off_pending = !s.clipboard_history.turn_off_pending;
            } else {
                s.clipboard_history.turn_off_pending = false;
                s.set(|c| {
                    c.clipboard.enabled = true;
                    c.clipboard.keep_history_when_disabled = false;
                });
            }
        })
        .build(k)
        .key("clipboard-history-switch");

    setting_with_lock(
        k,
        &icons::CLIPBOARD,
        "Clipboard history",
        Some(if !enabled && s.config.clipboard.keep_history_when_disabled {
            "Recording is off. Existing history was kept."
        } else {
            "Keeps copies encrypted on this Mac; type clip and Space to search it."
        }),
        switch,
        s.lock_note(locked),
    )
}

pub(super) fn turn_off_choice(s: &Prefs, k: &Kit) -> Option<El> {
    if !s.clipboard_history.turn_off_pending || !s.config.clipboard.enabled || s.locked("clipboard") {
        return None;
    }
    let controls = rune::row()
        .gap(6.0)
        .child(
            Button::new("Cancel")
                .on_press(|s: &mut Prefs| {
                    s.clipboard_history.turn_off_pending = false;
                })
                .build(k)
                .key("clipboard-off-cancel"),
        )
        .child(
            Button::new("Keep History")
                .on_press(|s: &mut Prefs| turn_off(s, true))
                .build(k)
                .key("clipboard-off-keep"),
        )
        .child(
            Button::new("Delete History")
                .variant(ButtonVariant::Danger)
                .on_press(|s: &mut Prefs| turn_off(s, false))
                .build(k)
                .key("clipboard-off-delete"),
        );
    Some(setting_with_lock(
        k,
        &icons::CLIPBOARD,
        "Turn off clipboard history?",
        Some("Stop recording new copies. Choose what happens to saved copies in the current location."),
        controls,
        None,
    ))
}

fn turn_off(s: &mut Prefs, keep: bool) {
    if s.clipboard_history.turn_off_pending && s.config.clipboard.enabled && !s.locked("clipboard") {
        s.clipboard_history.turn_off_pending = false;
        s.set(|c| {
            c.clipboard.enabled = false;
            c.clipboard.keep_history_when_disabled = keep;
        });
    }
}

pub(super) fn storage(s: &Prefs, k: &Kit) -> El {
    use rune::{col, row, text};

    let locked = s.locked("clipboard");
    let configured = s.config.clipboard.storage_folder.as_deref();
    let active = s.clipboard_history.active_folder.as_deref();
    let describe_path = |folder: Option<&std::path::Path>| {
        if folder.is_none() && rune::tooling::is_headless() {
            // Docs use a random temporary XDG directory; render the standard example.
            return "~/Library/Application Support/Dupin/storage".into();
        }
        crate::clipboard::storage_path(folder)
            .map(|path| super::controls::tilde(&path.to_string_lossy()))
            .unwrap_or_else(|| "Storage is unavailable".into())
    };
    let path = describe_path(active);
    let controls = row()
        .gap(6.0)
        .child(
            Button::new("Change…")
                .disabled(locked)
                .on_press(change_folder)
                .build(k),
        )
        .children(configured.is_some().then(|| {
            Button::new("Use Default")
                .disabled(locked)
                .on_press(|s: &mut Prefs| {
                    if !s.locked("clipboard") {
                        s.set(|c| c.clipboard.storage_folder = None);
                    }
                })
                .build(k)
        }));
    let active_detail = format!("Current folder: {path}");
    let heading = setting_with_lock(
        k,
        &icons::FOLDER,
        "History storage",
        Some(&active_detail),
        controls,
        s.lock_note(locked),
    );
    let detail = if configured != active {
        format!("After restart: {}", describe_path(configured))
    } else {
        "Changes apply after restart. Existing history is not moved.".to_owned()
    };
    let text_line = |line: String| {
        text(line)
            .mx(super::controls::ROW_PX + 28.0)
            .font(super::controls::DESCRIPTION)
            .color(k.c.text_muted)
            .wrap()
    };
    col().key("clipboard-history-storage").child(heading).child(
        col().mb(10.0).gap(4.0).child(text_line(detail)).children(
            s.clipboard_history
                .notice
                .as_ref()
                .map(|notice| text_line(notice.clone())),
        ),
    )
}

fn change_folder(s: &mut Prefs) {
    if s.locked("clipboard") {
        return;
    }
    let Some(folder) = super::extensions::pick(
        dupin_mac::pick::Kind::Folder,
        "Choose a folder for encrypted clipboard history",
    ) else {
        return;
    };
    match folder.canonicalize() {
        Ok(folder) if folder.is_dir() && folder.to_str().is_some() => {
            if tempfile::tempfile_in(&folder).is_err() {
                s.clipboard_history.notice = Some("Dupin cannot write to that folder.".into());
                return;
            }
            s.set(|c| c.clipboard.storage_folder = Some(folder));
            s.clipboard_history.notice = None;
        }
        _ => {
            s.clipboard_history.notice = Some("Choose an available folder.".into());
        }
    }
}
