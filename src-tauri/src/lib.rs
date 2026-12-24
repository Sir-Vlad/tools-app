// L'app usa il desktop Linux (D-Bus, portali xdg, KDE): altre piattaforme no
#[cfg(not(target_os = "linux"))]
compile_error!("tools-app supporta solo Linux");

#[cfg(feature = "cinema-mode")]
mod cinema;
mod command;
mod customization;
mod error;
mod shortcut;
mod tray;
mod update;

use std::sync::{Mutex, MutexGuard, PoisonError};

use command::{
    install_customization, list_customizations, list_shortcuts, set_shortcut,
    uninstall_customization,
};
use tauri::Manager;

/// Un lock rimasto avvelenato da un panico non deve bloccare l'app: i dati
/// protetti sono semplici mappe, sempre coerenti
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn run() {
    drop_inherited_appimage_env();

    let app = tauri::Builder::default()
        // per primo: così registra anche i messaggi degli altri plugin
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show(app);
        }))
        .plugin(shortcut::build_shortcut())
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .args([tray::AUTOSTART_ARG])
                .build(),
        )
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            #[cfg(feature = "cinema-mode")]
            cinema::cinema_state,
            #[cfg(feature = "cinema-mode")]
            cinema::cinema_toggle,
            #[cfg(feature = "cinema-mode")]
            cinema::cinema_set_screen,
            #[cfg(feature = "cinema-mode")]
            cinema::cinema_apps,
            #[cfg(feature = "cinema-mode")]
            cinema::cinema_set_app,
            update::available_update,
            update::install_update,
            install_customization,
            list_customizations,
            list_shortcuts,
            set_shortcut,
            uninstall_customization
        ])
        .setup(|app| {
            // prima di tutto: scorciatoie e comandi leggono il registro
            app.manage(customization::Registry::detect());
            tray::create(app.handle())?;
            // la finestra parte nascosta: all'avvio con il sistema resta la sola icona
            if !std::env::args().any(|a| a == tray::AUTOSTART_ARG) {
                tray::show(app.handle());
            }
            #[cfg(feature = "cinema-mode")]
            cinema::emit_changes(app.handle());
            customization::start_all(app.handle());
            update::check(app.handle());
            exit_on_signals(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            // la X nasconde la finestra: l'app resta attiva nell'icona
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!());
    match app {
        Ok(app) => app.run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                customization::stop_all(app);
                shortcut::unregister(app);
            }
        }),
        // il log non c'è ancora: resta l'uscita d'errore
        Err(e) => {
            eprintln!("impossibile avviare l'app: {e}");
            std::process::exit(1);
        }
    }
}

/// Ctrl+C (`SIGINT`) e la chiusura dal sistema o al logout (`SIGTERM`) passano per
/// l'uscita normale, così `RunEvent::Exit` annulla ciò che l'app ha lasciato.
/// `SIGKILL` non si può intercettare.
fn exit_on_signals(app: &tauri::AppHandle) {
    use tokio::signal::unix::{SignalKind, signal};

    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let (Ok(mut interrupt), Ok(mut terminate)) = (
            signal(SignalKind::interrupt()),
            signal(SignalKind::terminate()),
        ) else {
            log::error!("impossibile ascoltare i segnali di chiusura");
            return;
        };
        tokio::select! {
            _ = interrupt.recv() => {}
            _ = terminate.recv() => {}
        }
        app.exit(0);
    });
}

/// `APPIMAGE` e `APPDIR` le imposta il runtime `AppImage` per il programma che
/// contiene, ma passano anche ai processi che lancia. Se l'app è stata avviata
/// da un altro `AppImage` (per esempio un launcher) le eredita, e Tauri e il
/// plugin di autostart la scambiano per quell'`AppImage`. Si tolgono quando
/// l'eseguibile non è dentro `APPDIR`.
fn drop_inherited_appimage_env() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let appdir = std::env::var_os("APPDIR").map(std::path::PathBuf::from);
    if std::env::var_os("APPIMAGE").is_some() || appdir.is_some() {
        if inside_appdir(&exe, appdir.as_deref()) {
            return;
        }
        // SAFETY: chiamato all'inizio di `run`, prima che Tauri crei altri thread
        unsafe {
            std::env::remove_var("APPIMAGE");
            std::env::remove_var("APPDIR");
        }
    }
}

fn inside_appdir(exe: &std::path::Path, appdir: Option<&std::path::Path>) -> bool {
    appdir.is_some_and(|dir| exe.starts_with(dir))
}

#[cfg(test)]
mod tests {
    use super::inside_appdir;
    use std::path::Path;

    #[test]
    fn own_appimage_keeps_env() {
        let dir = Path::new("/tmp/.mount_tools-abc");
        assert!(inside_appdir(&dir.join("usr/bin/tools-app"), Some(dir)));
    }

    #[test]
    fn inherited_env_is_dropped() {
        let vicinae = Path::new("/tmp/.mount_Vicinae123");
        assert!(!inside_appdir(
            Path::new("/usr/bin/tools-app"),
            Some(vicinae)
        ));
        assert!(!inside_appdir(Path::new("/usr/bin/tools-app"), None));
    }
}
