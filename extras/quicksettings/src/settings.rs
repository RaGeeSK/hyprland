use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::process::Command;

use anyhow::{Result, bail};
use gtk::prelude::*;
use gtk::{Align, Button, Label, Orientation};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Wifi,
    Bluetooth,
    Notifications,
}

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Self::Wifi => "Wi-Fi",
            Self::Bluetooth => "Bluetooth",
            Self::Notifications => "Уведомления",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Network {
    pub ssid: String,
    pub bssid: String,
    pub device: String,
    pub signal: u8,
    pub security: String,
    pub connected: bool,
}

#[derive(Clone, Debug)]
pub enum Item {
    Network(Network),
    Device {
        address: String,
        name: String,
        paired: bool,
        connected: bool,
    },
    Notification {
        id: String,
        title: String,
        body: String,
    },
}

#[derive(Debug)]
pub struct Snapshot {
    pub enabled: bool,
    pub items: Vec<Item>,
}

// Deliberately no Debug: connection passwords must not enter logs.
pub enum Operation {
    Refresh,
    Scan,
    SetEnabled(bool),
    ConnectWifi(Network, String),
    DisconnectWifi(String),
    ConnectDevice(String),
    PairDevice(String),
    DisconnectDevice(String),
    RemoveDevice(String),
    ClearHistory,
    RestoreNotification(String),
}

fn checked(args: &[&str]) -> Result<String> {
    let output = Command::new(args[0])
        .args(&args[1..])
        .env("LC_ALL", "C")
        .env("NO_COLOR", "1")
        .output()?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !output.status.success() {
        bail!("{}", if stderr.is_empty() { stdout } else { stderr });
    }
    // bluetoothctl can report a D-Bus failure with a successful exit status.
    if args[0] == "bluetoothctl"
        && (stdout.contains("Failed to ")
            || stdout.contains("not available")
            || stdout.contains("No default controller"))
    {
        bail!("{stdout}");
    }
    Ok(stdout)
}

/// nmcli escapes both ':' and '\\' in terse output, including SSIDs and BSSIDs.
fn fields(line: &str) -> Vec<String> {
    let mut result = vec![String::new()];
    let mut escaped = false;
    for ch in line.chars() {
        if escaped {
            result.last_mut().unwrap().push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == ':' {
            result.push(String::new());
        } else {
            result.last_mut().unwrap().push(ch);
        }
    }
    if escaped {
        result.last_mut().unwrap().push('\\');
    }
    result
}

fn networks(output: &str) -> Vec<Item> {
    let mut seen = HashSet::new();
    let mut networks = output
        .lines()
        .filter_map(|line| {
            let parts = fields(line);
            if parts.len() != 6 || parts[1].is_empty() {
                return None;
            }
            Some(Network {
                connected: parts[0] == "*",
                ssid: parts[1].clone(),
                bssid: parts[2].clone(),
                signal: parts[3].parse().unwrap_or(0),
                security: parts[4].clone(),
                device: parts[5].clone(),
            })
        })
        .collect::<Vec<_>>();
    networks.sort_by_key(|n| (std::cmp::Reverse(n.connected), std::cmp::Reverse(n.signal)));
    networks
        .into_iter()
        .filter(|n| seen.insert((n.device.clone(), n.ssid.clone(), n.security.clone())))
        .map(Item::Network)
        .collect()
}

fn notifications(output: &str) -> Result<Vec<Item>> {
    let json: serde_json::Value = serde_json::from_str(output)?;
    let Some(history) = json["data"][0].as_array() else {
        bail!("Не удалось прочитать историю уведомлений Dunst");
    };
    Ok(history
        .iter()
        .take(30)
        .filter_map(|notification| {
            let title = notification["summary"]["data"].as_str()?.to_string();
            let app = notification["appname"]["data"].as_str().unwrap_or("");
            let body = notification["body"]["data"].as_str().unwrap_or("");
            Some(Item::Notification {
                id: notification["id"]["data"].as_i64()?.to_string(),
                title: if app.is_empty() {
                    title
                } else {
                    format!("{app} · {title}")
                },
                body: body.to_string(),
            })
        })
        .collect())
}

pub fn read(page: Page) -> Result<Snapshot> {
    match page {
        Page::Wifi => {
            let enabled = checked(&["nmcli", "radio", "wifi"])? == "enabled";
            let items = if enabled {
                networks(&checked(&[
                    "nmcli",
                    "-t",
                    "--escape",
                    "yes",
                    "-f",
                    "IN-USE,SSID,BSSID,SIGNAL,SECURITY,DEVICE",
                    "device",
                    "wifi",
                    "list",
                    "--rescan",
                    "no",
                ])?)
            } else {
                Vec::new()
            };
            Ok(Snapshot { enabled, items })
        }
        Page::Bluetooth => {
            let enabled = checked(&["bluetoothctl", "show"])?.contains("Powered: yes");
            let mut items = Vec::new();
            if enabled {
                for line in checked(&["bluetoothctl", "devices"])?.lines() {
                    let Some(device) = line.strip_prefix("Device ") else {
                        continue;
                    };
                    let Some((address, name)) = device.split_once(' ') else {
                        continue;
                    };
                    let info = checked(&["bluetoothctl", "info", address])?;
                    items.push(Item::Device {
                        address: address.to_string(),
                        name: name.to_string(),
                        paired: info.contains("Paired: yes"),
                        connected: info.contains("Connected: yes"),
                    });
                }
            }
            Ok(Snapshot { enabled, items })
        }
        Page::Notifications => Ok(Snapshot {
            enabled: checked(&["dunstctl", "is-paused"])? != "true",
            items: notifications(&checked(&["dunstctl", "history"])?)?,
        }),
    }
}

pub fn perform(page: Page, operation: Operation) -> Result<Snapshot> {
    match operation {
        Operation::Refresh => {}
        Operation::Scan => match page {
            Page::Wifi => {
                checked(&["nmcli", "--wait", "12", "device", "wifi", "rescan"])?;
            }
            Page::Bluetooth => {
                checked(&["bluetoothctl", "--timeout", "6", "scan", "on"])?;
            }
            Page::Notifications => {}
        },
        Operation::SetEnabled(enabled) => match page {
            Page::Wifi => {
                checked(&["nmcli", "radio", "wifi", if enabled { "on" } else { "off" }])?;
            }
            Page::Bluetooth => {
                checked(&[
                    "bluetoothctl",
                    "--timeout",
                    "5",
                    "power",
                    if enabled { "on" } else { "off" },
                ])?;
            }
            Page::Notifications => {
                checked(&[
                    "dunstctl",
                    "set-paused",
                    if enabled { "false" } else { "true" },
                ])?;
            }
        },
        Operation::ConnectWifi(network, password) => {
            let mut args = vec![
                "nmcli",
                "--wait",
                "25",
                "device",
                "wifi",
                "connect",
                &network.bssid,
                "ifname",
                &network.device,
            ];
            if !password.is_empty() {
                args.extend(["password", &password]);
            }
            checked(&args)?;
        }
        Operation::DisconnectWifi(device) => {
            checked(&["nmcli", "--wait", "10", "device", "disconnect", &device])?;
        }
        Operation::ConnectDevice(address) => {
            checked(&["bluetoothctl", "--timeout", "20", "connect", &address])?;
        }
        Operation::PairDevice(address) => {
            crate::pairing::pair(&address)?;
        }
        Operation::DisconnectDevice(address) => {
            checked(&["bluetoothctl", "--timeout", "10", "disconnect", &address])?;
        }
        Operation::RemoveDevice(address) => {
            checked(&["bluetoothctl", "--timeout", "10", "remove", &address])?;
        }
        Operation::ClearHistory => {
            checked(&["dunstctl", "history-clear"])?;
        }
        Operation::RestoreNotification(id) => {
            checked(&["dunstctl", "history-pop", &id])?;
        }
    }
    read(page)
}

pub struct View {
    pub root: gtk::Box,
    pub controls: gtk::Box,
    pub toggle: Button,
    pub refresh: Button,
    pub clear: Button,
    pub status: Label,
    pub list: gtk::Box,
    pub form: gtk::Box,
    pub network_label: Label,
    pub password: gtk::PasswordEntry,
    pub connect: Button,
    pub cancel: Button,
    pub pairing_box: gtk::Box,
    pub pairing_label: Label,
    pub pairing_entry: gtk::Entry,
    pub pairing_accept: Button,
    pub pairing_cancel: Button,
    pub selected: RefCell<Option<Network>>,
    pub page: Cell<Option<Page>>,
    pub enabled: Cell<bool>,
    pub generation: Cell<u64>,
    pub busy: Cell<bool>,
}

impl View {
    pub fn build() -> Self {
        let root = gtk::Box::new(Orientation::Vertical, 10);
        let controls = gtk::Box::new(Orientation::Horizontal, 8);
        let toggle = button("Включить");
        let refresh = button("Обновить");
        controls.append(&toggle);
        controls.append(&refresh);
        root.append(&controls);
        let status = label("");
        status.add_css_class("qs-settings-status");
        root.append(&status);

        let form = gtk::Box::new(Orientation::Vertical, 8);
        form.add_css_class("qs-settings-card");
        let network_label = label("");
        form.append(&network_label);
        let password = gtk::PasswordEntry::new();
        password.set_show_peek_icon(true);
        password.set_placeholder_text(Some("Пароль; пусто для сохранённой сети"));
        form.append(&password);
        let form_actions = gtk::Box::new(Orientation::Horizontal, 8);
        let connect = button("Подключить");
        let cancel = button("Отмена");
        form_actions.append(&connect);
        form_actions.append(&cancel);
        form.append(&form_actions);
        form.set_visible(false);
        root.append(&form);

        let pairing_box = gtk::Box::new(Orientation::Vertical, 8);
        pairing_box.add_css_class("qs-settings-card");
        let pairing_label = label("");
        let pairing_entry = gtk::Entry::new();
        pairing_entry.set_placeholder_text(Some("PIN-код"));
        let pairing_actions = gtk::Box::new(Orientation::Horizontal, 8);
        let pairing_accept = button("Подтвердить");
        let pairing_cancel = button("Отмена");
        pairing_actions.append(&pairing_accept);
        pairing_actions.append(&pairing_cancel);
        pairing_box.append(&pairing_label);
        pairing_box.append(&pairing_entry);
        pairing_box.append(&pairing_actions);
        pairing_box.set_visible(false);
        root.append(&pairing_box);

        let list = gtk::Box::new(Orientation::Vertical, 8);
        let scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vscrollbar_policy(gtk::PolicyType::Automatic)
            .min_content_height(100)
            .max_content_height(340)
            .propagate_natural_height(true)
            .child(&list)
            .build();
        root.append(&scroll);
        let clear = button("Очистить историю");
        root.append(&clear);
        Self {
            root,
            controls,
            toggle,
            refresh,
            clear,
            status,
            list,
            form,
            network_label,
            password,
            connect,
            cancel,
            pairing_box,
            pairing_label,
            pairing_entry,
            pairing_accept,
            pairing_cancel,
            selected: RefCell::new(None),
            page: Cell::new(None),
            enabled: Cell::new(false),
            generation: Cell::new(0),
            busy: Cell::new(false),
        }
    }

    pub fn clear_list(&self) {
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
    }

    pub fn close_form(&self) {
        self.form.set_visible(false);
        self.password.set_text("");
        self.selected.borrow_mut().take();
    }

    pub fn set_busy(&self, busy: bool) {
        self.busy.set(busy);
        self.controls.set_sensitive(!busy);
        self.list.set_sensitive(!busy);
        self.clear.set_sensitive(!busy);
        self.form.set_sensitive(!busy);
    }
}

pub fn button(text: &str) -> Button {
    let button = Button::with_label(text);
    button.add_css_class("qs-action");
    button.set_hexpand(true);
    button
}

pub fn label(text: &str) -> Label {
    let label = Label::new(Some(text));
    label.set_xalign(0.0);
    label.set_halign(Align::Fill);
    label.set_wrap(true);
    label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    label.set_natural_wrap_mode(gtk::NaturalWrapMode::Word);
    label.set_max_width_chars(42);
    label
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_escaped_wifi_and_prefers_connected_access_point() {
        let items = networks(
            " :Cafe\\:5G:AA\\:BB:95:WPA2:wlan0\n*:Cafe\\:5G:CC\\:DD:65:WPA2:wlan0\n:Guest:EE\\:FF:40:--:wlan0",
        );
        assert_eq!(items.len(), 2);
        let Item::Network(network) = &items[0] else {
            panic!()
        };
        assert_eq!(network.ssid, "Cafe:5G");
        assert_eq!(network.bssid, "CC:DD");
        assert!(network.connected);
        assert_eq!(fields(r"Back\\slash\:name"), vec![r"Back\slash:name"]);
    }

    #[test]
    fn parses_dunst_history_without_treating_text_as_markup() {
        let items = notifications(r#"{"data":[[{"id":{"data":42},"summary":{"data":"<b>Title</b>"},"body":{"data":"Body"},"appname":{"data":"App"}}]]}"#).unwrap();
        let Item::Notification { id, title, body } = &items[0] else {
            panic!()
        };
        assert_eq!(id, "42");
        assert_eq!(title, "App · <b>Title</b>");
        assert_eq!(body, "Body");
        assert!(notifications(r#"{"data":[]}"#).is_err());
    }
}
