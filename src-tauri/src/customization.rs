//! Registro delle personalizzazioni compilate (una feature di Cargo per
//! ciascuna), controllo dei loro requisiti e ciclo di vita: una
//! personalizzazione adatta al sistema e installata è *attiva*, cioè ha le sue
//! scorciatoie e ciò che `start` ha avviato, fino alla chiusura dell'app.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager};
use tools_core::{Action, Context, Customization, Installer, Running, System};

use crate::error::{Error, Result};
use crate::{lock, shortcut};

/// Evento per il frontend: le personalizzazioni si sono attivate all'avvio
const CHANGED_EVENT: &str = "customizations-changed";

/// Una personalizzazione compilata nell'eseguibile
pub(crate) struct Entry {
    pub customization: &'static dyn Customization,
    /// Perché il sistema non va bene; `None` se va bene
    pub missing: Option<String>,
}

/// Stato dell'app: il sistema rilevato all'avvio, le personalizzazioni
/// compilate con l'esito del controllo dei requisiti, e quelle attive
pub(crate) struct Registry {
    system: System,
    entries: Vec<Entry>,
    /// id -> ciò che `start` ha lasciato attivo; lasciarlo lo ferma
    active: Mutex<HashMap<&'static str, Option<Running>>>,
    /// id -> perché l'ultimo `start` non è riuscito
    failed: Mutex<HashMap<&'static str, String>>,
    /// id -> conflitto segnalato da `start`, che non ha impedito l'attivazione
    conflicts: Mutex<HashMap<&'static str, String>>,
    /// Preso mentre si attiva una personalizzazione; `true` quando l'app si
    /// chiude: da lì non se ne attivano altre, che nessuno fermerebbe
    closing: Mutex<bool>,
    /// Occupato durante l'avvio, un'installazione o una rimozione: una alla volta
    installing: tokio::sync::Mutex<()>,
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
        Self {
            system,
            entries,
            active: Mutex::default(),
            failed: Mutex::default(),
            conflicts: Mutex::default(),
            closing: Mutex::default(),
            installing: tokio::sync::Mutex::default(),
        }
    }
}

/// Le personalizzazioni incluse dalle feature
fn compiled() -> Vec<&'static dyn Customization> {
    vec![
        #[cfg(feature = "cinema-mode")]
        &tools_cinema_mode::CinemaMode,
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

pub(crate) fn is_active(app: &AppHandle, id: &str) -> bool {
    lock(&registry(app).active).contains_key(id)
}

/// Perché la personalizzazione non si è attivata, se ci ha provato
pub(crate) fn start_error(app: &AppHandle, id: &str) -> Option<String> {
    lock(&registry(app).failed).get(id).cloned()
}

/// Conflitto segnalato all'attivazione, che non l'ha impedita
pub(crate) fn start_conflict(app: &AppHandle, id: &str) -> Option<String> {
    lock(&registry(app).conflicts).get(id).cloned()
}

/// Azioni delle personalizzazioni attive, con l'id della personalizzazione
pub(crate) fn owned_actions(app: &AppHandle) -> Vec<(&'static str, &'static dyn Action)> {
    entries(app)
        .iter()
        .filter(|e| is_active(app, e.customization.id()))
        .flat_map(|e| {
            let c = e.customization;
            c.actions().iter().map(move |&a| (c.id(), a))
        })
        .collect()
}

/// Azioni delle personalizzazioni attive
pub(crate) fn actions(app: &AppHandle) -> Vec<&'static dyn Action> {
    owned_actions(app).into_iter().map(|(_, a)| a).collect()
}

/// Personalizzazione con un programma da installare, adatta al sistema
pub(crate) fn installable(
    app: &AppHandle,
    id: &str,
) -> Result<(&'static dyn Customization, &'static dyn Installer)> {
    let entry = entries(app)
        .iter()
        .find(|e| e.customization.id() == id)
        .ok_or_else(|| Error::UnknownCustomization(id.into()))?;
    let c = entry.customization;
    if let Some(reason) = &entry.missing {
        return Err(Error::Unsuitable {
            name: c.name(),
            reason: reason.clone(),
        });
    }
    let installer = c.installer().ok_or(Error::NotInstallable(c.name()))?;
    Ok((c, installer))
}

/// Prenota l'unica installazione o rimozione possibile alla volta, finché il
/// risultato resta in vita. Il frontend blocca già i pulsanti, ma perde lo
/// stato se la pagina si ricarica.
pub(crate) fn begin_install(app: &AppHandle) -> Result<tokio::sync::MutexGuard<'_, ()>> {
    registry(app).installing.try_lock().map_err(|_| Error::Busy)
}

/// Adatta al sistema e, se serve un programma, installata
fn ready(ctx: &AppContext, entry: &Entry) -> bool {
    entry.missing.is_none()
        && entry
            .customization
            .installer()
            .is_none_or(|i| i.is_installed(ctx))
}

/// All'avvio, in background per non ritardare la finestra: attiva le
/// personalizzazioni pronte, poi registra le scorciatoie, che sono le loro
pub(crate) fn start_all(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _installing = begin_install(&app);
        activate_ready(&app);
        if *lock(&registry(&app).closing) {
            return;
        }
        shortcut::register(&app);
        let _ = app.emit(CHANGED_EVENT, ());
    });
}

fn activate_ready(app: &AppHandle) {
    let ctx = AppContext(app.clone());
    for entry in entries(app) {
        if ready(&ctx, entry) {
            activate(&ctx, entry.customization);
        }
    }
}

fn activate(ctx: &AppContext, c: &'static dyn Customization) {
    let registry = registry(&ctx.0);
    let closing = lock(&registry.closing);
    if *closing || is_active(&ctx.0, c.id()) {
        return;
    }
    lock(&registry.failed).remove(c.id());
    lock(&registry.conflicts).remove(c.id());
    match c.start(ctx) {
        Ok(running) => {
            lock(&registry.active).insert(c.id(), running);
        }
        // un conflitto si segnala soltanto: la personalizzazione resta attiva
        Err(tools_core::Error::Conflict(conflict)) => {
            log::warn!("{}: {conflict}", c.id());
            lock(&registry.conflicts).insert(c.id(), conflict);
            lock(&registry.active).insert(c.id(), None);
        }
        Err(e) => {
            log::error!("impossibile attivare {}: {e}", c.id());
            lock(&registry.failed).insert(c.id(), e.to_string());
        }
    }
}

/// Ferma ciò che la personalizzazione ha avviato e toglie le sue azioni
pub(crate) fn deactivate(app: &AppHandle, id: &str) {
    lock(&registry(app).failed).remove(id);
    lock(&registry(app).conflicts).remove(id);
    let running = lock(&registry(app).active).remove(id);
    // fermato fuori dal lock: può richiedere qualche secondo
    drop(running);
}

/// Dopo un'installazione o una rimozione: attiva o disattiva secondo lo stato
pub(crate) fn sync(app: &AppHandle, c: &'static dyn Customization) {
    let ctx = AppContext(app.clone());
    let ready = entries(app)
        .iter()
        .find(|e| e.customization.id() == c.id())
        .is_some_and(|e| ready(&ctx, e));
    if ready {
        activate(&ctx, c);
    } else {
        deactivate(app, c.id());
    }
}

/// Alla chiusura dell'app: ferma tutto ciò che le personalizzazioni hanno avviato
pub(crate) fn stop_all(app: &AppHandle) {
    // aspetta un'attivazione in corso, così ferma anche quella
    *lock(&registry(app).closing) = true;
    let active = std::mem::take(&mut *lock(&registry(app).active));
    drop(active);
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

    fn data_dir(&self) -> tools_core::Result<PathBuf> {
        self.0
            .path()
            .app_data_dir()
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
