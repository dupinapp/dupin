mod row;
use row::Row;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use dupin_core::{Action, Intent};
use gtk4::accessible::{Property, Relation, State};
use gtk4::prelude::*;
use gtk4::{
    AccessibleRole, Application, ApplicationWindow, EventControllerKey, Label, Orientation, Text, gdk, gio,
    glib, pango,
};

use crate::{Search, output};

const APP_ID: &str = "app.dupin.Wayland";
const ROWS: usize = 8;
type Apps = BTreeMap<PathBuf, gio::AppInfo>;

fn discover() -> Result<(Search, Apps), String> {
    let apps: Apps = gio::AppInfo::all()
        .into_iter()
        .filter(|app| app.should_show())
        .filter_map(|app| {
            let id = app.id()?;
            (!id.is_empty() && !id.contains('/')).then(|| (PathBuf::from(id.as_str()), app))
        })
        .collect();
    let search = Search::apps(
        apps.iter()
            .map(|(id, app)| (id.clone(), app.display_name().to_string())),
    )?;
    Ok((search, apps))
}

pub fn print_matches(query: &str) -> Result<(), String> {
    let (mut search, _) = discover()?;
    search.edit(query);
    search.wait()?;
    for item in search.session.items() {
        let id = item.id.replace(['\t', '\r', '\n'], " ");
        let title = item.display_title().replace(['\t', '\r', '\n'], " ");
        output(&format!("{id}\t{title}"))?;
    }
    Ok(())
}

struct Panel {
    search: RefCell<Search>,
    apps: Apps,
    rows: Vec<Row>,
    mode: Label,
    status: Label,
    syncing: Cell<bool>,
    composing: Cell<bool>,
    polling: Cell<bool>,
    ready: Cell<Instant>,
    picked: Cell<bool>,
}

impl Panel {
    fn render(self: &Rc<Self>, entry: &Text) {
        let search = self.search.borrow();
        let session = &search.session;
        let query = session.query();
        if entry.text() != query {
            self.syncing.set(true);
            entry.set_text(query);
            entry.set_position(-1);
            self.syncing.set(false);
        }
        let title = &session.command().presentation.placeholder;
        let mode = if search.action.is_some() {
            session
                .selected_item()
                .map(|item| item.display_title())
                .unwrap_or("Actions")
        } else if let Some(path) = session.folder() {
            path.file_name().and_then(|name| name.to_str()).unwrap_or("/")
        } else if session.command_id().as_str() == "apps.search" {
            ""
        } else {
            title.as_str()
        };
        self.mode.set_visible(!mode.is_empty());
        self.mode.set_text(mode);
        let hint = if search.action.is_some() {
            "Actions"
        } else if session.folder().is_some() {
            "Filter folder"
        } else if mode.is_empty() {
            "Search applications or press Space for files"
        } else {
            "Search"
        };
        entry.set_placeholder_text(Some(hint));
        entry.update_property(&[Property::Label(if mode.is_empty() { title } else { mode })]);
        let selected = search.action.unwrap_or_else(|| session.selected());
        let start = selected / ROWS * ROWS;
        let mut active = None;
        for (offset, row) in self.rows.iter().enumerate() {
            let index = start + offset;
            let visible = if search.busy() {
                false
            } else if search.action.is_some() {
                session
                    .selected_item()
                    .and_then(|item| item.actions.get(index))
                    .map(|action| row.action(&action.title, index == selected))
                    .is_some()
            } else {
                session
                    .items()
                    .get(index)
                    .map(|item| row.item(item, &self.apps))
                    .is_some()
            };
            let row = &row.root;
            row.set_visible(visible);
            if !visible {
                continue;
            }
            row.update_state(&[State::Selected(Some(index == selected))]);
            if index == selected {
                row.add_css_class("selected");
                active = Some(row);
            } else {
                row.remove_css_class("selected");
            }
        }
        if let Some(row) = active {
            entry.update_relation(&[Relation::ActiveDescendant(row.upcast_ref())]);
        } else {
            entry.reset_relation(gtk4::AccessibleRelation::ActiveDescendant);
        }
        let message = if search.busy() {
            self.poll(entry);
            "Reading folder…"
        } else if session.failures().next().is_some() {
            "Could not read folder"
        } else if active.is_none() {
            "No matches"
        } else {
            ""
        };
        self.message(message);
    }

    fn message(&self, text: &str) {
        self.status.set_text(text);
        self.status.set_visible(!text.is_empty());
    }

    fn poll(self: &Rc<Self>, entry: &Text) {
        if self.polling.replace(true) {
            return;
        }
        let panel = self.clone();
        let entry = entry.downgrade();
        glib::timeout_add_local(Duration::from_millis(12), move || {
            let Some(entry) = entry.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let mut search = panel.search.borrow_mut();
            while search.busy() {
                match search.receive(Duration::ZERO) {
                    Ok(()) => {}
                    Err(RecvTimeoutError::Timeout) => return glib::ControlFlow::Continue,
                    Err(RecvTimeoutError::Disconnected) => {
                        panel.message("Folder search stopped");
                        panel.polling.set(false);
                        return glib::ControlFlow::Break;
                    }
                }
            }
            drop(search);
            panel.polling.set(false);
            panel.render(&entry);
            glib::ControlFlow::Break
        });
    }

    fn launch(&self, entry: &Text, action: Action) -> Result<(), String> {
        let context = entry.display().app_launch_context();
        match action {
            Action::Open(id) if id.is_absolute() => {
                let uri = gio::File::for_path(id).uri();
                gio::AppInfo::launch_default_for_uri(&uri, Some(&context))
            }
            Action::Open(id) => self
                .apps
                .get(&id)
                .ok_or_else(|| format!("Application unavailable: {}", id.display()))?
                .launch(&[], Some(&context)),
            Action::OpenUrl(url) => gio::AppInfo::launch_default_for_uri(&url, Some(&context)),
            Action::Copy(line) => {
                output(&line)?;
                self.picked.set(true);
                return Ok(());
            }
            _ => return Err("Unavailable action".into()),
        }
        .map_err(|e| e.to_string())
    }

    fn activate(self: &Rc<Self>, entry: &Text, alternate: bool) {
        if self.composing.get() || Instant::now() < self.ready.get() {
            return;
        }
        let action = self.search.borrow_mut().activate(alternate);
        let Some(action) = action else {
            self.render(entry);
            return;
        };
        match self.launch(entry, action) {
            Ok(()) => close(entry),
            Err(error) => {
                let message = format!("Could not open: {error}");
                self.message(&message);
                eprintln!("{message}");
            }
        }
    }

    fn keys(self: &Rc<Self>, entry: &Text, key: gdk::Key, state: gdk::ModifierType) -> glib::Propagation {
        use gdk::{Key, ModifierType as Mod};
        if self.composing.get() {
            return glib::Propagation::Proceed;
        }
        let modifiers = state & gtk4::accelerator_get_default_mod_mask();
        let intent = if modifiers == Mod::CONTROL_MASK {
            match key {
                Key::k => Intent::Actions,
                Key::n => Intent::Down,
                Key::p => Intent::Up,
                Key::Return | Key::KP_Enter => {
                    self.activate(entry, true);
                    return glib::Propagation::Stop;
                }
                _ => return glib::Propagation::Proceed,
            }
        } else if modifiers.is_empty() {
            match key {
                Key::Up | Key::KP_Up => Intent::Up,
                Key::Down | Key::KP_Down => Intent::Down,
                Key::Tab => Intent::Complete,
                Key::Escape if self.search.borrow().action.is_some() => Intent::Actions,
                Key::Escape => {
                    close(entry);
                    return glib::Propagation::Stop;
                }
                Key::BackSpace if entry.text().is_empty() => Intent::Backspace,
                Key::Right
                    if entry.selection_bounds().is_none()
                        && entry.position() == i32::from(entry.text_length()) =>
                {
                    Intent::Actions
                }
                _ => return glib::Propagation::Proceed,
            }
        } else {
            return glib::Propagation::Proceed;
        };
        self.search.borrow_mut().intent(intent);
        self.render(entry);
        glib::Propagation::Stop
    }
}

fn close(entry: &Text) {
    if let Some(window) = entry.root().and_downcast::<ApplicationWindow>() {
        window.close();
    }
}

fn label(role: AccessibleRole) -> Label {
    Label::builder()
        .accessible_role(role)
        .xalign(0.0)
        .single_line_mode(true)
        .ellipsize(pango::EllipsizeMode::End)
        .build()
}

pub fn run(query: &str, picker: bool) -> Result<ExitCode, String> {
    glib::set_prgname(Some(APP_ID));
    let (mut search, apps) = if picker {
        let mut input = String::new();
        const MAX: u64 = 4 * 1024 * 1024;
        io::stdin()
            .take(MAX + 1)
            .read_to_string(&mut input)
            .map_err(|e| e.to_string())?;
        if input.len() as u64 > MAX {
            return Err("pick input exceeds 4 MiB".into());
        }
        (Search::picker(&input)?, Apps::new())
    } else {
        discover()?
    };
    search.edit(query);
    gtk4::init().map_err(|e| e.to_string())?;
    let app = Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    let panel = Rc::new(Panel {
        search: RefCell::new(search),
        apps,
        rows: (0..ROWS).map(|_| Row::new()).collect(),
        mode: label(AccessibleRole::Label),
        status: label(AccessibleRole::Status),
        syncing: Cell::new(false),
        composing: Cell::new(false),
        polling: Cell::new(false),
        ready: Cell::new(Instant::now()),
        picked: Cell::new(false),
    });
    let showing = panel.clone();
    app.connect_activate(move |app| show(app, &showing));
    let code = app.run_with_args(&["dupin-linux"]);
    Ok(if picker && !panel.picked.get() {
        ExitCode::FAILURE
    } else {
        code.into()
    })
}

fn show(app: &Application, panel: &Rc<Panel>) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Dupin Linux (Experimental)")
        .decorated(false)
        .resizable(false)
        .default_width(660)
        .build();
    let css = gtk4::CssProvider::new();
    window.add_css_class("dupin");
    css.load_from_data(include_str!("panel/style.css"));
    gtk4::style_context_add_provider_for_display(
        &WidgetExt::display(&window),
        &css,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let content = gtk4::Box::new(Orientation::Vertical, 0);
    content.add_css_class("panel");
    let header = gtk4::Box::new(Orientation::Horizontal, 12);
    header.add_css_class("header");
    let glass = gtk4::Image::from_icon_name("system-search-symbolic");
    glass.set_pixel_size(22);
    header.append(&glass);
    panel.mode.add_css_class("mode");
    panel.mode.set_max_width_chars(22);
    panel.mode.set_valign(gtk4::Align::Center);
    header.append(&panel.mode);
    let entry = Text::new();
    entry.add_css_class("query");
    entry.set_hexpand(true);
    header.append(&entry);
    content.append(&header);
    panel.status.add_css_class("status");
    let list = gtk4::Box::builder()
        .orientation(Orientation::Vertical)
        .accessible_role(AccessibleRole::ListBox)
        .build();
    entry.update_relation(&[Relation::Controls(&[list.upcast_ref()])]);
    list.add_css_class("results");
    for row in &panel.rows {
        list.append(&row.root);
    }
    content.append(&list);
    content.append(&panel.status);
    let composing = panel.clone();
    entry.connect_preedit_changed(move |_, text| composing.composing.set(!text.is_empty()));
    let editing = panel.clone();
    entry.connect_changed(move |entry| {
        if !editing.syncing.get() {
            editing.search.borrow_mut().edit(&entry.text());
            editing.render(entry);
        }
    });
    let opening = panel.clone();
    entry.connect_activate(move |entry| opening.activate(entry, false));
    let keys = EventControllerKey::new();
    keys.set_propagation_phase(gtk4::PropagationPhase::Capture);
    let handling = panel.clone();
    let field = entry.clone();
    keys.connect_key_pressed(move |_, key, _, state| handling.keys(&field, key, state));
    content.add_controller(keys);
    window.set_child(Some(&content));
    panel.status.set_visible(false);
    let (_, full_page_height, _, _) = content.measure(Orientation::Vertical, -1);
    content.set_height_request(full_page_height);
    panel.render(&entry);
    window.connect_is_active_notify(|window| {
        if !window.is_active() {
            window.close();
        }
    });
    if !panel.search.borrow().session.query().is_empty() {
        panel.ready.set(Instant::now() + Duration::from_millis(500));
    }
    window.present();
    entry.grab_focus();
}
