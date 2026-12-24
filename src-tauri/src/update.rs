//! Aggiornamenti dell'app con `tauri-plugin-updater`: all'avvio si controlla
//! l'ultima release su GitHub e si avvisa; si installa solo se l'utente lo chiede.

use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};
use tools_core::{Context, Progress};

use crate::customization::{self, AppContext};
use crate::error::{Error, Result};
use crate::{command, lock};

/// Evento per il frontend: c'è una versione nuova
const AVAILABLE_EVENT: &str = "update-available";
/// Id dell'aggiornamento negli eventi di avanzamento
const PROGRESS_ID: &str = "update";

/// All'accesso la rete può non essere ancora pronta: si riprova
const ATTEMPTS: u32 = 5;
const RETRY: Duration = Duration::from_secs(60);
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
/// Per tutto il download: una rete che si blocca deve dare un errore
const DOWNLOAD_TIMEOUT: Duration = Duration::from_mins(30);

/// Stato dell'app: la versione nuova trovata all'avvio
#[derive(Default)]
struct Available(Mutex<Option<Update>>);

/// In background: se c'è una versione più recente la segnala con una notifica
pub(crate) fn check(app: &AppHandle) {
    app.manage(Available::default());
    // fuori da un pacchetto (sviluppo, test) non c'è niente da aggiornare: il
    // plugin sostituirebbe l'eseguibile appena compilato
    if tauri::utils::platform::bundle_type().is_none() {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        for attempt in 1..=ATTEMPTS {
            match find(&app).await {
                Ok(update) => {
                    if let Some(update) = update {
                        announce(&app, update);
                    }
                    return;
                }
                Err(e) => log::warn!("controllo degli aggiornamenti: {e}"),
            }
            if attempt < ATTEMPTS {
                tokio::time::sleep(RETRY).await;
            }
        }
    });
}

async fn find(app: &AppHandle) -> Result<Option<Update>> {
    let updater = app.updater_builder().timeout(CHECK_TIMEOUT).build()?;
    Ok(updater.check().await?)
}

fn announce(app: &AppHandle, update: Update) {
    let body = format!(
        "È disponibile la versione {}: apri Tools per aggiornare",
        update.version
    );
    *lock(&app.state::<Available>().0) = Some(update);
    let _ = app.emit(AVAILABLE_EVENT, ());
    if let Err(e) = AppContext(app.clone()).notify("Nuova versione di Tools", &body) {
        log::error!("notifica: {e}");
    }
}

/// La versione nuova, se il controllo all'avvio ne ha trovata una
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "i comandi Tauri ricevono gli argomenti per valore"
)]
pub(crate) fn available_update(app: AppHandle) -> Option<String> {
    lock(&app.state::<Available>().0)
        .as_ref()
        .map(|u| u.version.clone())
}

/// Scarica la versione nuova, ne verifica la firma, la installa e riavvia l'app.
/// L'avanzamento arriva con l'evento `install-progress`.
#[tauri::command]
pub(crate) async fn install_update(app: AppHandle) -> Result<()> {
    // il riavvio interromperebbe un'installazione in corso
    let _installing = customization::begin_install(&app)?;
    let mut update = lock(&app.state::<Available>().0)
        .clone()
        .ok_or(Error::NoUpdate)?;
    update.timeout = Some(DOWNLOAD_TIMEOUT);

    let mut progress = command::progress_emitter(app.clone(), PROGRESS_ID);
    let mut done = 0;
    update
        .download_and_install(
            |chunk, total| {
                done += chunk as u64;
                progress(Progress { done, total });
            },
            || {},
        )
        .await?;
    // passa da `RunEvent::Exit`, che ferma ciò che l'app ha avviato
    app.request_restart();
    Ok(())
}
