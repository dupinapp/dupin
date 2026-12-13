#![cfg(target_os = "windows")]

use dupin_win::apps::{App as WindowsApp, discover};
use rune::tok::{self, type_};
use rune::{
    Align, App, AppSpec, Cx, DisplayTarget, El, ImageCache, Key, KeyEvent, OverlayPlacement, ScreenEdge,
    TextEdit, Tx, Waker, WindowOptions, WindowSpec, col, el, row, text, text_input,
};

const ICON_SIZE: f32 = 24.0;

struct Launcher {
    query: TextEdit,
    apps: Vec<WindowsApp>,
    selected: usize,
    window: rune::AppHandle<Launcher>,
    icons: Option<ImageCache>,
}

impl Launcher {
    fn matches(&self) -> Vec<usize> {
        let query = self.query.text.to_lowercase();
        if query.is_empty() {
            return Vec::new();
        }
        self.apps
            .iter()
            .enumerate()
            .filter(|(_, app)| app.name.to_lowercase().contains(&query))
            .map(|(index, _)| index)
            .take(8)
            .collect()
    }

    fn setup(&mut self, waker: Waker) {
        self.icons = Some(ImageCache::new(waker));
    }

    fn icon(&self, app: &WindowsApp) -> El {
        let slot = el().size(ICON_SIZE, ICON_SIZE);
        match &self.icons {
            Some(cache) => {
                let image = cache.app_icon(&app.icon, ICON_SIZE);
                slot.pixels(image.pixels())
            }
            None => slot,
        }
    }

    fn open_selected(&mut self, tx: &mut Tx) {
        if let Some(index) = self.matches().get(self.selected).copied() {
            if let Err(error) = self.apps[index].launch() {
                eprintln!("{error}");
            }
        }
        tx.close_window();
    }
}

fn view(state: &Launcher, _: &mut Cx<Launcher>) -> El {
    let theme = tok::theme(true);
    let matches = state.matches();
    let input = text_input(&state.query, type_::BODY)
        .key("query")
        .label("Search applications")
        .single_line()
        .grow(1.0)
        .color(theme.text)
        .placeholder("Search applications", theme.text_secondary)
        .on_edit(|state: &mut Launcher| &mut state.query)
        .on_input_key(|state: &mut Launcher, event: &KeyEvent, tx: &mut Tx| {
            let count = state.matches().len();
            match event.key {
                Key::Down if count > 0 => state.selected = (state.selected + 1) % count,
                Key::Up if count > 0 => state.selected = (state.selected + count - 1) % count,
                Key::Escape => tx.close_window(),
                _ => return false,
            }
            true
        })
        .on_input_change(|state: &mut Launcher, _| state.selected = 0)
        .on_submit(Launcher::open_selected);
    let mut content = col()
        .key("panel")
        .w(560.0)
        .padding(16.0)
        .gap(10.0)
        .radius(12.0)
        .fill(theme.card)
        .border(1.0, theme.separator)
        .child(
            row()
                .h(40.0)
                .gap(10.0)
                .center_y()
                .child(text("⌕").font(type_::TITLE).color(theme.text_secondary))
                .child(input),
        );
    for (position, index) in matches.iter().enumerate() {
        let app = &state.apps[*index];
        content = content.child(
            row()
                .key(format!("app-{position}"))
                .h(32.0)
                .px(10.0)
                .gap(10.0)
                .center_y()
                .radius(6.0)
                .fill(if position == state.selected {
                    tok::accent(0, true)
                } else {
                    theme.card
                })
                .child(state.icon(app))
                .child(text(&app.name).font(type_::BODY).color(theme.text)),
        );
    }
    col().w_full().h_full().align(Align::Start).child(content)
}

fn show_panel(state: &mut Launcher, _: &mut Tx) {
    state.window.place(
        DisplayTarget::Primary,
        OverlayPlacement::Edge {
            edge: ScreenEdge::Top,
            margin: 120.0,
            align: Align::Center,
            inset: 0.0,
        },
    );
    state.window.open();
}

pub fn run() {
    let apps = discover().unwrap_or_default();
    rune::run_windows(move |_| {
        let mut query = TextEdit::new("");
        query.focused = true;
        let mut spec = AppSpec::new("Dupin", (600.0, 80.0), || unreachable!(), view);
        spec.setup = Some(Launcher::setup);
        let app = App::new(spec).windowless();
        let handle = app.handle();
        let app = app
            .init(move || Launcher {
                query,
                apps,
                selected: 0,
                window: handle,
                icons: None,
            })
            .global_shortcut("ctrl+alt+space", show_panel)
            .on_focus(|_, focused, tx| {
                if !focused {
                    tx.close_window();
                }
            });
        let options = WindowOptions {
            visible: false,
            borderless: true,
            transparent: true,
            resizable: false,
            ..Default::default()
        };
        let window: rune::AnyWindowSpec = WindowSpec::from_app("launcher", app)
            .configured_options(options.into())
            .into();
        vec![window]
    });
}
