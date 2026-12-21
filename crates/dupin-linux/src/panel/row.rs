use std::path::Path;

use dupin_core::{Action, Item, View, fuzzy};
use gtk4::prelude::*;
use gtk4::{AccessibleRole, Image, Label, Orientation, gio, pango};

use super::{Apps, label};

pub(super) struct Row {
    pub root: gtk4::Box,
    icon: Image,
    title: Label,
    detail: Label,
    hint: Label,
}

impl Row {
    pub fn new() -> Self {
        let root = gtk4::Box::builder()
            .accessible_role(AccessibleRole::Option)
            .spacing(12)
            .build();
        root.add_css_class("result");
        let icon = Image::new();
        icon.set_pixel_size(28);
        let lines = gtk4::Box::new(Orientation::Vertical, 1);
        lines.set_valign(gtk4::Align::Center);
        lines.set_hexpand(true);
        let title = label(AccessibleRole::Label);
        let detail = label(AccessibleRole::Label);
        detail.add_css_class("detail");
        let hint = label(AccessibleRole::Label);
        hint.add_css_class("hint");
        lines.append(&title);
        lines.append(&detail);
        root.append(&icon);
        root.append(&lines);
        root.append(&hint);
        Self {
            root,
            icon,
            title,
            detail,
            hint,
        }
    }

    pub fn action(&self, title: &str, selected: bool) {
        self.icon.set_visible(false);
        self.title.set_attributes(None);
        self.title.set_text(title);
        self.detail.set_visible(false);
        self.hint.set_text(if selected { "↵" } else { "" });
    }

    pub fn item(&self, item: &Item, apps: &Apps) {
        self.title.set_text(item.display_title());
        let attrs = pango::AttrList::new();
        for range in fuzzy::matched_ranges(item.display_title(), &item.matched) {
            let mut weight = pango::AttrInt::new_weight(pango::Weight::Bold);
            weight.set_start_index(range.start as u32);
            weight.set_end_index(range.end as u32);
            attrs.insert(weight);
        }
        self.title.set_attributes(Some(&attrs));
        let subtitle = match &item.view {
            View::Text { subtitle, .. } => subtitle.as_str(),
            _ => "",
        };
        self.detail.set_text(subtitle);
        self.detail.set_visible(!subtitle.is_empty());
        self.hint.set_text(&match item.action("keyword") {
            Some(Action::Keyword(key)) => dupin_core::session::keyword_tag(key).to_string(),
            _ => String::new(),
        });
        self.icon.set_visible(true);
        if let Some(icon) = apps.get(Path::new(&item.id)).and_then(gio::AppInfo::icon) {
            self.icon.set_from_gicon(&icon);
        } else {
            let name = match item.action("default") {
                Some(Action::OpenUrl(_)) => "web-browser-symbolic",
                Some(Action::Open(_)) if item.action("browse").is_some() => "folder",
                Some(Action::Open(path)) if path.is_absolute() => "text-x-generic",
                Some(Action::Open(_)) => "application-x-executable",
                _ => "system-search-symbolic",
            };
            self.icon.set_icon_name(Some(name));
        }
    }
}
