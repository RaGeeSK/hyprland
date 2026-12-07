//! Embedded playback mixer. PulseAudio's protocol is provided by pipewire-pulse.
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::process::Command;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use gtk::prelude::*;
use gtk::{Button, Label, Orientation, Scale, Widget, glib};
use serde_json::Value;

use crate::settings;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Target {
    Sink(String),
    Application(String),
    Stream { index: u32, serial: Option<String> },
}

#[derive(Clone, Debug)]
struct Channel {
    target: Target,
    title: String,
    subtitle: String,
    application: Option<String>,
    percent: f64,
    muted: bool,
}

#[derive(Debug)]
struct Snapshot {
    master: Channel,
    streams: Vec<Channel>,
}

enum Request {
    Refresh,
    Volume(Target, f64),
    Mute(Target, bool),
}

enum Event {
    Snapshot(Result<Snapshot, String>),
    Changed(Result<(), String>),
}

fn pactl(args: &[&str]) -> Result<String> {
    let output = Command::new("pactl")
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .context("Не удалось запустить pactl")?;
    if !output.status.success() {
        bail!("{}", String::from_utf8_lossy(&output.stderr).trim());
    }
    Ok(String::from_utf8(output.stdout)?)
}

fn volume(value: &Value) -> Result<f64> {
    value["volume"]
        .as_object()
        .and_then(|channels| {
            channels
                .values()
                .filter_map(|channel| channel["value"].as_f64())
                .reduce(f64::max)
        })
        .map(|value| value / 65536.0 * 100.0)
        .context("Аудиосервер не вернул уровень громкости")
}

fn property<'a>(item: &'a Value, name: &str) -> Option<&'a str> {
    item["properties"][name].as_str().filter(|s| !s.is_empty())
}

fn stream(item: &Value) -> Result<Option<Channel>> {
    let application =
        property(item, "application.name").or_else(|| property(item, "application.process.binary"));
    // Internal echo-cancellation links are not applications. Paused application
    // streams, on the other hand, remain useful and must stay in the mixer.
    if application.is_none() && property(item, "node.virtual") == Some("true") {
        return Ok(None);
    }
    let index = item["index"]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .context("Некорректный идентификатор аудиопотока")?;
    let title = application
        .or_else(|| property(item, "media.name"))
        .unwrap_or("Приложение")
        .to_string();
    let subtitle = property(item, "media.name")
        .filter(|s| *s != title)
        .unwrap_or("")
        .to_string();
    let application = property(item, "application.id")
        .map(|id| format!("id:{id}"))
        .unwrap_or_else(|| {
            format!(
                "{}:{}",
                title,
                property(item, "application.process.binary").unwrap_or("")
            )
        });
    Ok(Some(Channel {
        target: Target::Stream {
            index,
            serial: property(item, "object.serial").map(str::to_string),
        },
        title,
        subtitle,
        application: Some(application),
        percent: volume(item)?,
        muted: item["mute"].as_bool().unwrap_or(false),
    }))
}

fn parse_streams(text: &str) -> Result<Vec<Channel>> {
    let json: Value = serde_json::from_str(text)?;
    let list = json
        .as_array()
        .context("Некорректный список аудиопотоков")?;
    let mut streams = Vec::new();
    for item in list {
        if let Some(channel) = stream(item)? {
            streams.push(channel);
        }
    }
    streams.sort_by(|a, b| {
        a.title
            .cmp(&b.title)
            .then_with(|| a.subtitle.cmp(&b.subtitle))
    });
    Ok(streams)
}

fn read() -> Result<Snapshot> {
    let default = pactl(&["get-default-sink"])?;
    let default = default.trim();
    let sinks: Value = serde_json::from_str(&pactl(&["--format=json", "list", "sinks"])?)?;
    let sink = sinks
        .as_array()
        .and_then(|sinks| sinks.iter().find(|s| s["name"].as_str() == Some(default)))
        .context("Устройство вывода звука не найдено")?;
    Ok(Snapshot {
        master: Channel {
            target: Target::Sink(default.to_string()),
            title: "Общая громкость".to_string(),
            subtitle: sink["description"].as_str().unwrap_or(default).to_string(),
            percent: volume(sink)?,
            muted: sink["mute"].as_bool().unwrap_or(false),
            application: None,
        },
        streams: applications(parse_streams(&pactl(&[
            "--format=json",
            "list",
            "sink-inputs",
        ])?)?),
    })
}

fn applications(streams: Vec<Channel>) -> Vec<Channel> {
    let mut apps: HashMap<String, Channel> = HashMap::new();
    for mut stream in streams {
        let key = stream
            .application
            .clone()
            .unwrap_or_else(|| stream.title.clone());
        if let Some(app) = apps.get_mut(&key) {
            app.percent = app.percent.max(stream.percent);
            app.muted &= stream.muted;
        } else {
            stream.target = Target::Application(key.clone());
            stream.subtitle.clear();
            apps.insert(key, stream);
        }
    }
    let mut apps: Vec<_> = apps.into_values().collect();
    apps.sort_by(|a, b| a.title.cmp(&b.title));
    apps
}

fn change(target: &Target, value: Option<f64>, muted: Option<bool>) -> Result<()> {
    let targets = match target {
        Target::Sink(name) => vec![("sink", name.clone())],
        Target::Application(key) => {
            let streams = parse_streams(&pactl(&["--format=json", "list", "sink-inputs"])?)?;
            let targets: Vec<_> = streams
                .into_iter()
                .filter(|s| s.application.as_ref() == Some(key))
                .filter_map(|s| match s.target {
                    Target::Stream { index, .. } => Some(("sink-input", index.to_string())),
                    _ => None,
                })
                .collect();
            if targets.is_empty() {
                bail!("Аудиопотоки приложения завершены. Список обновится автоматически.");
            }
            targets
        }
        Target::Stream { index, .. } => {
            // PulseAudio indices may be reused when apps close and reopen.
            let streams = parse_streams(&pactl(&["--format=json", "list", "sink-inputs"])?)?;
            if !streams.iter().any(|s| &s.target == target) {
                bail!("Аудиопоток завершён. Список обновится автоматически.");
            }
            vec![("sink-input", index.to_string())]
        }
    };
    for (kind, id) in targets {
        if let Some(value) = value {
            pactl(&[
                &format!("set-{kind}-volume"),
                &id,
                &format!("{:.0}%", value.clamp(0.0, 150.0)),
            ])?;
        }
        if let Some(muted) = muted {
            pactl(&[
                &format!("set-{kind}-mute"),
                &id,
                if muted { "1" } else { "0" },
            ])?;
        }
    }
    Ok(())
}

struct Row {
    root: gtk::Box,
    scale: Scale,
    mute: Button,
    title: Label,
    percent: Label,
    syncing: Cell<bool>,
    muted: Cell<bool>,
    edited: Cell<Option<Instant>>,
    pending: Cell<Option<f64>>,
    scheduled: Cell<bool>,
}

impl Row {
    fn build(channel: &Channel, tx: &mpsc::Sender<Request>) -> Rc<Self> {
        let root = gtk::Box::new(Orientation::Vertical, 2);
        root.add_css_class("qs-settings-card");
        root.add_css_class("qs-audio-row");
        let header = gtk::Box::new(Orientation::Horizontal, 8);
        let title = settings::label(&channel.title);
        title.add_css_class("qs-audio-title");
        title.set_hexpand(true);
        header.append(&title);
        let percent = Label::new(None);
        percent.add_css_class("qs-value");
        percent.set_width_chars(4);
        percent.set_xalign(1.0);
        header.append(&percent);
        let mute = Button::with_label("\u{f028}");
        mute.add_css_class("qs-icon-btn");
        mute.add_css_class("qs-audio-mute");
        mute.set_focusable(false);
        mute.set_focus_on_click(false);
        header.append(&mute);
        root.append(&header);
        let scale = Scale::with_range(Orientation::Horizontal, 0.0, 150.0, 5.0);
        scale.add_css_class("qs-scale");
        scale.set_hexpand(true);
        scale.set_draw_value(false);
        scale.set_size_request(180, -1);
        scale.update_property(&[gtk::accessible::Property::Label(&format!(
            "Громкость: {}",
            channel.title
        ))]);
        root.append(&scale);
        let row = Rc::new(Self {
            root,
            scale,
            mute,
            title,
            percent,
            syncing: Cell::new(false),
            muted: Cell::new(false),
            edited: Cell::new(None),
            pending: Cell::new(None),
            scheduled: Cell::new(false),
        });
        row.update(channel);

        let weak = Rc::downgrade(&row);
        let target = channel.target.clone();
        let sender = tx.clone();
        row.scale.connect_value_changed(move |scale| {
            let Some(row) = weak.upgrade() else { return };
            if row.syncing.get() {
                return;
            }
            let value = scale.value();
            row.percent.set_text(&format!("{value:.0}%"));
            row.edited.set(Some(Instant::now()));
            row.pending.set(Some(value));
            if !row.scheduled.replace(true) {
                let weak = Rc::downgrade(&row);
                let target = target.clone();
                let sender = sender.clone();
                glib::timeout_add_local_once(Duration::from_millis(80), move || {
                    if let Some(row) = weak.upgrade() {
                        row.scheduled.set(false);
                        if let Some(value) = row.pending.take() {
                            let _ = sender.send(Request::Volume(target, value));
                        }
                    }
                });
            }
        });
        let weak = Rc::downgrade(&row);
        let target = channel.target.clone();
        let sender = tx.clone();
        row.mute.connect_clicked(move |_| {
            if let Some(row) = weak.upgrade() {
                let muted = !row.muted.get();
                row.edited.set(Some(Instant::now()));
                row.update_mute(muted);
                let _ = sender.send(Request::Mute(target.clone(), muted));
            }
        });

        let motion = gtk::EventControllerMotion::new();
        let weak = Rc::downgrade(&row);
        motion.connect_enter(move |_, _, _| {
            if let Some(row) = weak.upgrade() {
                row.root.add_css_class("pointer");
            }
        });
        let weak = Rc::downgrade(&row);
        motion.connect_leave(move |_| {
            if let Some(row) = weak.upgrade() {
                row.root.remove_css_class("pointer");
            }
        });
        row.root.add_controller(motion);

        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let pressed = Rc::new(Cell::new(false));
        let held = pressed.clone();
        let weak = Rc::downgrade(&row);
        keys.connect_key_pressed(move |_, key, _, _| {
            if key != gtk::gdk::Key::space && key != gtk::gdk::Key::KP_Space {
                return glib::Propagation::Proceed;
            }
            if !held.replace(true)
                && let Some(row) = weak.upgrade()
            {
                row.mute.emit_clicked();
            }
            glib::Propagation::Stop
        });
        let held = pressed.clone();
        keys.connect_key_released(move |_, key, _, _| {
            if key == gtk::gdk::Key::space || key == gtk::gdk::Key::KP_Space {
                held.set(false);
            }
        });
        row.root.add_controller(keys);
        let focus = gtk::EventControllerFocus::new();
        focus.connect_leave(move |_| pressed.set(false));
        row.root.add_controller(focus);
        row
    }

    fn update_mute(&self, muted: bool) {
        self.muted.set(muted);
        self.mute
            .set_label(if muted { "\u{f026}" } else { "\u{f028}" });
        self.mute
            .update_property(&[gtk::accessible::Property::Label(if muted {
                "Включить звук"
            } else {
                "Выключить звук"
            })]);
        self.mute.set_tooltip_text(Some(if muted {
            "Включить звук"
        } else {
            "Выключить звук"
        }));
        if muted {
            self.root.add_css_class("muted");
            self.mute.add_css_class("muted");
        } else {
            self.root.remove_css_class("muted");
            self.mute.remove_css_class("muted");
        }
    }

    fn update(&self, channel: &Channel) {
        self.title.set_text(&channel.title);
        if self
            .edited
            .get()
            .is_some_and(|t| t.elapsed() < Duration::from_millis(700))
        {
            return;
        }
        self.syncing.set(true);
        self.scale.set_value(channel.percent.clamp(0.0, 150.0));
        self.percent
            .set_text(&format!("{:.0}%", self.scale.value()));
        self.update_mute(channel.muted);
        self.syncing.set(false);
    }
}

pub struct Mixer {
    pub root: gtk::Box,
    master_box: gtk::Box,
    list: gtk::Box,
    status: Label,
    empty: Label,
    master: RefCell<Option<(Target, Rc<Row>)>>,
    rows: RefCell<HashMap<Target, Rc<Row>>>,
    tx: mpsc::Sender<Request>,
    active: Cell<bool>,
    refreshing: Cell<bool>,
    poll: RefCell<Option<glib::SourceId>>,
    error_until: Cell<Option<Instant>>,
    navigation: RefCell<Vec<Scale>>,
    focus_pending: Cell<bool>,
}

impl Mixer {
    pub fn build() -> Rc<Self> {
        let (tx, rx) = mpsc::channel();
        let (events, incoming) = async_channel::unbounded();
        std::thread::spawn(move || {
            while let Ok(request) = rx.recv() {
                let event = match request {
                    Request::Refresh => Event::Snapshot(read().map_err(|e| e.to_string())),
                    Request::Volume(target, value) => Event::Changed(
                        change(&target, Some(value), None).map_err(|e| e.to_string()),
                    ),
                    Request::Mute(target, muted) => Event::Changed(
                        change(&target, None, Some(muted)).map_err(|e| e.to_string()),
                    ),
                };
                if events.send_blocking(event).is_err() {
                    break;
                }
            }
        });
        let root = gtk::Box::new(Orientation::Vertical, 4);
        let master_box = gtk::Box::new(Orientation::Vertical, 0);
        root.append(&master_box);
        let heading = settings::label("Приложения");
        heading.add_css_class("qs-audio-heading");
        root.append(&heading);
        let status = settings::label("Загрузка…");
        status.add_css_class("qs-settings-status");
        root.append(&status);
        let list = gtk::Box::new(Orientation::Vertical, 4);
        let scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vscrollbar_policy(gtk::PolicyType::Automatic)
            .max_content_height(320)
            .propagate_natural_height(true)
            .child(&list)
            .build();
        root.append(&scroll);
        let empty = settings::label("Приложения с аудиопотоками появятся здесь автоматически.");
        root.append(&empty);
        let mixer = Rc::new(Self {
            root,
            master_box,
            list,
            status,
            empty,
            master: RefCell::new(None),
            rows: RefCell::new(HashMap::new()),
            tx,
            active: Cell::new(false),
            refreshing: Cell::new(false),
            poll: RefCell::new(None),
            error_until: Cell::new(None),
            navigation: RefCell::new(Vec::new()),
            focus_pending: Cell::new(false),
        });
        let weak = Rc::downgrade(&mixer);
        glib::MainContext::default().spawn_local(async move {
            while let Ok(event) = incoming.recv().await {
                let Some(mixer) = weak.upgrade() else { break };
                match event {
                    Event::Snapshot(result) => {
                        mixer.refreshing.set(false);
                        if !mixer.active.get() {
                            continue;
                        }
                        match result {
                            Ok(snapshot) => mixer.update(snapshot),
                            Err(error) => mixer.error(&error),
                        }
                    }
                    Event::Changed(Err(error)) => mixer.error(&error),
                    Event::Changed(Ok(())) => {}
                }
            }
        });
        mixer
    }

    fn refresh(&self) {
        if !self.refreshing.replace(true) {
            let _ = self.tx.send(Request::Refresh);
        }
    }

    pub fn start(self: &Rc<Self>) {
        self.active.set(true);
        self.focus_pending.set(true);
        self.refresh();
        if self.poll.borrow().is_none() {
            let weak = Rc::downgrade(self);
            let source = glib::timeout_add_local(Duration::from_secs(1), move || {
                let Some(mixer) = weak.upgrade() else {
                    return glib::ControlFlow::Break;
                };
                mixer.refresh();
                glib::ControlFlow::Continue
            });
            *self.poll.borrow_mut() = Some(source);
        }
    }

    pub fn stop(&self) {
        self.active.set(false);
        if let Some(source) = self.poll.borrow_mut().take() {
            source.remove();
        }
    }

    pub fn handle_navigation(&self, key: gtk::gdk::Key) -> bool {
        use gtk::gdk::Key;
        if !matches!(
            key,
            Key::Left
                | Key::Right
                | Key::Up
                | Key::Down
                | Key::KP_Left
                | Key::KP_Right
                | Key::KP_Up
                | Key::KP_Down
        ) {
            return false;
        }
        let scales = self.navigation.borrow();
        if scales.is_empty() {
            return true;
        }
        let current = scales.iter().position(|scale| scale.has_focus());
        match key {
            Key::Up | Key::KP_Up => {
                let index = current.map_or(0, |i| i.saturating_sub(1));
                scales[index].grab_focus();
            }
            Key::Down | Key::KP_Down => {
                let index = current.map_or(0, |i| (i + 1).min(scales.len() - 1));
                scales[index].grab_focus();
            }
            _ => {
                if let Some(index) = current {
                    let scale = &scales[index];
                    let adjustment = scale.adjustment();
                    let direction = if matches!(key, Key::Left | Key::KP_Left) {
                        -1.0
                    } else {
                        1.0
                    };
                    scale.set_value(
                        (scale.value() + direction * adjustment.step_increment())
                            .clamp(adjustment.lower(), adjustment.upper()),
                    );
                }
            }
        }
        true
    }

    fn error(&self, error: &str) {
        self.status.set_visible(true);
        self.status.set_text(error);
        self.status.add_css_class("error");
        self.error_until
            .set(Some(Instant::now() + Duration::from_secs(4)));
    }

    fn update(&self, snapshot: Snapshot) {
        if self
            .error_until
            .get()
            .is_none_or(|until| Instant::now() >= until)
        {
            self.status.remove_css_class("error");
            self.status.set_visible(false);
        }
        let mut master = self.master.borrow_mut();
        if master
            .as_ref()
            .is_none_or(|(target, _)| target != &snapshot.master.target)
        {
            if let Some((_, row)) = master.take() {
                self.master_box.remove(&row.root);
            }
            let row = Row::build(&snapshot.master, &self.tx);
            self.master_box.append(&row.root);
            *master = Some((snapshot.master.target.clone(), row));
        } else if let Some((_, row)) = master.as_ref() {
            row.update(&snapshot.master);
        }
        let mut navigation = Vec::new();
        if let Some((_, row)) = master.as_ref() {
            navigation.push(row.scale.clone());
        }

        let mut rows = self.rows.borrow_mut();
        let live: HashSet<_> = snapshot.streams.iter().map(|s| s.target.clone()).collect();
        rows.retain(|target, row| {
            if live.contains(target) {
                true
            } else {
                self.list.remove(&row.root);
                false
            }
        });
        let mut previous: Option<Widget> = None;
        for channel in &snapshot.streams {
            let row = rows.entry(channel.target.clone()).or_insert_with(|| {
                let row = Row::build(channel, &self.tx);
                self.list.append(&row.root);
                row
            });
            row.update(channel);
            navigation.push(row.scale.clone());
            self.list.reorder_child_after(&row.root, previous.as_ref());
            previous = Some(row.root.clone().upcast());
        }
        self.empty.set_visible(rows.is_empty());
        if self.focus_pending.replace(false)
            && let Some(scale) = navigation.first()
        {
            scale.grab_focus();
        }
        *self.navigation.borrow_mut() = navigation;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_numeric_volume_and_preserves_channel_peak() {
        let value: Value = serde_json::from_str(r#"{"volume":{"left":{"value":32768,"value_percent":"50%"},"right":{"value":65536,"value_percent":"100%"}}}"#).unwrap();
        assert_eq!(volume(&value).unwrap(), 100.0);
        assert!(volume(&serde_json::json!({})).is_err());
    }

    #[test]
    fn hides_internal_links_but_keeps_paused_apps_and_stream_identity() {
        let streams=parse_streams(r#"[
            {"index":1,"properties":{"node.virtual":"true"}},
            {"index":2,"corked":true,"mute":true,"volume":{"mono":{"value":32768}},"properties":{"application.name":"Browser","media.name":"Video","object.serial":"123"}},
            {"index":3,"volume":{"mono":{"value":65536}},"properties":{"application.process.binary":"player","object.serial":"124"}}
        ]"#).unwrap();
        assert_eq!(streams.len(), 2);
        assert_eq!(streams[0].title, "Browser");
        assert_eq!(streams[0].subtitle, "Video");
        assert_eq!(streams[0].percent, 50.0);
        assert!(streams[0].muted);
        assert_eq!(
            streams[0].target,
            Target::Stream {
                index: 2,
                serial: Some("123".to_string())
            }
        );
        assert_eq!(streams[1].title, "player");
    }

    #[test]
    fn groups_all_streams_of_an_app_and_keeps_the_row_identity_stable() {
        let streams = parse_streams(r#"[
          {"index":1,"mute":true,"volume":{"mono":{"value":32768}},"properties":{"application.name":"Browser","application.process.binary":"browser","object.serial":"1"}},
          {"index":2,"mute":false,"volume":{"mono":{"value":65536}},"properties":{"application.name":"Browser","application.process.binary":"browser","object.serial":"2"}},
          {"index":3,"mute":false,"volume":{"mono":{"value":65536}},"properties":{"application.name":"Other","application.process.binary":"browser","object.serial":"3"}}
        ]"#).unwrap();
        let grouped = applications(streams.clone());
        assert_eq!(grouped.len(), 2);
        assert_eq!(grouped[0].title, "Browser");
        assert_eq!(grouped[0].percent, 100.0);
        assert!(!grouped[0].muted);
        assert_eq!(
            grouped[0].target,
            applications(vec![streams[1].clone()])[0].target
        );
        assert!(applications(vec![streams[0].clone()])[0].muted);
    }
}
