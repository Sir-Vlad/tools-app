use serde::Serialize;
use tauri::AppHandle;

use crate::customization;
use crate::error::{Error, Result};
use crate::shortcut::{self, Backend};

#[derive(Serialize)]
pub(crate) struct ShortcutInfo {
    /// id dell'azione
    name: &'static str,
    label: &'static str,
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
        backend: shortcut::backend(&app),
        actions: customization::actions(&app)
            .map(|a| ShortcutInfo {
                name: a.id(),
                label: a.label(),
                trigger: triggers.remove(a.id()).unwrap_or_default(),
            })
            .collect(),
    }
}

/// Imposta la combinazione scelta nell'app. Con il portale il desktop chiede
/// conferma, e il comando ritorna quando l'utente ha risposto.
#[tauri::command]
pub(crate) async fn set_shortcut(app: AppHandle, name: String, keys: String) -> Result<()> {
    match shortcut::backend(&app) {
        Backend::X11 => shortcut::x11::set(&app, &name, &keys),
        Backend::Portal => shortcut::portal::set(&app, &name, &keys).await,
        Backend::None => Err(Error::Unavailable),
    }
}

#[derive(Serialize)]
pub(crate) struct SystemInfo {
    distro: String,
    desktop: String,
    session: &'static str,
}

#[derive(Serialize)]
pub(crate) struct CustomizationInfo {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    /// Perché non è adatta a questo sistema; assente se lo è
    unavailable: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct CustomizationList {
    system: SystemInfo,
    customizations: Vec<CustomizationInfo>,
}

/// Personalizzazioni compilate nell'eseguibile, con il sistema rilevato
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "i comandi Tauri ricevono gli argomenti per valore"
)]
pub(crate) fn list_customizations(app: AppHandle) -> CustomizationList {
    let system = customization::system(&app);
    let desktop = system
        .desktops
        .iter()
        .map(tools_core::Desktop::label)
        .collect::<Vec<_>>()
        .join(", ");
    CustomizationList {
        system: SystemInfo {
            distro: system.distro.name.clone(),
            desktop,
            session: system.session.label(),
        },
        customizations: customization::entries(&app)
            .iter()
            .map(|e| CustomizationInfo {
                id: e.customization.id(),
                name: e.customization.name(),
                description: e.customization.description(),
                unavailable: e.missing.clone(),
            })
            .collect(),
    }
}
