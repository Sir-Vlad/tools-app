//! Scorciatoie su X11 con il plugin `global-shortcut` (`XGrabKey`).
//! Le combinazioni scelte dall'utente si salvano in `shortcuts.json`.

use std::collections::HashMap;
use std::fs;

use tauri::AppHandle;
use tauri::Manager;
use tauri_plugin_global_shortcut::GlobalShortcutExt;
use tauri_plugin_global_shortcut::Shortcut;
use tauri_plugin_global_shortcut::ShortcutState;

use crate::error::{Error, Result};
use tools_core::Action;

use crate::customization;
use crate::shortcut::{execute, find, shortcut};

const NAME_FILE_SHORTCUT: &str = "shortcuts.json";

/// Combinazioni scelte dall'utente: nome dell'azione -> tasti
type ShortcutMap = HashMap<String, String>;

fn load(app: &AppHandle) -> ShortcutMap {
    app.path()
        .app_config_dir()
        .ok()
        .and_then(|dir| fs::read_to_string(dir.join(NAME_FILE_SHORTCUT)).ok())
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

fn save(app: &AppHandle, map: &ShortcutMap) -> Result<()> {
    let dir = app.path().app_config_dir()?;
    fs::create_dir_all(&dir)?;
    let json = serde_json::to_string_pretty(map)?;
    // scrittura atomica: un'interruzione non lascia il file a metà
    let tmp = dir.join(format!("{NAME_FILE_SHORTCUT}.tmp"));
    fs::write(&tmp, json)?;
    fs::rename(&tmp, dir.join(NAME_FILE_SHORTCUT))?;
    Ok(())
}

/// Scelta dell'utente, altrimenti il predefinito
fn keys_for(map: &ShortcutMap, action: &dyn Action) -> Shortcut {
    map.get(action.id())
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| shortcut(action.default_keys()))
}

fn bind(app: &AppHandle, action: &'static dyn Action, keys: Shortcut) -> Result<()> {
    app.global_shortcut()
        .on_shortcut(keys, move |app, _, event| {
            if event.state == ShortcutState::Pressed {
                execute(app, action);
            }
        })?;
    Ok(())
}

/// Registra tutte le azioni con le combinazioni salvate
pub(crate) fn register(app: &AppHandle) {
    let map = load(app);
    for action in customization::actions(app) {
        if let Err(e) = bind(app, action, keys_for(&map, action)) {
            log::error!("impossibile registrare {}: {e}", action.id());
        }
    }
}

/// Registra di nuovo le azioni attive, dopo che una personalizzazione si è
/// attivata o disattivata
pub(crate) fn refresh(app: &AppHandle) {
    if let Err(e) = app.global_shortcut().unregister_all() {
        log::error!("impossibile togliere le scorciatoie: {e}");
    }
    register(app);
}

/// Combinazione attuale di ogni azione, nel formato del plugin
pub(crate) fn triggers(app: &AppHandle) -> HashMap<&'static str, String> {
    let map = load(app);
    customization::actions(app)
        .into_iter()
        .map(|a| (a.id(), keys_for(&map, a).into_string()))
        .collect()
}

/// Cambia la combinazione di un'azione e la salva.
/// Se la registrazione o il salvataggio falliscono torna alla precedente.
pub(crate) fn set(app: &AppHandle, id: &str, keys: &str) -> Result<()> {
    let action = find(app, id)?;
    let new: Shortcut = keys.parse().map_err(|_| Error::InvalidShortcut)?;
    let mut map = load(app);
    let old = keys_for(&map, action);

    if new == old {
        return Ok(());
    }
    if customization::actions(app)
        .into_iter()
        .any(|a| a.id() != action.id() && keys_for(&map, a) == new)
    {
        return Err(Error::ShortcutInUse);
    }

    let _ = app.global_shortcut().unregister(old);
    if let Err(e) = bind(app, action, new) {
        let _ = bind(app, action, old);
        return Err(e);
    }

    map.insert(action.id().into(), new.into_string());
    if let Err(e) = save(app, &map) {
        let _ = app.global_shortcut().unregister(new);
        let _ = bind(app, action, old);
        return Err(e);
    }

    Ok(())
}
