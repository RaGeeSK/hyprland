//! A BlueZ agent for pairings initiated by this menu, including PIN/confirmation.
//! It is not registered as the system's default agent.
use std::cell::RefCell;
use std::rc::Rc;

use anyhow::{Context, Result};
use gio::{DBusCallFlags, DBusConnection, DBusMethodInvocation};
use glib::variant::ToVariant;
use gtk::prelude::*;

use crate::app::App;
use crate::settings::Page;

const PATH: &str = "/io/github/ragees/quicksettings/agent";
const XML: &str = r#"<node><interface name="org.bluez.Agent1">
<method name="Release"/>
<method name="Cancel"/>
<method name="RequestPinCode"><arg type="o" direction="in"/><arg type="s" direction="out"/></method>
<method name="RequestPasskey"><arg type="o" direction="in"/><arg type="u" direction="out"/></method>
<method name="DisplayPinCode"><arg type="o" direction="in"/><arg type="s" direction="in"/></method>
<method name="DisplayPasskey"><arg type="o" direction="in"/><arg type="u" direction="in"/><arg type="q" direction="in"/></method>
<method name="RequestConfirmation"><arg type="o" direction="in"/><arg type="u" direction="in"/></method>
<method name="RequestAuthorization"><arg type="o" direction="in"/></method>
<method name="AuthorizeService"><arg type="o" direction="in"/><arg type="s" direction="in"/></method>
</interface></node>"#;

type Pending = Rc<RefCell<Option<(DBusMethodInvocation, String)>>>;

pub struct Agent {
    connection: DBusConnection,
    registration: Option<gio::RegistrationId>,
    pending: Pending,
    device: Rc<RefCell<Option<String>>>,
    prompt: gtk::Box,
}

fn call(
    connection: &DBusConnection,
    path: &str,
    interface: &str,
    method: &str,
    parameters: Option<&glib::Variant>,
    timeout: i32,
) -> Result<glib::Variant> {
    Ok(connection.call_sync(
        Some("org.bluez"),
        path,
        interface,
        method,
        parameters,
        None,
        DBusCallFlags::NONE,
        timeout,
        gio::Cancellable::NONE,
    )?)
}

fn cancel_device(connection: &DBusConnection, device: &RefCell<Option<String>>) {
    if let Some(path) = device.borrow_mut().take() {
        let connection = connection.clone();
        std::thread::spawn(move || {
            let _ = call(
                &connection,
                &path,
                "org.bluez.Device1",
                "CancelPairing",
                None,
                3000,
            );
        });
    }
}

pub fn pair(address: &str) -> Result<()> {
    // bus_get_sync returns the shared process connection on which our agent is registered.
    let connection = gio::bus_get_sync(gio::BusType::System, gio::Cancellable::NONE)?;
    let objects = call(
        &connection,
        "/",
        "org.freedesktop.DBus.ObjectManager",
        "GetManagedObjects",
        None,
        3000,
    )?;
    let suffix = format!("/dev_{}", address.replace(':', "_"));
    let mut path = None;
    for object in objects.child_value(0).iter() {
        let key = object.child_value(0);
        if let Some(value) = key.str()
            && value.ends_with(&suffix)
        {
            path = Some(value.to_string());
            break;
        }
    }
    let path = path.context("Устройство больше не доступно. Повторите поиск.")?;
    call(&connection, &path, "org.bluez.Device1", "Pair", None, 90000)?;
    call(
        &connection,
        &path,
        "org.bluez.Device1",
        "Connect",
        None,
        20000,
    )?;
    Ok(())
}

impl Agent {
    pub fn register(app: &Rc<App>) -> Result<Self> {
        let connection = gio::bus_get_sync(gio::BusType::System, gio::Cancellable::NONE)?;
        let owner = connection.call_sync(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
            "GetNameOwner",
            Some(&("org.bluez",).to_variant()),
            None,
            DBusCallFlags::NONE,
            3000,
            gio::Cancellable::NONE,
        )?;
        let owner = owner
            .child_value(0)
            .str()
            .context("BlueZ has no bus owner")?
            .to_string();
        let node = gio::DBusNodeInfo::for_xml(XML)?;
        let interface = node
            .lookup_interface("org.bluez.Agent1")
            .context("missing Agent1 interface")?;
        let pending: Pending = Rc::new(RefCell::new(None));
        let device: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let active_device = device.clone();
        let weak = Rc::downgrade(app);
        let waiting = pending.clone();
        let registration = connection
            .register_object(PATH, &interface)
            .method_call(move |_, sender, _, _, method, parameters, invocation| {
                if sender != Some(owner.as_str()) {
                    invocation.return_dbus_error(
                        "org.bluez.Error.Rejected",
                        "Only BlueZ may use this agent",
                    );
                    return;
                }
                let Some(app) = weak.upgrade() else {
                    invocation.return_dbus_error("org.bluez.Error.Rejected", "Menu closed");
                    return;
                };
                let view = &app.panel.settings;
                if matches!(method, "Cancel" | "Release") {
                    active_device.borrow_mut().take();
                    if let Some((previous, _)) = waiting.borrow_mut().take() {
                        previous.return_dbus_error("org.bluez.Error.Canceled", "Pairing canceled");
                    }
                    view.pairing_box.set_visible(false);
                    invocation.return_value(None);
                    return;
                }
                if view.page.get() != Some(Page::Bluetooth)
                    || !app.window.is_visible()
                    || !view.busy.get()
                    || app.panel.stack.visible_child_name().as_deref() != Some("settings")
                {
                    invocation.return_dbus_error(
                        "org.bluez.Error.Rejected",
                        "Open Bluetooth settings to pair",
                    );
                    return;
                }
                if method == "AuthorizeService" {
                    invocation.return_value(None);
                    return;
                }
                *active_device.borrow_mut() = parameters.child_value(0).str().map(str::to_string);
                if let Some((previous, _)) = waiting.borrow_mut().take() {
                    previous.return_dbus_error(
                        "org.bluez.Error.Canceled",
                        "Superseded pairing request",
                    );
                }
                view.pairing_entry.set_text("");
                let input = matches!(method, "RequestPinCode" | "RequestPasskey");
                view.pairing_entry.set_visible(input);
                view.pairing_accept.set_visible(true);
                let prompt = match method {
                    "RequestPinCode" => "Введите PIN-код устройства".to_string(),
                    "RequestPasskey" => "Введите шестизначный код устройства".to_string(),
                    "RequestConfirmation" => format!(
                        "Код на устройстве совпадает? {:06}",
                        parameters.child_value(1).get::<u32>().unwrap_or(0)
                    ),
                    "DisplayPasskey" => format!(
                        "Введите на устройстве код {:06}",
                        parameters.child_value(1).get::<u32>().unwrap_or(0)
                    ),
                    "DisplayPinCode" => format!(
                        "Введите на устройстве код {}",
                        parameters.child_value(1).str().unwrap_or("")
                    ),
                    "RequestAuthorization" => "Разрешить сопряжение с устройством?".to_string(),
                    _ => {
                        invocation.return_dbus_error(
                            "org.bluez.Error.Rejected",
                            "Unsupported pairing request",
                        );
                        return;
                    }
                };
                view.pairing_label.set_text(&prompt);
                view.pairing_box.set_visible(true);
                if method.starts_with("Display") {
                    view.pairing_accept.set_visible(false);
                    invocation.return_value(None);
                } else {
                    *waiting.borrow_mut() = Some((invocation, method.to_string()));
                    if input {
                        view.pairing_entry.grab_focus();
                    } else {
                        view.pairing_accept.grab_focus();
                    }
                }
            })
            .build()?;
        let path = glib::variant::ObjectPath::try_from(PATH)?;
        if let Err(error) = call(
            &connection,
            "/org/bluez",
            "org.bluez.AgentManager1",
            "RegisterAgent",
            Some(&(path, "KeyboardDisplay").to_variant()),
            3000,
        ) {
            let _ = connection.unregister_object(registration);
            return Err(error);
        }

        let weak = Rc::downgrade(app);
        let waiting = pending.clone();
        app.panel.settings.pairing_accept.connect_clicked(move |_| {
            let Some(app) = weak.upgrade() else { return };
            let view = &app.panel.settings;
            let Some((_, method)) = waiting
                .borrow()
                .as_ref()
                .map(|(i, m)| (i.clone(), m.clone()))
            else {
                return;
            };
            let text = view.pairing_entry.text();
            let value = match method.as_str() {
                "RequestPasskey" => match text.parse::<u32>() {
                    Ok(code) if code <= 999999 => Some((code,).to_variant()),
                    _ => {
                        view.pairing_label.set_text("Введите код из 1–6 цифр");
                        return;
                    }
                },
                "RequestPinCode" => {
                    if text.is_empty() {
                        return;
                    }
                    Some((text.as_str(),).to_variant())
                }
                _ => None,
            };
            if let Some((invocation, _)) = waiting.borrow_mut().take() {
                invocation.return_value(value.as_ref());
            }
            view.pairing_entry.set_text("");
            view.pairing_box.set_visible(false);
        });
        let waiting = pending.clone();
        let weak = Rc::downgrade(app);
        let active_device = device.clone();
        let cancel_connection = connection.clone();
        app.panel.settings.pairing_cancel.connect_clicked(move |_| {
            cancel_device(&cancel_connection, &active_device);
            if let Some((invocation, _)) = waiting.borrow_mut().take() {
                invocation.return_dbus_error("org.bluez.Error.Rejected", "Canceled by user");
            }
            if let Some(app) = weak.upgrade() {
                app.panel.settings.pairing_box.set_visible(false);
            }
        });
        Ok(Self {
            connection,
            registration: Some(registration),
            pending,
            device,
            prompt: app.panel.settings.pairing_box.clone(),
        })
    }

    pub fn cancel(&self) {
        cancel_device(&self.connection, &self.device);
        if let Some((invocation, _)) = self.pending.borrow_mut().take() {
            invocation.return_dbus_error("org.bluez.Error.Rejected", "Menu closed");
        }
        self.prompt.set_visible(false);
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        self.cancel();
        if let Some(registration) = self.registration.take() {
            let _ = self.connection.unregister_object(registration);
        }
    }
}
