use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;

use dupin_core::Intent;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, CssProvider, Entry, EventControllerKey, Label, Orientation, gdk, gio,
    glib, pango,
};

use super::{PLACEHOLDER, ROWS, Search};

const APP_ID: &str = "app.dupin.Wayland";

fn discover() -> (Search, BTreeMap<PathBuf, gio::AppInfo>) {
    let apps: BTreeMap<_, _> = gio::AppInfo::all()
        .into_iter()
        .filter(|app| app.should_show())
        .filter_map(|app| Some((PathBuf::from(app.id()?.as_str()), app)))
        .collect();
    let search = Search::new(
        apps.iter()
            .map(|(id, app)| (id.clone(), app.display_name().to_string())),
    );
    (search, apps)
}

pub fn print_matches(query: &str) {
    let (mut search, _) = discover();
    search.edit(query);
    for item in search.session.items() {
        println!("{}\t{}", item.id, item.display_title());
    }
}

struct Panel {
    search: RefCell<Search>,
    rows: Vec<Label>,
}

impl Panel {
    fn render(&self) {
        let search = self.search.borrow();
        let items = search.session.items();
        for (i, row) in self.rows.iter().enumerate() {
            row.set_visible(i < items.len() || i == 0);
            row.set_text(items.get(i).map_or("No matches", |item| item.display_title()));
            if i == search.session.selected() && !items.is_empty() {
                row.add_css_class("selected");
            } else {
                row.remove_css_class("selected");
            }
        }
    }
}

fn show(app: &Application) {
    if let Some(window) = app.active_window() {
        window.present();
        return;
    }

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Dupin Wayland")
        .decorated(false)
        .resizable(false)
        .default_width(520)
        .build();
    let css = CssProvider::new();
    css.load_from_data(
        "
        window { background: #181a20; color: #eceef4; }
        box.panel { padding: 10px; }
        entry { background: #242832; color: #fafbff; font-size: 19px; padding: 8px 12px; border-radius: 8px; }
        label.result { padding: 7px 12px; font-size: 15px; border-radius: 6px; }
        label.selected { background: #394e78; color: white; }
    ",
    );
    gtk4::style_context_add_provider_for_display(
        &WidgetExt::display(&window),
        &css,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let content = gtk4::Box::new(Orientation::Vertical, 3);
    content.add_css_class("panel");
    let entry = Entry::builder().placeholder_text(PLACEHOLDER).build();
    content.append(&entry);
    let (search, apps) = discover();
    let rows = (0..ROWS)
        .map(|_| {
            let row = Label::builder()
                .xalign(0.0)
                .ellipsize(pango::EllipsizeMode::End)
                .build();
            row.add_css_class("result");
            content.append(&row);
            row
        })
        .collect();
    let panel = Rc::new(Panel {
        search: RefCell::new(search),
        rows,
    });
    panel.render();

    let editing = panel.clone();
    entry.connect_changed(move |entry| {
        editing.search.borrow_mut().edit(&entry.text());
        editing.render();
    });

    let opening = panel.clone();
    let launcher = app.clone();
    entry.connect_activate(move |entry| {
        let Some(id) = opening.search.borrow_mut().open() else {
            return;
        };
        let context = entry.display().app_launch_context();
        if let Err(error) = apps[&id].launch(&[], Some(&context)) {
            eprintln!("Could not launch {}: {error}", id.display());
        }
        launcher.quit();
    });

    let keys = EventControllerKey::new();
    let launcher = app.clone();
    keys.connect_key_pressed(move |_, key, _, _| {
        let intent = match key {
            gdk::Key::Up => Intent::Up,
            gdk::Key::Down => Intent::Down,
            gdk::Key::Escape => {
                launcher.quit();
                return glib::Propagation::Stop;
            }
            _ => return glib::Propagation::Proceed,
        };
        panel.search.borrow_mut().session.intent(intent);
        panel.render();
        glib::Propagation::Stop
    });
    content.add_controller(keys);
    window.set_child(Some(&content));
    window.connect_is_active_notify(|window| {
        if !window.is_active() {
            window.close();
        }
    });
    window.present();
    entry.grab_focus();
}

pub fn run() {
    glib::set_prgname(Some(APP_ID));
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(show);
    std::process::exit(app.run().into());
}
