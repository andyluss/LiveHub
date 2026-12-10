#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    net::{SocketAddr, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command},
    sync::Mutex,
    time::Duration,
};

use tauri::{
    Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};

const DEFAULT_URL: &str = "http://127.0.0.1:8787";
const DEFAULT_ADDR: &str = "127.0.0.1:8787";

struct DaemonState(Mutex<Option<Child>>);

fn main() {
    let url = std::env::var("LIVEHUB_URL").unwrap_or_else(|_| DEFAULT_URL.to_owned());
    let spawn_daemon = std::env::var("LIVEHUB_URL").is_err();

    let app = tauri::Builder::default()
        .manage(DaemonState(Mutex::new(None)))
        .setup(move |app| {
            #[cfg(desktop)]
            app.handle().plugin(
                tauri_plugin_global_shortcut::Builder::new()
                    .with_shortcuts(["CommandOrControl+Shift+Space"])?
                    .with_handler(|app, _shortcut, event| {
                        if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                    })
                    .build(),
            )?;

            if spawn_daemon && !port_open(DEFAULT_ADDR) {
                if let Some(child) = start_daemon(app) {
                    *app.state::<DaemonState>().0.lock().expect("daemon lock") = Some(child);
                }
            }

            let parsed = url
                .parse()
                .map_err(|error| format!("invalid LIVEHUB_URL: {error}"))?;
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(parsed))
                .title("LiveHub")
                .inner_size(1280.0, 820.0)
                .min_inner_size(960.0, 640.0)
                .build()?;

            install_tray(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!())
        .expect("failed to build LiveHub desktop");

    app.run(|app, event| {
        if let RunEvent::ExitRequested { .. } = event {
            if let Some(mut child) = app
                .state::<DaemonState>()
                .0
                .lock()
                .expect("daemon lock")
                .take()
            {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    });
}

fn install_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let show = MenuItem::with_id(app, "show", "显示 LiveHub", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &quit])?;
    let mut builder = TrayIconBuilder::new().menu(&menu);
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

fn start_daemon(app: &tauri::App) -> Option<Child> {
    let daemon = daemon_path(app)?;
    let vault = app.path().app_data_dir().ok()?.join("vault");
    std::fs::create_dir_all(&vault).ok()?;
    let web_dir = web_dir(app);

    let mut command = Command::new(&daemon);
    command
        .env("LIVEHUB_VAULT", &vault)
        .env("LIVEHUB_ADDR", DEFAULT_ADDR)
        .env("RUST_LOG", "warn");
    if let Some(web_dir) = web_dir {
        command.env("LIVEHUB_WEB_DIR", web_dir);
    }

    match command.spawn() {
        Ok(child) => {
            for _ in 0..50 {
                if port_open(DEFAULT_ADDR) {
                    return Some(child);
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            eprintln!("livehubd started but did not open {DEFAULT_ADDR}");
            Some(child)
        }
        Err(error) => {
            eprintln!("failed to start livehubd at {}: {error}", daemon.display());
            None
        }
    }
}

fn daemon_path(app: &tauri::App) -> Option<PathBuf> {
    if let Ok(path) = std::env::var("LIVEHUB_DAEMON") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    if let Ok(resource) = app.path().resource_dir() {
        let bundled = resource
            .join("resources")
            .join("binaries")
            .join(if cfg!(windows) { "livehubd.exe" } else { "livehubd" });
        if bundled.is_file() {
            return Some(bundled);
        }
    }
    let current = std::env::current_exe().ok()?;
    if let Some(parent) = current.parent() {
        let sibling = parent.join(if cfg!(windows) {
            "livehubd.exe"
        } else {
            "livehubd"
        });
        if sibling.is_file() {
            return Some(sibling);
        }
    }
    let dev = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../target/debug/livehubd");
    dev.is_file().then_some(dev)
}

fn web_dir(app: &tauri::App) -> Option<PathBuf> {
    if let Ok(path) = std::env::var("LIVEHUB_WEB_DIR") {
        return Some(PathBuf::from(path));
    }
    if let Ok(resource) = app.path().resource_dir() {
        let bundled = resource.join("resources").join("web");
        if bundled.is_dir() {
            return Some(bundled);
        }
    }
    let current = std::env::current_exe().ok()?;
    let bundled = current.parent()?.join("web");
    if bundled.is_dir() {
        return Some(bundled);
    }
    let dev = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/dist");
    dev.is_dir().then_some(dev)
}

fn port_open(addr: &str) -> bool {
    let Ok(addr) = addr.parse::<SocketAddr>() else {
        return false;
    };
    TcpStream::connect_timeout(&addr, Duration::from_millis(120)).is_ok()
}
