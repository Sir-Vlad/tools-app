//! Registro delle personalizzazioni compilate (una feature di Cargo per
//! ciascuna) e controllo dei loro requisiti sul sistema attuale.

use tauri::{AppHandle, Manager};
use tools_core::{Action, Context, Customization, System};

/// Una personalizzazione compilata nell'eseguibile
pub(crate) struct Entry {
    pub customization: &'static dyn Customization,
    /// Perché il sistema non va bene; `None` se va bene
    pub missing: Option<String>,
}

/// Stato dell'app: il sistema rilevato all'avvio e le personalizzazioni
/// compilate, con l'esito del controllo dei requisiti
pub(crate) struct Registry {
    system: System,
    entries: Vec<Entry>,
}

impl Registry {
    /// Rileva il sistema e controlla ogni personalizzazione compilata
    pub(crate) fn detect() -> Self {
        let system = tools_platform::detect();
        let entries = compiled()
            .into_iter()
            .map(|customization| Entry {
                missing: customization
                    .requires()
                    .missing(&system, |p| tools_platform::find_program(p).is_some()),
                customization,
            })
            .collect();
        Self { system, entries }
    }
}

/// Le personalizzazioni incluse dalle feature
fn compiled() -> Vec<&'static dyn Customization> {
    vec![
        #[cfg(feature = "vicinae-launcher")]
        &tools_vicinae_launcher::VicinaeLauncher,
    ]
}

/// Il registro, messo nello stato dell'app in `setup` prima di tutto il resto
fn registry(app: &AppHandle) -> &Registry {
    app.state::<Registry>().inner()
}

/// Sistema rilevato all'avvio
pub(crate) fn system(app: &AppHandle) -> &System {
    &registry(app).system
}

pub(crate) fn entries(app: &AppHandle) -> &[Entry] {
    &registry(app).entries
}

/// Azioni delle personalizzazioni adatte al sistema
pub(crate) fn actions(app: &AppHandle) -> impl Iterator<Item = &'static dyn Action> + '_ {
    entries(app)
        .iter()
        .filter(|e| e.missing.is_none())
        .flat_map(|e| e.customization.actions().iter().copied())
}

/// `Context` delle personalizzazioni, sopra l'`AppHandle` di Tauri
pub(crate) struct AppContext(pub AppHandle);

impl Context for AppContext {
    fn notify(&self, title: &str, body: &str) -> tools_core::Result<()> {
        use tauri_plugin_notification::NotificationExt;

        self.0
            .notification()
            .builder()
            .title(title)
            .body(body)
            .show()
            .map_err(|e| tools_core::Error::Host(e.to_string()))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::HashSet;

    use super::*;

    pub(crate) fn compiled_actions() -> Vec<&'static dyn Action> {
        compiled()
            .into_iter()
            .flat_map(|c| c.actions().iter().copied())
            .collect()
    }

    #[test]
    fn customization_ids_are_unique() {
        let ids: Vec<_> = compiled().iter().map(|c| c.id()).collect();
        assert_eq!(
            ids.len(),
            ids.iter().collect::<HashSet<_>>().len(),
            "{ids:?}"
        );
    }

    #[test]
    fn action_ids_are_unique() {
        let ids: Vec<_> = compiled_actions().iter().map(|a| a.id()).collect();
        assert_eq!(
            ids.len(),
            ids.iter().collect::<HashSet<_>>().len(),
            "{ids:?}"
        );
    }
}
