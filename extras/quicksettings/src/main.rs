mod app;
mod audio;
mod backend;
mod ipc;
mod keys;
mod media;
mod pairing;
mod settings;
mod ui;

use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::Duration;

use anyhow::{Context, Result};
use gio::prelude::*;

fn main() -> Result<()> {
    init_logging();

    let mut daemon = false;
    let mut show = false;
    let mut hide = false;
    let mut quit = false;
    let mut power = false;

    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--daemon" => daemon = true,
            "--show" => show = true,
            "--hide" => hide = true,
            "--quit" => quit = true,
            "--power" => power = true,
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            other => {
                eprintln!("quicksettings: неизвестный аргумент {other:?}");
                print_help();
                std::process::exit(2);
            }
        }
    }

    if quit {
        if ipc::send("quit") {
            return Ok(());
        }
        ipc::cleanup();
        return Ok(());
    }

    if hide {
        ipc::send("hide");
        return Ok(());
    }

    if power {
        if ipc::send("power") {
            return Ok(());
        }
        spawn_daemon(true, true)?;
        return Ok(());
    }

    if !daemon {
        if show {
            if ipc::send("show") {
                return Ok(());
            }
        } else if ipc::send("toggle") {
            return Ok(());
        }

        // Демона нет — запускаем его и сразу показываем панель.
        spawn_daemon(true, false)?;
        return Ok(());
    }

    let application = gtk::Application::new(
        Some("io.github.ragees.quicksettings"),
        gio::ApplicationFlags::empty(),
    );

    let show_now = show || power;
    let show_power = power;
    application.connect_activate(move |application| {
        if let Err(err) = app::App::start(application, show_now, show_power) {
            log::error!("не удалось запустить демон: {err:#}");
            application.quit();
        }
    });

    application.run_with_args(&["quicksettings"]);
    Ok(())
}

fn init_logging() {
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp_secs()
        .try_init();
}

fn spawn_daemon(show: bool, power: bool) -> Result<()> {
    let executable = std::env::current_exe().context("не удалось определить путь бинарника")?;
    let log_path = ipc::log_path();
    if let Some(parent) = log_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let log_file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .ok();

    let mut command = Command::new(executable);
    command.env("GTK_THEME", "TokyoDark");
    command.arg("--daemon");
    if show {
        command.arg("--show");
    }
    if power {
        command.arg("--power");
    }
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(match log_file {
            Some(file) => Stdio::from(file),
            None => Stdio::null(),
        });

    // Демон должен пережить завершение родительского процесса.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }

    let child = command.spawn().context("не удалось запустить демон")?;
    log::info!("запущен демон pid={}", child.id());

    // Даём демону мгновение создать сокет; не блокируем открытие.
    std::thread::sleep(Duration::from_millis(20));
    Ok(())
}

fn print_help() {
    eprintln!(
        "Быстрые настройки — демон панели\n\
         \n\
         Использование:\n\
           quicksettings             открыть/закрыть панель\n\
           quicksettings --show      показать\n\
           quicksettings --hide      скрыть\n\
           quicksettings --power     открыть встроенное меню питания\n\
           quicksettings --daemon    запустить демон скрытым\n\
           quicksettings --quit      остановить демон"
    );
}
