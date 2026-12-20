mod models;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use tauri::Manager;
use crate::models::hotkeys::HotKeys;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {

    let manager = GlobalHotKeyManager::new().unwrap();

    let note_hotkey = HotKey::new(
        Some(Modifiers::CONTROL | Modifiers::ALT),
        Code::KeyN,
    );

    let note_hotkey_id = note_hotkey.id();

    {
        manager.register(note_hotkey).unwrap();
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(move |app| {
            let mut hotkeys = HotKeys::new();
            hotkeys.set(note_hotkey_id);
            app.manage(hotkeys);

            let app_handle = app.handle().clone();

            tauri::async_runtime::spawn_blocking(move || {
                let receiver = GlobalHotKeyEvent::receiver();

                while let Ok(event) = receiver.recv() {
                    if event.id == note_hotkey_id
                        && event.state == HotKeyState::Released
                    {
                        if let Some(window) = app_handle.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        } else {
                            tauri::WebviewWindowBuilder::new(
                                &app_handle,
                                "main",
                                tauri::WebviewUrl::App("index.html".into()),
                            )
                                .title("Note")
                                .inner_size(800.0, 600.0)
                                .build()
                                .unwrap();
                        }
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, event| {
            if let tauri::RunEvent::ExitRequested { api, code, .. } = event {
                if code.is_none() {
                    api.prevent_exit();
                }
            }
        });

    drop(manager);
}
