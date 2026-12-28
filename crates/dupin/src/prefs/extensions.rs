use dupin_extension_bridge::{
    Bridge, ConsentReason, ConsentRequest, ConsentState, GrantSource, OsAccess, OsPermission, PackageId,
    Review, Scope, ScopeEntry,
};
use rune::{El, Icon, Key, KeyEvent, ScrollSpec, TextEdit, Tx, col, el, icon, row, text, text_input};
use rune_kit::{Badge, BadgeVariant, Button, ButtonVariant, Kit, Switch};

use super::Prefs;
use super::controls::{DESCRIPTION, ROW_PX, card, note, searchable_setting_with_lock, setting, tilde};
use crate::extensions::packages::{Kind, Listed};
use crate::icons;

const LIST_WIDTH: f32 = 240.0;

#[derive(Clone)]
pub(crate) struct TextPreference {
    pub package: String,
    pub name: String,
    pub title: String,
    pub default: String,
    pub saved: String,
}

impl TextPreference {
    fn store(self, config: &mut dupin_core::Config, value: String, declared: &[String]) {
        let packages = &mut config.extension_preferences;
        if let Some(fields) = packages.get_mut(&self.package) {
            fields.retain(|name, _| declared.contains(name));
        }
        if value != self.default {
            packages.entry(self.package).or_default().insert(self.name, value);
        } else if let Some(fields) = packages.get_mut(&self.package) {
            fields.remove(&self.name);
            if fields.is_empty() {
                packages.remove(&self.package);
            }
        }
    }
}

struct Field {
    preference: TextPreference,
    edit: TextEdit,
}

pub(super) struct Browser {
    fields: Vec<Field>,
    pub(super) query: TextEdit,
    pub(super) selected: Option<PackageId>,
}

impl Browser {
    pub(super) fn new() -> Self {
        Self {
            fields: Vec::new(),
            query: TextEdit::new(""),
            selected: None,
        }
    }
}

fn keywords(s: &Prefs, extension: &Listed) -> Vec<String> {
    if !extension.built_in {
        return extension.keyword.iter().cloned().collect();
    }
    let name = extension
        .package
        .as_str()
        .trim_start_matches(crate::extensions::BUNDLED_PREFIX);
    crate::features::ported_command(name)
        .map(|command| s.keywords.command_keywords(command))
        .unwrap_or_default()
}

pub(super) fn search_keywords(s: &Prefs, extension: &Listed) -> String {
    keywords(s, extension).join(" ")
}

fn matches(s: &Prefs, extension: &Listed, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty()
        || [extension.title.as_str(), extension.package.as_str()]
            .into_iter()
            .map(str::to_owned)
            .chain(keywords(s, extension))
            .any(|field| field.to_lowercase().contains(&query))
}

fn shown(s: &Prefs) -> Vec<(usize, &Listed)> {
    s.extensions
        .0
        .iter()
        .enumerate()
        .filter(|(_, extension)| matches(s, extension, &s.extension_browser.query.text))
        .collect()
}

fn selected<'a>(s: &Prefs, shown: &[(usize, &'a Listed)]) -> Option<(usize, &'a Listed)> {
    let picked = s.extension_browser.selected.as_ref();
    shown
        .iter()
        .find(|(_, extension)| Some(&extension.package) == picked)
        .or_else(|| shown.first())
        .copied()
}

pub(super) fn page(s: &Prefs, k: &Kit, narrow: bool) -> Vec<El> {
    let folder = card(k, vec![folder_setting(s, k), manager_controls(s, k)]);
    let Some(bridge) = &s.access else {
        return std::iter::once(folder).chain(skipped(s, k)).collect();
    };
    let mut notices: Vec<El> = skipped(s, k).into_iter().collect();
    for problem in bridge.problems() {
        notices.push(note(k, &problem));
    }
    let pending = bridge.pending(None);
    let shown = shown(s);
    if narrow {
        let mut rows = vec![folder, search(s, k, false)];
        if !pending.is_empty() {
            rows.push(heading(k, "waiting", "Waiting for you"));
            rows.push(
                card(
                    k,
                    pending
                        .iter()
                        .enumerate()
                        .map(|(index, request)| pending_row(s, k, index, request))
                        .collect(),
                )
                .key("pending-card"),
            );
        }
        for &(index, extension) in &shown {
            rows.push(
                row()
                    .key(format!("extension-{index}-heading"))
                    .gap(6.0)
                    .center_y()
                    .mx(ROW_PX)
                    .mt(8.0)
                    .child(extension_icon(k, format!("extension-{index}-icon"), extension))
                    .child(
                        text(&extension.title)
                            .key(format!("extension-{index}"))
                            .role("heading")
                            .font(k.ty.ui_medium)
                            .color(k.c.text_base)
                            .grow(1.0)
                            .min_w(0.0)
                            .wrap(),
                    ),
            );
            rows.push(
                card(k, package_rows(s, bridge, k, index, extension)).key(format!("extension-{index}-card")),
            );
        }
        if shown.is_empty() {
            rows.push(note(
                k,
                if s.extension_browser.query.text.trim().is_empty() {
                    "No extensions are loaded."
                } else {
                    "No matches for this search."
                },
            ));
        } else {
            rows.extend(explanations(k));
        }
        rows.extend(notices);
        return rows;
    }
    let listed = &s.extensions.0;
    let orphans: Vec<_> = pending
        .iter()
        .enumerate()
        .filter(|(_, request)| {
            !listed
                .iter()
                .any(|extension| extension.package == request.package)
        })
        .collect();
    if !orphans.is_empty() {
        notices.push(heading(k, "waiting-other", "Waiting for you"));
        notices.push(
            card(
                k,
                orphans
                    .into_iter()
                    .map(|(index, request)| pending_row(s, k, index, request))
                    .collect(),
            )
            .key("waiting-other-card"),
        );
    }
    let current = selected(s, &shown);
    vec![
        folder,
        row()
            .key("extensions")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .mt(4.0)
            .gap(20.0)
            .child(list(
                s,
                k,
                bridge,
                &shown,
                current.map(|(index, _)| index),
                &pending,
            ))
            .child(detail(s, k, bridge, current, &pending, notices)),
    ]
}

pub(super) fn count(s: &Prefs, k: &Kit) -> Option<El> {
    let bridge = s.access.as_ref()?;
    let loaded = s.extensions.0.len();
    let pending = bridge.pending(None);
    let waiting = s
        .extensions
        .0
        .iter()
        .filter(|extension| pending.iter().any(|request| request.package == extension.package))
        .count();
    let mut words = format!("{loaded} loaded");
    if waiting > 0 {
        words.push_str(&format!(" · {waiting} waiting"));
    }
    Some(
        text(words)
            .key("extension-count")
            .font(k.ty.small)
            .color(k.c.text_muted),
    )
}

fn list(
    s: &Prefs,
    k: &Kit,
    bridge: &Bridge,
    shown: &[(usize, &Listed)],
    current: Option<usize>,
    pending: &[ConsentRequest],
) -> El {
    let c = &k.c;
    let mut list = col()
        .key("extension-list")
        .role("list")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(2.0)
        .scroll(ScrollSpec { stick_bottom: false });
    for &(index, extension) in shown {
        let on = current == Some(index);
        let id = extension.package.clone();
        let waiting = pending.iter().any(|request| request.package == extension.package);
        let state = if bridge.is_blocked(&extension.package) {
            "Blocked"
        } else if bridge.is_turned_off(&extension.package) || !bridge.is_enabled(&extension.package) {
            "Off"
        } else {
            "On"
        };
        list = list.child(
            col()
                .key(format!("extension-{index}"))
                .role("listitem")
                .label(&extension.title)
                .focusable(true)
                .focus_selected(on)
                .focus_ring(2.0, 0.0, c.border_focus)
                .w_full()
                .px(10.0)
                .py(8.0)
                .gap(2.0)
                .radius(k.radius.sm)
                .hover(c.hover)
                .press(c.pressed)
                .fill(if on { c.layer_02 } else { c.bg_base })
                .on_press(move |p: &mut Prefs| p.extension_browser.selected = Some(id.clone()))
                .child(
                    row()
                        .w_full()
                        .gap(6.0)
                        .center_y()
                        .child(extension_icon(k, format!("extension-{index}-icon"), extension))
                        .child(
                            text(&extension.title)
                                .font(k.ty.ui_medium)
                                .color(c.text_base)
                                .truncate(),
                        )
                        .child(el().grow(1.0))
                        .children(waiting.then(|| {
                            Badge::new("Waiting")
                                .variant(BadgeVariant::Accent)
                                .build(k)
                                .key(format!("extension-{index}-waiting"))
                        })),
                )
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .child(
                            text(trigger(s, extension))
                                .font(k.ty.small)
                                .color(c.text_muted)
                                .truncate(),
                        )
                        .child(el().grow(1.0))
                        .child(text(state).font(k.ty.small).color(c.text_muted)),
                ),
        );
    }
    if shown.is_empty() {
        let words = if s.extension_browser.query.text.trim().is_empty() {
            "No extensions are loaded."
        } else {
            "No matches for this search."
        };
        list = list.child(
            text(words)
                .px(10.0)
                .py(8.0)
                .font(k.ty.small)
                .color(c.text_muted)
                .wrap(),
        );
    }
    let sidebar = col()
        .key("extension-sidebar")
        .gap(8.0)
        .child(search(s, k, true))
        .child(list);
    sidebar.w(LIST_WIDTH).h_full()
}

fn search(s: &Prefs, k: &Kit, selection_shown: bool) -> El {
    text_input(&s.extension_browser.query, k.ty.ui)
        .key("extension-search")
        .label("Search extensions")
        .single_line()
        .placeholder("Search extensions", k.c.text_muted)
        .color(k.c.text_base)
        .px(8.0)
        .py(6.0)
        .radius(k.radius.sm)
        .fill(k.c.layer_02)
        .on_edit(|p: &mut Prefs| &mut p.extension_browser.query)
        .on_input_change(move |p: &mut Prefs, tx: &mut Tx| p.reveal_extension(tx, selection_shown))
        .on_input_key(move |p: &mut Prefs, ev: &KeyEvent, tx: &mut Tx| {
            p.extensions_key(ev, tx, selection_shown)
        })
}

fn trigger(s: &Prefs, extension: &Listed) -> String {
    let keywords = keywords(s, extension);
    let reached = if keywords.is_empty() {
        "Built-in command".into()
    } else {
        keywords.join(", ")
    };
    if extension.main_search {
        format!("{reached} · main search")
    } else {
        reached
    }
}

fn detail(
    s: &Prefs,
    k: &Kit,
    bridge: &Bridge,
    current: Option<(usize, &Listed)>,
    pending: &[ConsentRequest],
    notices: Vec<El>,
) -> El {
    let c = &k.c;
    let detail = col()
        .key(match current {
            Some((_, extension)) => format!("extension-detail-{}", extension.package),
            None => "extension-detail".into(),
        })
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .gap(12.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .child(
            col()
                .key("extension-detail-notices")
                .w_full()
                .py(8.0)
                .gap(12.0)
                .children(notices),
        );
    let Some((index, extension)) = current else {
        return detail.child(
            col()
                .key("extension-empty")
                .w_full()
                .grow(1.0)
                .center()
                .gap(6.0)
                .child(
                    text("Select an extension.")
                        .font(k.ty.small)
                        .color(c.text_muted)
                        .wrap(),
                ),
        );
    };
    let waiting: Vec<_> = pending
        .iter()
        .enumerate()
        .filter(|(_, request)| request.package == extension.package)
        .collect();
    let waiting = (!waiting.is_empty()).then(|| {
        [
            heading(k, "waiting", "Waiting for you"),
            card(
                k,
                waiting
                    .into_iter()
                    .map(|(position, request)| pending_row(s, k, position, request))
                    .collect(),
            )
            .key("waiting-card"),
        ]
    });
    detail
        .child(
            row()
                .key(format!("extension-{index}-heading"))
                .gap(8.0)
                .center_y()
                .mx(ROW_PX)
                .child(extension_icon(
                    k,
                    format!("extension-{index}-detail-icon"),
                    extension,
                ))
                .child(
                    text(&extension.title)
                        .key(format!("extension-{index}-title"))
                        .role("heading")
                        .font(rune::TextStyle {
                            size: 20.0,
                            ..k.ty.ui_medium
                        })
                        .color(c.text_base)
                        .wrap(),
                ),
        )
        .child(
            text(
                if extension.keyword.as_deref() == Some(extension.package.as_str()) {
                    trigger(s, extension)
                } else {
                    format!("{} · {}", trigger(s, extension), extension.package)
                },
            )
            .font(k.ty.small)
            .color(c.text_muted)
            .mx(ROW_PX)
            .wrap()
            .selectable(true),
        )
        .children(waiting.into_iter().flatten())
        .child(card(k, package_rows(s, bridge, k, index, extension)).key("extension-card"))
        .children(explanations(k))
}

fn text_preference(s: &Prefs, k: &Kit, extension: &Listed, index: usize, field: &Field) -> El {
    let Field { preference, edit } = field;
    let locked = s.locked("extension_preferences");
    let input = if locked {
        text(&preference.saved).font(k.ty.ui).color(k.c.text_muted)
    } else {
        let id = extension.package.clone();
        let revision = extension.revision.clone();
        let name = preference.name.clone();
        text_input(edit, k.ty.ui)
            .key(format!("preference-{}-{}", preference.package, preference.name))
            .label(&preference.title)
            .single_line()
            .color(k.c.text_base)
            .px(8.0)
            .py(6.0)
            .radius(k.radius.sm)
            .fill(k.c.layer_02)
            .on_edit(move |p: &mut Prefs| &mut p.extension_browser.fields[index].edit)
            .on_input_key(move |p: &mut Prefs, ev: &KeyEvent, _: &mut Tx| {
                if ev.key != Key::Enter {
                    return false;
                }
                let Some(field) = p.extension_browser.fields.get(index) else {
                    return true;
                };
                if field.preference.package != id.as_str()
                    || field.preference.name != name
                    || p.locked("extension_preferences")
                    || !p.access.as_ref().is_some_and(|bridge| {
                        bridge.revision(&id).as_ref() == Some(&revision) && !bridge.is_blocked(&id)
                    })
                {
                    return true;
                }
                let value = field.edit.text.clone();
                if dupin_core::config::extensions::valid_text(&value) && value != field.preference.saved {
                    let preference = field.preference.clone();
                    let declared: Vec<_> = p
                        .extension_browser
                        .fields
                        .iter()
                        .filter(|field| field.preference.package == preference.package)
                        .map(|field| field.preference.name.clone())
                        .collect();
                    p.set(move |config| preference.store(config, value, &declared));
                }
                true
            })
    };
    let hint = if locked {
        s.lock_note
    } else if !dupin_core::config::extensions::valid_text(&edit.text) {
        "Enter one line of up to 1024 bytes."
    } else if edit.text != preference.saved {
        "Press Return to save. Never enter secrets."
    } else {
        "Plain text shared with this extension. Never enter secrets."
    };
    col()
        .gap(4.0)
        .mx(ROW_PX)
        .py(10.0)
        .child(text(&preference.title).font(k.ty.ui).color(k.c.text_base))
        .child(input)
        .child(text(hint).font(k.ty.small).color(k.c.text_muted).wrap())
}

fn explanations(k: &Kit) -> [El; 2] {
    [
        note(
            k,
            "An extension can use only what it declares and you allow here or when it asks. \
             Allowing runs nothing it asked for before. Revoking takes effect at once and drops \
             work it was doing.",
        ),
        note(
            k,
            "Bundled extensions ship with Dupin and are on until you turn them off, except Window \
             Management, which waits for you to turn it on. \
             One that answers a built-in command needs both that command's setting and its switch \
             here on. Run dupin ext eject NAME to copy one into the extensions folder and edit it \
             there; delete the copy to go back to the bundled one.",
        ),
    ]
}

fn extension_icon(k: &Kit, key: String, extension: &Listed) -> El {
    let size = crate::symbols::INLINE;
    extension
        .icon
        .as_ref()
        .and_then(|icon| crate::symbols::icon(icon, size, k.c.text_base))
        .map_or_else(
            || icon(&icons::PUZZLE, size.square).color(k.c.icon_muted),
            |pixels| el().size(size.square, size.square).pixels(&pixels),
        )
        .key(key)
}

fn folder_setting(s: &Prefs, k: &Kit) -> El {
    let locked = s.locked("extensions");
    let enabled = s.config.extensions;
    let switch = Switch::new(enabled)
        .label("Extensions folder")
        .hide_label()
        .disabled(locked)
        .on_toggle(move |s: &mut Prefs| s.set(|c| c.extensions = !enabled))
        .build(k);
    let folder = crate::extensions::directory()
        .map(|path| tilde(&path.to_string_lossy()))
        .unwrap_or_else(|| "the extensions folder".into());
    let status = if enabled {
        format!("Extensions in {folder} answer their keywords")
    } else {
        format!("Off. Extensions in {folder} are third-party code; when on, they answer their keywords")
    };
    searchable_setting_with_lock(
        k,
        &icons::FOLDER,
        "Extensions folder",
        Some(&status),
        switch,
        s.lock_note(locked),
    )
}

fn skipped(s: &Prefs, k: &Kit) -> Option<El> {
    let (_, problems) = &s.extensions;
    (!problems.is_empty()).then(|| {
        col()
            .key("extension-problems")
            .w_full()
            .px(ROW_PX)
            .gap(4.0)
            .child(text("Skipped extensions").font(k.ty.ui).color(k.c.text_base))
            .children(problems.iter().map(|problem| {
                text(problem.clone())
                    .font(DESCRIPTION)
                    .color(k.c.text_muted)
                    .wrap()
                    .w_full()
            }))
    })
}

fn heading(k: &Kit, key: &str, title: &str) -> El {
    text(title.to_owned())
        .key(key)
        .role("heading")
        .font(k.ty.ui_medium)
        .color(k.c.text_base)
        .mx(ROW_PX)
        .mt(8.0)
}

fn name_of(s: &Prefs, id: &PackageId) -> String {
    s.extensions
        .0
        .iter()
        .find(|extension| extension.package == *id)
        .map_or_else(|| id.to_string(), |extension| extension.title.clone())
}

fn storage_note(bridge: &Bridge, id: &PackageId, scope: &Scope) -> Option<&'static str> {
    match scope {
        Scope::Storage { .. } if bridge.has_saved_data(id) => Some(
            "Data already saved is still here. Allowing this lets the extension read it. Delete Data removes it from this Mac.",
        ),
        Scope::StorageSync => {
            Some("Allowing this also lets the extension read what it saved on your other Macs.")
        }
        _ => None,
    }
}

fn pending_row(s: &Prefs, k: &Kit, index: usize, request: &ConsentRequest) -> El {
    let (id, revision, scope) = (
        request.package.clone(),
        request.revision.clone(),
        request.scope.clone(),
    );
    let title = format!(
        "{} wants to {}",
        name_of(s, &request.package),
        request.description
    );
    let detail = match request.reason {
        ConsentReason::OsAccess(permission) => {
            format!("macOS hasn't allowed Dupin {} yet.", permission.name())
        }
        ConsentReason::Changed => "The extension changed. Review this permission again.".into(),
        ConsentReason::NotGranted => request.key().to_string(),
    };
    let note = s
        .access
        .as_ref()
        .and_then(|bridge| storage_note(bridge, &request.package, &request.scope));
    let detail = match note {
        Some(note) => format!("{detail} · {note}"),
        None => detail,
    };
    let allow = if let ConsentReason::OsAccess(permission) = request.reason {
        request_access_button(k, &format!("pending-{index}-request"), permission)
    } else {
        Button::new(allow_label(&scope))
            .variant(ButtonVariant::Submit)
            .on_press(move |s: &mut Prefs| s.allow(&id, &revision, &scope))
            .build(k)
            .key(format!("pending-{index}-allow"))
    };
    let (deny_id, key) = (request.package.clone(), request.key());
    let deny = Button::new("Deny")
        .variant(ButtonVariant::Outline)
        .on_press(move |s: &mut Prefs| s.revoke(&deny_id, &key))
        .build(k)
        .key(format!("pending-{index}-deny"));
    stacked(
        k,
        glyph(&request.scope),
        &title,
        &detail,
        request.review.as_ref(),
        false,
        row().gap(8.0).center_y().child(deny).child(allow),
    )
}

fn manager_controls(s: &Prefs, k: &Kit) -> El {
    let busy = s.extension_manager_busy;
    let check = Button::new("Check for Updates")
        .variant(ButtonVariant::Outline)
        .disabled(busy)
        .on_press(|s: &mut Prefs| s.check_extension_updates())
        .build(k)
        .key("extensions-check-updates");
    let update = Button::new("Update All")
        .variant(ButtonVariant::Submit)
        .disabled(busy || s.managed_extensions.is_empty())
        .on_press(|s: &mut Prefs| s.update_extensions(None))
        .build(k)
        .key("extensions-update-all");
    let message = if busy {
        s.extension_manager_progress
            .clone()
            .unwrap_or_else(|| "Preparing installed extensions…".to_owned())
    } else if let Some(problem) = &s.extension_manager_problem {
        problem.clone()
    } else if s.managed_extensions_loaded {
        let available = s
            .extension_updates
            .iter()
            .filter(|(_, status)| status == "Update available")
            .count();
        if available > 0 {
            format!(
                "{} installed with dupin ext install · {available} update{} available",
                s.managed_extensions.len(),
                if available == 1 { "" } else { "s" }
            )
        } else {
            format!("{} installed with dupin ext install", s.managed_extensions.len())
        }
    } else {
        "Manage extensions installed with dupin ext install".to_owned()
    };
    stacked(
        k,
        &icons::REFRESH,
        "Installed packages",
        &message,
        None,
        false,
        row().gap(8.0).center_y().child(check).child(update),
    )
}

fn package_rows(s: &Prefs, bridge: &Bridge, k: &Kit, index: usize, extension: &Listed) -> Vec<El> {
    let enabled = bridge.is_enabled(&extension.package);
    let runs = !bridge.is_turned_off(&extension.package);
    let id = extension.package.clone();
    let revision = extension.revision.clone();
    let switch = Switch::new(enabled)
        .label(extension.title.clone())
        .hide_label()
        .on_toggle(move |s: &mut Prefs| s.set_extension_enabled(&id, &revision, !enabled))
        .build(k)
        .key(format!("extension-{index}-enabled"));
    let status = if runs && bridge.needs_reactivation(&extension.package) {
        "Check the source before turning this extension on again. Its source or sandbox needs a fresh review."
            .to_owned()
    } else {
        status(extension, enabled, runs)
    };
    let blocked = bridge.is_blocked(&extension.package);
    let mut rows = Vec::new();
    if !blocked {
        rows.push(setting(k, &icons::PUZZLE, "On", Some(&status), switch));
    }
    if blocked || matches!(extension.kind, Kind::User | Kind::Modified) {
        rows.push(build_row(k, index, extension, blocked));
    }
    if !blocked {
        rows.extend(
            s.extension_browser
                .fields
                .iter()
                .enumerate()
                .filter(|(_, field)| field.preference.package == extension.package.as_str())
                .map(|(index, field)| text_preference(s, k, extension, index, field)),
        );
    }
    if let Some(package) = s
        .managed_extensions
        .iter()
        .find(|package| package.name == extension.package.as_str())
    {
        let entry = &package.entry;
        let commit = entry
            .commit
            .as_deref()
            .map(|commit| format!(" · {}", &commit[..commit.len().min(12)]))
            .unwrap_or_default();
        let rev = entry
            .rev
            .as_deref()
            .map(|rev| format!(" · {rev}"))
            .unwrap_or_default();
        rows.push(setting(
            k,
            &icons::INFO,
            "Installed package",
            Some(&format!(
                "Version {} · {}{}{}",
                entry.version, entry.source, rev, commit
            )),
            row(),
        ));
        rows.push(setting(
            k,
            &icons::REFRESH,
            "Last updated",
            Some(&entry.installed_at),
            row(),
        ));
        let update_status = s
            .extension_updates
            .iter()
            .find(|(name, _)| name == &package.name)
            .map(|(_, status)| status.as_str())
            .unwrap_or("Check for updates to see whether a newer version is available.");
        let id = package.name.clone();
        let update = Button::new("Update")
            .variant(ButtonVariant::Outline)
            .disabled(s.extension_manager_busy)
            .on_press(move |s: &mut Prefs| s.update_extensions(Some(id.clone())))
            .build(k)
            .key(format!("extension-{index}-update"));
        rows.push(setting(
            k,
            &icons::REFRESH,
            "Update status",
            Some(update_status),
            row().child(update),
        ));
    }
    let scopes = bridge.scopes(&extension.package);
    if scopes.is_empty() {
        rows.push(setting(
            k,
            &icons::INFO,
            "Declares nothing",
            Some("Once on, it receives what you type after its keyword."),
            row(),
        ));
    }
    for (position, entry) in scopes.into_iter().enumerate() {
        rows.push(scope_row(
            bridge,
            k,
            &format!("extension-{index}-scope-{position}"),
            extension,
            entry,
        ));
    }
    rows
}

fn build_row(k: &Kit, index: usize, extension: &Listed, blocked: bool) -> El {
    let id = extension.package.clone();
    let revision = extension.revision.clone();
    let content = revision.content();
    let digest = content.strip_prefix("blake3:").unwrap_or(content);
    let (title, detail, action) = if blocked {
        (
            "Blocked on this Mac",
            format!("Build {digest:.12} stays blocked across reinstalls. Unblocking leaves it off."),
            "Unblock This Build",
        )
    } else {
        (
            "Installed build",
            format!(
                "Blocking {digest:.12} stops this build and clears local permissions. Other builds can still run."
            ),
            "Block This Build",
        )
    };
    let button = Button::new(action)
        .variant(ButtonVariant::Outline)
        .on_press(move |s: &mut Prefs| {
            if let Some(bridge) = &s.access {
                s.extension_problem = bridge
                    .set_blocked(&id, &revision, !blocked)
                    .err()
                    .map(|e| e.to_string());
                if s.extension_problem.is_none() {
                    s.forget_history();
                }
            }
        })
        .build(k)
        .key(format!("extension-{index}-block"));
    setting(k, &icons::INFO, title, Some(&detail), button)
}

fn allow_label(scope: &Scope) -> &'static str {
    match scope {
        _ if scope.needs_pick() => "Choose…",
        Scope::Exec { background: true, .. } => "Allow Background Runs",
        Scope::Exec { .. } => "Allow Command",
        Scope::Script { .. } => "Allow Script",
        _ => "Allow",
    }
}

fn scope_row(bridge: &Bridge, k: &Kit, key: &str, extension: &Listed, entry: ScopeEntry) -> El {
    let ScopeEntry {
        scope,
        state,
        description,
        permission,
        review,
    } = entry;
    let (label, variant) = match state {
        ConsentState::Granted(GrantSource::Local) => ("Allowed", BadgeVariant::Accent),
        ConsentState::Granted(GrantSource::Base) => ("Allowed by config", BadgeVariant::Accent),
        ConsentState::Granted(GrantSource::Bundled) => ("Built in", BadgeVariant::Accent),
        ConsentState::Revoked => ("Revoked", BadgeVariant::Neutral),
        ConsentState::DeniedByBase => ("Denied by config", BadgeVariant::Neutral),
        ConsentState::Changed => ("Changed", BadgeVariant::Neutral),
        ConsentState::Undecided => ("Not allowed", BadgeVariant::Neutral),
    };
    let badge = Badge::new(label)
        .variant(variant)
        .build(k)
        .key(format!("{key}-state"));
    let mut controls = row().gap(8.0).center_y().child(badge);
    let id = extension.package.clone();
    let granted = matches!(state, ConsentState::Granted(_));
    if granted {
        let scope_key = scope.key();
        controls = controls.child(
            Button::new("Revoke")
                .variant(ButtonVariant::Outline)
                .on_press(move |s: &mut Prefs| s.revoke(&id, &scope_key))
                .build(k)
                .key(format!("{key}-revoke")),
        );
        if let Some(permission) = permission
            && bridge.os_access(permission) != OsAccess::Allowed
        {
            controls = controls.child(request_access_button(k, &format!("{key}-request"), permission));
        }
    } else if state != ConsentState::DeniedByBase
        && bridge.is_enabled(&extension.package)
        && bridge.revision(&extension.package).as_ref() == Some(&extension.revision)
    {
        let revision = extension.revision.clone();
        let scope_for_allow = scope.clone();
        controls = controls.child(
            Button::new(allow_label(&scope))
                .on_press(move |s: &mut Prefs| s.allow(&id, &revision, &scope_for_allow))
                .build(k)
                .key(format!("{key}-allow")),
        );
    }
    if matches!(scope, Scope::Storage { .. }) {
        let id = extension.package.clone();
        controls = controls.child(
            Button::new("Delete Data")
                .variant(ButtonVariant::Outline)
                .on_press(move |s: &mut Prefs| s.delete_extension_data(&id))
                .build(k)
                .key(format!("{key}-delete-data")),
        );
    }
    let mut detail = scope.key().to_string();
    if let Some(permission) = permission {
        detail.push_str(&format!(" · Also needs macOS {} access", permission.name()));
    }
    for input in dupin_extension_bridge::exec_inputs(&scope) {
        detail.push_str(&format!(" · input {{{input}}} is one line of text"));
    }
    if !granted
        && state != ConsentState::DeniedByBase
        && let Some(note) = storage_note(bridge, &extension.package, &scope)
    {
        detail.push_str(&format!(" · {note}"));
    }
    stacked(
        k,
        glyph(&scope),
        &capitalized(&description),
        &detail,
        review.as_ref(),
        granted,
        controls,
    )
}

fn stacked(
    k: &Kit,
    glyph: &'static Icon,
    label: &str,
    detail: &str,
    review: Option<&Review>,
    granted: bool,
    controls: El,
) -> El {
    let warning = |review: &Review| {
        text(&review.warning)
            .font(k.ty.ui_medium)
            .color(k.c.text_base)
            .wrap()
    };
    row()
        .w_full()
        .px(ROW_PX)
        .py(10.0)
        .gap(12.0)
        .label(label)
        .child(icon(glyph, 16.0).color(k.c.icon_base).mt(2.0))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .children(review.filter(|_| !granted).map(warning))
                .child(text(label.to_owned()).font(k.ty.ui).color(k.c.text_base).wrap())
                .child(
                    text(detail.to_owned())
                        .font(DESCRIPTION)
                        .color(k.c.text_muted)
                        .wrap(),
                )
                .child(controls.mt(6.0).flex_wrap())
                .children(review.filter(|_| granted).map(warning)),
        )
}

fn status(extension: &Listed, enabled: bool, runs: bool) -> String {
    let origin = match extension.kind {
        Kind::Bundled => "Bundled with Dupin",
        Kind::Copy => "Your copy of a bundled extension, unchanged",
        Kind::Modified => "Replaces a bundled extension of the same name, without its grants",
        Kind::User => "From the extensions folder",
    };
    let Some(keyword) = extension.keyword.as_deref().filter(|_| !extension.built_in) else {
        return match (runs, extension.registered, enabled) {
            (false, ..) => format!("{origin}. Off, so its built-in command isn't available."),
            (true, false, _) => format!("{origin}. Not answering: its built-in command is off in Settings."),
            (true, true, true) => {
                format!("{origin}. Answers its built-in command; it can use what you allow below.")
            }
            (true, true, false) => format!("{origin}. Turn it on before it can answer its built-in command."),
        };
    };
    match (runs, extension.registered, enabled) {
        (false, ..) => format!("{origin}. Off."),
        (true, false, _) => format!("{origin}. Not answering: another command already uses {keyword}."),
        (true, true, true) => {
            format!("{origin}. Type {keyword} then Space; it can use what you allow below.")
        }
        (true, true, false) => {
            format!("{origin}. Type {keyword} then Space to turn it on before it can see your query.")
        }
    }
}

fn request_access_button(k: &Kit, key: &str, permission: OsPermission) -> El {
    Button::new("Request Access")
        .on_press(move |s: &mut Prefs| s.request_os_access(permission))
        .build(k)
        .key(key.to_owned())
}

fn glyph(scope: &Scope) -> &'static Icon {
    match scope {
        Scope::Http { .. } => &icons::SEARCH,
        Scope::Files { .. } => &icons::FOLDER,
        Scope::Exec { .. } | Scope::Script { .. } => &icons::KEYBOARD,
        Scope::Storage { .. } => &icons::FILES,
        Scope::StorageSync => &icons::CLOUD,
        Scope::Clipboard { .. } => &icons::CLIPBOARD,
        Scope::Dictionary => &icons::LANGUAGES,
        Scope::Calculator => &icons::CALCULATOR,
        Scope::Snippets => &icons::QUOTE,
        Scope::Calendar { .. } => &icons::CALENDAR,
        Scope::Contacts { .. } => &icons::CONTACTS,
        Scope::Reminders { .. } | Scope::RemindersComplete => &icons::CHECKLIST,
        Scope::Windows { .. } | Scope::Context { .. } | Scope::Apps { .. } | Scope::Audio { .. } => {
            &icons::PANEL
        }
        Scope::Bluetooth { .. } => &icons::BLUETOOTH,
        Scope::Rows { .. } | Scope::Query => &icons::SEARCH,
    }
}

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

pub(super) fn shown_path(path: &std::path::Path) -> String {
    tilde(&path.to_string_lossy())
}

impl Prefs {
    pub(super) fn load_managed_extensions(&mut self) {
        if self.extension_manager_busy {
            return;
        }
        self.extension_manager_busy = true;
        self.extension_manager_progress = Some("Checking installed extensions…".into());
        let me = self.me.clone();
        std::thread::spawn(move || {
            let result = crate::extension_install::installer()
                .map_err(|error| error.to_string())
                .and_then(|(installer, _)| installer.list().map_err(|error| error.to_string()));
            me.update(move |s, _| {
                s.extension_manager_busy = false;
                match result {
                    Ok(packages) => {
                        s.managed_extensions = packages;
                        s.managed_extensions_loaded = true;
                        s.extension_manager_problem = None;
                    }
                    Err(problem) => s.extension_manager_problem = Some(problem),
                }
            });
        });
    }

    fn merge_extension_updates(&mut self, fresh: Vec<(String, String)>) {
        for (name, status) in fresh {
            match self
                .extension_updates
                .iter_mut()
                .find(|(known, _)| *known == name)
            {
                Some(entry) => entry.1 = status,
                None => self.extension_updates.push((name, status)),
            }
        }
        let installed = &self.managed_extensions;
        self.extension_updates
            .retain(|(name, _)| installed.iter().any(|package| package.name == *name));
    }

    pub(super) fn check_extension_updates(&mut self) {
        if self.extension_manager_busy {
            return;
        }
        self.extension_manager_busy = true;
        self.extension_manager_problem = None;
        let me = self.me.clone();
        std::thread::spawn(move || {
            let result = crate::extension_install::installer()
                .map_err(|error| error.to_string())
                .and_then(|(installer, _)| {
                    let packages = installer.list().map_err(|error| error.to_string())?;
                    let progress_me = me.clone();
                    let updates = installer
                        .check_updates(None, move |name| {
                            let message = format!("Checking {name} for updates…");
                            progress_me.update(move |s, _| {
                                s.extension_manager_progress = Some(message);
                            });
                        })
                        .map_err(|error| error.to_string())?
                        .into_iter()
                        .map(|(name, result)| {
                            let status = match result {
                                Ok(true) => "Update available".to_owned(),
                                Ok(false) => "Up to date".to_owned(),
                                Err(error) if error.code == "local-source" => {
                                    "From a local folder; there is no remote update to check".to_owned()
                                }
                                Err(error) => error.to_string(),
                            };
                            (name, status)
                        })
                        .collect();
                    Ok((packages, updates))
                });
            me.update(move |s, _| {
                s.extension_manager_busy = false;
                s.extension_manager_progress = None;
                match result {
                    Ok((packages, updates)) => {
                        s.managed_extensions = packages;
                        s.managed_extensions_loaded = true;
                        s.merge_extension_updates(updates);
                        s.extension_manager_problem = None;
                    }
                    Err(problem) => s.extension_manager_problem = Some(problem),
                }
            });
        });
    }

    pub(super) fn update_extensions(&mut self, name: Option<String>) {
        if self.extension_manager_busy {
            return;
        }
        self.extension_manager_busy = true;
        self.extension_manager_progress = Some("Preparing package update…".into());
        self.extension_manager_problem = None;
        let me = self.me.clone();
        std::thread::spawn(move || {
            let result = crate::extension_install::installer()
                .map_err(|error| error.to_string())
                .and_then(|(installer, bundled)| {
                    let taken = crate::extension_install::routed_keywords(bundled);
                    let progress_me = me.clone();
                    let outcomes = installer
                        .update_with_progress(name.as_deref(), &taken, move |name| {
                            let message = format!("Updating {name}…");
                            progress_me.update(move |s, _| {
                                s.extension_manager_progress = Some(message);
                            });
                        })
                        .map_err(|error| error.to_string())?;
                    let statuses: Vec<_> = outcomes
                        .into_iter()
                        .map(|(name, result)| {
                            let status = match result {
                                Ok(change) if change.unchanged() => {
                                    format!("Up to date · {}", change.entry.version)
                                }
                                Ok(change) => format!("Updated · {}", change.entry.version),
                                Err(error) => format!("Update failed: {error}"),
                            };
                            (name, status)
                        })
                        .collect();
                    let packages = installer.list().map_err(|error| error.to_string())?;
                    Ok((packages, statuses))
                });
            me.update(move |s, _| {
                s.extension_manager_busy = false;
                s.extension_manager_progress = None;
                match result {
                    Ok((packages, statuses)) => {
                        s.managed_extensions = packages;
                        s.managed_extensions_loaded = true;
                        s.merge_extension_updates(statuses);
                        s.extension_manager_problem = None;
                    }
                    Err(problem) => s.extension_manager_problem = Some(problem),
                }
            });
        });
    }

    pub(crate) fn reflect_text_preferences(&mut self, preferences: Vec<TextPreference>) {
        let mut previous = std::mem::take(&mut self.extension_browser.fields);
        self.extension_browser.fields = preferences
            .into_iter()
            .map(|preference| {
                let edit = previous
                    .iter()
                    .position(|Field { preference: old, .. }| {
                        old.package == preference.package
                            && old.name == preference.name
                            && old.saved == preference.saved
                    })
                    .map(|index| previous.swap_remove(index).edit)
                    .unwrap_or_else(|| TextEdit::new(&preference.saved));
                Field { preference, edit }
            })
            .collect();
    }

    pub(super) fn extensions_key(&mut self, ev: &KeyEvent, tx: &mut Tx, selection_shown: bool) -> bool {
        match ev.key {
            Key::Command('f') => tx.focus("extension-search", false),
            Key::Escape if !self.extension_browser.query.text.is_empty() => {
                self.extension_browser.query = TextEdit::new("");
                self.extension_browser.query.focused = true;
                self.reveal_extension(tx, selection_shown);
            }
            Key::Down | Key::Up if selection_shown => {
                let shown = shown(self);
                if shown.is_empty() {
                    return true;
                }
                let at =
                    selected(self, &shown).and_then(|(index, _)| shown.iter().position(|&(i, _)| i == index));
                let next = match (ev.key == Key::Down, at) {
                    (true, Some(i)) => (i + 1).min(shown.len() - 1),
                    (false, Some(i)) => i.saturating_sub(1),
                    _ => 0,
                };
                let (index, extension) = shown[next];
                self.extension_browser.selected = Some(extension.package.clone());
                tx.scroll_into_view(format!("extension-{index}"));
            }
            _ => return false,
        }
        true
    }

    fn reveal_extension(&mut self, tx: &mut Tx, scroll_selection_into_view: bool) {
        let Some((index, extension)) = selected(self, &shown(self)) else {
            return;
        };
        self.extension_browser.selected = Some(extension.package.clone());
        if scroll_selection_into_view {
            tx.scroll_into_view(format!("extension-{index}"));
        }
    }

    pub fn reflect_extension_access(&mut self, bridge: Bridge) {
        self.access = Some(bridge);
    }

    pub(super) fn extension_consumers(&self, permission: dupin_mac::privacy::Permission) -> Vec<String> {
        let mut names: Vec<String> = self
            .consumers(permission)
            .into_iter()
            .map(|consumer| {
                let name = name_of(self, &consumer.package);
                if consumer.granted && consumer.enabled {
                    name
                } else {
                    format!("{name} (not allowed)")
                }
            })
            .collect();
        names.sort();
        names.dedup();
        names
    }

    pub(super) fn extension_use(&self, permission: dupin_mac::privacy::Permission) -> ExtensionUse {
        let consumers = self.consumers(permission);
        if consumers
            .iter()
            .any(|consumer| consumer.enabled && consumer.granted)
        {
            ExtensionUse::InUse
        } else if consumers.iter().any(|consumer| consumer.enabled) {
            ExtensionUse::NotAllowed
        } else {
            ExtensionUse::Off
        }
    }

    fn consumers(
        &self,
        permission: dupin_mac::privacy::Permission,
    ) -> Vec<dupin_extension_bridge::OsConsumer> {
        let Some(bridge) = &self.access else {
            return Vec::new();
        };
        bridge
            .os_consumers()
            .into_iter()
            .filter(|consumer| dupin_mac::privacy::Permission::of(consumer.permission) == permission)
            .filter(|consumer| {
                self.extensions
                    .0
                    .iter()
                    .any(|listed| listed.package == consumer.package)
            })
            .collect()
    }

    pub fn show_extensions(&mut self, id: PackageId, tx: &mut Tx) {
        self.show(super::Page::Extensions);
        if let Some(extension) = self.extensions.0.iter().find(|extension| extension.package == id) {
            if !matches(self, extension, &self.extension_browser.query.text) {
                self.extension_browser.query = TextEdit::new("");
            }
            self.extension_browser.selected = Some(id.clone());
            self.reveal_extension(tx, true);
        }
        let waiting = self.access.as_ref().and_then(|bridge| {
            bridge
                .pending(None)
                .iter()
                .position(|request| request.package == id)
        });
        match waiting {
            Some(index) => tx.scroll_into_view(format!("pending-{index}-deny")),
            None => {
                if let Some((index, _)) = selected(self, &shown(self)) {
                    let control = if self.access.as_ref().is_some_and(|bridge| bridge.is_blocked(&id)) {
                        "block"
                    } else {
                        "enabled"
                    };
                    tx.scroll_into_view(format!("extension-{index}-{control}"));
                }
            }
        }
    }

    fn allow(&mut self, id: &PackageId, revision: &dupin_extension_bridge::Revision, scope: &Scope) {
        let Some(bridge) = self.access.clone() else { return };
        let binding = match scope {
            _ if !scope.needs_pick() => None,
            Scope::Files { name, kind, .. } => {
                let kind = match kind {
                    dupin_extension_bridge::FilesKind::File => dupin_mac::pick::Kind::File,
                    dupin_extension_bridge::FilesKind::Directory => dupin_mac::pick::Kind::Folder,
                };
                match pick(kind, &format!("Choose what “{name}” may read")) {
                    Some(path) => Some(path),
                    None => return,
                }
            }
            Scope::Exec { name, .. } => match pick(
                dupin_mac::pick::Kind::Program,
                &format!("Choose the program “{name}” runs"),
            ) {
                Some(path) => Some(path),
                None => return,
            },
            _ => None,
        };
        let picked = binding.as_deref().map(shown_path);
        let result = bridge.allow(id, revision, scope, binding);
        if result.is_ok() {
            self.forget_history();
        }
        self.extension_problem = match result {
            Ok(()) => picked.map(|path| format!("Allowed {path}.")),
            Err(error) => Some(error.to_string()),
        };
    }

    fn revoke(&mut self, id: &PackageId, key: &dupin_extension_bridge::ScopeKey) {
        let Some(bridge) = self.access.clone() else { return };
        let result = bridge.revoke(id, key);
        if result.is_ok() {
            self.forget_history();
        }
        self.extension_problem = match result {
            Ok(()) if *key == dupin_extension_bridge::ScopeKey::Storage => Some(format!(
                "Revoked. {}'s stored data is kept until you delete it or remove the extension.",
                name_of(self, id)
            )),
            Ok(()) => None,
            Err(error) => Some(error.to_string()),
        };
    }

    fn delete_extension_data(&mut self, id: &PackageId) {
        let Some(bridge) = self.access.clone() else { return };
        let (id, origin) = (id.clone(), bridge.origin(id));
        self.extension_problem = Some(format!("Deleting {}'s stored data.", name_of(self, &id)));
        self.forget_history();
        std::thread::spawn(move || {
            if let Err(failure) = bridge.delete_data(&id, origin) {
                crate::log::warn(&format!("couldn't delete {id}'s stored data: {failure}"));
            }
        });
    }

    fn set_extension_enabled(
        &mut self,
        id: &PackageId,
        revision: &dupin_extension_bridge::Revision,
        enabled: bool,
    ) {
        let Some(bridge) = self.access.clone() else { return };
        self.extension_problem = bridge
            .set_enabled_for(id, revision, enabled)
            .err()
            .map(|error| error.to_string());
        if self.extension_problem.is_none() {
            self.forget_history();
        }
        if enabled && self.extension_problem.is_none() {
            for permission in os_access_to_request(&bridge, id) {
                self.request_os_access(permission);
            }
        }
    }

    fn request_os_access(&mut self, permission: OsPermission) {
        if cfg!(test) || rune::tooling::is_headless() {
            return;
        }
        match permission {
            OsPermission::Calendars | OsPermission::Reminders | OsPermission::Contacts => {
                self.prompts
                    .request(dupin_mac::privacy::Permission::of(permission));
            }
            OsPermission::Pasteboard => {
                std::thread::spawn(dupin_mac::clipboard::request_access);
            }
            OsPermission::Accessibility => crate::extensions::access::request_accessibility(),
            OsPermission::Bluetooth => crate::extensions::access::request_bluetooth(),
        }
        self.refresh_permissions();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ExtensionUse {
    InUse,
    NotAllowed,
    Off,
}

fn os_access_to_request(bridge: &Bridge, id: &PackageId) -> Vec<OsPermission> {
    if !bridge.ships_off(id) {
        return Vec::new();
    }
    let mut permissions: Vec<_> = bridge
        .scopes(id)
        .into_iter()
        .filter(|entry| matches!(entry.state, ConsentState::Granted(_)))
        .filter_map(|entry| entry.permission)
        .filter(|permission| bridge.os_access(*permission) == OsAccess::NotDetermined)
        .collect();
    permissions.sort();
    permissions.dedup();
    permissions
}

pub(super) fn pick(kind: dupin_mac::pick::Kind, message: &str) -> Option<std::path::PathBuf> {
    if cfg!(test) || rune::tooling::is_headless() {
        return None;
    }
    dupin_mac::pick::choose(kind, message)
}

pub(super) fn problem(s: &Prefs, k: &Kit) -> Option<El> {
    s.extension_problem.as_deref().map(|problem| {
        col().key("extension-problem").w_full().px(ROW_PX).child(
            text(problem.to_owned())
                .font(DESCRIPTION)
                .color(k.c.text_base)
                .wrap(),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_says_whether_its_keyword_reaches_it_and_what_it_may_use() {
        let listed = |registered| Listed {
            revision: dupin_extension_bridge::Revision::new("blake3:fixture").unwrap(),
            package: PackageId::new("help").unwrap(),
            title: "Help".into(),
            keyword: Some("help".into()),
            icon: None,
            kind: Kind::User,
            registered,
            main_search: false,
            built_in: false,
        };
        assert_eq!(
            status(&listed(true), true, true),
            "From the extensions folder. Type help then Space; it can use what you allow below."
        );
        assert_eq!(
            status(&listed(true), false, true),
            "From the extensions folder. Type help then Space to turn it on before it can see your query."
        );
        assert_eq!(
            status(&listed(false), true, true),
            "From the extensions folder. Not answering: another command already uses help."
        );
        assert_eq!(
            status(&listed(false), false, false),
            "From the extensions folder. Off."
        );
    }

    #[test]
    fn only_turning_on_a_package_that_ships_off_asks_macos_for_what_its_grants_need() {
        let bridge = Bridge::new(
            dupin_extension_bridge::Broker::new(Default::default(), Default::default()),
            None,
            dupin_extension_bridge::Services::none(),
        );
        let capabilities = |value| dupin_extension_bridge::Capabilities::parse(&value).unwrap();
        let revision = dupin_extension_bridge::Revision::new("blake3:fixture").unwrap();
        let bundled = PackageId::new("bundled:windows").unwrap();
        bridge.set_bundled(&bundled, revision.clone(), false);
        bridge.install(
            &bundled,
            revision.clone(),
            capabilities(serde_json::json!({ "windows": ["read", "arrange"], "dictionary": ["lookup"] })),
        );
        let calendar = PackageId::new("bundled:calendar").unwrap();
        bridge.set_bundled(&calendar, revision.clone(), true);
        bridge.install(
            &calendar,
            revision.clone(),
            capabilities(
                serde_json::json!({ "calendar": { "access": ["read"], "pastDays": 1, "futureDays": 1 } }),
            ),
        );
        let user = PackageId::new("arranger").unwrap();
        bridge.install(
            &user,
            revision.clone(),
            capabilities(serde_json::json!({ "windows": ["arrange"] })),
        );
        let granted = PackageId::new("reader").unwrap();
        bridge.install(
            &granted,
            revision.clone(),
            capabilities(
                serde_json::json!({ "calendar": { "access": ["read"], "pastDays": 1, "futureDays": 1 } }),
            ),
        );
        bridge.set_enabled(&granted, true).unwrap();
        for entry in bridge.scopes(&granted) {
            bridge.allow(&granted, &revision, &entry.scope, None).unwrap();
        }
        assert_eq!(
            os_access_to_request(&bridge, &bundled),
            [OsPermission::Accessibility]
        );
        assert!(
            os_access_to_request(&bridge, &user).is_empty(),
            "an extension that holds no grant asks for nothing"
        );
        assert!(
            os_access_to_request(&bridge, &calendar).is_empty(),
            "a built-in command's own setting asks for its package"
        );
        assert!(
            os_access_to_request(&bridge, &granted).is_empty(),
            "any other extension asks through Request Access"
        );
        bridge.set_os_access(OsPermission::Accessibility, OsAccess::Denied);
        assert!(
            os_access_to_request(&bridge, &bundled).is_empty(),
            "a decision macOS already holds is changed in System Settings"
        );
    }

    #[test]
    fn a_built_in_row_says_its_command_is_what_answers() {
        let listed = |kind, registered| Listed {
            revision: dupin_extension_bridge::Revision::new("blake3:fixture").unwrap(),
            package: PackageId::new("bundled:calendar").unwrap(),
            title: "Calendar".into(),
            keyword: Some("cal".into()),
            icon: None,
            kind,
            registered,
            main_search: false,
            built_in: true,
        };
        assert_eq!(
            status(&listed(Kind::Bundled, true), true, true),
            "Bundled with Dupin. Answers its built-in command; it can use what you allow below."
        );
        assert_eq!(
            status(&listed(Kind::Copy, false), true, true),
            "Your copy of a bundled extension, unchanged. Not answering: its built-in command is off in Settings."
        );
        assert_eq!(
            status(&listed(Kind::Modified, true), false, true),
            "Replaces a bundled extension of the same name, without its grants. Turn it on before it can answer its built-in command."
        );
        assert_eq!(
            status(&listed(Kind::Bundled, true), true, false),
            "Bundled with Dupin. Off, so its built-in command isn't available."
        );
    }
}
