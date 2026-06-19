// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Manager;
use std::sync::Mutex;

// 共享状态
struct AppState {
    server_url: Mutex<Option<String>>,
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn get_server_url(state: tauri::State<AppState>) -> Option<String> {
    state.server_url.lock().unwrap().clone()
}

#[tauri::command]
fn set_server_url(url: String, state: tauri::State<AppState>) {
    *state.server_url.lock().unwrap() = Some(url);
}

#[tauri::command]
fn parse_markdown(markdown: String) -> String {
    markdown::to_html(&markdown)
}

#[tauri::command]
fn kill_sidecar() -> Result<(), String> {
    // TODO: 实现停止本地服务器逻辑
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .manage(AppState {
            server_url: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            get_server_url,
            set_server_url,
            parse_markdown,
            kill_sidecar
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
