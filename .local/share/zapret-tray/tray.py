#!/usr/bin/env python3
"""Small StatusNotifierItem controller for zapret-discord-youtube-linux."""
import fcntl
import os
from pathlib import Path
import re
import subprocess
import tempfile
import threading

BASE = Path.home() / ".local/share/zapret-discord-youtube-linux"
UNIT = "zapret_discord_youtube.service"
ASSETS = Path(__file__).resolve().parent


def strategies(base=BASE):
    names = {p.name for folder in ("zapret-latest", "custom-strategies")
             for p in (base / folder).glob("general*.bat") if p.is_file()}
    def order(name):
        if name == "general.bat":
            return (0, 0, name)
        match = re.fullmatch(r"general_alt(\d*)\.bat", name)
        if match:
            return (1, int(match[1] or "1"), name)
        return (2, 0, name.lower())
    return sorted(names, key=order)


def label(name):
    if name == "general.bat":
        return "Обычная"
    match = re.fullmatch(r"general_alt(\d*)\.bat", name)
    if match:
        return "ALT" + match[1]
    return name.removeprefix("general_").removesuffix(".bat").replace("_", " ")


def selected(data):
    match = re.search(r"(?m)^strategy=([^\r\n]+)", data)
    return match[1].strip().strip("\"'") if match else ""


def replace_strategy(data, name, available):
    if name not in available or not re.fullmatch(r"[\w.-]+\.bat", name):
        raise ValueError("Стратегия отсутствует в установленном zapret")
    if len(re.findall(r"(?m)^strategy=", data)) != 1:
        raise ValueError("В conf.env должна быть одна строка strategy=")
    return re.sub(r"(?m)^strategy=[^\r\n]*", "strategy=" + name, data)


def write_atomic(path, data):
    mode = path.stat().st_mode & 0o777
    fd, temporary = tempfile.mkstemp(prefix=".tray-", dir=path.parent)
    try:
        with os.fdopen(fd, "w", newline="") as stream:
            stream.write(data)
            stream.flush()
            os.fsync(stream.fileno())
            os.fchmod(stream.fileno(), mode)
        os.replace(temporary, path)
    finally:
        if os.path.exists(temporary):
            os.unlink(temporary)


def run(command, timeout=10):
    return subprocess.run(command, capture_output=True, text=True, timeout=timeout)


def state():
    result = run(["systemctl", "show", UNIT, "--property=LoadState,ActiveState"])
    values = dict(line.split("=", 1) for line in result.stdout.splitlines() if "=" in line)
    if result.returncode or values.get("LoadState") != "loaded":
        return "missing"
    return values.get("ActiveState", "unknown")


def control(action):
    if action not in ("start", "stop", "try-restart"):
        raise ValueError("Недопустимое действие")
    result = run(["pkexec", "/usr/bin/systemctl", action, UNIT], timeout=180)
    if result.returncode:
        if result.returncode in (126, 127):
            raise RuntimeError("Действие отменено или пароль не подтверждён")
        raise RuntimeError(result.stderr.strip()[-600:] or "Не удалось изменить состояние zapret")


def change_strategy(name, base=BASE, get_state=state, apply=control):
    path = base / "conf.env"
    original = path.read_text()
    updated = replace_strategy(original, name, strategies(base))
    if original == updated:
        return
    active = get_state() in ("active", "activating", "reloading")
    write_atomic(path, updated)
    if active:
        try:
            apply("try-restart")
        except Exception:
            # Do not overwrite an external edit made while authentication was open.
            if path.read_text() == updated:
                write_atomic(path, original)
            raise


def main():
    import gi
    gi.require_version("Gtk", "3.0")
    gi.require_version("Dbusmenu", "0.4")
    gi.require_version("DbusmenuGtk3", "0.4")
    from gi.repository import Gtk, GLib, Gio, Dbusmenu, DbusmenuGtk3

    class StatusItem:
        interface = "org.kde.StatusNotifierItem"
        path = "/StatusNotifierItem"

        def __init__(self, menu):
            self.title = "Zapret"
            self.icon = str(ASSETS / "icons/zapret-off.svg")
            self.connection = Gio.bus_get_sync(Gio.BusType.SESSION, None)
            self.server = Dbusmenu.Server.new("/Menu")
            self.server.set_root(DbusmenuGtk3.gtk_parse_menu_structure(menu))
            properties = {"Category": "s", "Id": "s", "Title": "s", "Status": "s",
                          "IconName": "s", "ItemIsMenu": "b", "Menu": "o"}
            xml = '<node><interface name="org.kde.StatusNotifierItem">'
            for name, signature in properties.items():
                xml += f'<property name="{name}" type="{signature}" access="read"/>'
            for method in ("Activate", "ContextMenu", "SecondaryActivate"):
                xml += f'<method name="{method}"><arg type="i" direction="in"/><arg type="i" direction="in"/></method>'
            xml += '<signal name="NewIcon"/><signal name="NewTitle"/></interface></node>'
            info = Gio.DBusNodeInfo.new_for_xml(xml).interfaces[0]
            self.registration = self.connection.register_object(self.path, info, self.invoke, self.get, None)
            self.watch = Gio.bus_watch_name_on_connection(
                self.connection, "org.kde.StatusNotifierWatcher", Gio.BusNameWatcherFlags.NONE,
                self.register, None)

        def get(self, _connection, _sender, _path, _interface, name):
            values = {"Category": ("s", "SystemServices"), "Id": ("s", "zapret-tray"),
                      "Title": ("s", self.title), "Status": ("s", "Active"),
                      "IconName": ("s", self.icon), "ItemIsMenu": ("b", True), "Menu": ("o", "/Menu")}
            return GLib.Variant(*values[name])

        def invoke(self, _connection, _sender, _path, _interface, _method, _parameters, invocation):
            # Waybar opens the exported menu itself because ItemIsMenu is true.
            invocation.return_value(None)

        def register(self, connection, _name, _owner):
            connection.call("org.kde.StatusNotifierWatcher", "/StatusNotifierWatcher",
                            "org.kde.StatusNotifierWatcher", "RegisterStatusNotifierItem",
                            GLib.Variant("(s)", (self.path,)), None, Gio.DBusCallFlags.NONE,
                            5000, None, self.registered, None)

        def registered(self, connection, result, _data):
            try:
                connection.call_finish(result)
            except GLib.Error as exc:
                print(f"Tray registration: {exc}", flush=True)

        def set_icon_full(self, icon, _description):
            if icon != self.icon:
                self.icon = icon
                self.connection.emit_signal(None, self.path, self.interface, "NewIcon", None)

        def set_title(self, title):
            if title != self.title:
                self.title = title
                self.connection.emit_signal(None, self.path, self.interface, "NewTitle", None)

    lock = open(Path(os.environ.get("XDG_RUNTIME_DIR", "/tmp")) / f"zapret-tray-{os.getuid()}.lock", "w")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        return

    class Tray:
        def __init__(self):
            self.busy = False
            self.refreshing = False
            self.snapshot = None
            self.menu = Gtk.Menu()
            self.status_item = Gtk.MenuItem(label="Zapret · проверка…")
            self.status_item.set_sensitive(False)
            self.menu.append(self.status_item)
            self.toggle = Gtk.MenuItem(label="Запустить")
            self.toggle.connect("activate", self.toggle_service)
            self.menu.append(self.toggle)
            self.menu.append(Gtk.SeparatorMenuItem())
            self.strategy_item = Gtk.MenuItem(label="Стратегия")
            self.menu.append(self.strategy_item)
            self.menu.show_all()
            self.indicator = StatusItem(self.menu)
            self.refresh()
            GLib.timeout_add_seconds(4, self.refresh)

        def refresh(self):
            if self.busy or self.refreshing:
                return True
            self.refreshing = True

            def poll():
                try:
                    status = state()
                    current = selected((BASE / "conf.env").read_text())
                    names = strategies()
                except (OSError, subprocess.SubprocessError):
                    status, current, names = "unknown", "", []
                GLib.idle_add(self.render, status, current, names)
            threading.Thread(target=poll, daemon=True).start()
            return True

        def render(self, status, current, names):
            self.refreshing = False
            if self.busy:
                return False
            active = status in ("active", "activating", "reloading")
            captions = {"active": "работает", "inactive": "остановлен", "failed": "ошибка",
                        "missing": "служба не установлена", "activating": "запускается",
                        "deactivating": "останавливается", "unknown": "статус недоступен"}
            self.status_item.set_label("Zapret · " + captions.get(status, status))
            self.indicator.set_title(self.status_item.get_label())
            self.indicator.set_icon_full(str(ASSETS / "icons" / ("zapret-on.svg" if active else "zapret-off.svg")), "Zapret")
            self.toggle.set_label("Остановить" if active else "Запустить")
            self.toggle.set_sensitive(status in ("active", "inactive", "failed"))
            self.active = active
            self.strategy_item.set_label("Стратегия · " + (label(current) if current else "не выбрана"))
            self.strategy_item.set_sensitive(bool(names) and status != "missing")
            snapshot = (current, tuple(names))
            if snapshot != self.snapshot:
                submenu = Gtk.Menu()
                group = None
                for name in names:
                    item = Gtk.RadioMenuItem.new_with_label(group, label(name))
                    group = item.get_group()
                    item.set_active(name == current)
                    item.connect("activate", self.pick, name)
                    submenu.append(item)
                submenu.show_all()
                self.strategy_item.set_submenu(submenu)
                self.snapshot = snapshot
            return False

        def toggle_service(self, _item):
            self.work(lambda: control("stop" if self.active else "start"))

        def pick(self, item, name):
            if item.get_active() and not self.busy:
                self.work(lambda: change_strategy(name))

        def work(self, action):
            if self.busy:
                return
            self.busy = True
            self.status_item.set_label("Zapret · применяю…")
            self.toggle.set_sensitive(False)
            self.strategy_item.set_sensitive(False)

            def worker():
                error = None
                try:
                    action()
                except Exception as exc:
                    error = str(exc)
                GLib.idle_add(self.finish, error)
            threading.Thread(target=worker, daemon=True).start()

        def finish(self, error):
            self.busy = False
            self.snapshot = None
            if error:
                # Notification is local only; it does not send anything to others.
                subprocess.Popen(["notify-send", "Zapret", error])
            self.refresh()
            return False

    tray = Tray()
    Gtk.main()


if __name__ == "__main__":
    main()
