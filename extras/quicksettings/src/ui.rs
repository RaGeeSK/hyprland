use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk::prelude::*;
use gtk::{Align, Button, Grid, Label, Orientation, Scale, Stack, Widget};

use crate::backend::State;

const TILES: &[(&str, &str, &str)] = &[
    ("dnd", "Уведомления", "\u{f0f3}"),
    ("wifi", "Wi-Fi", "\u{f1eb}"),
    ("bluetooth", "Bluetooth", "\u{f293}"),
    ("sound", "Звук", "\u{f028}"),
];

const POWER_ACTIONS: &[(&str, &str, &str)] = &[
    ("shutdown", "Выключение", "\u{f011}"),
    ("reboot", "Перезагрузка", "\u{f021}"),
    ("suspend", "Сон", "\u{f186}"),
    ("logout", "Выйти из сессии", "\u{f2f5}"),
    ("lock", "Блокировать", "\u{f023}"),
];

pub struct Panel {
    pub root: gtk::Box,
    pub panel: gtk::Box,
    pub stack: Stack,
    pub title_label: Label,
    pub back_button: Button,
    pub close_button: Button,
    pub tiles: HashMap<&'static str, Button>,
    pub scales: HashMap<&'static str, Scale>,
    pub value_labels: HashMap<&'static str, Label>,
    pub mute_buttons: HashMap<&'static str, Button>,
    pub scale_limits: HashMap<&'static str, (f64, f64)>,
    pub focus_items: Vec<Widget>,
    sound_label: Label,
    sound_icon: Label,
    pub power_button: Button,
    pub power_buttons: Vec<(&'static str, Button)>,
    pub settings: crate::settings::View,
    pub audio: Rc<crate::audio::Mixer>,
    pub media: crate::media::View,
    pub syncing: Rc<Cell<bool>>,
}

impl Panel {
    pub fn build() -> Self {
        let root = gtk::Box::new(Orientation::Vertical, 0);
        root.add_css_class("qs-root");
        root.set_hexpand(true);
        root.set_vexpand(true);

        let panel = gtk::Box::new(Orientation::Vertical, 10);
        panel.add_css_class("qs-panel");
        panel.set_halign(Align::End);
        panel.set_valign(Align::Start);
        panel.set_margin_top(48);
        panel.set_margin_end(10);
        panel.set_margin_start(10);
        panel.set_margin_bottom(10);
        root.append(&panel);

        // ── общий заголовок ──────────────────────────────────
        let header = gtk::Box::new(Orientation::Horizontal, 8);

        let back_button = Button::with_label("\u{f060}");
        back_button.add_css_class("qs-back");
        back_button.set_visible(false);
        header.append(&back_button);

        let title_label = Label::new(Some("Быстрые настройки"));
        title_label.add_css_class("qs-title");
        title_label.set_hexpand(true);
        title_label.set_halign(Align::Start);
        header.append(&title_label);

        let close_button = Button::with_label("\u{f00d}");
        close_button.add_css_class("qs-close");
        header.append(&close_button);
        panel.append(&header);

        let mut focus_items: Vec<Widget> = Vec::new();
        focus_items.push(back_button.clone().upcast::<Widget>());
        focus_items.push(close_button.clone().upcast::<Widget>());

        let stack = Stack::new();
        stack.set_hhomogeneous(false);
        stack.set_vhomogeneous(false);

        // ── главный экран ────────────────────────────────────
        let main_view = gtk::Box::new(Orientation::Vertical, 10);

        let mut tiles = HashMap::new();
        let mut sound_label = None;
        let mut sound_icon = None;
        let grid = Grid::new();
        grid.set_column_spacing(8);
        grid.set_row_spacing(8);
        grid.set_column_homogeneous(true);

        let power_button = Button::new();
        power_button.add_css_class("qs-tile");
        power_button.add_css_class("qs-tile-power");
        let power_content = gtk::Box::new(Orientation::Horizontal, 8);
        power_content.set_halign(Align::Center);
        let power_icon = Label::new(Some("\u{f011}"));
        power_icon.add_css_class("qs-tile-icon");
        power_icon.add_css_class("qs-tile-power-icon");
        let power_label = Label::new(Some("Питание"));
        power_label.add_css_class("qs-tile-label");
        power_content.append(&power_icon);
        power_content.append(&power_label);
        power_button.set_child(Some(&power_content));
        grid.attach(&power_button, 0, 0, 2, 1);
        focus_items.push(power_button.clone().upcast::<Widget>());

        for (index, (id, text, icon)) in TILES.iter().enumerate() {
            let button = Button::new();
            button.add_css_class("qs-tile");

            let content = gtk::Box::new(Orientation::Vertical, 2);
            let icon_label = Label::new(Some(*icon));
            icon_label.add_css_class("qs-tile-icon");
            if *id == "wifi" {
                icon_label.add_css_class("qs-tile-wifi-icon");
            }
            let text_label = Label::new(Some(*text));
            text_label.add_css_class("qs-tile-label");
            content.append(&icon_label);
            content.append(&text_label);
            if *id == "sound" {
                icon_label.add_css_class("qs-tile-sound-icon");
                sound_label = Some(text_label.clone());
                sound_icon = Some(icon_label.clone());
            }
            button.set_child(Some(&content));

            grid.attach(&button, (index % 2) as i32, (index / 2) as i32 + 1, 1, 1);
            tiles.insert(*id, button.clone());
            focus_items.push(button.upcast::<Widget>());
        }

        main_view.append(&grid);

        let media = crate::media::View::build();
        main_view.append(&media.root);
        for button in &media.controls {
            focus_items.push(button.clone().upcast::<Widget>());
        }

        // ── громкость — самый нижний элемент ─────────────────
        let mut scales = HashMap::new();
        let mut value_labels = HashMap::new();
        let mut mute_buttons = HashMap::new();
        let mut scale_limits = HashMap::new();

        let volume_row = gtk::Box::new(Orientation::Horizontal, 8);
        let mute = Button::with_label("\u{f028}");
        mute.add_css_class("qs-icon-btn");
        mute.set_focusable(false);
        volume_row.append(&mute);
        mute_buttons.insert("sink", mute.clone());

        let volume_scale = Scale::with_range(Orientation::Horizontal, 0.0, 150.0, 5.0);
        volume_scale.add_css_class("qs-scale");
        volume_scale.set_hexpand(true);
        volume_scale.set_draw_value(false);
        volume_scale.set_focusable(true);
        volume_row.append(&volume_scale);
        scales.insert("sink", volume_scale.clone());
        scale_limits.insert("sink", (0.0, 150.0));
        focus_items.push(volume_scale.clone().upcast::<Widget>());

        let volume_label = Label::new(Some("0%"));
        volume_label.add_css_class("qs-value");
        volume_label.set_width_chars(4);
        volume_label.set_xalign(1.0);
        volume_row.append(&volume_label);
        value_labels.insert("sink", volume_label);

        main_view.append(&volume_row);

        // ── встроенное меню питания ──────────────────────────
        let power_view = gtk::Box::new(Orientation::Vertical, 6);
        let mut power_buttons = Vec::new();
        for (action, text, icon) in POWER_ACTIONS {
            let button = power_action_button(icon, text);
            power_buttons.push((*action, button.clone()));
            focus_items.push(button.clone().upcast::<Widget>());
            power_view.append(&button);
        }

        stack.add_named(&main_view, Some("main"));
        stack.add_named(&power_view, Some("power"));
        let settings = crate::settings::View::build();
        stack.add_named(&settings.root, Some("settings"));
        let audio = crate::audio::Mixer::build();
        stack.add_named(&audio.root, Some("audio"));
        stack.set_visible_child_name("main");
        panel.append(&stack);

        Self {
            root,
            panel,
            stack,
            title_label,
            back_button,
            close_button,
            tiles,
            scales,
            value_labels,
            mute_buttons,
            scale_limits,
            focus_items,
            sound_label: sound_label.expect("sound tile must exist"),
            sound_icon: sound_icon.expect("sound tile must exist"),
            power_button,
            power_buttons,
            settings,
            audio,
            media,
            syncing: Rc::new(Cell::new(false)),
        }
    }

    pub fn focus_first(&self) {
        self.power_button.grab_focus();
    }

    pub fn show_main_view(&self) {
        self.stack.set_visible_child_name("main");
        self.title_label.set_text("Быстрые настройки");
        self.back_button.set_visible(false);

        let button = self.power_button.clone();
        gtk::glib::timeout_add_local_once(Duration::from_millis(30), move || {
            button.grab_focus();
        });
    }

    pub fn show_power_view(&self) {
        self.stack.set_visible_child_name("power");
        self.title_label.set_text("Питание");
        self.back_button.set_visible(true);

        let button = self.power_buttons.first().map(|(_, button)| button.clone());
        gtk::glib::timeout_add_local_once(Duration::from_millis(30), move || {
            if let Some(button) = button {
                button.grab_focus();
            }
        });
    }

    pub fn is_subview(&self) -> bool {
        self.stack
            .visible_child_name()
            .is_some_and(|name| name != "main")
    }

    pub fn is_inside(&self, x: f64, y: f64) -> bool {
        let Some(rect) = self.panel.compute_bounds(&self.root) else {
            return false;
        };
        let left = rect.x() as f64;
        let top = rect.y() as f64;
        x >= left && x <= left + rect.width() as f64 && y >= top && y <= top + rect.height() as f64
    }

    pub fn update(&self, state: &State, last_change: Option<Instant>) {
        self.media.update(state.track.as_ref());
        self.set_active("dnd", state.dnd);
        self.set_active("wifi", state.wifi);
        self.set_active("bluetooth", state.bluetooth);

        let recent = last_change
            .map(|time| time.elapsed() < Duration::from_millis(700))
            .unwrap_or(false);

        let Some(scale) = self.scales.get("sink") else {
            return;
        };
        let limit = self.scale_limits["sink"].1;
        let percent = if recent {
            scale.value().round() as i32
        } else {
            ((state.sink_vol * 100.0).round() as i32).min(limit as i32)
        };

        self.sound_label.set_text("Звук");
        self.sound_icon.set_text(if state.sink_muted {
            "\u{f026}"
        } else {
            "\u{f028}"
        });

        if !recent {
            self.syncing.set(true);
            scale.set_value(percent as f64);
            self.syncing.set(false);
        }
        if let Some(label) = self.value_labels.get("sink") {
            label.set_text(&format!("{percent}%"));
        }
        if let Some(button) = self.mute_buttons.get("sink") {
            button.set_label(if state.sink_muted {
                "\u{f026}"
            } else {
                "\u{f028}"
            });
            if state.sink_muted {
                button.add_css_class("muted");
            } else {
                button.remove_css_class("muted");
            }
        }
    }

    fn set_active(&self, id: &str, active: bool) {
        if let Some(button) = self.tiles.get(id) {
            if active {
                button.add_css_class("active");
            } else {
                button.remove_css_class("active");
            }
        }
    }
}

fn power_action_button(icon: &str, text: &str) -> Button {
    let button = Button::new();
    button.add_css_class("qs-power");
    button.set_hexpand(true);
    button.set_halign(Align::Fill);

    let content = gtk::Box::new(Orientation::Horizontal, 10);
    content.set_halign(Align::Start);
    let icon_label = Label::new(Some(icon));
    icon_label.add_css_class("qs-power-icon");
    content.append(&icon_label);
    content.append(&Label::new(Some(text)));
    button.set_child(Some(&content));
    button
}
