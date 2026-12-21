pub mod command;
pub mod session;
pub mod shortcut;

use command::{list_shortcuts, set_shortcut};
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(shortcut::build_shortcut())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![list_shortcuts, set_shortcut])
        .setup(|app| {
            // il plugin global-shortcut funziona solo su X11
            match session::detect() {
                session::Session::X11 => shortcut::register(app.handle()),
                other => eprintln!("sessione {other:?}: scorciatoie globali non disponibili"),
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
