# Teto Dots

Конфиги Arch Linux + Hyprland в теме **Ashen** с сохранённым фоном `#0e1116`.
Репозиторий содержит конфигурационные файлы и все зависимые изображения —
без кэшей, логов, сессий, истории и секретов.

<img src="assets/preview.png" alt="Превью рабочего стола" width="100%">

> Тема: [ashen.nvim](https://github.com/ficd0/ashen.nvim) и официальные
> Ashen-extras для kitty, fuzzel, yazi, Zed.

---

## Палитра

| Роль | Цвет |
|---|---|
| Фон | `#0e1116` |
| Панель | `#191919` |
| Поверхность | `#212121` |
| Поверхность 2 | `#323232` |
| Граница | `#535353` |
| Текст | `#b4b4b4` |
| Приглушённый текст | `#737373` |
| Акцент | `#DF6464` |
| Красный | `#B14242` |
| Оранжевый | `#D87C4A` |
| Warning | `#E5A72A` |
| Success | `#629C7D` |
| Info / teal | `#4A8B8B` |

---

## Структура

```
teto-dots/
├── README.md
├── PACKAGES.md                   # полный список пакетов и источников
├── install.sh                    # автоустановка пакетов и конфигов
├── packages/
│   ├── pacman.txt                # официальные репозитории
│   ├── extra-pacman.txt          # без базовой системы (85)
│   ├── base.txt                  # исключённые базовые пакеты
│   └── aur.txt                   # AUR (yay)
├── assets/
│   └── preview.png               # превью для README
├── fonts/
│   └── fontawesome/              # локальные шрифты
├── themes/
│   └── TokyoDark/                # GTK-тема (Ashen)
├── system/
│   └── ly/config.ini             # → /etc/ly/config.ini (Ashen, без matrix)
├── .zshrc                        # zsh + свой промпт Ashen
├── .gtkrc-2.0                    # GTK2
├── .config/                      # → ~/.config
│   ├── teto/assets/
│   │   ├── wallpapers/night_city.jpg   # обои Hyprland/hyprlock
│   │   └── logos/logo.png              # логотип fastfetch/neofetch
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
│   ├── bin/neofetch             # обёртка: image_backend=kitty + запрет переноса
│   └── share/
│       ├── neofetch-shim/       # identify/convert без ImageMagick
│       └── PrismLauncher/themes/Ashen/
└── extras/
    ├── dark-reader/             # настройки Dark Reader (Zen)
    ├── obsidian/                # тема Ashen + appearance.json
    └── prism/                   # копия темы Prism Launcher
```

---

## Приложения

| Приложение | Где лежит | Что настроено |
|---|---|---|
| **Hyprland** | `.config/hypr/` | Активный `hyprland.lua`, legacy `hyprland.conf`, `hyprlock.conf`, монитор `HDMI-A-1` 1920×1080@180, scale 1, обои из `.config/teto/assets/wallpapers/` |
| **Kitty** | `.config/kitty/kitty.conf` | Ashen, JetBrainsMono NF 11, прозрачность 0.96, padding 20, без bell |
| **Fuzzel** | `.config/fuzzel/fuzzel.ini` | Ashen, без иконок и обводки, шрифт 16, ширина 19, почти прямые углы |
| **Waybar** | `.config/waybar/` | Ashen, CPU/память раз в 2 с, модули arch/workspaces/clock/tray/cpu-memory/language/settings |
| **Dunst** | `.config/dunst/dunstrc` | Уведомления в палитре Ashen |
| **btop** | `.config/btop/` | Ashen-тема (файл исторически называется `tokyodark.theme`) |
| **fastfetch** | `.config/fastfetch/` | Ashen, PNG-логотип `kitty-direct` 36×18, `disableLinewrap`, логотип из `.config/teto/assets/logos/` |
| **neofetch** | `.config/neofetch/` | Ashen, PNG-логотип через kitty, `crop_mode=none`, `gap=3`, логотип из `.config/teto/assets/logos/` |
| **cava** | `.config/cava/` | Ashen + шейдеры |
| **Yazi** | `.config/yazi/` | Официальный flavor `ashen` |
| **Neovim** | `.config/nvim/` | LazyVim + `ficd0/ashen.nvim`, фон `#0e1116` |
| **Zed** | `.config/zed/` | Тема `Ashen`, шрифт JetBrainsMono NF |
| **opencode** | `.config/opencode/` | Тема `ashen` (`cli.json`), `opencode.jsonc`, без ключей и `node_modules` |
| **GTK 2/3/4** | `.config/gtk-*`, `.gtkrc-2.0` | Тёмная тема, Papirus-Dark, JetBrainsMono NF |
| **Qt 5/6** | `.config/qt5ct`, `.config/qt6ct` | Fusion + цветовая схема `Gruvbox-Soft` (перекрашена в Ashen) |
| **Kvantum** | `.config/Kvantum/` | Тема `TokyoDark` (внутри палитра Ashen) |
| **gtklock** | `.config/gtklock/` | Ashen, layout и стили |
| **wofi** | `.config/wofi/` | Ashen, power menu |
| **Celluloid / mpv** | `.config/celluloid/mpv.conf` | Настройки плеера |
| **gowall** | `.config/gowall/` | Конфиг и тема для обоев |
| **fontconfig** | `.config/fontconfig/fonts.conf` | Шрифты и сглаживание |
| **xsettingsd / nwg-look** | `.config/xsettingsd`, `.config/nwg-look` | GTK-настройки для XWayland |
| **htop** | `.config/htoprc` | Настройки htop |
| **justray** | `.config/justray/config.json` | Маршрутизация: Discord, Telegram, Codex, Zen, Vesktop — через VPN, остальное напрямую |
| **Vesktop** | `.config/vesktop/` | `quickCss.css` в палитре Ashen + settings |
| **Obsidian** | `extras/obsidian/` | Локальная тема `Ashen`, `appearance.json` |
| **Prism Launcher** | `.local/share/PrismLauncher/themes/Ashen/` | Локальная тема `Ashen` |
| **Dark Reader** | `extras/dark-reader/zen-darkreader.json` | Фон `#0e1116`, текст `#b4b4b4`, selection `#DF6464`, scrollbar `#323232` |
| **Zsh** | `.zshrc` | Промпт `[user@pc ~]$`, цвет по элементам, p10k отключён |
| **ly** | `system/ly/config.ini` → `/etc/ly/` | Ashen: фон `#0e1116`, текст `#b4b4b4`, рамка `#DF6464`, ошибки `#C53030`, анимация `none` (matrix отключён) |
| **Dolphin / MIME** | `.config/dolphinrc`, `mimeapps.list`, `kdeglobals` | Ассоциации файлов и вид Dolphin |
| **XDG-каталоги** | `.config/user-dirs.dirs` | Стандартные папки пользователя |
| **Медиа** | `.config/teto/assets/` | `night_city.jpg` для обоев и `logo.png` для fastfetch/neofetch |

---

## Установка

Автоматически — пакеты и конфиги:

```sh
git clone <repo-url> ~/teto-dots
cd ~/teto-dots
chmod +x install.sh
./install.sh
```

Скрипт:

1. ставит **152 пакета** из официальных репозиториев через `pacman`
   (или **85** с флагом `--extra-only`, без базовой системы);
2. ставит **21 пакет** из AUR через `yay` (при отсутствии `yay` соберёт его);
3. делает резервную копию заменяемых конфигов в
   `~/.teto-dots-backup-ГГГГММДД-ЧЧММСС`;
4. копирует `.config`, `.local`, `.zshrc`, `.gtkrc-2.0`, GTK-тему, шрифты
   и тему Obsidian;
5. подставляет ваш `$HOME` вместо `/home/ragees`;
6. перезапускает waybar/dunst и перезагружает Hyprland, если они запущены;
7. записывает `system/ly/config.ini` в `/etc/ly/config.ini` (через `sudo`,
   с бэкапом `config.ini.bak-*`); тема применится после выхода из сессии.

Флаги:

```sh
./install.sh --packages-only   # только пакеты
./install.sh --configs-only    # только конфиги
./install.sh --extra-only      # без base/ядра/Xorg (106 пакетов)
./install.sh --dry-run         # показать команды без выполнения
./install.sh --yes             # без подтверждений
```

Полный список пакетов и источников — в [`PACKAGES.md`](PACKAGES.md).

### Ручная установка конфигов

Если пакеты уже стоят:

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

# подстановка домашнего каталога
grep -rIl '/home/ragees' ~/.config ~/.local 2>/dev/null | while read -r f; do
    sed -i "s|/home/ragees|$HOME|g" "$f"
done

# ly (системный конфиг)
sudo cp -a /etc/ly/config.ini /etc/ly/config.ini.bak
sudo install -m 644 system/ly/config.ini /etc/ly/config.ini
```

Изображения (обои и логотип) лежат внутри `.config/teto/assets/` и
копируются вместе с конфигами.

### После установки

1. **Ключи opencode.** `opencode.jsonc` ссылается на
   `~/.config/opencode/*.key`. Создайте файлы с ключами самостоятельно —
   в репозитории их нет.
2. **Dark Reader.** Импортируйте `extras/dark-reader/zen-darkreader.json` в
   Dark Reader → Dev tools → Import settings.
3. **Prism Launcher.** Тема уже лежит в
   `~/.local/share/PrismLauncher/themes/Ashen`; выберите её в
   Settings → Appearance.
4. **Vesktop.** `quickCss.css` подключается в настройках Vesktop → Custom CSS.
5. **Obsidian.** Выберите тему `Ashen` в Appearance.
6. Перелогиньтесь, чтобы применились GTK/Qt-темы, шрифты и zsh.

---

## Зависимости

Полный список из 173 пакетов (или 106 без базовой системы) — в
[`PACKAGES.md`](PACKAGES.md) и `packages/*.txt`. Основное для текущего вида:

- `hyprland`, `hyprlock`, `waybar`, `dunst`, `kitty`, `fuzzel`
- `btop`, `fastfetch`, `neofetch`, `cava`, `yazi`, `htop`
- `neovim` (LazyVim), `zed`, `opencode`
- `qt5ct`, `qt6ct`, `kvantum`, `nwg-look`, `xsettingsd`
- `papirus-icon-theme`, `ttf-jetbrains-mono-nerd`
- `awww` — установка обоев
- `grim`, `slurp`, `hyprshot` для скриншотов
- `kitten` (kitty) для картинок в neofetch
- `python-pillow` для шима neofetch (`identify`)

`imagemagick` **не нужен**: neofetch использует шим из
`.local/share/neofetch-shim`. Обёртка `.local/bin/neofetch` также отключает
автоперенос строк (`ESC[?7l`), чтобы длинный текст не уезжал под логотип.

---

## Что не включено

- история shell (`.zsh_history`, `.bash_history`), кэши и логи;
- браузерные профили Zen/Firefox (`zen/`, `mozilla/`) — только настройки
  Dark Reader в `extras/`;
- `node_modules`, `sessionData`, `Crashpad`, `Singleton*` и прочие рабочие данные;
- ключи и токены (`*.key`, `service.json`);
- резервные копии `*.bak`, `*.tmp*`;
- локальные сборки и pipx-окружения (`quicksettings`, `settings-app`, `uv`,
  `lyrics`, `maigret`) — это не пакеты, они не ставятся скриптом.

Обои и логотип **включены** — они лежат в `.config/teto/assets/`.

---

## Примечания

- Каталоги и файлы с именем `tokyodark`/`TokyoDark` оставлены для
  совместимости — внутри уже палитра Ashen.
- Hyprland 0.57+ использует `hyprland.lua`; `hyprland.conf` — legacy-копия.
- Системный масштаб — 1×, fuzzel масштабируется отдельно (шрифт 16).
- `justray` настроен на 5 приложений через VPN, остальной трафик — напрямую.

---

## Credits

- [ficd0/ashen.nvim](https://github.com/ficd0/ashen.nvim) — палитра и тема Neovim
- Ashen-extras — kitty, fuzzel, yazi, Zed
- [LazyVim](https://www.lazyvim.org/) — база для Neovim
