use crate::customization::Context;
use crate::error::Result;

/// Avanzamento di un download, in byte
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub done: u64,
    /// `None` se il server non dice la dimensione
    pub total: Option<u64>,
}

/// Installazione del programma di una personalizzazione nella cartella dei
/// dati dell'app, senza toccare il sistema
pub trait Installer: Sync {
    /// Se la copia dell'app è installata. L'app usa solo questa: altre
    /// installazioni nel sistema non contano.
    fn is_installed(&self, ctx: &dyn Context) -> bool;

    /// Altre installazioni dello stesso programma che potrebbero entrare in
    /// conflitto: l'app le segnala soltanto, senza usarle né toccarle
    fn conflicts(&self, _ctx: &dyn Context) -> Vec<String> {
        Vec::new()
    }

    /// Installa nella cartella dei dati dell'app
    ///
    /// # Errors
    /// Se il download, la verifica o la scrittura non riescono
    fn install(&self, ctx: &dyn Context, progress: &mut dyn FnMut(Progress)) -> Result<()>;

    /// Rimuove ciò che `install` ha messo nella cartella dei dati dell'app
    ///
    /// # Errors
    /// Se i file non si possono cancellare
    fn uninstall(&self, ctx: &dyn Context) -> Result<()>;
}
