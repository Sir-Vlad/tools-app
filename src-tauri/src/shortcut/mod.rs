//! Scorciatoie globali, attive solo mentre l'app è in esecuzione.
//! Il metodo dipende dalla sessione: plugin `global-shortcut` su X11,
//! portale `GlobalShortcuts` su Wayland.

mod desktop_entry;
pub(crate) mod portal;
pub(crate) mod x11;

use std::collections::HashMap;

use serde::Serialize;
use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Emitter, Runtime};
use tauri_plugin_global_shortcut::Shortcut;
use tools_core::{Action, Context, Keys, Session};

use crate::customization::{self, AppContext};
use crate::error::{Error, Result};

/// Evento per il frontend: le combinazioni sono cambiate
pub(crate) const CHANGED_EVENT: &str = "shortcuts-changed";

pub(crate) fn build_shortcut<R: Runtime>() -> TauriPlugin<R> {
    tauri_plugin_global_shortcut::Builder::<R>::new().build()
}

/// Tasti di `tools-core` nel tipo del plugin: sono gli stessi `Code` e `Modifiers`
fn shortcut(keys: Keys) -> Shortcut {
    Shortcut::new(Some(keys.mods), keys.code)
}

fn find(app: &AppHandle, id: &str) -> Result<&'static dyn Action> {
    customization::actions(app)
        .into_iter()
        .find(|a| a.id() == id)
        .ok_or_else(|| Error::UnknownAction(id.into()))
}

fn execute(app: &AppHandle, action: &'static dyn Action) {
    let ctx = AppContext(app.clone());
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(e) = action.run(&ctx) {
            log::error!("{}: {e}", action.id());
            // chi ha premuto i tasti non vede il log
            if let Err(e) = ctx.notify(action.label(), &e.to_string()) {
                log::error!("notifica: {e}");
            }
        }
    });
}

/// Chi gestisce le scorciatoie in questa sessione
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Backend {
    /// Plugin `global-shortcut`; i tasti si cambiano dall'app
    X11,
    /// Portale `GlobalShortcuts`; i tasti si scelgono nell'app e il desktop chiede conferma
    Portal,
    /// Nessun metodo disponibile
    None,
}

pub(crate) fn backend(app: &AppHandle) -> Backend {
    match customization::system(app).session {
        Session::X11 => Backend::X11,
        Session::Wayland => Backend::Portal,
        Session::Unknown => Backend::None,
    }
}

/// Registra le scorciatoie all'avvio dell'app
pub(crate) fn register(app: &AppHandle) {
    match backend(app) {
        Backend::X11 => x11::register(app),
        Backend::Portal => portal::start(app),
        Backend::None => log::warn!("{}", Error::Unavailable),
    }
    let _ = app.emit(CHANGED_EVENT, ());
}

/// Scorciatoie di nuovo allineate alle personalizzazioni attive
pub(crate) async fn refresh(app: &AppHandle) {
    match backend(app) {
        Backend::X11 => x11::refresh(app),
        Backend::Portal => portal::refresh(app).await,
        Backend::None => {}
    }
    let _ = app.emit(CHANGED_EVENT, ());
}

/// Annulla alla chiusura dell'app ciò che `register` ha lasciato sul sistema
pub(crate) fn unregister(app: &AppHandle) {
    if backend(app) == Backend::Portal {
        desktop_entry::remove(app);
    }
}

/// Combinazione attuale di ogni azione, nel formato del backend
pub(crate) fn triggers(app: &AppHandle) -> HashMap<&'static str, String> {
    match backend(app) {
        Backend::X11 => x11::triggers(app),
        Backend::Portal => portal::triggers(app),
        Backend::None => HashMap::new(),
    }
}
