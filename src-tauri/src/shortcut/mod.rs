//! Scorciatoie globali, attive solo mentre l'app è in esecuzione.
//! Il metodo dipende dalla sessione: plugin global-shortcut su X11,
//! portale GlobalShortcuts su Wayland.

#[cfg(target_os = "linux")]
mod desktop_entry;
#[cfg(target_os = "linux")]
pub mod portal;
pub mod x11;

use std::collections::HashMap;

use serde::Serialize;
use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Runtime};
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};

use crate::session::{self, Session};

/// Evento per il frontend: le combinazioni sono cambiate
pub const CHANGED_EVENT: &str = "shortcuts-changed";

pub fn build_shortcut<R: Runtime>() -> TauriPlugin<R> {
    tauri_plugin_global_shortcut::Builder::<R>::new().build()
}

#[derive(Debug)]
pub struct Keys {
    pub mods: Modifiers,
    pub code: Code,
}

impl Keys {
    pub const fn ctrl_alt(code: Code) -> Self {
        Self {
            mods: Modifiers::CONTROL.union(Modifiers::ALT),
            code,
        }
    }

    pub const fn super_shift(code: Code) -> Self {
        Self {
            mods: Modifiers::SUPER.union(Modifiers::SHIFT),
            code,
        }
    }

    pub fn shortcut(&self) -> Shortcut {
        Shortcut::new(Some(self.mods), self.code)
    }
}

#[derive(Debug)]
pub struct Action {
    /// Identificatore stabile: chiave in shortcuts.json e id nel portale
    pub name: &'static str,
    pub keys: Keys,
    pub run: fn(&AppHandle) -> Result<(), String>,
}

pub const ACTIONS: &[Action] = &[
    // Azione di prova per verificare le scorciatoie: da togliere
    Action {
        name: "hello-world",
        keys: Keys::ctrl_alt(Code::KeyH),
        run: hello_world,
    },
];

fn hello_world(app: &AppHandle) -> Result<(), String> {
    use tauri_plugin_notification::NotificationExt;

    app.notification()
        .builder()
        .title("Tools")
        .body("Hello world")
        .show()
        .map_err(|e| e.to_string())
}

fn find(name: &str) -> Result<&'static Action, String> {
    ACTIONS
        .iter()
        .find(|a| a.name == name)
        .ok_or_else(|| "Azione sconosciuta".into())
}

fn execute(app: &AppHandle, action: &'static Action) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(e) = (action.run)(&app) {
            eprintln!("{}: {e}", action.name);
        }
    });
}

/// Chi gestisce le scorciatoie in questa sessione
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    /// Plugin global-shortcut; i tasti si cambiano dall'app
    X11,
    /// Portale GlobalShortcuts; i tasti si cambiano dalla finestra del desktop
    Portal,
    /// Nessun metodo disponibile
    None,
}

pub fn backend() -> Backend {
    match session::detect() {
        Session::X11 => Backend::X11,
        #[cfg(target_os = "linux")]
        Session::Wayland => Backend::Portal,
        _ => Backend::None,
    }
}

/// Registra le scorciatoie all'avvio dell'app
pub fn register(app: &AppHandle) {
    match backend() {
        Backend::X11 => x11::register(app),
        #[cfg(target_os = "linux")]
        Backend::Portal => portal::start(app),
        _ => eprintln!("scorciatoie globali non disponibili in questa sessione"),
    }
}

/// Annulla alla chiusura dell'app ciò che `register` ha lasciato sul sistema
pub fn unregister(app: &AppHandle) {
    #[cfg(target_os = "linux")]
    if backend() == Backend::Portal {
        desktop_entry::remove(app);
    }
    #[cfg(not(target_os = "linux"))]
    let _ = app;
}

/// Combinazione attuale di ogni azione, nel formato del backend
pub fn triggers(app: &AppHandle) -> HashMap<&'static str, String> {
    match backend() {
        Backend::X11 => x11::triggers(app),
        #[cfg(target_os = "linux")]
        Backend::Portal => portal::triggers(app),
        _ => HashMap::new(),
    }
}
