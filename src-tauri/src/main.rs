#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use once_cell::sync::OnceCell;
use std::sync::Arc;
use tauri::{
    menu::{MenuBuilder, MenuEvent},
    tray::TrayIconBuilder,
    App, AppHandle, Manager,
};
use tokio::net::TcpListener;
use xmpp_proxy::{
    common::{certs_key::CertsKey, outgoing::OutgoingConfig},
    outgoing::spawn_outgoing_listener,
};

static PROXY_PORT: OnceCell<Result<u16, &'static str>> = OnceCell::new();

#[tauri::command]
fn proxy_port() -> Result<u16, &'static str> {
    println!("returning proxy_port");
    *PROXY_PORT.wait()
}

async fn start_proxy() -> Result<u16, std::io::Error> {
    let outgoing_cfg = OutgoingConfig {
        // limit incoming stanzas to this many bytes, default to ejabberd's default
        // https://github.com/processone/ejabberd/blob/master/ejabberd.yml.example#L32
        // xmpp-proxy will use this many bytes + 16k per connection
        max_stanza_size_bytes: 262_144,
        certs_key: Arc::new(CertsKey {}),
    };
    // try to listen to a specific port (10032), but otherwise listen on any available
    let listener = match TcpListener::bind("127.0.0.1:10032").await {
        Ok(listener) => listener,
        Err(_) => TcpListener::bind("127.0.0.1:0").await?,
    };
    let port = listener.local_addr()?.port();
    spawn_outgoing_listener(listener, outgoing_cfg);
    println!("started proxy at port: {port}");
    Ok(port)
}

fn create_tray(app: &App) -> tauri::Result<()> {
    let menu = MenuBuilder::new(app)
        .text("show", "Show")
        .separator()
        .text("hide", "Hide")
        .separator()
        .text("quit", "Quit")
        .build()?;
    TrayIconBuilder::new()
        .icon_templated(tauri::include_image!("icons/icon.png"))
        .menu(&menu)
        .on_menu_event(on_tray_menu_event)
        .build(app)?;
    Ok(())
}

fn on_tray_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        "quit" => app.exit(0),
        "hide" => {
            let window = app.get_webview_window("main").unwrap();
            window.hide().unwrap();
        }
        "show" => {
            let window = app.get_webview_window("main").unwrap();
            window.show().unwrap();
        }
        _ => {}
    }
}

fn main() {
    tauri::async_runtime::spawn(async {
        PROXY_PORT
            .set(
                start_proxy()
                    .await
                    .map_err(|e| Box::leak(Box::new(format!("{:?}", e))).as_str()),
            )
            .expect("this is the only place that calls set");
    });
    tauri::Builder::default()
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            create_tray(app)?;
            #[cfg(debug_assertions)] // only include this code on debug builds
            {
                let window = app.get_webview_window("main").unwrap();
                window.open_devtools();
                window.close_devtools();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![proxy_port])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
