use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use gio::prelude::*;
use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, CssProvider, Widget, gdk, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use log::info;

use crate::backend::{self, State};
use crate::ipc;
use crate::keys::{self, Direction};
use crate::settings::{self, Item, Operation, Page, Snapshot};
use crate::ui::Panel;

#[derive(Clone, Copy, Debug)]
pub enum Command {
    Toggle,
    Show,
    Hide,
    ShowPower,
    Quit,
    Refresh,
}

#[derive(Debug)]
pub enum Message {
    Command(Command),
    State(State),
    Settings {
        generation: u64,
        page: Page,
        result: Result<Snapshot, String>,
    },
}

pub struct App {
    pub application: Application,
    pub window: ApplicationWindow,
    pub panel: Panel,
    css: CssProvider,
    tx: async_channel::Sender<Message>,
    last_user_change: Rc<Cell<Option<Instant>>>,
    pending: Rc<RefCell<HashMap<&'static str, f64>>>,
    applying: Rc<Cell<bool>>,
    refreshing: Rc<Cell<bool>>,
    poll_source: RefCell<Option<glib::SourceId>>,
    pairing_agent: RefCell<Option<crate::pairing::Agent>>,
    _hold_guard: gio::ApplicationHoldGuard,
    _socket_guard: ipc::SocketGuard,
}

impl App {
    pub fn start(application: &Application, show_now: bool, show_power: bool) -> Result<()> {
        let (tx, rx) = async_channel::unbounded::<Message>();

        ipc::start_listener(tx.clone())?;
        let socket_guard = ipc::SocketGuard;

        let app = Rc::new(Self::new(application, tx, socket_guard)?);
        app.connect_ui();
        match crate::pairing::Agent::register(&app) {
            Ok(agent) => *app.pairing_agent.borrow_mut() = Some(agent),
            Err(error) => log::warn!("Bluetooth pairing agent: {error}"),
        }
        keys::setup(&app);

        let app_loop = app.clone();
        glib::MainContext::default().spawn_local(async move {
            while let Ok(message) = rx.recv().await {
                app_loop.handle_message(message);
            }
        });

        if show_now || show_power {
            app.show_panel();
        }
        if show_power {
            app.show_power_view();
        }

        info!("daemon started, visible={}", show_now || show_power);
        Ok(())
    }

    fn new(
        application: &Application,
        tx: async_channel::Sender<Message>,
        socket_guard: ipc::SocketGuard,
    ) -> Result<Self> {
        let window = ApplicationWindow::new(application);
        window.set_decorated(false);
        window.add_css_class("qs-window");

        // layer-shell нужно инициализировать до первого realize.
        window.init_layer_shell();
        window.set_layer(Layer::Overlay);
        window.set_namespace(Some("quicksettings"));
        window.set_keyboard_mode(KeyboardMode::None);
        window.set_exclusive_zone(-1);
        for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
            window.set_anchor(edge, true);
        }

        let panel = Panel::build();
        window.set_child(Some(&panel.root));

        let app = Self {
            application: application.clone(),
            window,
            panel,
            css: CssProvider::new(),
            tx,
            last_user_change: Rc::new(Cell::new(None)),
            pending: Rc::new(RefCell::new(HashMap::new())),
            applying: Rc::new(Cell::new(false)),
            refreshing: Rc::new(Cell::new(false)),
            poll_source: RefCell::new(None),
            pairing_agent: RefCell::new(None),
            _hold_guard: application.hold(),
            _socket_guard: socket_guard,
        };

        app.load_css();
        let display = gdk::Display::default().context("no Wayland display")?;
        gtk::style_context_add_provider_for_display(
            &display,
            &app.css,
            gtk::STYLE_PROVIDER_PRIORITY_USER,
        );

        Ok(app)
    }

    fn load_css(&self) {
        let path = ipc::css_path();
        if path.exists() {
            self.css.load_from_path(&path);
        } else {
            self.css.load_from_string(include_str!("../style.css"));
        }
    }

    fn connect_ui(self: &Rc<Self>) {
        for (id, button) in &self.panel.tiles {
            let id = *id;
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                if let Some(app) = weak.upgrade() {
                    app.on_tile(id);
                }
            });
        }

        for (kind, scale) in &self.panel.scales {
            let kind = *kind;
            let syncing = self.panel.syncing.clone();
            let pending = self.pending.clone();
            let applying = self.applying.clone();
            let last_change = self.last_user_change.clone();
            let labels = self.panel.value_labels.clone();

            scale.connect_value_changed(move |scale| {
                if syncing.get() {
                    return;
                }
                let value = scale.value();
                if let Some(label) = labels.get(kind) {
                    label.set_text(&format!("{}%", value.round() as i32));
                }
                pending.borrow_mut().insert(kind, value);
                last_change.set(Some(Instant::now()));

                if !applying.replace(true) {
                    let pending = pending.clone();
                    let applying = applying.clone();
                    glib::timeout_add_local_once(Duration::from_millis(80), move || {
                        let values: Vec<(&'static str, f64)> =
                            pending.borrow_mut().drain().collect();
                        for (kind, value) in values {
                            backend::set_volume(kind, value);
                        }
                        applying.set(false);
                    });
                }
            });
        }

        for (kind, button) in &self.panel.mute_buttons {
            let kind = *kind;
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                if let Some(app) = weak.upgrade() {
                    app.toggle_mute(kind);
                }
            });
        }

        let weak = Rc::downgrade(self);
        self.panel.power_button.connect_clicked(move |_| {
            if let Some(app) = weak.upgrade() {
                app.show_power_view();
            }
        });

        let weak = Rc::downgrade(self);
        self.panel.back_button.connect_clicked(move |_| {
            if let Some(app) = weak.upgrade() {
                app.navigate_back();
            }
        });

        for (action, button) in &self.panel.power_buttons {
            let action = *action;
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                if let Some(app) = weak.upgrade() {
                    app.run_power_action(action);
                }
            });
        }

        let weak = Rc::downgrade(self);
        self.panel.close_button.connect_clicked(move |_| {
            if let Some(app) = weak.upgrade() {
                app.hide_panel();
            }
        });

        let weak = Rc::downgrade(self);
        self.window.connect_close_request(move |_| {
            if let Some(app) = weak.upgrade() {
                app.hide_panel();
            }
            glib::Propagation::Stop
        });

        let view = &self.panel.settings;
        let weak = Rc::downgrade(self);
        view.toggle.connect_clicked(move |_| {
            if let Some(app) = weak.upgrade() {
                app.settings_operation(Operation::SetEnabled(!app.panel.settings.enabled.get()));
            }
        });
        let weak = Rc::downgrade(self);
        view.refresh.connect_clicked(move |_| {
            if let Some(app) = weak.upgrade() {
                let operation = if app.panel.settings.page.get() == Some(Page::Notifications) {
                    Operation::Refresh
                } else {
                    Operation::Scan
                };
                app.settings_operation(operation);
            }
        });
        let weak = Rc::downgrade(self);
        view.clear.connect_clicked(move |_| {
            if let Some(app) = weak.upgrade() {
                app.settings_operation(Operation::ClearHistory);
            }
        });
        let weak = Rc::downgrade(self);
        view.cancel.connect_clicked(move |_| {
            if let Some(app) = weak.upgrade() {
                app.panel.settings.close_form();
            }
        });
        let weak = Rc::downgrade(self);
        view.connect.connect_clicked(move |_| {
            if let Some(app) = weak.upgrade() {
                app.connect_wifi();
            }
        });
        let weak = Rc::downgrade(self);
        view.password.connect_activate(move |_| {
            if let Some(app) = weak.upgrade() {
                app.connect_wifi();
            }
        });
    }

    fn handle_message(self: &Rc<Self>, message: Message) {
        match message {
            Message::Command(Command::Toggle) => {
                if self.window.is_visible() {
                    self.hide_panel();
                } else {
                    self.show_panel();
                }
            }
            Message::Command(Command::Show) => self.show_panel(),
            Message::Command(Command::Hide) => self.hide_panel(),
            Message::Command(Command::ShowPower) => {
                if !self.window.is_visible() {
                    self.show_panel();
                }
                self.show_power_view();
            }
            Message::Command(Command::Quit) => {
                info!("quit requested");
                ipc::cleanup();
                self.application.quit();
            }
            Message::Command(Command::Refresh) => self.refresh_async(),
            Message::State(state) => {
                self.refreshing.set(false);
                self.panel.update(&state, self.last_user_change.get());
            }
            Message::Settings {
                generation,
                page,
                result,
            } => {
                let view = &self.panel.settings;
                if view.generation.get() != generation || view.page.get() != Some(page) {
                    return;
                }
                self.cancel_pairing_prompt();
                view.set_busy(false);
                match result {
                    Ok(snapshot) => self.render_settings(page, snapshot),
                    Err(error) => {
                        view.status.set_text(&error);
                        view.status.add_css_class("error");
                    }
                }
                self.refresh_async();
            }
        }
    }

    pub fn show_panel(self: &Rc<Self>) {
        self.panel.audio.stop();
        self.load_css();
        self.panel.show_main_view();
        self.window.set_keyboard_mode(KeyboardMode::Exclusive);
        self.window.present();

        let app = self.clone();
        glib::timeout_add_local_once(Duration::from_millis(30), move || {
            app.panel.focus_first();
        });

        self.start_polling();
        self.refresh_async();
    }

    pub fn show_power_view(&self) {
        self.cancel_pairing_prompt();
        self.panel.settings.close_form();
        self.panel.audio.stop();
        self.panel.show_power_view();
    }

    pub fn show_main_view(&self) {
        self.panel.audio.stop();
        self.cancel_pairing_prompt();
        self.panel.settings.close_form();
        self.panel.show_main_view();
    }

    pub fn navigate_back(&self) {
        self.cancel_pairing_prompt();
        if self.panel.settings.form.is_visible() {
            self.panel.settings.close_form();
        } else {
            self.show_main_view();
        }
    }

    pub fn hide_panel(&self) {
        self.panel.audio.stop();
        self.cancel_pairing_prompt();
        self.panel.settings.close_form();
        self.window.set_keyboard_mode(KeyboardMode::None);
        self.window.set_visible(false);
        self.stop_polling();
    }

    fn start_polling(self: &Rc<Self>) {
        if self.poll_source.borrow().is_some() {
            return;
        }
        let weak = Rc::downgrade(self);
        let id = glib::timeout_add_local(Duration::from_secs(1), move || {
            if let Some(app) = weak.upgrade() {
                app.refresh_async();
            }
            glib::ControlFlow::Continue
        });
        *self.poll_source.borrow_mut() = Some(id);
    }

    fn stop_polling(&self) {
        if let Some(id) = self.poll_source.borrow_mut().take() {
            id.remove();
        }
    }

    fn refresh_async(&self) {
        if self.refreshing.replace(true) {
            return;
        }
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let state = backend::read_state();
            let _ = tx.send_blocking(Message::State(state));
        });
    }

    fn refresh_after(self: &Rc<Self>, milliseconds: u64) {
        let weak = Rc::downgrade(self);
        glib::timeout_add_local_once(Duration::from_millis(milliseconds), move || {
            if let Some(app) = weak.upgrade() {
                app.refresh_async();
            }
        });
    }

    fn on_tile(self: &Rc<Self>, id: &str) {
        match id {
            "dnd" => self.show_settings(Page::Notifications),
            "wifi" => self.show_settings(Page::Wifi),
            "bluetooth" => self.show_settings(Page::Bluetooth),
            "sound" => self.run_action("sound"),
            "lock" => self.run_action("lock"),
            _ => {}
        }
    }

    fn cancel_pairing_prompt(&self) {
        if let Some(agent) = self.pairing_agent.borrow().as_ref() {
            agent.cancel();
        }
    }

    fn show_settings(self: &Rc<Self>, page: Page) {
        self.panel.audio.stop();
        let view = &self.panel.settings;
        view.page.set(Some(page));
        // Ignore results from a previous visit to another settings page.
        view.generation.set(view.generation.get().wrapping_add(1));
        view.set_busy(false);
        view.close_form();
        view.clear_list();
        view.clear.set_visible(page == Page::Notifications);
        view.toggle.set_label("Загрузка…");
        view.toggle.set_sensitive(false);
        view.refresh.set_sensitive(true);
        view.refresh.set_label(if page == Page::Notifications {
            "Обновить"
        } else {
            "Поиск"
        });
        self.panel.title_label.set_text(page.title());
        self.panel.back_button.set_visible(true);
        self.panel.stack.set_visible_child_name("settings");
        self.panel.back_button.grab_focus();
        self.settings_operation(Operation::Refresh);
    }

    fn settings_operation(self: &Rc<Self>, operation: Operation) {
        let view = &self.panel.settings;
        let Some(page) = view.page.get() else { return };
        if view.busy.get() {
            return;
        }
        view.set_busy(true);
        view.status.remove_css_class("error");
        view.status.set_text("Подождите…");
        let generation = view.generation.get();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let result = settings::perform(page, operation).map_err(|error| error.to_string());
            let _ = tx.send_blocking(Message::Settings {
                generation,
                page,
                result,
            });
        });
    }

    fn connect_wifi(self: &Rc<Self>) {
        let view = &self.panel.settings;
        let network = view.selected.borrow().clone();
        if let Some(network) = network {
            let password = view.password.text().to_string();
            view.close_form();
            self.settings_operation(Operation::ConnectWifi(network, password));
        }
    }

    fn settings_button<F>(self: &Rc<Self>, text: &str, action: F) -> gtk::Button
    where
        F: Fn(&Rc<Self>) + 'static,
    {
        let button = settings::button(text);
        let weak = Rc::downgrade(self);
        button.connect_clicked(move |_| {
            if let Some(app) = weak.upgrade() {
                action(&app);
            }
        });
        button
    }

    fn render_settings(self: &Rc<Self>, page: Page, snapshot: Snapshot) {
        let view = &self.panel.settings;
        view.enabled.set(snapshot.enabled);
        view.toggle.set_sensitive(true);
        view.toggle.set_label(match (page, snapshot.enabled) {
            (Page::Wifi, true) => "Выключить Wi-Fi",
            (Page::Wifi, false) => "Включить Wi-Fi",
            (Page::Bluetooth, true) => "Выключить Bluetooth",
            (Page::Bluetooth, false) => "Включить Bluetooth",
            (Page::Notifications, true) => "Отключить уведомления",
            (Page::Notifications, false) => "Включить уведомления",
        });
        view.refresh
            .set_sensitive(snapshot.enabled || page == Page::Notifications);
        view.status.remove_css_class("error");
        view.status
            .set_text(match (page, snapshot.enabled, snapshot.items.is_empty()) {
                (Page::Wifi, false, _) => "Wi-Fi выключен",
                (Page::Wifi, true, true) => "Сети не найдены. Нажмите «Поиск».",
                (Page::Wifi, true, false) => "Выберите сеть для подключения",
                (Page::Bluetooth, false, _) => "Bluetooth выключен",
                (Page::Bluetooth, true, _) => {
                    "Для поиска переведите устройство в режим сопряжения и нажмите «Поиск»."
                }
                (Page::Notifications, _, true) => "История уведомлений пуста",
                (Page::Notifications, true, false) => "Уведомления включены · история",
                (Page::Notifications, false, false) => "Не беспокоить включён · история",
            });
        view.clear_list();
        for item in snapshot.items {
            let card = gtk::Box::new(gtk::Orientation::Vertical, 6);
            card.add_css_class("qs-settings-card");
            let actions = gtk::Box::new(gtk::Orientation::Horizontal, 6);
            match item {
                Item::Network(network) => {
                    card.append(&settings::label(&network.ssid));
                    card.append(&settings::label(&format!(
                        "{}% · {}{}",
                        network.signal,
                        if network.security.is_empty() || network.security == "--" {
                            "Открытая сеть"
                        } else {
                            &network.security
                        },
                        if network.connected {
                            " · Подключено"
                        } else {
                            ""
                        }
                    )));
                    if network.connected {
                        actions.append(&self.settings_button(
                            "Отключиться",
                            move |app| {
                                app.settings_operation(Operation::DisconnectWifi(
                                    network.device.clone(),
                                ));
                            },
                        ));
                    } else {
                        actions.append(&self.settings_button("Подключить", move |app| {
                            if network.security.is_empty() || network.security == "--" {
                                app.settings_operation(Operation::ConnectWifi(
                                    network.clone(),
                                    String::new(),
                                ));
                            } else {
                                let view = &app.panel.settings;
                                view.network_label.set_text(&network.ssid);
                                view.password.set_text("");
                                *view.selected.borrow_mut() = Some(network.clone());
                                view.form.set_visible(true);
                                view.password.grab_focus();
                            }
                        }));
                    }
                }
                Item::Device {
                    address,
                    name,
                    paired,
                    connected,
                } => {
                    card.append(&settings::label(&name));
                    card.append(&settings::label(&format!(
                        "{address} · {}",
                        if connected {
                            "Подключено"
                        } else if paired {
                            "Сопряжено"
                        } else {
                            "Новое устройство"
                        }
                    )));
                    let target = address.clone();
                    actions.append(&self.settings_button(
                        if connected {
                            "Отключить"
                        } else if paired {
                            "Подключить"
                        } else {
                            "Сопрячь"
                        },
                        move |app| {
                            app.settings_operation(if connected {
                                Operation::DisconnectDevice(target.clone())
                            } else if paired {
                                Operation::ConnectDevice(target.clone())
                            } else {
                                Operation::PairDevice(target.clone())
                            });
                        },
                    ));
                    if paired {
                        actions.append(&self.settings_button("Забыть", move |app| {
                            app.settings_operation(Operation::RemoveDevice(address.clone()));
                        }));
                    }
                }
                Item::Notification { id, title, body } => {
                    card.append(&settings::label(&title));
                    if !body.is_empty() {
                        card.append(&settings::label(&body));
                    }
                    actions.append(&self.settings_button("Показать", move |app| {
                        app.settings_operation(Operation::RestoreNotification(id.clone()));
                    }));
                }
            }
            card.append(&actions);
            view.list.append(&card);
        }
    }

    pub fn run_action(self: &Rc<Self>, action: &'static str) {
        match action {
            "sound" => {
                self.cancel_pairing_prompt();
                self.panel.settings.close_form();
                self.panel.title_label.set_text("Звук");
                self.panel.back_button.set_visible(true);
                self.panel.stack.set_visible_child_name("audio");
                self.panel.back_button.grab_focus();
                self.panel.audio.start();
            }
            "dnd" | "wifi" | "bluetooth" => self.on_tile(action),
            "power" => self.show_power_view(),
            _ => {
                self.hide_panel();
                glib::timeout_add_local_once(Duration::from_millis(120), move || {
                    backend::launch_action(action);
                });
            }
        }
    }

    pub fn run_power_action(self: &Rc<Self>, action: &'static str) {
        if action == "lock" {
            self.run_action("lock");
            return;
        }
        self.hide_panel();
        glib::timeout_add_local_once(Duration::from_millis(120), move || {
            backend::power_action(action);
        });
    }

    pub fn toggle_mute(self: &Rc<Self>, kind: &'static str) {
        std::thread::spawn(move || backend::toggle_mute(kind));
        self.refresh_after(120);
    }

    pub fn nudge_volume(&self, kind: &'static str, delta: f64) {
        if let Some(scale) = self.panel.scales.get(kind) {
            let (minimum, maximum) = self.panel.scale_limits[kind];
            let value = (scale.value() + delta).clamp(minimum, maximum);
            scale.set_value(value);
        }
    }

    pub fn move_focus(&self, direction: Direction) {
        let Some(current) = gtk::prelude::GtkWindowExt::focus(&self.window) else {
            self.panel.focus_first();
            return;
        };
        let Some(cur) = current.compute_bounds(&self.panel.panel) else {
            return;
        };

        let cur_left = cur.x() as f64;
        let cur_top = cur.y() as f64;
        let cur_right = cur_left + cur.width() as f64;
        let cur_bottom = cur_top + cur.height() as f64;

        #[derive(Clone)]
        struct Candidate {
            widget: Widget,
            left: f64,
            top: f64,
            right: f64,
            bottom: f64,
            cy: f64,
        }

        let mut candidates = Vec::new();
        for widget in &self.panel.focus_items {
            if widget == &current || !widget.is_mapped() || !widget.is_sensitive() {
                continue;
            }
            let Some(rect) = widget.compute_bounds(&self.panel.panel) else {
                continue;
            };
            let left = rect.x() as f64;
            let top = rect.y() as f64;
            candidates.push(Candidate {
                widget: widget.clone(),
                left,
                top,
                right: left + rect.width() as f64,
                bottom: top + rect.height() as f64,
                cy: top + rect.height() as f64 / 2.0,
            });
        }

        if candidates.is_empty() {
            return;
        }

        let horizontal_distance = |c: &Candidate| {
            if c.left <= cur_right && c.right >= cur_left {
                0.0
            } else {
                (c.left - cur_right).abs().min((cur_left - c.right).abs())
            }
        };

        if direction == Direction::Up || direction == Direction::Down {
            let mut pool: Vec<(Candidate, f64)> = candidates
                .into_iter()
                .filter_map(|c| {
                    let gap = if direction == Direction::Down {
                        c.top - cur_bottom
                    } else {
                        cur_top - c.bottom
                    };
                    (gap > 1.0).then_some((c, gap))
                })
                .collect();
            if pool.is_empty() {
                return;
            }

            let min_gap = pool
                .iter()
                .map(|(_, gap)| *gap)
                .fold(f64::INFINITY, f64::min);
            pool.retain(|(_, gap)| *gap <= min_gap + 8.0);

            let cur_cy = (cur_top + cur_bottom) / 2.0;
            let best = pool.into_iter().min_by(|(a, _), (b, _)| {
                horizontal_distance(a)
                    .partial_cmp(&horizontal_distance(b))
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| {
                        (a.cy - cur_cy)
                            .abs()
                            .partial_cmp(&(b.cy - cur_cy).abs())
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
            });
            if let Some((candidate, _)) = best {
                candidate.widget.grab_focus();
            }
            return;
        }

        let cur_cy = (cur_top + cur_bottom) / 2.0;
        let mut pool: Vec<(Candidate, f64)> = candidates
            .into_iter()
            .filter_map(|c| {
                let gap = if direction == Direction::Right {
                    c.left - cur_right
                } else {
                    cur_left - c.right
                };
                (gap > 1.0).then_some((c, gap))
            })
            .collect();
        if pool.is_empty() {
            return;
        }

        let min_gap = pool
            .iter()
            .map(|(_, gap)| *gap)
            .fold(f64::INFINITY, f64::min);
        pool.retain(|(_, gap)| *gap <= min_gap + 8.0);

        let vertical_distance = |c: &Candidate| {
            if c.top <= cur_bottom && c.bottom >= cur_top {
                0.0
            } else {
                (c.top - cur_bottom).abs().min((cur_top - c.bottom).abs())
            }
        };

        let best = pool.into_iter().min_by(|(a, _), (b, _)| {
            vertical_distance(a)
                .partial_cmp(&vertical_distance(b))
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    (a.cy - cur_cy)
                        .abs()
                        .partial_cmp(&(b.cy - cur_cy).abs())
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
        });
        if let Some((candidate, _)) = best {
            candidate.widget.grab_focus();
        }
    }
}
