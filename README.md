# Teto Dots

Arch Linux + Hyprland configs in the **Ashen** theme with a custom `#0e1116` background.
The repository contains configuration files and every referenced image —
no caches, logs, sessions, history or secrets.

<img src="assets/preview.png" alt="Desktop preview" width="100%">

> Theme: [ashen.nvim](https://github.com/ficd0/ashen.nvim) and the official
> Ashen extras for kitty, fuzzel, yazi and Zed.

---

## Palette

| Role | Color |
|---|---|
| Background | `#0e1116` |
| Panel | `#191919` |
| Surface | `#212121` |
| Surface 2 | `#323232` |
| Border | `#535353` |
| Text | `#b4b4b4` |
| Muted text | `#737373` |
| Accent | `#DF6464` |
| Red | `#B14242` |
| Orange | `#D87C4A` |
| Warning | `#E5A72A` |
| Success | `#629C7D` |
| Info / teal | `#4A8B8B` |

---

## Structure

```
teto-dots/
├── README.md
├── PACKAGES.md                   # full package/source list
├── install.sh                    # automated package + config install
├── packages/
│   ├── pacman.txt                # official repositories
│   ├── extra-pacman.txt          # without the base system (85)
│   ├── base.txt                  # excluded base packages
│   └── aur.txt                   # AUR (yay)
├── assets/
│   └── preview.png               # README preview image
├── fonts/
│   └── fontawesome/              # local fonts
├── themes/
│   └── TokyoDark/                # GTK theme (Ashen)
├── system/
│   └── ly/config.ini             # → /etc/ly/config.ini (Ashen, no matrix)
├── .zshrc                        # zsh + custom Ashen prompt
├── .gtkrc-2.0                    # GTK2
├── .config/                      # → ~/.config
│   ├── teto/assets/
│   │   ├── wallpapers/night_city.jpg   # Hyprland/hyprlock wallpaper
│   │   └── logos/logo.png              # fastfetch/neofetch logo
│   ├── hypr/                     # Hyprland (lua), hyprlock
│   ├── kitty/
│   ├── fuzzel/
│   ├── waybar/
│   ├── dunst/
│   ├── btop/
│   ├── fastfetch/
│   ├── neofetch/
│   ├── cava/
│   ├── yazi/
│   ├── nvim/                     # LazyVim + ashen.nvim
│   ├── zed/
│   ├── opencode/
│   ├── Kvantum/
│   ├── qt5ct/
│   ├── qt6ct/
│   ├── gtk-3.0/
│   ├── gtk-4.0/
│   ├── gtklock/
│   ├── wofi/
│   ├── celluloid/
│   ├── gowall/
│   ├── fontconfig/
│   ├── xsettingsd/
│   ├── nwg-look/
│   ├── justray/
│   ├── vesktop/
│   ├── dolphinrc
│   ├── htoprc
│   ├── kdeglobals
│   ├── mimeapps.list
│   └── user-dirs.dirs
├── .local/
│   ├── bin/neofetch             # wrapper: image_backend=kitty + no line wrap
│   └── share/
│       ├── neofetch-shim/       # identify/convert without ImageMagick
│       └── PrismLauncher/themes/Ashen/
└── extras/
    ├── dark-reader/             # Dark Reader settings (Zen)
    ├── obsidian/                # Ashen theme + appearance.json
    └── prism/                   # copy of the Prism Launcher theme
```

---

## Applications

| Application | Location | What is configured |
|---|---|---|
| **Hyprland** | `.config/hypr/` | Active `hyprland.lua`, legacy `hyprland.conf`, `hyprlock.conf`, `HDMI-A-1` 1920×1080@180, scale 1, wallpaper from `.config/teto/assets/wallpapers/` |
| **Kitty** | `.config/kitty/kitty.conf` | Ashen, JetBrainsMono NF 11, opacity 0.96, padding 20, no bell |
| **Fuzzel** | `.config/fuzzel/fuzzel.ini` | Ashen, no icons or outline, font size 16, width 19, nearly square corners |
| **Waybar** | `.config/waybar/` | Ashen, CPU/memory every 2 s, modules arch/workspaces/clock/tray/cpu-memory/language/settings |
| **Dunst** | `.config/dunst/dunstrc` | Notifications in the Ashen palette |
| **btop** | `.config/btop/` | Ashen theme (the file is historically named `tokyodark.theme`) |
| **fastfetch** | `.config/fastfetch/` | Ashen, `kitty-direct` PNG logo 36×18, `disableLinewrap`, logo from `.config/teto/assets/logos/` |
| **neofetch** | `.config/neofetch/` | Ashen, PNG logo via kitty, `crop_mode=none`, `gap=3`, logo from `.config/teto/assets/logos/` |
| **cava** | `.config/cava/` | Ashen + shaders |
| **Yazi** | `.config/yazi/` | Official `ashen` flavor |
| **Neovim** | `.config/nvim/` | LazyVim + `ficd0/ashen.nvim`, background `#0e1116` |
| **Zed** | `.config/zed/` | `Ashen` theme, JetBrainsMono NF font |
| **opencode** | `.config/opencode/` | `ashen` theme (`cli.json`), `opencode.jsonc`, no keys or `node_modules` |
| **GTK 2/3/4** | `.config/gtk-*`, `.gtkrc-2.0` | Dark theme, Papirus-Dark, JetBrainsMono NF |
| **Qt 5/6** | `.config/qt5ct`, `.config/qt6ct` | Fusion + `Gruvbox-Soft` color scheme (repainted in Ashen) |
| **Kvantum** | `.config/Kvantum/` | `TokyoDark` theme (Ashen palette inside) |
| **gtklock** | `.config/gtklock/` | Ashen layout and styles |
| **wofi** | `.config/wofi/` | Ashen power menu |
| **Celluloid / mpv** | `.config/celluloid/mpv.conf` | Player settings |
| **gowall** | `.config/gowall/` | Wallpaper config and theme |
| **fontconfig** | `.config/fontconfig/fonts.conf` | Fonts and antialiasing |
| **xsettingsd / nwg-look** | `.config/xsettingsd`, `.config/nwg-look` | GTK settings for XWayland |
| **htop** | `.config/htoprc` | htop settings |
| **justray** | `.config/justray/config.json` | Routing: Discord, Telegram, Codex, Zen, Vesktop go through the VPN, everything else direct |
| **Vesktop** | `.config/vesktop/` | `quickCss.css` in the Ashen palette + settings |
| **Obsidian** | `extras/obsidian/` | Local `Ashen` theme, `appearance.json` |
| **Prism Launcher** | `.local/share/PrismLauncher/themes/Ashen/` | Local `Ashen` theme |
| **Dark Reader** | `extras/dark-reader/zen-darkreader.json` | Background `#0e1116`, text `#b4b4b4`, selection `#DF6464`, scrollbar `#323232` |
| **Zsh** | `.zshrc` | Prompt `[user@pc ~]$`, per-element colors, p10k disabled |
| **ly** | `system/ly/config.ini` → `/etc/ly/` | Ashen: background `#0e1116`, text `#b4b4b4`, border `#DF6464`, errors `#C53030`, animation `none` (matrix disabled) |
| **Dolphin / MIME** | `.config/dolphinrc`, `mimeapps.list`, `kdeglobals` | File associations and Dolphin appearance |
| **XDG directories** | `.config/user-dirs.dirs` | Standard user folders |
| **Media** | `.config/teto/assets/` | `night_city.jpg` for the wallpaper and `logo.png` for fastfetch/neofetch |

---

## Installation

Automatic — packages and configs:

```sh
git clone <repo-url> ~/teto-dots
cd ~/teto-dots
chmod +x install.sh
./install.sh
```

The script:

1. installs **152 packages** from the official repositories via `pacman`
   (or **85** with `--extra-only`, without the base system);
2. installs **21 packages** from the AUR via `yay` (builds `yay` if missing);
3. backs up replaced configs to `~/.teto-dots-backup-YYYYMMDD-HHMMSS`;
4. copies `.config`, `.local`, `.zshrc`, `.gtkrc-2.0`, the GTK theme, fonts
   and the Obsidian theme;
5. substitutes your `$HOME` for `/home/ragees`;
6. restarts waybar/dunst and reloads Hyprland if they are running;
7. writes `system/ly/config.ini` to `/etc/ly/config.ini` (via `sudo`,
   with a `config.ini.bak-*` backup); the theme takes effect after logout.

Flags:

```sh
./install.sh --packages-only   # packages only
./install.sh --configs-only    # configs only
./install.sh --extra-only      # skip base/kernel/Xorg (106 packages)
./install.sh --dry-run         # print commands without running them
./install.sh --yes             # no prompts
```

The full package list and sources are in [`PACKAGES.md`](PACKAGES.md).

### Manual config installation

If the packages are already installed:

```sh
cd ~/teto-dots

mkdir -p ~/.config ~/.local/bin ~/.local/share ~/.themes ~/.local/share/fonts
cp -a .config/. ~/.config/
cp -a .local/bin/. ~/.local/bin/
cp -a .local/share/. ~/.local/share/
cp -a .zshrc .gtkrc-2.0 ~/
cp -a themes/TokyoDark ~/.themes/
cp -a fonts/fontawesome ~/.local/share/fonts/

# Obsidian
mkdir -p ~/RaGeeS/.obsidian/themes
cp -a extras/obsidian/Ashen ~/RaGeeS/.obsidian/themes/
cp -a extras/obsidian/appearance.json ~/RaGeeS/.obsidian/

# substitute the home directory
grep -rIl '/home/ragees' ~/.config ~/.local 2>/dev/null | while read -r f; do
    sed -i "s|/home/ragees|$HOME|g" "$f"
done

# ly (system config)
sudo cp -a /etc/ly/config.ini /etc/ly/config.ini.bak
sudo install -m 644 system/ly/config.ini /etc/ly/config.ini
```

The images (wallpaper and logo) live inside `.config/teto/assets/` and are
copied together with the configs.

### After installation

1. **opencode keys.** `opencode.jsonc` references
   `~/.config/opencode/*.key`. Create those files yourself — they are not
   included in the repository.
2. **Dark Reader.** Import `extras/dark-reader/zen-darkreader.json` in
   Dark Reader → Dev tools → Import settings.
3. **Prism Launcher.** The theme is already in
   `~/.local/share/PrismLauncher/themes/Ashen`; select it in
   Settings → Appearance.
4. **Vesktop.** `quickCss.css` is enabled in Vesktop settings → Custom CSS.
5. **Obsidian.** Select the `Ashen` theme in Appearance.
6. Log out and back in so the GTK/Qt themes, fonts and zsh take effect.

---

## Dependencies

The full list of 173 packages (or 106 without the base system) is in
[`PACKAGES.md`](PACKAGES.md) and `packages/*.txt`. The essentials for the
current look:

- `hyprland`, `hyprlock`, `waybar`, `dunst`, `kitty`, `fuzzel`
- `btop`, `fastfetch`, `neofetch`, `cava`, `yazi`, `htop`
- `neovim` (LazyVim), `zed`, `opencode`
- `qt5ct`, `qt6ct`, `kvantum`, `nwg-look`, `xsettingsd`
- `papirus-icon-theme`, `ttf-jetbrains-mono-nerd`
- `awww` — wallpaper setup
- `grim`, `slurp`, `hyprshot` for screenshots
- `kitten` (kitty) for images in neofetch
- `python-pillow` for the neofetch shim (`identify`)

`imagemagick` is **not** required: neofetch uses the shim from
`.local/share/neofetch-shim`. The `.local/bin/neofetch` wrapper also disables
automatic line wrapping (`ESC[?7l`) so long text does not run under the logo.

---

## What is not included

- shell history (`.zsh_history`, `.bash_history`), caches and logs;
- Zen/Firefox browser profiles (`zen/`, `mozilla/`) — only the Dark Reader
  settings in `extras/`;
- `node_modules`, `sessionData`, `Crashpad`, `Singleton*` and other runtime data;
- keys and tokens (`*.key`, `service.json`);
- backups (`*.bak`, `*.tmp*`);
- local builds and pipx environments (`quicksettings`, `settings-app`, `uv`,
  `lyrics`, `maigret`) — these are not packages and are not installed by the script.

The wallpaper and logo **are** included — they live in `.config/teto/assets/`.

---

## Notes

- Directories and files named `tokyodark`/`TokyoDark` are kept for
  compatibility — they already contain the Ashen palette.
- Hyprland 0.57+ uses `hyprland.lua`; `hyprland.conf` is a legacy copy.
- System scale is 1×; fuzzel is scaled separately (font size 16).
- `justray` routes 5 applications through the VPN, all other traffic goes direct.

---

## Credits

- [ficd0/ashen.nvim](https://github.com/ficd0/ashen.nvim) — palette and Neovim theme
- Ashen extras — kitty, fuzzel, yazi, Zed
- [LazyVim](https://www.lazyvim.org/) — Neovim base
