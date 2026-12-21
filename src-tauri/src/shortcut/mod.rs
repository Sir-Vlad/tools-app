pub mod config;

use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Runtime};
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};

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
    pub name: &'static str,
    pub keys: Keys,
    pub run: fn(&AppHandle) -> Result<(), String>,
}

pub const ACTIONS: &[Action] = &[];

fn execute(app: &AppHandle, action: &'static Action) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(e) = (action.run)(&app) {
            eprintln!("{}: {e}", action.name);
        }
    });
}

/// Scorciatoie gestite dall'app (X11), con le combinazioni salvate dall'utente
pub fn register(app: &AppHandle) {
    let map = config::load(app);
    for action in ACTIONS {
        let keys = config::keys_for(&map, action);
        if let Err(e) = config::bind(app, action, keys) {
            eprintln!("impossibile registrare {}: {e}", action.name);
        }
    }
}
