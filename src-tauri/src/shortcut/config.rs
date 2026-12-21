use std::collections::HashMap;
use std::fs;

use tauri::AppHandle;
use tauri::Manager;
use tauri_plugin_global_shortcut::GlobalShortcutExt;
use tauri_plugin_global_shortcut::Shortcut;
use tauri_plugin_global_shortcut::ShortcutState;

use crate::shortcut::Action;
use crate::shortcut::execute;

pub const NAME_FILE_SHORTCUT: &str = "shortcuts.json";

/// Combinazioni scelte dall'utente: nome dell'azione -> tasti
pub type ShortcutMap = HashMap<String, String>;

pub fn load(app: &AppHandle) -> ShortcutMap {
    app.path()
        .app_config_dir()
        .ok()
        .and_then(|dir| fs::read_to_string(dir.join(NAME_FILE_SHORTCUT)).ok())
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

pub fn save(app: &AppHandle, map: &ShortcutMap) -> Result<(), String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(map).map_err(|e| e.to_string())?;
    // scrittura atomica: un'interruzione non lascia il file a metà
    let tmp = dir.join(format!("{NAME_FILE_SHORTCUT}.tmp"));
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, dir.join(NAME_FILE_SHORTCUT)).map_err(|e| e.to_string())
}

/// Scelta dell'utente, altrimenti il predefinito
pub fn keys_for(map: &ShortcutMap, action: &Action) -> Shortcut {
    map.get(action.name)
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| action.keys.shortcut())
}

pub fn bind(app: &AppHandle, action: &'static Action, keys: Shortcut) -> Result<(), String> {
    app.global_shortcut()
        .on_shortcut(keys, move |app, _, event| {
            if event.state == ShortcutState::Pressed {
                execute(app, action);
            }
        })
        .map_err(|e| e.to_string())
}
