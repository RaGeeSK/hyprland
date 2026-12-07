# Quicksettings

Custom Rust/GTK4 layer-shell menu. Wi-Fi, Bluetooth pairing, notification history,
power actions, an MPRIS now-playing card, master volume and grouped application volume controls.

Build and install: `bash extras/quicksettings/install.sh` from the dotfiles root.
Requires Rust 1.93+, GTK 4.22+, gtk4-layer-shell 1.3+ and pkg-config. Runtime tools:
NetworkManager (`nmcli`), BlueZ (`bluetoothctl`), Dunst (`dunstctl`), PulseAudio
utilities (`pactl`, also available with PipeWire's PulseAudio compatibility service).

`quicksettings` toggles the panel; `--show`, `--hide`, `--daemon`, `--quit` and
`--power` are also available. Styles are loaded from `~/.config/quicksettings/style.css`.

In the audio page, Up/Down selects a slider, Left/Right changes volume by 5%,
and Space toggles mute. Volume percentages remain visible and update while adjusting. The mute button is shown on mouse hover.

Development source on the original workstation: `~/Projects/menu-rs`. Keep this
public source copy and its CSS synchronized with that project.

The main page shows the current track above master volume: artwork, title, artist
and previous/play-pause/next controls. Playing players take priority, then Spotify.
The card hides when no track is available. HTTP(S) artwork requires `curl`; local
artwork is supported too. Artwork is downloaded only when its URL changes.
