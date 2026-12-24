//! Errori dell'app. Verso il frontend viaggiano come testo del messaggio.

use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Azione sconosciuta: {0}")]
    UnknownAction(String),
    #[error("Personalizzazione sconosciuta: {0}")]
    UnknownCustomization(String),
    #[error("{0} non ha niente da installare")]
    NotInstallable(&'static str),
    #[error("{name} non è adatta a questo sistema: {reason}")]
    Unsuitable { name: &'static str, reason: String },
    #[error("Un'altra operazione è già in corso")]
    Busy,
    #[error("Nessun aggiornamento disponibile")]
    NoUpdate,
    #[error("Combinazione non valida")]
    InvalidShortcut,
    #[error("Combinazione già usata")]
    ShortcutInUse,
    #[error("Scorciatoie globali non disponibili in questa sessione")]
    Unavailable,
    #[error("Tasto non supportato dal portale")]
    UnsupportedKey,
    #[error("Il portale delle scorciatoie non è ancora pronto")]
    PortalNotReady,
    #[error("Scorciatoia non confermata: l'azione è rimasta senza tasto")]
    NotConfirmed,
    #[error("{0} esiste già e non è dell'app: lo lascio com'è")]
    ForeignFile(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Tauri(#[from] tauri::Error),
    #[error(transparent)]
    GlobalShortcut(#[from] tauri_plugin_global_shortcut::Error),
    #[error(transparent)]
    Customization(#[from] tools_core::Error),
    #[error(transparent)]
    Update(#[from] tauri_plugin_updater::Error),
    #[error(transparent)]
    Portal(#[from] ashpd::Error),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// I comandi Tauri restituiscono l'errore al frontend: basta il messaggio
impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
