use serde::Serialize;
use tauri::AppHandle;

use crate::error::{Error, Result};
use crate::shortcut::{self, ACTIONS, Backend};

#[derive(Serialize)]
pub(crate) struct ShortcutInfo {
    name: &'static str,
    /// X11: formato del plugin (`shift+super+KeyC`);
    /// portale: descrizione del desktop (`Meta+Shift+C`), vuota se non assegnata
    trigger: String,
}

#[derive(Serialize)]
pub(crate) struct ShortcutList {
    backend: Backend,
    actions: Vec<ShortcutInfo>,
}

#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "i comandi Tauri ricevono gli argomenti per valore"
)]
pub(crate) fn list_shortcuts(app: AppHandle) -> ShortcutList {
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
pub(crate) async fn set_shortcut(app: AppHandle, name: String, keys: String) -> Result<()> {
    match shortcut::backend() {
        Backend::X11 => shortcut::x11::set(&app, &name, &keys),
        #[cfg(target_os = "linux")]
        Backend::Portal => shortcut::portal::set(&app, &name, &keys).await,
        _ => Err(Error::Unavailable),
    }
}
