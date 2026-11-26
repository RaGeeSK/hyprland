# Teto Dots

Arch Linux + Hyprland dotfiles in the **Ashen** theme with a `#0e1116` background.

<img src="assets/preview.png" alt="Desktop preview" width="100%">

> Sorry for the extra apps and packages in this repo — this is my personal
> daily-driver setup, and everything here is something I actually use.

## Install

```sh
git clone <repo-url> ~/teto-dots
cd ~/teto-dots
./install.sh
```

The script installs packages, copies configs, backs up the files it replaces,
substitutes `__HOME__` with your home directory and writes `system/ly/config.ini`
to `/etc/ly` via `sudo`.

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
cp -a themes/TokyoDark ~/.themes/
cp -a fonts/fontawesome ~/.local/share/fonts/

find ~/.config ~/.local ~/.zshrc -type f -exec grep -Il '__HOME__' {} + |
while read -r f; do sed -i "s|__HOME__|$HOME|g" "$f"; done

sudo install -m 644 system/ly/config.ini /etc/ly/config.ini
```

The wallpaper and logo are stored in `.config/teto/assets/` and copied with the
rest of the configs.

## After installation

- create `~/.config/opencode/*.key`;
- import `extras/dark-reader/zen-darkreader.json` into Dark Reader;
- select the `Ashen` theme in Obsidian and Prism Launcher, enable the Vesktop
  custom CSS;
- log out and back in to apply GTK/Qt themes, fonts and zsh.

## Not included

Shell history, caches, logs, browser profiles, keys/tokens, backups and local
builds/pipx environments.

## Notes

- `tokyodark`/`TokyoDark` names are kept for compatibility; the palette is Ashen.
- Hyprland 0.57+ uses `hyprland.lua`; `hyprland.conf` is a legacy copy.
- System scale is 1×, fuzzel is scaled separately.
- The `ly` theme is applied after the display manager restarts.

## Credits

- [ficd0/ashen.nvim](https://github.com/ficd0/ashen.nvim) — palette and Neovim theme
- Ashen extras — kitty, fuzzel, yazi, Zed
- [LazyVim](https://www.lazyvim.org/) — Neovim base
