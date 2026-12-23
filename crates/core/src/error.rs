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
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
