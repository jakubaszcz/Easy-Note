use tauri_plugin_autostart::ManagerExt;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let manager = GlobalHotKeyManager::new().unwrap();

    let note_hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyN);

    let note_hotkey_id = note_hotkey.id();

    {
        manager.register(note_hotkey).unwrap();
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .setup(move |app| {

            if !cfg!(debug_assertions) {
                if let Err(e) = app.autolaunch().enable() {
                    eprintln!("Failed to enable autostart: {}", e);
                }
            }

            let app_handle = app.handle().clone();

            tauri::async_runtime::spawn_blocking(move || {
                let receiver = GlobalHotKeyEvent::receiver();

                while let Ok(event) = receiver.recv() {
                    if event.id == note_hotkey_id && event.state == HotKeyState::Released {
                        if let Some(window) = app_handle.get_webview_window("main") {
                            if window.is_visible().unwrap() {
                                window.hide().unwrap();
                            } else {
                                window.show().unwrap();
                                window.unminimize().unwrap();
                                window.set_focus().unwrap();
                            }
                        }
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![])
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
