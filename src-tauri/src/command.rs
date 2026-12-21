use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

use crate::session;
use crate::shortcut::{
    ACTIONS,
    config::{bind, keys_for, load, save},
};

#[derive(Serialize)]
pub struct ShortcutInfo {
    name: &'static str,
    keys: String,
}

#[derive(Serialize)]
pub struct ShortcutList {
    /// false dove il plugin non può registrare scorciatoie (fuori da X11)
    available: bool,
    actions: Vec<ShortcutInfo>,
}

#[tauri::command]
pub fn list_shortcuts(app: AppHandle) -> ShortcutList {
    let map = load(&app);
    ShortcutList {
        available: session::detect() == session::Session::X11,
        actions: ACTIONS
            .iter()
            .map(|a| ShortcutInfo {
                name: a.name,
                keys: keys_for(&map, a).into_string(),
            })
            .collect(),
    }
}

#[tauri::command]
pub async fn set_shortcut(app: AppHandle, name: String, keys: String) -> Result<(), String> {
    if session::detect() != session::Session::X11 {
        return Err("Scorciatoie globali non disponibili in questa sessione".into());
    }
    let action = ACTIONS
        .iter()
        .find(|a| a.name == name)
        .ok_or("Azione sconosciuta")?;
    let new: Shortcut = keys.parse().map_err(|_| "Combinazione non valida")?;
    let mut map = load(&app);
    let old = keys_for(&map, action);

    if new == old {
        return Ok(());
    }
    if ACTIONS
        .iter()
        .any(|a| a.name != action.name && keys_for(&map, a) == new)
    {
        return Err("Combinazione già usata".into());
    }

    let _ = app.global_shortcut().unregister(old);
    if let Err(e) = bind(&app, action, new) {
        let _ = bind(&app, action, old);
        return Err(e);
    }

    map.insert(name, new.into_string());
    if let Err(e) = save(&app, &map) {
        // non salvata: torna alla combinazione precedente
        let _ = app.global_shortcut().unregister(new);
        let _ = bind(&app, action, old);
        return Err(e);
    }

    Ok(())
}
