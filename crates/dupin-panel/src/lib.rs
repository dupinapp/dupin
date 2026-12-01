//! The launcher's frame, query field and text results. The host supplies the session, input
//! handlers and platform artwork.

mod header;
mod results;
mod theme;

use rune::{Color, El, SystemMaterial, col, effect};

pub use header::{HEADER_H, header, hint_row, mode_chip, query_field};
pub use results::{
    LIST_PAD, RowLabels, list_order, matched_text, result_row, results_box, row_key, text_row, visible_rows,
    windowed_results,
};
pub use theme::{INLINE, Icons, ResolvedTheme, SymbolSize, divider};

/// How much of the theme's card colour covers the glass.
const FROST: f32 = 0.45;

pub fn panel(radius: f32, theme: &ResolvedTheme, room: Option<f32>, grows_up: bool, content: El) -> El {
    let mut root = col().w_full();
    if let Some(room) = room {
        // Taller than the room, Rune moves the window into the display, and the field with it.
        root = root.max_h(room);
    }
    // Headless and opaque windows draw the same card in place of Liquid Glass.
    root.child(towards_field(
        col()
            .key("panel")
            .w_full()
            .shrink()
            .min_h(0.0)
            .radius(radius)
            .continuous_corners()
            .fill(theme.card)
            .system_material(SystemMaterial::Glass)
            .child(content),
        grows_up,
    ))
}

pub fn launcher(
    radius: f32,
    theme: &ResolvedTheme,
    dark: bool,
    backdrop: Option<u32>,
    grows_up: bool,
    parts: Vec<El>,
) -> El {
    // A light frost over the glass keeps text readable over whatever is behind the panel.
    let ink = if dark { Color::WHITE } else { Color::BLACK };
    let mut panel = col()
        .key("frost")
        .w_full()
        .shrink()
        .min_h(0.0)
        .radius(radius)
        .continuous_corners()
        .clip_rounded(radius)
        .fill(theme.card.alpha(FROST))
        .border(1.0, ink.alpha(0.08));
    if let Some(mark) = backdrop {
        let accent = theme.accent;
        panel = panel.child(
            effect(mark)
                .key("backdrop")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .effect_data([accent.r, accent.g, accent.b, if dark { 1.0 } else { 0.0 }]),
        );
    }
    towards_field(panel, grows_up).children(parts)
}

/// Packs `column` against the field, so what doesn't fit is cut on the far side, never over it.
fn towards_field(column: El, grows_up: bool) -> El {
    if grows_up { column.justify_end() } else { column }
}

#[cfg(test)]
mod tests {
    use dupin_core::{CommandId, CommandRegistry, CommandSpec, History, QueryPresentation, Session};
    use rune::{Cx, Env, Runtime, el};

    use super::*;

    const ROOM: f32 = 621.0;

    /// What the panel shows past its field.
    #[derive(Clone, Copy)]
    enum Body {
        List,
        Rigid,
        Short,
        /// A column taller than the room, handed to the panel as the picker hands its own.
        Picker,
    }

    struct Case {
        room: Option<f32>,
        grows_up: bool,
        body: Body,
    }

    fn theme() -> ResolvedTheme {
        ResolvedTheme::new(&dupin_core::config::Theme::default(), false)
    }

    fn session() -> Session {
        let apps = CommandId::new("apps.search").unwrap();
        let mut commands = CommandRegistry::new(apps.clone(), None);
        commands
            .register(CommandSpec::new(
                apps,
                20,
                QueryPresentation {
                    placeholder: "Search apps".into(),
                    chip: None,
                    empty_hint: None,
                    no_results_hint: None,
                    show_searching: false,
                    backdrop: 0.0,
                },
            ))
            .unwrap();
        Session::new(History::default(), commands).unwrap()
    }

    fn view(case: &Case, _: &mut Cx<Case>) -> El {
        let t = theme();
        let grows_up = case.grows_up;
        let field = el().key("field").w_full().h(HEADER_H);
        let body = match case.body {
            Body::List => {
                let rows = (0..20)
                    .map(|i| el().key(format!("row-{i}")).w_full().h(52.0))
                    .collect();
                windowed_results(&session(), 520.0, 52.0, grows_up, rows, |l| l, |s| s)
                    .shrink()
                    .min_h(0.0)
            }
            Body::Rigid => el().key("body").w_full().h(800.0),
            Body::Short => el().key("body").w_full().h(200.0),
            Body::Picker => {
                let parts = list_order(vec![field, el().w_full().h(800.0)], grows_up);
                return panel(16.0, &t, case.room, grows_up, col().w_full().children(parts));
            }
        };
        let notice = el().key("notice").w_full().h(43.0);
        let parts = list_order(vec![field, notice, divider(&t).key("divider"), body], grows_up);
        panel(
            16.0,
            &t,
            case.room,
            grows_up,
            launcher(16.0, &t, false, None, grows_up, parts),
        )
    }

    /// Lays `case` out in a window taller than `ROOM`, and returns each key's rect.
    fn layout(room: Option<f32>, grows_up: bool, body: Body, keys: &[&str]) -> Vec<[f32; 4]> {
        let case = Case { room, grows_up, body };
        let mut rt = Runtime::new(case, view, (680.0, 1000.0), Env::new(true, 1.0));
        rt.frame(0.0);
        keys.iter()
            .map(|key| rt.presented(key).unwrap_or_else(|| panic!("{key} is drawn")).0)
            .collect()
    }

    /// The height the window asks for when it fits its content, as a headless run sizes it.
    fn requested_height(room: Option<f32>, grows_up: bool, body: Body) -> f32 {
        let tree = std::env::temp_dir().join(format!(
            "dupin-panel-{}-{room:?}-{grows_up}-{}.json",
            std::process::id(),
            body as u8
        ));
        rune::App::new(rune::AppSpec::new(
            "Panel",
            (680.0, HEADER_H),
            || unreachable!(),
            view,
        ))
        .init(move || Case { room, grows_up, body })
        .args(["--tree".to_owned(), tree.display().to_string()])
        .fit_content_height()
        .try_run()
        .unwrap();
        let json = std::fs::read(&tree).unwrap();
        std::fs::remove_file(&tree).unwrap();
        let tree: serde_json::Value = serde_json::from_slice(&json).unwrap();
        tree["viewport"][1].as_f64().unwrap() as f32
    }

    fn assert_field_holds_its_edge(panel: [f32; 4], field: [f32; 4], grows_up: bool) {
        if grows_up {
            assert_eq!(
                field[1] + field[3],
                panel[1] + panel[3],
                "the field keeps the bottom edge"
            );
        } else {
            assert_eq!(field[1], panel[1], "the field keeps the top edge");
        }
    }

    #[test]
    fn a_panel_short_of_room_scrolls_its_list_and_keeps_its_field() {
        for grows_up in [false, true] {
            let [panel, field, scroll] =
                layout(Some(ROOM), grows_up, Body::List, &["panel", "field", "scroll"])[..]
            else {
                unreachable!()
            };
            assert_eq!(panel[3], ROOM, "grows_up {grows_up}");
            assert_eq!(
                scroll[3],
                ROOM - HEADER_H - 43.0 - 1.0 - 2.0 * LIST_PAD,
                "grows_up {grows_up}"
            );
            assert_field_holds_its_edge(panel, field, grows_up);
        }
    }

    #[test]
    fn rigid_overflow_is_cut_away_from_the_field() {
        for grows_up in [false, true] {
            let keys = ["panel", "field", "notice", "divider", "body"];
            let [panel, field, notice, divider, body] = layout(Some(ROOM), grows_up, Body::Rigid, &keys)[..]
            else {
                unreachable!()
            };
            assert_eq!(panel[3], ROOM, "grows_up {grows_up}");
            assert_field_holds_its_edge(panel, field, grows_up);
            for part in [notice, divider] {
                assert!(
                    part[1] >= panel[1] && part[1] + part[3] <= panel[1] + panel[3],
                    "grows_up {grows_up}: {part:?} lies inside {panel:?}"
                );
            }
            if grows_up {
                assert_eq!(body[1] + body[3], divider[1], "the body ends at the divider");
            } else {
                assert_eq!(body[1], divider[1] + divider[3], "the body starts at the divider");
            }
            assert_eq!(body[3], 800.0, "the body keeps its height");

            let [panel, field] = layout(Some(ROOM), grows_up, Body::Picker, &["panel", "field"])[..] else {
                unreachable!()
            };
            assert_eq!(panel[3], ROOM, "grows_up {grows_up}");
            assert_field_holds_its_edge(panel, field, grows_up);
        }
    }

    #[test]
    fn the_window_asks_for_no_more_than_the_room() {
        for grows_up in [false, true] {
            for (body, natural) in [(Body::List, 640.0), (Body::Rigid, 908.0), (Body::Picker, 864.0)] {
                assert_eq!(
                    requested_height(None, grows_up, body),
                    natural,
                    "grows_up {grows_up}"
                );
                assert_eq!(
                    requested_height(Some(ROOM), grows_up, body),
                    ROOM,
                    "grows_up {grows_up}"
                );
            }
            for room in [None, Some(ROOM)] {
                assert_eq!(
                    requested_height(room, grows_up, Body::Short),
                    308.0,
                    "grows_up {grows_up}"
                );
            }
        }
    }

    #[test]
    fn a_panel_that_fits_is_unchanged() {
        let keys = ["panel", "frost", "field", "notice", "body"];
        for grows_up in [false, true] {
            assert_eq!(
                layout(Some(ROOM), grows_up, Body::Short, &keys),
                layout(None, grows_up, Body::Short, &keys),
                "grows_up {grows_up}"
            );
        }
    }
}
