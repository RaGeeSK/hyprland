#!/usr/bin/env bash
#
# Teto Dots installer — Arch Linux
#
# Устанавливает пакеты из packages/pacman.txt и packages/aur.txt,
# затем копирует конфиги из репозитория в $HOME.
#
# Использование:
#   ./install.sh                  # пакеты + конфиги
#   ./install.sh --packages-only  # только пакеты
#   ./install.sh --configs-only   # только конфиги
#   ./install.sh --dry-run        # показать, что будет сделано
#   ./install.sh --yes            # без подтверждений
#
set -Eeuo pipefail

REPO_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" >/dev/null 2>&1 && pwd)"
PACMAN_LIST="$REPO_DIR/packages/pacman.txt"
AUR_LIST="$REPO_DIR/packages/aur.txt"

DO_PACKAGES=1
DO_CONFIGS=1
ASSUME_YES=0
DRY_RUN=0
EXTRA_ONLY=0

usage() {
    cat <<'EOF'
Teto Dots installer

  --packages-only   установить только пакеты
  --configs-only    установить только конфиги
  --extra-only      не ставить базовые пакеты (base, ядро, Xorg и т.п.)
  --yes             не задавать вопросов
  --dry-run         только показать команды
  -h, --help        эта справка

Пакеты берутся из:
  packages/pacman.txt        — официальные репозитории (pacman)
  packages/extra-pacman.txt  — то же без базовой системы
  packages/aur.txt           — AUR (yay)
EOF
}

while (($#)); do
    case "$1" in
        --packages-only) DO_CONFIGS=0 ;;
        --configs-only)  DO_PACKAGES=0 ;;
        --extra-only)    EXTRA_ONLY=1 ;;
        --yes|-y)        ASSUME_YES=1 ;;
        --dry-run)       DRY_RUN=1 ;;
        -h|--help)       usage; exit 0 ;;
        *) echo "Неизвестный аргумент: $1" >&2; usage; exit 2 ;;
    esac
    shift
done

log()  { printf '\033[1;38;2;223;100;100m==>\033[0m %s\n' "$*"; }
warn() { printf '\033[1;38;2;229;167;42m[!]\033[0m %s\n' "$*"; }
die()  { printf '\033[1;38;2;197;48;48m[x]\033[0m %s\n' "$*" >&2; exit 1; }

run() {
    if ((DRY_RUN)); then
        printf '[dry-run]'; printf ' %q' "$@"; printf '\n'
        return 0
    fi
    "$@"
}

run_sudo() {
    if ((EUID == 0)); then
        run "$@"
    else
        run sudo "$@"
    fi
}

confirm() {
    ((ASSUME_YES)) && return 0
    local answer
    read -r -p "$1 [y/N] " answer
    [[ "$answer" =~ ^[Yy]$ ]]
}

# ---------------------------------------------------------------- checks ----
command -v pacman >/dev/null 2>&1 || die "pacman не найден. Скрипт рассчитан на Arch Linux."
((EUID != 0)) || die "Запустите установщик обычным пользователем: sudo будет вызван для системных действий."
command -v python3 >/dev/null 2>&1 || die "Для проверки комплекта нужен python (sudo pacman -S python)."
python3 "$REPO_DIR/check-files.py" || die "Комплект файлов неполный."
if ((EXTRA_ONLY)); then
    PACMAN_LIST="$REPO_DIR/packages/extra-pacman.txt"
fi
[[ -f "$PACMAN_LIST" ]] || die "Нет файла $PACMAN_LIST"
[[ -f "$AUR_LIST" ]] || die "Нет файла $AUR_LIST"

mapfile -t NATIVE < <(grep -vE '^[[:space:]]*(#|$)' "$PACMAN_LIST")
mapfile -t AUR    < <(grep -vE '^[[:space:]]*(#|$)' "$AUR_LIST")

# CPU microcode is selected for the machine receiving these dotfiles.
if grep -q 'vendor_id.*AuthenticAMD' /proc/cpuinfo &&
   [[ ! " ${NATIVE[*]} " =~ " amd-ucode " ]]; then
    NATIVE+=(amd-ucode)
fi
if grep -q 'vendor_id.*GenuineIntel' /proc/cpuinfo; then
    NATIVE+=(intel-ucode)
fi

if ((EUID == 0)) && ((DO_PACKAGES)) && ((${#AUR[@]})); then
    warn "Скрипт запущен от root. AUR-пакеты (yay) нельзя собирать от root."
fi

if ((DO_PACKAGES)); then
    log "Пакетов из репозиториев: ${#NATIVE[@]}"
    log "Пакетов из AUR:            ${#AUR[@]}"
    if ! grep -qE '^\[multilib\]' /etc/pacman.conf 2>/dev/null; then
        warn "Репозиторий [multilib] не включён — пакет steam может не установиться."
    fi
    confirm "Установить пакеты?" || die "Отменено."
fi

# --------------------------------------------------------------- packages ---
install_native() {
    ((${#NATIVE[@]})) || return 0
    log "Установка пакетов из официальных репозиториев..."
    run_sudo pacman -Syu --needed --noconfirm "${NATIVE[@]}"
}

ensure_yay() {
    command -v yay >/dev/null 2>&1 && return 0
    ((EUID == 0)) && die "Для установки yay запустите скрипт не от root."
    log "yay не найден — собираю из AUR..."
    if ((DRY_RUN)); then
        echo '[dry-run] git clone yay из AUR; makepkg -si обычным пользователем'
        return 0
    fi
    local tmp
    tmp="$(mktemp -d)"
    (
        trap 'rm -rf "$tmp"' EXIT
        git clone --depth=1 https://aur.archlinux.org/yay.git "$tmp/yay"
        cd "$tmp/yay"
        makepkg -si --noconfirm
    )
}

install_aur() {
    ((${#AUR[@]})) || return 0
    ensure_yay
    log "Установка пакетов из AUR..."
    local opts=(--needed --noconfirm --answerclean None --answerdiff None --answeredit None)
    if ! run yay -S "${opts[@]}" "${AUR[@]}"; then
        warn "Часть AUR-пакетов не установилась. Проверьте вывод выше."
        return 1
    fi
}

if ((DO_PACKAGES)); then
    install_native || die "Не все пакеты установлены. Исправьте ошибки и повторите установку."
    install_aur    || die "Не все AUR-пакеты установлены. Исправьте ошибки и повторите установку."
fi

# ---------------------------------------------------------------- configs ---
backup_item() {
    local target="$1" rel="$2"
    [[ -e "$target" || -L "$target" ]] || return 0
    mkdir -p "$BACKUP_DIR/$(dirname "$rel")"
    cp -a "$target" "$BACKUP_DIR/$rel"
}

install_configs() {
    local stamp name
    stamp="$(date +%Y%m%d-%H%M%S)"
    BACKUP_DIR="$HOME/.teto-dots-backup-$stamp"

    log "Резервная копия существующих конфигов → $BACKUP_DIR"
    if ((DRY_RUN)); then
        echo "[dry-run] backup → $BACKUP_DIR"
    else
        mkdir -p "$BACKUP_DIR"
        while IFS= read -r name; do
            backup_item "$HOME/.config/$name" ".config/$name"
        done < <(find "$REPO_DIR/.config" -mindepth 1 -maxdepth 1 -printf '%f\n' 2>/dev/null)

        backup_item "$HOME/.zshrc" ".zshrc"
        backup_item "$HOME/.gtkrc-2.0" ".gtkrc-2.0"
        backup_item "$HOME/.oh-my-zsh" ".oh-my-zsh"
        backup_item "$HOME/.local/share/PrismLauncher/themes/Ashen" ".local/share/PrismLauncher/themes/Ashen"
        backup_item "$HOME/.local/share/PrismLauncher/catpacks/Teto" ".local/share/PrismLauncher/catpacks/Teto"
        backup_item "$HOME/.local/share/telegram-themes/Ashen" ".local/share/telegram-themes/Ashen"
        backup_item "$HOME/.local/share/neofetch-shim" ".local/share/neofetch-shim"
        backup_item "$HOME/.local/bin/neofetch" ".local/bin/neofetch"
        backup_item "$HOME/.themes/TokyoDark" ".themes/TokyoDark"
        backup_item "$HOME/.local/share/fonts/fontawesome" ".local/share/fonts/fontawesome"
        backup_item "$HOME/.icons/default" ".icons/default"
        backup_item "$HOME/.local/share/icons/Catppuccin-Ashen-Dark" ".local/share/icons/Catppuccin-Ashen-Dark"
        backup_item "$HOME/.local/bin/quicksettings" ".local/bin/quicksettings"
        backup_item "$HOME/.local/bin/screen-translator" ".local/bin/screen-translator"
        backup_item "$HOME/.local/bin/rust-book" ".local/bin/rust-book"
        backup_item "$HOME/.local/bin/lyrics" ".local/bin/lyrics"
        backup_item "$HOME/.local/bin/desktop-clock" ".local/bin/desktop-clock"
        backup_item "$HOME/.local/share/desktop-clock" ".local/share/desktop-clock"
    fi

    run mkdir -p "$HOME/.config" "$HOME/.local/bin" "$HOME/.local/share" \
        "$HOME/.local/share/fonts" "$HOME/.themes"

    log "Копирование конфигов..."
    run cp -a "$REPO_DIR/.config/." "$HOME/.config/"
    run cp -a "$REPO_DIR/.local/bin/." "$HOME/.local/bin/"
    run cp -a "$REPO_DIR/.local/share/." "$HOME/.local/share/"
    run cp -a "$REPO_DIR/.zshrc" "$REPO_DIR/.gtkrc-2.0" "$HOME/"
    run mkdir -p "$HOME/.oh-my-zsh"
    run cp -a "$REPO_DIR/extras/oh-my-zsh/." "$HOME/.oh-my-zsh/"
    run cp -a "$REPO_DIR/themes/TokyoDark" "$HOME/.themes/"
    run cp -a "$REPO_DIR/fonts/fontawesome" "$HOME/.local/share/fonts/"
    run mkdir -p "$HOME/.icons"
    run cp -a "$REPO_DIR/.icons/." "$HOME/.icons/"

    local vault found=0
    while IFS= read -r vault; do
        found=1
        log "Установка темы Obsidian → $vault"
        run mkdir -p "$vault/themes"
        run cp -a "$REPO_DIR/extras/obsidian/Ashen" "$vault/themes/"
        run cp -a "$REPO_DIR/extras/obsidian/appearance.json" "$vault/"
    done < <(find "$HOME" -maxdepth 3 -type d -name .obsidian -print 2>/dev/null)
    ((found)) || warn "Каталог Obsidian (.obsidian) не найден — тема Obsidian пропущена."

    # В конфигах вместо домашнего каталога записан __HOME__.
    if ((!DRY_RUN)); then
        log "Подстановка \$HOME в путях конфигов..."
        while IFS= read -r rel; do
            rel="${rel#./}"
            local dest="$HOME/$rel"
            if [[ -f "$dest" ]] && grep -Iq . "$dest"; then
                sed -i "s|__HOME__|$HOME|g" "$dest"
            fi
        done < <(cd "$REPO_DIR" && grep -rIl '__HOME__' \
                    .config .local .zshrc .gtkrc-2.0 2>/dev/null || true)
    fi

    log "Сборка и установка Rust-меню quicksettings..."
    run bash "$REPO_DIR/extras/quicksettings/install.sh"
    log "Сборка и подготовка локального переводчика (нужна сеть для моделей)..."
    run bash "$REPO_DIR/extras/screen-translator/setup.sh" --yes
    log "Сборка lyrics без подписи источника..."
    run bash "$REPO_DIR/extras/terminal-lyrics/install-ashen.sh"
    log "Подготовка русской Rust Book для чтения офлайн..."
    run python3 "$REPO_DIR/extras/rust-book/install.py"
    if command -v gsettings >/dev/null 2>&1; then
        run gsettings set org.gnome.desktop.interface gtk-theme TokyoDark
        run gsettings set org.gnome.desktop.interface icon-theme Papirus-Dark
        run gsettings set org.gnome.desktop.interface color-scheme prefer-dark
        run gsettings set org.gnome.desktop.interface cursor-theme Catppuccin-Ashen-Dark
        run gsettings set org.gnome.desktop.interface cursor-size 18
    fi

    if ((!DRY_RUN)); then
        command -v fc-cache >/dev/null 2>&1 && fc-cache -f >/dev/null 2>&1 || true
        if command -v hyprctl >/dev/null 2>&1 && pgrep -x Hyprland >/dev/null 2>&1; then
            hyprctl reload >/dev/null 2>&1 || true
            hyprctl setcursor Catppuccin-Ashen-Dark 18 >/dev/null 2>&1 || true
        fi
        if pgrep -x waybar >/dev/null 2>&1; then
            pkill -x waybar 2>/dev/null || true
            setsid waybar >/dev/null 2>&1 &
        fi
        if pgrep -x dunst >/dev/null 2>&1; then
            pkill -x dunst 2>/dev/null || true
            setsid dunst >/dev/null 2>&1 &
        fi
        pgrep -x kitty >/dev/null 2>&1 && pkill -USR1 -x kitty 2>/dev/null || true
    fi

    install_system_configs
    log "Включение служб сети, Bluetooth и PipeWire..."
    run_sudo systemctl enable NetworkManager.service bluetooth.service
    run systemctl --user enable pipewire.socket pipewire-pulse.socket wireplumber.service
    run systemctl --user daemon-reload
    run systemctl --user enable zapret-tray.service
    run systemctl --user enable desktop-clock.service
}

# --------------------------------------------------------- system configs ---
install_system_configs() {
    local stamp backup
    log "Системные конфиги (ly, SDDM)..."

    if ((DRY_RUN)); then
        echo "[dry-run] sudo cp -a /etc/ly/config.ini /etc/ly/config.ini.bak-<timestamp>"
        echo "[dry-run] sudo install -m 644 $REPO_DIR/system/ly/config.ini /etc/ly/config.ini"
        echo "[dry-run] sudo cp -a $REPO_DIR/system/sddm/themes/ashen/. /usr/share/sddm/themes/ashen/"
        echo "[dry-run] sudo install -m 644 $REPO_DIR/system/sddm/sddm.conf.d/ashen.conf /etc/sddm.conf.d/ashen.conf"
        echo "[dry-run] sudo systemctl disable ly@tty2.service"
        echo "[dry-run] sudo systemctl enable sddm.service"
        return 0
    fi

    if command -v ly-dm >/dev/null 2>&1; then
        if confirm "Записать конфиг ly в /etc/ly (нужен sudo)?"; then
            stamp="$(date +%Y%m%d-%H%M%S)"
            backup="/etc/ly/config.ini.bak-$stamp"
            if [[ -f /etc/ly/config.ini ]]; then
                run_sudo cp -a /etc/ly/config.ini "$backup"
            fi
            run_sudo install -Dm644 "$REPO_DIR/system/ly/config.ini" /etc/ly/config.ini
            log "Бэкап ly: $backup"
        else
            warn "ly пропущен."
        fi
    else
        warn "ly не установлен — пропущен."
    fi

    if command -v sddm >/dev/null 2>&1 && [[ -f "$REPO_DIR/system/sddm/themes/ashen/Main.qml" ]]; then
        if confirm "Установить тему SDDM «Ashen» и включить sddm?"; then
            run_sudo install -d /etc/sddm.conf.d /usr/share/sddm/themes/ashen
            run_sudo cp -a "$REPO_DIR/system/sddm/themes/ashen/." /usr/share/sddm/themes/ashen/
            run_sudo install -m 644 "$REPO_DIR/system/sddm/sddm.conf.d/ashen.conf" /etc/sddm.conf.d/ashen.conf
            run_sudo chown -R root:root /usr/share/sddm/themes/ashen
            run_sudo chmod -R a+rX /usr/share/sddm/themes/ashen
            run_sudo systemctl disable ly@tty2.service >/dev/null 2>&1 || true
            run_sudo systemctl enable sddm.service
            log "SDDM включён; тема применится после перезагрузки."
        else
            warn "SDDM пропущен."
        fi
    else
        warn "sddm не установлен — пропущен."
    fi
}

if ((DO_CONFIGS)); then
    confirm "Установить конфиги в $HOME?" || die "Отменено."
    install_configs
fi

log "Готово."
if ((DO_CONFIGS)); then
    cat <<EOF

Что ещё нужно сделать вручную:
  • opencode: создать ~/.config/opencode/*.key (ключи не входят в репозиторий);
  • Dark Reader: импортировать extras/dark-reader/zen-darkreader.json;
  • Obsidian: выбрать тему Ashen в Appearance, если она не активна;
  • Prism Launcher: выбрать тему Ashen в Settings → Appearance;
  • quicksettings собран из extras/quicksettings; settings-app не входит в пакеты;
  • перелогиниться, чтобы применились GTK/Qt-темы и zsh.
EOF
fi
