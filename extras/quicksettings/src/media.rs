//! MPRIS playback metadata and controls; all I/O runs away from the GTK thread.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::process::Command;
use std::rc::Rc;

use gio::prelude::*;
use gtk::prelude::*;
use gtk::{Button, Label, Orientation, glib};

const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
type Properties = HashMap<String, glib::Variant>;

#[derive(Clone, Debug)]
pub struct Track {
    player: String,
    title: String,
    artist: String,
    cover: String,
    playing: bool,
    can_play: bool,
    can_pause: bool,
    can_previous: bool,
    can_next: bool,
}

fn text(properties: &Properties, key: &str) -> String {
    properties
        .get(key)
        .and_then(|v| v.str())
        .unwrap_or_default()
        .to_string()
}

fn flag(properties: &Properties, key: &str) -> bool {
    properties
        .get(key)
        .and_then(|v| v.get::<bool>())
        .unwrap_or(false)
}

fn parse_track(player: String, properties: &Properties) -> Option<Track> {
    let metadata = properties.get("Metadata")?.get::<Properties>()?;
    let title = text(&metadata, "xesam:title");
    if title.trim().is_empty() {
        return None;
    }
    let artist = metadata
        .get("xesam:artist")
        .and_then(|v| v.get::<Vec<String>>())
        .unwrap_or_default()
        .join(", ");
    let control = flag(properties, "CanControl");
    Some(Track {
        player,
        title,
        artist,
        cover: text(&metadata, "mpris:artUrl"),
        playing: text(properties, "PlaybackStatus") == "Playing",
        can_play: control && flag(properties, "CanPlay"),
        can_pause: control && flag(properties, "CanPause"),
        can_previous: control && flag(properties, "CanGoPrevious"),
        can_next: control && flag(properties, "CanGoNext"),
    })
}

fn preferred(tracks: &mut [Track]) {
    tracks.sort_by_key(|t| {
        (
            !t.playing,
            !t.player.starts_with("org.mpris.MediaPlayer2.spotify"),
            t.player.clone(),
        )
    });
}

pub fn read_track() -> Option<Track> {
    let connection = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).ok()?;
    let names = connection
        .call_sync(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
            "ListNames",
            None,
            None,
            gio::DBusCallFlags::NONE,
            300,
            gio::Cancellable::NONE,
        )
        .ok()?
        .child_value(0)
        .get::<Vec<String>>()?;
    let mut tracks = Vec::new();
    for name in names
        .into_iter()
        .filter(|n| n.starts_with("org.mpris.MediaPlayer2."))
        .take(16)
    {
        let Ok(reply) = connection.call_sync(
            Some(&name),
            PATH,
            "org.freedesktop.DBus.Properties",
            "GetAll",
            Some(&(PLAYER,).to_variant()),
            None,
            gio::DBusCallFlags::NONE,
            300,
            gio::Cancellable::NONE,
        ) else {
            continue;
        };
        if let Some(properties) = reply.child_value(0).get::<Properties>()
            && let Some(track) = parse_track(name, &properties)
        {
            tracks.push(track);
        }
    }
    preferred(&mut tracks);
    tracks.into_iter().next()
}

fn artwork(uri: &str) -> Option<Vec<u8>> {
    const LIMIT: u64 = 2 * 1024 * 1024;
    if uri.starts_with("file://") {
        let path = gio::File::for_uri(uri).path()?;
        let metadata = path.metadata().ok()?;
        if !metadata.is_file() || metadata.len() > LIMIT {
            return None;
        }
        return std::fs::read(path).ok();
    }
    if !uri.starts_with("https://") && !uri.starts_with("http://") {
        return None;
    }
    let result = Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--location",
            "--proto",
            "=http,https",
            "--proto-redir",
            "=http,https",
            "--connect-timeout",
            "1",
            "--max-time",
            "3",
            "--max-filesize",
            "2097152",
            uri,
        ])
        .output()
        .ok()?;
    (result.status.success() && result.stdout.len() as u64 <= LIMIT).then_some(result.stdout)
}

fn thumbnail(bytes: Vec<u8>) -> Option<Vec<u8>> {
    let stream = gio::MemoryInputStream::from_bytes(&glib::Bytes::from_owned(bytes));
    gtk::gdk_pixbuf::Pixbuf::from_stream_at_scale(&stream, 40, 40, true, gio::Cancellable::NONE)
        .ok()?
        .save_to_bufferv("png", &[])
        .ok()
}

pub struct View {
    pub root: gtk::Box,
    pub controls: [Button; 3],
    title: Label,
    artist: Label,
    cover: gtk::Picture,
    placeholder: Label,
    track: Rc<RefCell<Option<Track>>>,
    cover_uri: RefCell<String>,
    cover_generation: Rc<Cell<u64>>,
}

impl View {
    pub fn build() -> Self {
        let root = gtk::Box::new(Orientation::Horizontal, 8);
        root.add_css_class("qs-media");
        root.set_visible(false);
        let art = gtk::Box::new(Orientation::Horizontal, 0);
        art.add_css_class("qs-media-art");
        art.set_overflow(gtk::Overflow::Hidden);
        let cover = gtk::Picture::new();
        cover.set_size_request(40, 40);
        cover.set_can_shrink(true);
        cover.set_content_fit(gtk::ContentFit::Cover);
        cover.set_visible(false);
        let placeholder = Label::new(Some("\u{f001}"));
        placeholder.add_css_class("qs-media-placeholder");
        placeholder.set_size_request(40, 40);
        art.append(&cover);
        art.append(&placeholder);
        root.append(&art);
        let info = gtk::Box::new(Orientation::Vertical, 2);
        info.set_hexpand(true);
        info.set_valign(gtk::Align::Center);
        let title = Label::new(None);
        title.add_css_class("qs-media-title");
        let artist = Label::new(None);
        artist.add_css_class("qs-media-artist");
        for label in [&title, &artist] {
            label.set_xalign(0.0);
            label.set_ellipsize(gtk::pango::EllipsizeMode::End);
            label.set_max_width_chars(18);
            info.append(label);
        }
        root.append(&info);
        let track = Rc::new(RefCell::new(None::<Track>));
        let controls = [
            Button::with_label("\u{f048}"),
            Button::with_label("\u{f04b}"),
            Button::with_label("\u{f051}"),
        ];
        for (button, method, description) in [
            (&controls[0], "Previous", "Предыдущий трек"),
            (&controls[1], "PlayPause", "Воспроизвести / пауза"),
            (&controls[2], "Next", "Следующий трек"),
        ] {
            button.add_css_class("qs-media-control");
            button.set_valign(gtk::Align::Center);
            button.set_tooltip_text(Some(description));
            button.update_property(&[gtk::accessible::Property::Label(description)]);
            let selection = track.clone();
            button.connect_clicked(move |_| {
                let Some(selected) = selection.borrow().clone() else {
                    return;
                };
                std::thread::spawn(move || {
                    let result = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE)
                        .and_then(|bus| {
                            bus.call_sync(
                                Some(&selected.player),
                                PATH,
                                PLAYER,
                                method,
                                None,
                                None,
                                gio::DBusCallFlags::NONE,
                                1000,
                                gio::Cancellable::NONE,
                            )
                        });
                    if let Err(error) = result {
                        log::warn!("MPRIS {method}: {error}");
                    }
                });
            });
            root.append(button);
        }
        Self {
            root,
            controls,
            title,
            artist,
            cover,
            placeholder,
            track,
            cover_uri: RefCell::new(String::new()),
            cover_generation: Rc::new(Cell::new(0)),
        }
    }

    pub fn update(&self, track: Option<&Track>) {
        *self.track.borrow_mut() = track.cloned();
        self.root.set_visible(track.is_some());
        let Some(track) = track else {
            self.cover_uri.borrow_mut().clear();
            self.cover_generation
                .set(self.cover_generation.get().wrapping_add(1));
            self.cover.set_paintable(gtk::gdk::Paintable::NONE);
            self.cover.set_visible(false);
            self.placeholder.set_visible(true);
            return;
        };
        self.title.set_text(&track.title);
        self.title.set_tooltip_text(Some(&track.title));
        self.artist.set_text(&track.artist);
        self.artist.set_tooltip_text(Some(&track.artist));
        self.artist.set_visible(!track.artist.is_empty());
        self.controls[0].set_sensitive(track.can_previous);
        self.controls[1].set_sensitive(if track.playing {
            track.can_pause
        } else {
            track.can_play
        });
        self.controls[2].set_sensitive(track.can_next);
        self.controls[1].set_label(if track.playing {
            "\u{f04c}"
        } else {
            "\u{f04b}"
        });
        if *self.cover_uri.borrow() == track.cover {
            return;
        }
        *self.cover_uri.borrow_mut() = track.cover.clone();
        let generation = self.cover_generation.get().wrapping_add(1);
        self.cover_generation.set(generation);
        self.cover.set_visible(false);
        self.placeholder.set_visible(true);
        if track.cover.is_empty() {
            return;
        }
        let uri = track.cover.clone();
        let (tx, rx) = async_channel::bounded(1);
        std::thread::spawn(move || {
            let _ = tx.send_blocking(artwork(&uri).and_then(thumbnail));
        });
        let cover = self.cover.downgrade();
        let placeholder = self.placeholder.downgrade();
        let current = self.cover_generation.clone();
        glib::MainContext::default().spawn_local(async move {
            if let Ok(Some(bytes)) = rx.recv().await
                && current.get() == generation
                && let (Some(cover), Some(placeholder)) = (cover.upgrade(), placeholder.upgrade())
                && let Ok(texture) = gtk::gdk::Texture::from_bytes(&glib::Bytes::from_owned(bytes))
            {
                cover.set_paintable(Some(&texture));
                cover.set_visible(true);
                placeholder.set_visible(false);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn properties(title: &str, status: &str) -> Properties {
        HashMap::from([
            (
                "Metadata".into(),
                HashMap::from([
                    ("xesam:title".to_string(), title.to_variant()),
                    ("xesam:artist".to_string(), vec!["One", "Two"].to_variant()),
                ])
                .to_variant(),
            ),
            ("PlaybackStatus".into(), status.to_variant()),
            ("CanControl".into(), true.to_variant()),
            ("CanPlay".into(), true.to_variant()),
        ])
    }

    #[test]
    fn reads_mpris_metadata_and_rejects_empty_tracks() {
        let track = parse_track("test".into(), &properties("Song <&>\nTitle", "Playing")).unwrap();
        assert_eq!(track.title, "Song <&>\nTitle");
        assert_eq!(track.artist, "One, Two");
        assert!(track.playing && track.can_play);
        assert!(!track.can_next);
        assert!(parse_track("test".into(), &properties(" ", "Paused")).is_none());
    }

    #[test]
    fn prefers_playing_player_then_spotify() {
        let mut tracks = vec![
            parse_track(
                "org.mpris.MediaPlayer2.spotify".into(),
                &properties("Paused", "Paused"),
            )
            .unwrap(),
            parse_track(
                "org.mpris.MediaPlayer2.test".into(),
                &properties("Active", "Playing"),
            )
            .unwrap(),
        ];
        preferred(&mut tracks);
        assert_eq!(tracks[0].title, "Active");
        tracks[1].playing = true;
        preferred(&mut tracks);
        assert!(tracks[0].player.ends_with("spotify"));
    }
}
