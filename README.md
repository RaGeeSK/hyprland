# Teto Dots

Arch Linux + Hyprland dotfiles in the **Ashen** theme with a `#0e1116` background.

<img src="assets/preview.png" alt="Desktop preview" width="100%">

> Sorry for the extra apps and packages in this repo — this is my personal
> daily-driver setup, and everything here is something I actually use.

## Install

You can copy this entire folder (including hidden files) to a new **installed
Arch Linux** system; cloning Git is optional. This is a configuration installer,
not an operating system installer. Run it as your normal user with working
`sudo`, Internet access and the `[multilib]` repository enabled for Steam.
Install the prerequisites with `sudo pacman -Syu --needed python git base-devel`.
The installer updates the system before installing its packages.

For a copied folder:

```sh
cd ~/teto-dots
python3 check-files.py
bash install.sh
```

The integrity check verifies every bundled file and symlink against
`files-manifest.json`, including GTK4 links in their installed layout. After
intentional edits, refresh it with `python3 check-files.py --write-manifest`.
You can preview installation with `bash install.sh --configs-only --dry-run --yes`.
The package lists and a dry run were checked locally; a fresh OS installation
has not been performed as part of this audit.

Alternatively, clone the repository:

```sh
git clone https://github.com/RaGeeSK/hyprland.git ~/teto-dots
cd ~/teto-dots
./install.sh
```

The script installs packages, copies configs, backs up the files it replaces,
substitutes `__HOME__` with your home directory and installs the system configs
for `ly` and SDDM (`system/`) via `sudo`.

```sh
./install.sh --packages-only   # packages only
./install.sh --configs-only    # configs only
./install.sh --extra-only      # skip base system packages
./install.sh --dry-run         # show commands without running them
./install.sh --yes             # no prompts
```

The full package list is in [`PACKAGES.md`](PACKAGES.md).

## Manual install

```sh
cp -a .config/. ~/.config/
cp -a .local/. ~/.local/
cp -a .zshrc .gtkrc-2.0 ~/
mkdir -p ~/.oh-my-zsh ~/.themes ~/.local/share/fonts
cp -a extras/oh-my-zsh/. ~/.oh-my-zsh/
cp -a themes/TokyoDark ~/.themes/
cp -a fonts/fontawesome ~/.local/share/fonts/
mkdir -p ~/.icons
cp -a .icons/. ~/.icons/
bash extras/quicksettings/install.sh
bash extras/screen-translator/setup.sh
gsettings set org.gnome.desktop.interface cursor-theme Catppuccin-Ashen-Dark
gsettings set org.gnome.desktop.interface cursor-size 18

find ~/.config ~/.local ~/.zshrc -type f -exec grep -Il '__HOME__' {} + |
while read -r f; do sed -i "s|__HOME__|$HOME|g" "$f"; done

sudo install -m 644 system/ly/config.ini /etc/ly/config.ini
```

The wallpaper and logo are stored in `.config/teto/assets/` and copied with the
rest of the configs.

## Screen Translator

`Super+Shift+T` selects a screen region and shows a local translation into a chosen language (Russian by default)
in a floating Hyprland window (640×400). It supports English, Russian, German,
French, Spanish, Italian, Portuguese, Polish, Ukrainian, simplified Chinese,
Japanese and Korean, with automatic detection and manual OCR language selection.
Text already in the target language passes through unchanged; other directions
use English as a pivot when needed. Run `bash extras/screen-translator/setup.sh`
to choose the target interactively, or add `--target en` / `--target ru`.
The full dotfiles installer keeps the saved target or defaults to Russian. No daemon or online
API is used. The installer builds `extras/screen-translator` and downloads its
OCR / translation models once; see its README for controls and setup details.
`Home` remains the screenshot shortcut.

## Rust Book in Russian

Run `rust-book` to open the downloaded Russian translation in your browser.
Reading, navigation and search work locally with the Ashen theme; no server or
daemon is needed. The full installer prepares the book automatically. To install
or rebuild it separately, run `python3 extras/rust-book/install.py`.
The first installation requires Internet; online playground execution and links
to external documentation still require a connection. Fonts come from the system.
The theme is editable in `~/.config/rust-book/ashen.css` and refreshed on launch.
Source and build tools are pinned; see `extras/rust-book/README.md`.

## After installation

- create `~/.config/opencode/*.key`;
- import `extras/dark-reader/zen-darkreader.json` into Dark Reader;
- in Telegram, open Settings → Chat settings → ⋮ → Create theme →
  Import existing theme, and select `~/.local/share/telegram-themes/Ashen/Ashen.tdesktop-theme`;
- select the `Ashen` theme in Obsidian and Prism Launcher, enable the Vesktop
  custom CSS;
- in Prism Launcher, select the `Teto` catpack in Settings → Appearance.
  It is bundled in `.local/share/PrismLauncher/catpacks/Teto` and copied by the installer;
- log out and back in to apply GTK/Qt themes, fonts and zsh.

## Notes

- Run `hyprsnow` for a light Ashen snow overlay; stop it with `pkill -x hyprsnow`.
  It starts automatically with Hyprland. Settings are in `~/.config/hypr/hyprsnow.lua`
  (60 FPS, intensity 2, hidden over fullscreen windows). The installer builds the
  official source at a pinned revision; run `bash extras/hyprsnow/install.sh`
  to install it separately. The first build needs Internet access.

- The Zapret tray icon opens a menu with start/stop and ALT strategy selection.
  Coral means running; grey means stopped. Actions use a standard polkit password
  prompt. Switching strategy preserves the other settings and restarts only a
  running service; cancelling authentication restores the previous configuration.
  It controls an existing `zapret_discord_youtube.service` and installation at
  `~/.local/share/zapret-discord-youtube-linux`; Zapret itself is not bundled.
  The installer enables `zapret-tray.service` for the user. After copying files
  manually, run `systemctl --user daemon-reload` and
  `systemctl --user enable --now zapret-tray.service`.

- `lyrics` shows synced terminal lyrics without the provider label in the bottom-left
  corner. The pinned 0.4.0 source and licenses are in `extras/terminal-lyrics`;
  rebuild with `bash extras/terminal-lyrics/install-ashen.sh`.

- Oh My Zsh and the git/autosuggestions plugins are bundled in
  `extras/oh-my-zsh`; no separate download is needed for the shell configuration.
- NetworkManager, Bluetooth and PipeWire services are enabled by the installer.
  Connect to Wi-Fi and pair Bluetooth devices on the new machine yourself.
- The Lua monitor configuration preserves the original 1080p/180Hz HDMI rule
  and includes a preferred-mode fallback for other connectors. Adjust the
  explicit rule if a different monitor uses the same HDMI connector.
- Browser profiles, cookies, passwords, Obsidian vaults, Minecraft instances,
  VPN subscriptions, API keys and application accounts are intentionally absent.
  The included browser configuration does not reproduce profile-specific Zen mods.
- `tokyodark`/`TokyoDark` names are kept for compatibility; the palette is Ashen.
- Spotify uses the custom Spicetify Ashen theme and the adblockify extension.
  Extension source, pinned upstream revision and MIT license are included in
  `.config/spicetify/Extensions/`. Run `spicetify backup apply` after initially
  launching Spotify and copying the configs; Spotify application assets must be
  writable by your user. Reapplying may be necessary after Spotify updates.
- Hyprland 0.57+ uses `hyprland.lua`; `hyprland.conf` is a legacy copy.
- The custom Rust quicksettings menu is included in `extras/quicksettings` and
  built by the installer. See its README for build requirements and controls.
- The cursor is Catppuccin Mocha Dark recolored to Ashen, size 18; both Xcursor
  and Hyprcursor formats are included in `.local/share/icons/Catppuccin-Ashen-Dark`.
  Upstream cursor credits and license, palette and rebuild script are included there.
- System scale is 1×, fuzzel is scaled separately.
- `wl-clip-persist` keeps the regular clipboard available after the source app
  closes. `cliphist` provides clipboard history separately; both start with Hyprland.
- Package installation selects `amd-ucode` on AMD systems and includes RTKit,
  UPower and the wireless regulatory database. For the diagnosed boot warnings,
  run `sudo bash system/fix-boot.sh`, then reboot. This rebuilds the initramfs,
  starts RTKit, enables UPower and corrects the Bluetooth configuration directory mode.
- SDDM is enabled with the minimal Ashen theme and the Hyprland wallpaper;
  `ly` stays installed as a fallback.

## Credits

- [ficd0/ashen.nvim](https://github.com/ficd0/ashen.nvim) — palette and Neovim theme
- Ashen extras — kitty, fuzzel, yazi, Zed
- [LazyVim](https://www.lazyvim.org/) — Neovim base
