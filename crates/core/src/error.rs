#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Errore dell'app che ospita le personalizzazioni (notifiche, percorsi…)
    #[error("{0}")]
    Host(String),
    /// Un programma esterno non c'è o non è riuscito
    #[error("{program}: {reason}")]
    Program {
        program: &'static str,
        reason: String,
    },
    /// Download non riuscito
    #[error("download di {url}: {reason}")]
    Download { url: String, reason: String },
    /// Il file scaricato non è quello atteso
    #[error("il file scaricato da {url} non corrisponde: SHA-256 {actual}")]
    Checksum { url: String, actual: String },
    /// Qualcosa fuori dall'app potrebbe entrare in conflitto. Non blocca:
    /// l'app lo segnala, non lo tocca e va avanti
    #[error("{0}")]
    Conflict(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
