use std::process::{Command, Stdio};

use log::{debug, warn};

#[derive(Clone, Debug, Default)]
pub struct State {
    pub dnd: bool,
    pub wifi: bool,
    pub bluetooth: bool,
    pub sink_vol: f64,
    pub sink_muted: bool,
    pub track: Option<crate::media::Track>,
}

fn output(args: &[&str]) -> String {
    match Command::new(args[0]).args(&args[1..]).output() {
        Ok(out) => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        Err(err) => {
            debug!("command {:?} failed: {err}", args);
            String::new()
        }
    }
}

fn run(args: &[&str]) {
    match Command::new(args[0]).args(&args[1..]).output() {
        Ok(out) if !out.status.success() => warn!(
            "command {:?} exit {}: {}",
            args,
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ),
        Ok(_) => {}
        Err(err) => warn!("command {:?} failed: {err}", args),
    }
}

fn audio_node(kind: &str) -> &'static str {
    if kind == "source" {
        "@DEFAULT_AUDIO_SOURCE@"
    } else {
        "@DEFAULT_AUDIO_SINK@"
    }
}

fn parse_volume(node: &str) -> (f64, bool) {
    let out = output(&["wpctl", "get-volume", node]);
    let mut vol = 0.0;
    let mut muted = false;
    for part in out.split_whitespace() {
        if part == "[MUTED]" {
            muted = true;
        } else if let Ok(value) = part.parse::<f64>() {
            vol = value;
        }
    }
    (vol, muted)
}

pub fn read_state() -> State {
    let (sink_vol, sink_muted) = parse_volume("@DEFAULT_AUDIO_SINK@");
    State {
        dnd: output(&["dunstctl", "is-paused"]) == "true",
        wifi: output(&["nmcli", "radio", "wifi"]) == "enabled",
        bluetooth: output(&["bluetoothctl", "show"]).contains("Powered: yes"),
        sink_vol,
        sink_muted,
        track: crate::media::read_track(),
    }
}

pub fn toggle_mute(kind: &str) {
    run(&["wpctl", "set-mute", audio_node(kind), "toggle"]);
}

pub fn set_volume(kind: &str, percent: f64) {
    let max = if kind == "source" { 1.0 } else { 1.5 };
    let value = (percent / 100.0).clamp(0.0, max);
    run(&[
        "wpctl",
        "set-volume",
        audio_node(kind),
        &format!("{value:.2}"),
    ]);
}

fn spawn_detached(cmd: &str, args: &[String]) {
    let mut command = Command::new(cmd);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    // Отдельная сессия: процесс должен жить после закрытия панели.
    unsafe {
        use std::os::unix::process::CommandExt;
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }

    match command.spawn() {
        Ok(child) => debug!("spawned {} (pid {})", cmd, child.id()),
        Err(err) => warn!("spawn {cmd} failed: {err}"),
    }
}

fn spawn_command(cmd: &str, args: &[&str]) {
    let owned: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();
    spawn_detached(cmd, &owned);
}

fn logout() {
    if let Ok(session) = std::env::var("XDG_SESSION_ID")
        && !session.is_empty()
    {
        spawn_command("loginctl", &["terminate-session", session.as_str()]);
        return;
    }
    spawn_command(
        "sh",
        &[
            "-c",
            "hyprctl dispatch exit || loginctl terminate-user \"$USER\"",
        ],
    );
}

pub fn power_action(action: &str) {
    match action {
        "suspend" => spawn_command("systemctl", &["suspend"]),
        "reboot" => spawn_command("systemctl", &["reboot"]),
        "shutdown" => spawn_command("systemctl", &["poweroff"]),
        "logout" => logout(),
        "lock" => spawn_command("hyprlock", &[]),
        other => warn!("unknown power action: {other}"),
    }
}

pub fn launch_action(action: &str) {
    match action {
        "lock" => spawn_detached("hyprlock", &[]),
        other => warn!("unknown action: {other}"),
    }
}
