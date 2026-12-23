use crate::error::Result;
use crate::keys::Keys;
use crate::requirements::Requirements;

/// Ciò che l'app mette a disposizione delle personalizzazioni, al posto dei
/// suoi tipi interni (per esempio `tauri::AppHandle`)
pub trait Context: Send + Sync {
    /// Mostra una notifica del desktop
    ///
    /// # Errors
    /// Se il servizio delle notifiche non risponde
    fn notify(&self, title: &str, body: &str) -> Result<()>;
}

/// Azione con scorciatoia da tastiera
pub trait Action: Sync {
    /// Identificatore stabile e unico tra tutte le personalizzazioni: chiave in
    /// `shortcuts.json` e id nel portale
    fn id(&self) -> &'static str;
    /// Nome da mostrare
    fn label(&self) -> &'static str;
    /// Tasti predefiniti, per esempio
    /// `Keys::new(Modifiers::CONTROL | Modifiers::ALT, Code::KeyH)`
    fn default_keys(&self) -> Keys;
    /// Cosa fa l'azione quando si premono i tasti
    ///
    /// # Errors
    /// Se l'azione non riesce; l'app lo registra nel log
    fn run(&self, ctx: &dyn Context) -> Result<()>;
}

/// Una personalizzazione del desktop
pub trait Customization: Sync {
    /// Identificatore stabile, per esempio `windows-snap`
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;

    /// Cosa serve al sistema; il predefinito è "qualsiasi"
    fn requires(&self) -> Requirements {
        Requirements::ANY
    }

    /// Azioni con scorciatoia
    fn actions(&self) -> &'static [&'static dyn Action] {
        &[]
    }
}
