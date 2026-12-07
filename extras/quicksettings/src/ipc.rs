use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result};
use log::{info, warn};

use crate::app::{Command, Message};

pub fn socket_path() -> PathBuf {
    if let Ok(dir) = std::env::var("XDG_RUNTIME_DIR") {
        PathBuf::from(dir).join("quicksettings.sock")
    } else {
        PathBuf::from(format!("/tmp/quicksettings-{}.sock", unsafe {
            libc::getuid()
        }))
    }
}

pub fn css_path() -> PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|_| PathBuf::from("/tmp"));
    base.join("quicksettings/style.css")
}

pub fn log_path() -> PathBuf {
    let base = std::env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .unwrap_or_else(|_| PathBuf::from("/tmp"));
    base.join("quicksettings.log")
}

pub fn cleanup() {
    let _ = std::fs::remove_file(socket_path());
}

/// Удаляет сокет при завершении демона.
pub struct SocketGuard;

impl Drop for SocketGuard {
    fn drop(&mut self) {
        cleanup();
    }
}

pub fn send(command: &str) -> bool {
    let path = socket_path();
    let Ok(mut stream) = UnixStream::connect(&path) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(200)));

    if stream.write_all(command.as_bytes()).is_err() || stream.write_all(b"\n").is_err() {
        return false;
    }

    let mut response = [0u8; 8];
    match stream.read(&mut response) {
        Ok(n) if n > 0 => true,
        Ok(_) => false,
        Err(_) => true,
    }
}

pub fn start_listener(tx: async_channel::Sender<Message>) -> Result<()> {
    let path = socket_path();

    if path.exists() {
        if UnixStream::connect(&path).is_ok() {
            anyhow::bail!("another quicksettings daemon is already running");
        }
        let _ = std::fs::remove_file(&path);
    }

    let listener =
        UnixListener::bind(&path).with_context(|| format!("failed to bind {}", path.display()))?;
    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));

    std::thread::Builder::new()
        .name("quicksettings-ipc".into())
        .spawn(move || {
            for stream in listener.incoming() {
                match stream {
                    Ok(stream) => handle_client(stream, tx.clone()),
                    Err(err) => warn!("ipc accept failed: {err}"),
                }
            }
        })
        .context("failed to spawn IPC thread")?;

    info!("IPC listening on {}", path.display());
    Ok(())
}

fn handle_client(mut stream: UnixStream, tx: async_channel::Sender<Message>) {
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    let reader_stream = match stream.try_clone() {
        Ok(stream) => stream,
        Err(_) => return,
    };
    let mut reader = BufReader::new(reader_stream);
    let mut line = String::new();
    if reader.read_line(&mut line).is_err() {
        return;
    }

    let message = match line.trim() {
        "toggle" => Some(Message::Command(Command::Toggle)),
        "show" => Some(Message::Command(Command::Show)),
        "hide" => Some(Message::Command(Command::Hide)),
        "power" => Some(Message::Command(Command::ShowPower)),
        "quit" => Some(Message::Command(Command::Quit)),
        "refresh" => Some(Message::Command(Command::Refresh)),
        other => {
            warn!("unknown IPC command: {other:?}");
            None
        }
    };

    if let Some(message) = message {
        let _ = tx.send_blocking(message);
        let _ = stream.write_all(b"ok\n");
    } else {
        let _ = stream.write_all(b"error\n");
    }
}
