#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

const DEFAULT_URL: &str = "http://127.0.0.1:8787";

fn main() {
    let url = std::env::var("LIVEHUB_URL").unwrap_or_else(|_| DEFAULT_URL.to_owned());

    tauri::Builder::default()
        .setup(move |app| {
            let parsed = url
                .parse()
                .map_err(|error| format!("invalid LIVEHUB_URL: {error}"))?;

            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(parsed))
                .title("LiveHub")
                .inner_size(1280.0, 820.0)
                .min_inner_size(960.0, 640.0)
                .build()?;

            if let Some(window) = app.get_webview_window("main") {
                window.set_focus().ok();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to run LiveHub desktop");
}
