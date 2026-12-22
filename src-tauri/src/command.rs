use serde::Serialize;
use tauri::AppHandle;

use crate::shortcut::{self, ACTIONS, Backend};

#[derive(Serialize)]
pub struct ShortcutInfo {
    name: &'static str,
    /// X11: formato del plugin ("shift+super+KeyC");
    /// portale: descrizione del desktop ("Meta+Shift+C"), vuota se non assegnata
    trigger: String,
}

#[derive(Serialize)]
pub struct ShortcutList {
    backend: Backend,
    actions: Vec<ShortcutInfo>,
}

#[tauri::command]
pub fn list_shortcuts(app: AppHandle) -> ShortcutList {
    let mut triggers = shortcut::triggers(&app);
    ShortcutList {
        backend: shortcut::backend(),
        actions: ACTIONS
            .iter()
            .map(|a| ShortcutInfo {
                name: a.name,
                trigger: triggers.remove(a.name).unwrap_or_default(),
            })
            .collect(),
    }
}

/// Imposta la combinazione scelta nell'app. Con il portale il desktop chiede
/// conferma, e il comando ritorna quando l'utente ha risposto.
#[tauri::command]
pub async fn set_shortcut(app: AppHandle, name: String, keys: String) -> Result<(), String> {
    match shortcut::backend() {
        Backend::X11 => shortcut::x11::set(&app, &name, &keys),
        #[cfg(target_os = "linux")]
        Backend::Portal => shortcut::portal::set(&app, &name, &keys).await,
        _ => Err("Scorciatoie globali non disponibili in questa sessione".into()),
    }
}
