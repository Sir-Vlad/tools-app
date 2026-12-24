use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tools_core::{Customization, Installer, Progress};

use crate::customization::{self, AppContext};
use crate::error::{Error, Result};
use crate::shortcut::{self, Backend};

#[derive(Serialize)]
pub(crate) struct ShortcutInfo {
    /// id dell'azione
    name: &'static str,
    /// id della personalizzazione a cui appartiene
    customization: &'static str,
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
        actions: customization::owned_actions(&app)
            .into_iter()
            .map(|(customization, a)| ShortcutInfo {
                name: a.id(),
                customization,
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
    /// Ha le sue scorciatoie e ciò che ha avviato
    active: bool,
    /// Perché non si è attivata, se ci ha provato
    error: Option<String>,
    /// Possibili conflitti con ciò che c'è fuori dall'app: solo segnalati
    conflicts: Vec<String>,
    /// Assente se non c'è niente da installare
    install: Option<InstallInfo>,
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
    let ctx = AppContext(app.clone());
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
                active: customization::is_active(&app, e.customization.id()),
                error: customization::start_error(&app, e.customization.id()),
                conflicts: e
                    .customization
                    .installer()
                    .map_or_else(Vec::new, |i| i.conflicts(&ctx))
                    .into_iter()
                    .chain(customization::start_conflict(&app, e.customization.id()))
                    .collect(),
                install: e.customization.installer().map(|i| InstallInfo {
                    installed: i.is_installed(&ctx),
                }),
            })
            .collect(),
    }
}

#[derive(Serialize)]
pub(crate) struct InstallInfo {
    /// la copia dell'app è installata
    installed: bool,
}

/// Evento per il frontend: avanzamento di un download
const INSTALL_PROGRESS_EVENT: &str = "install-progress";

/// Ogni quanto si manda l'avanzamento: la barra del frontend si anima per
/// lo stesso tempo, così un tratto si collega al successivo
const PROGRESS_INTERVAL: std::time::Duration = std::time::Duration::from_millis(100);

#[derive(Clone, Serialize)]
struct InstallProgress {
    id: &'static str,
    done: u64,
    total: Option<u64>,
}

/// Manda al frontend l'avanzamento di `id`: un evento ogni `PROGRESS_INTERVAL`,
/// più l'ultimo, non uno per blocco letto
pub(crate) fn progress_emitter(app: AppHandle, id: &'static str) -> impl FnMut(Progress) {
    let mut last: Option<std::time::Instant> = None;
    move |p| {
        let finished = p.total == Some(p.done);
        if finished || last.is_none_or(|t| t.elapsed() >= PROGRESS_INTERVAL) {
            last = Some(std::time::Instant::now());
            let _ = app.emit(
                INSTALL_PROGRESS_EVENT,
                InstallProgress {
                    id,
                    done: p.done,
                    total: p.total,
                },
            );
        }
    }
}

/// Esegue un'operazione dell'installatore fuori dal thread dei comandi, con la
/// personalizzazione disattivata, poi la riattiva se è pronta e riallinea le
/// scorciatoie
async fn install_step<F>(app: AppHandle, id: &str, step: F) -> Result<()>
where
    F: FnOnce(&'static dyn Customization, &dyn Installer, &AppContext) -> tools_core::Result<()>
        + Send
        + 'static,
{
    let (c, installer) = customization::installable(&app, id)?;
    let _installing = customization::begin_install(&app)?;
    let worker = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        customization::deactivate(&worker, c.id());
        let ctx = AppContext(worker.clone());
        let result = step(c, installer, &ctx);
        customization::sync(&worker, c);
        result
    })
    .await?;
    shortcut::refresh(&app).await;
    Ok(result?)
}

/// Scarica e installa il programma nella cartella dei dati dell'app.
/// L'avanzamento arriva con l'evento `install-progress`.
#[tauri::command]
pub(crate) async fn install_customization(app: AppHandle, id: String) -> Result<()> {
    let emitter = app.clone();
    install_step(app, &id, move |c, installer, ctx| {
        installer.install(ctx, &mut progress_emitter(emitter, c.id()))
    })
    .await
}

/// Rimuove ciò che l'app ha installato nella sua cartella dei dati
#[tauri::command]
pub(crate) async fn uninstall_customization(app: AppHandle, id: String) -> Result<()> {
    install_step(app, &id, |_, installer, ctx| installer.uninstall(ctx)).await
}
