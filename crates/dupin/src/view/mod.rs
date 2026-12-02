mod actions;
mod detail;
mod files;
mod form;
mod header;
mod notices;
mod picker;
mod results;
mod scripts;
mod theme;

use rune::{Color, Cx, El};

use crate::ui::Ui;

use theme::divider;

pub use header::HEADER_H;
pub(crate) use results::visible_rows;
pub use results::{ListFit, list_fit, row_key, wanted_rows};
pub use theme::{ResolvedTheme, theme_preview};

pub fn view(s: &Ui, cx: &mut Cx<Ui>) -> El {
    let dark = cx.system_dark();
    let t = ResolvedTheme::new(&s.theme, dark, s.backdrop.module().is_some());
    let content = if let Some(picker) = &s.picker {
        picker::view(s, &picker.values, picker.selected)
    } else {
        launcher(s, &t, dark)
    };
    dupin_panel::panel(s.active_radius, &t, s.panel_room(), s.grows_up(), content)
}

fn from_field(s: &Ui, mut parts: Vec<El>) -> Vec<El> {
    if s.grows_up() {
        parts.reverse();
    }
    parts
}

fn launcher(s: &Ui, t: &ResolvedTheme, dark: bool) -> El {
    dupin_panel::launcher(
        s.active_radius,
        t,
        dark,
        s.backdrop.module().map(|_| crate::backdrop::MARK),
        s.grows_up(),
        from_field(s, launcher_parts(s, t, t.accent)),
    )
}

fn launcher_parts(s: &Ui, t: &ResolvedTheme, accent: Color) -> Vec<El> {
    if let Some(entry) = &s.script_entry {
        return scripts::script_arguments(s, entry, t).into();
    }
    let mut parts = vec![if s.action_screen.is_some() {
        actions::action_header(s, t, accent)
    } else {
        header::header(s, t)
    }];
    notices::panel_notices(&mut parts, s, t, accent);
    if let Some(card) = &s.script_card {
        parts.extend([
            divider(t),
            dupin_panel::towards_field(scripts::script_inline(card, t), s.grows_up()),
        ]);
        return parts;
    }
    notices::search_notices(&mut parts, s, t);
    let items = s.session.items();
    if let Some(draft) = s.form_draft() {
        parts.extend([
            divider(t),
            dupin_panel::towards_field(
                shrinking_list(form::form(draft, s.list_fit.body(), s.grows_up(), t, accent)),
                s.grows_up(),
            ),
        ]);
    } else if let Some(renaming) = s.session.renaming() {
        parts.extend([divider(t), files::rename_status(s, renaming, t)]);
    } else if s.action_screen.is_some() {
        parts.extend([divider(t), actions::action_list(s, t, accent)]);
    } else {
        let problem = header::query_problem(s);
        if !items.is_empty() && problem.is_none() {
            parts.extend([divider(t), shrinking_list(results::results(s, items, t, accent))]);
        } else if let Some(hint) = dupin_panel::hint_row(&s.session, problem, t) {
            parts.extend([divider(t), hint]);
        }
    }
    if s.session.destination().is_some() {
        parts.extend([divider(t), files::destination_hint(t)]);
    }
    parts
}

fn shrinking_list(part: El) -> El {
    part.shrink().min_h(0.0)
}
