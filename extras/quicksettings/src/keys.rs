use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, glib};

use crate::app::App;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    pub fn is_horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

pub fn setup(app: &Rc<App>) {
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let weak = Rc::downgrade(app);
    keys.connect_key_pressed(move |_, keyval, _, _| {
        if let Some(app) = weak.upgrade() {
            if handle_key(&app, keyval) {
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        } else {
            glib::Propagation::Proceed
        }
    });
    app.window.add_controller(keys);

    let click = gtk::GestureClick::new();
    let weak = Rc::downgrade(app);
    click.connect_pressed(move |_, _, x, y| {
        if let Some(app) = weak.upgrade()
            && !app.panel.is_inside(x, y)
        {
            app.hide_panel();
        }
    });
    app.panel.root.add_controller(click);
}

fn handle_key(app: &Rc<App>, keyval: gdk::Key) -> bool {
    if keyval == gdk::Key::Escape {
        if app.panel.is_subview() {
            app.navigate_back();
        } else {
            app.hide_panel();
        }
        return true;
    }

    if app
        .panel
        .stack
        .visible_child_name()
        .is_some_and(|name| name == "audio")
    {
        return app.panel.audio.handle_navigation(keyval);
    }

    // Settings use native GTK navigation and text input. In particular, typing
    // a Wi-Fi password must never trigger main-screen shortcuts (M, W, B, etc.).
    if app
        .panel
        .stack
        .visible_child_name()
        .is_some_and(|name| name == "settings")
    {
        return false;
    }

    let direction = match keyval {
        gdk::Key::Left => Some(Direction::Left),
        gdk::Key::Right => Some(Direction::Right),
        gdk::Key::Up => Some(Direction::Up),
        gdk::Key::Down => Some(Direction::Down),
        _ => None,
    };
    if let Some(direction) = direction {
        if direction.is_horizontal()
            && let Some(focus) = gtk::prelude::GtkWindowExt::focus(&app.window)
            && focus.is::<gtk::Scale>()
        {
            // На слайдере ←/→ должны менять значение, а не фокус.
            return false;
        }
        app.move_focus(direction);
        return true;
    }

    if keyval == gdk::Key::Home || keyval == gdk::Key::End {
        return false;
    }

    if let Some(ch) = keyval.to_unicode() {
        let low = ch.to_lowercase().next().unwrap_or(ch);

        if low == 'm' || low == 'ь' {
            app.toggle_mute("sink");
            return true;
        }

        if ch == '+' || ch == '=' {
            app.nudge_volume("sink", 5.0);
            return true;
        }
        if ch == '-' {
            app.nudge_volume("sink", -5.0);
            return true;
        }

        let action = match low {
            'l' | 'д' => Some("lock"),
            's' | 'ы' => Some("sound"),
            'p' | 'з' => Some("power"),
            'b' | 'и' => Some("bluetooth"),
            'w' | 'ц' => Some("wifi"),
            'n' | 'т' => Some("dnd"),
            _ => None,
        };
        if let Some(action) = action {
            app.run_action(action);
            return true;
        }
    }

    if keyval == gdk::Key::KP_Add {
        app.nudge_volume("sink", 5.0);
        return true;
    }
    if keyval == gdk::Key::KP_Subtract {
        app.nudge_volume("sink", -5.0);
        return true;
    }

    false
}
