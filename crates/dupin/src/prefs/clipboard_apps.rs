//! Clipboard exclusions use the same policy for history and extensions.

use dupin_core::config::DEFAULT_IGNORED_CLIPBOARD_APPS;
use rune::El;
use rune_kit::{Button, Kit, Switch};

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
    confirm_clear: bool,
    clearing: bool,
    notice: Option<String>,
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
        .disabled(locked || s.clipboard_history.clearing)
        .on_toggle(|s: &mut Prefs| {
            if !s.locked("clipboard") && !s.clipboard_history.clearing {
                s.set(|c| c.clipboard.enabled = !c.clipboard.enabled);
                s.clipboard_history.confirm_clear = false;
                s.clipboard_history.notice = None;
            }
        })
        .build(k)
        .key("clipboard-history-switch");
    setting_with_lock(
        k,
        &icons::CLIPBOARD,
        "Clipboard history",
        Some("Record new copies. Turning off recording keeps your existing history."),
        switch,
        s.lock_note(locked),
    )
}

pub(super) fn storage(s: &Prefs, k: &Kit) -> El {
    use rune::{row, text};

    let locked = s.locked("clipboard");
    let enabled = s.config.clipboard.enabled;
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
    let busy = s.clipboard_history.clearing;
    let controls = row()
        .gap(6.0)
        .child(
            Button::new("Change…")
                .disabled(locked || busy)
                .on_press(change_folder)
                .build(k),
        )
        .children(configured.is_some().then(|| {
            Button::new("Use Default")
                .disabled(locked || busy)
                .on_press(|s: &mut Prefs| {
                    if !s.locked("clipboard") {
                        s.set(|c| c.clipboard.storage_folder = None);
                    }
                })
                .build(k)
        }));
    let mut rows = vec![setting_with_lock(
        k,
        &icons::FOLDER,
        "History storage",
        None,
        controls,
        s.lock_note(locked),
    )];
    let text_row = |line: String| {
        text(line)
            .mx(super::controls::ROW_PX)
            .my(8.0)
            .font(super::controls::DESCRIPTION)
            .color(k.c.text_muted)
            .wrap()
    };
    rows.push(text_row(path));
    if configured != active {
        let next = describe_path(configured);
        rows.push(text_row(format!(
            "After restart: {next}\nThe current history stays where it is."
        )));
    } else {
        rows.push(text_row(
            "Changing folders takes effect after restart. Existing history is not moved or deleted.".into(),
        ));
    }

    let confirm = s.clipboard_history.confirm_clear && !enabled;
    let clear = Button::new(if confirm {
        "Confirm Delete"
    } else {
        "Delete History…"
    })
    .disabled(locked || enabled || busy)
    .on_press(clear_history)
    .build(k)
    .key("clipboard-delete-history");
    rows.push(setting(
        k,
        &icons::CLIPBOARD,
        "Delete saved history",
        Some(if enabled {
            "Turn recording off to delete clipboard history here."
        } else if confirm {
            "Permanently delete clipboard history in the current storage location?"
        } else {
            "Recording is off. Delete the saved history, or leave it for next time."
        }),
        row()
            .gap(6.0)
            .children(confirm.then(|| {
                Button::new("Cancel")
                    .on_press(|s: &mut Prefs| s.clipboard_history.confirm_clear = false)
                    .build(k)
            }))
            .child(clear),
    ));
    if let Some(notice) = &s.clipboard_history.notice {
        rows.push(text_row(notice.clone()));
    }
    card(k, rows).key("clipboard-history-storage")
}

fn change_folder(s: &mut Prefs) {
    if s.locked("clipboard") || s.clipboard_history.clearing {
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

fn clear_history(s: &mut Prefs) {
    if s.locked("clipboard") || s.config.clipboard.enabled || s.clipboard_history.clearing {
        return;
    }
    if !s.clipboard_history.confirm_clear {
        s.clipboard_history.confirm_clear = true;
        return;
    }
    s.clipboard_history.confirm_clear = false;
    s.clipboard_history.clearing = true;
    s.clipboard_history.notice = Some("Deleting saved clipboard history…".into());
    let settings = s.me.clone();
    s.panel.update(move |ui, _| {
        ui.delete_paused_clipboard_history(move |result| {
            settings.update(move |s, _| {
                s.clipboard_history.clearing = false;
                s.clipboard_history.notice = Some(match result {
                    Ok(()) => "Clipboard history deleted from the current location.".into(),
                    Err(problem) => format!("Could not clear clipboard history: {problem}"),
                });
            });
        });
    });
}
