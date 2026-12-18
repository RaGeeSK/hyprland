#!/usr/bin/env python3
"""An input-transparent clock above the wallpaper, below application windows."""
import ctypes
from datetime import datetime
import os
from pathlib import Path
import signal

# Layer-shell must be loaded before GTK initializes its Wayland backend.
ctypes.CDLL("libgtk4-layer-shell.so.0", mode=ctypes.RTLD_GLOBAL)
import cairo
import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Gtk4LayerShell", "1.0")
from gi.repository import Gio, GLib, GLibUnix, Gtk, Gdk, Gtk4LayerShell as Layer

WEEKDAYS = ("Понедельник", "Вторник", "Среда", "Четверг", "Пятница", "Суббота", "Воскресенье")
MONTHS = ("января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря")


class DesktopClock(Gtk.Application):
    def __init__(self):
        super().__init__(application_id="io.github.ragees.DesktopClock", flags=Gio.ApplicationFlags.DEFAULT_FLAGS)
        self.windows = []
        self.started = False

    def do_activate(self):
        if self.started:
            return
        self.started = True
        self.hold()
        display = Gdk.Display.get_default()
        provider = Gtk.CssProvider()
        provider.load_from_path(str(Path(__file__).with_name("style.css")))
        Gtk.StyleContext.add_provider_for_display(display, provider, Gtk.STYLE_PROVIDER_PRIORITY_USER + 1)
        self.monitors = display.get_monitors()
        self.monitors.connect("items-changed", self.rebuild)
        self.rebuild()
        GLib.timeout_add_seconds(1, self.tick)
        GLibUnix.signal_add(GLib.PRIORITY_DEFAULT, signal.SIGTERM, self.stop)

    def rebuild(self, *_args):
        for window, _time, _date in self.windows:
            window.close()
        self.windows = []
        for monitor in self.monitors:
            window = Gtk.ApplicationWindow(application=self, title="Desktop clock")
            window.add_css_class("desktop-clock")
            window.set_decorated(False)
            window.set_resizable(False)
            Layer.init_for_window(window)
            Layer.set_namespace(window, "ashen-desktop-clock")
            Layer.set_layer(window, Layer.Layer.BOTTOM)
            Layer.set_monitor(window, monitor)
            Layer.set_keyboard_mode(window, Layer.KeyboardMode.NONE)
            Layer.set_exclusive_zone(window, 0)
            Layer.set_anchor(window, Layer.Edge.LEFT, True)
            Layer.set_anchor(window, Layer.Edge.BOTTOM, True)
            Layer.set_margin(window, Layer.Edge.LEFT, 36)
            Layer.set_margin(window, Layer.Edge.BOTTOM, 38)
            box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=0)
            box.set_can_target(False)
            time_label = Gtk.Label(xalign=0.5)
            time_label.add_css_class("clock-time")
            date_label = Gtk.Label(xalign=0.5)
            date_label.add_css_class("clock-date")
            box.append(time_label)
            box.append(date_label)
            window.set_child(box)
            window.connect("map", self.click_through)
            self.windows.append((window, time_label, date_label))
            window.present()
        self.tick()

    @staticmethod
    def click_through(window):
        window.get_surface().set_input_region(cairo.Region())

    def tick(self):
        now = datetime.now().astimezone()
        clock = now.strftime("%H:%M")
        date = f"{WEEKDAYS[now.weekday()]}, {now.day} {MONTHS[now.month - 1]}"
        for _window, time_label, date_label in self.windows:
            if time_label.get_text() != clock:
                time_label.set_text(clock)
            if date_label.get_text() != date:
                date_label.set_text(date)
        return GLib.SOURCE_CONTINUE

    def stop(self):
        self.quit()
        return GLib.SOURCE_REMOVE


if __name__ == "__main__":
    os.environ.setdefault("GDK_BACKEND", "wayland")
    DesktopClock().run()
