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
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            list_shortcuts,
            set_shortcut
        ])
        .setup(|app| {
            shortcut::register(app.handle());
            #[cfg(unix)]
            exit_on_signals(app.handle());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                shortcut::unregister(app);
            }
        });
}

/// Ctrl+C (SIGINT) e la chiusura dal sistema o al logout (SIGTERM) passano per
/// l'uscita normale, così `RunEvent::Exit` annulla ciò che l'app ha lasciato.
/// SIGKILL non si può intercettare.
#[cfg(unix)]
fn exit_on_signals(app: &tauri::AppHandle) {
    use tokio::signal::unix::{SignalKind, signal};

    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let (Ok(mut interrupt), Ok(mut terminate)) =
            (signal(SignalKind::interrupt()), signal(SignalKind::terminate()))
        else {
            eprintln!("impossibile ascoltare i segnali di chiusura");
            return;
        };
        tokio::select! {
            _ = interrupt.recv() => {}
            _ = terminate.recv() => {}
        }
        app.exit(0);
    });
}
