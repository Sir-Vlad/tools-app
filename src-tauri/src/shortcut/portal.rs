//! Scorciatoie su Wayland con il portale `GlobalShortcuts` di xdg-desktop-portal.
//!
//! Le scorciatoie appartengono alla sessione del portale: esistono finché
//! l'app è in esecuzione e spariscono quando la sua connessione D-Bus si chiude.
//! Il portale non permette di impostare i tasti: l'app li *propone* e il
//! desktop chiede conferma all'utente, ma solo per scorciatoie nuove. Per
//! cambiare il tasto di un'azione la si scollega e la si ricollega con il
//! tasto scelto nell'app (vedi `set`).
//!
//! Se la sessione si chiude (per esempio perché il servizio del portale si è
//! riavviato) l'app la riapre da sola.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ashpd::desktop::global_shortcuts::{
    BindShortcutsOptions, GlobalShortcuts, NewShortcut, Shortcut,
};
use ashpd::desktop::{CreateSessionOptions, Session};
use ashpd::{AppID, register_host_app, zbus};
use futures_util::StreamExt;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut as HotKey};

use crate::customization;
use crate::error::{Error, Result};
use crate::lock;
use crate::shortcut::{CHANGED_EVENT, desktop_entry, execute, find, shortcut};

/// Attesa tra un tentativo e l'altro di riaprire la sessione
const RETRY_MIN: Duration = Duration::from_secs(1);
const RETRY_MAX: Duration = Duration::from_secs(60);

/// Sessione aperta con il portale
struct Portal {
    proxy: GlobalShortcuts,
    session: Session<GlobalShortcuts>,
    /// id dell'azione -> combinazione descritta dal desktop
    triggers: Mutex<HashMap<String, String>>,
    /// un solo cambio di tasti alla volta: è fatto di due collegamenti
    changing: tokio::sync::Mutex<()>,
}

/// Stato dell'app: la sessione attuale, assente finché non è pronta
/// o mentre si riapre
#[derive(Default)]
struct Current(Mutex<Option<Arc<Portal>>>);

fn current(app: &AppHandle) -> Option<Arc<Portal>> {
    app.try_state::<Current>().and_then(|c| lock(&c.0).clone())
}

fn set_current(app: &AppHandle, portal: Option<Arc<Portal>>) {
    if let Some(c) = app.try_state::<Current>() {
        *lock(&c.0) = portal;
    }
    let _ = app.emit(CHANGED_EVENT, ());
}

impl Portal {
    fn update(&self, shortcuts: &[Shortcut]) {
        *lock(&self.triggers) = shortcuts
            .iter()
            .map(|s| (s.id().into(), s.trigger_description().into()))
            .collect();
    }

    /// Collega esattamente queste scorciatoie: il portale toglie quelle
    /// omesse e chiede conferma per quelle nuove
    async fn bind(&self, shortcuts: &[NewShortcut]) -> Result<()> {
        let bound = self
            .proxy
            .bind_shortcuts(
                &self.session,
                shortcuts,
                None,
                BindShortcutsOptions::default(),
            )
            .await?
            .response()?;
        self.update(bound.shortcuts());
        Ok(())
    }
}

/// Scorciatoie da chiedere al portale: tutte le azioni con il tasto predefinito,
/// tranne `skip`; `choice` sostituisce il tasto proposto per un'azione
fn requested(
    app: &AppHandle,
    skip: Option<&str>,
    choice: Option<(&str, &str)>,
) -> Vec<NewShortcut> {
    customization::actions(app)
        .into_iter()
        .filter(|a| Some(a.id()) != skip)
        .map(|a| {
            let trigger = match choice {
                Some((id, trigger)) if id == a.id() => Some(trigger.to_string()),
                _ => xdg_trigger(&shortcut(a.default_keys())),
            };
            NewShortcut::new(a.id(), a.label()).preferred_trigger(trigger.as_deref())
        })
        .collect()
}

/// Il portale non trova ancora il file desktop dell'app.
/// Arriva come `org.freedesktop.portal.Error.Failed`, un errore generico:
/// solo il testo distingue questo caso.
fn is_app_info_missing(e: &ashpd::Error) -> bool {
    matches!(
        e,
        ashpd::Error::Zbus(zbus::Error::MethodError(name, Some(detail), _))
            if name.as_str() == "org.freedesktop.portal.Error.Failed"
                && detail.contains("App info not found")
    )
}

/// Il portale legge le applicazioni da una cache che si aggiorna in modo
/// asincrono: subito dopo aver scritto il file desktop può non vederlo ancora
/// (succede al primo avvio dopo il login). Si riprova per qualche secondo.
async fn register(id: &AppID) -> Result<()> {
    const ATTEMPTS: u32 = 10;
    let mut attempt = 1;
    loop {
        match register_host_app(id.clone()).await {
            Err(e) if attempt < ATTEMPTS && is_app_info_missing(&e) => {
                tokio::time::sleep(Duration::from_millis(300 * u64::from(attempt))).await;
                attempt += 1;
            }
            result => return result.map_err(Error::from),
        }
    }
}

/// Apre la sessione in background e la riapre se si chiude
pub(crate) fn start(app: &AppHandle) {
    app.manage(Current::default());
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = supervise(&app).await {
            log::error!("portale GlobalShortcuts: {e}");
        }
    });
}

async fn supervise(app: &AppHandle) -> Result<()> {
    // senza registrazione il portale attribuirebbe le scorciatoie a chi ha
    // lanciato l'app (per esempio il terminale): meglio non partire
    let identifier = &app.config().identifier;
    let id = identifier.parse::<AppID>().inspect_err(|_| {
        log::error!(
            "identifier \"{identifier}\" non valido come id applicazione: \
             lettere, cifre e _ in ogni segmento, il - solo nell'ultimo"
        );
    })?;
    // fuori da Flatpak il portale non sa chi è l'app: va dichiarato l'id,
    // e il portale lo accetta solo se esiste il file <id>.desktop.
    // Si scrive solo dopo aver controllato l'id, per non lasciare file inutili.
    if let Err(e) = desktop_entry::install(app) {
        log::warn!("file desktop per il portale: {e}");
    }
    register(&id).await?;

    let mut delay = RETRY_MIN;
    loop {
        match run(app).await {
            // la sessione era aperta: si riparte subito dal ritardo minimo
            Ok(()) => {
                log::warn!("portale GlobalShortcuts: sessione chiusa, la riapro");
                delay = RETRY_MIN;
            }
            Err(e) => log::error!("portale GlobalShortcuts: {e}; nuovo tentativo tra {delay:?}"),
        }
        set_current(app, None);
        tokio::time::sleep(delay).await;
        delay = (delay * 2).min(RETRY_MAX);
        // se il servizio del portale si è riavviato ha perso la registrazione;
        // se no la rifiuta perché c'è già, e va bene così
        if let Err(e) = register(&id).await {
            log::debug!("nuova registrazione dell'app: {e}");
        }
    }
}

/// Una sessione, dall'apertura alla chiusura
async fn run(app: &AppHandle) -> Result<()> {
    let proxy = GlobalShortcuts::new().await?;
    let session = proxy
        .create_session(CreateSessionOptions::default())
        .await?;
    let portal = Arc::new(Portal {
        triggers: Mutex::new(HashMap::new()),
        changing: tokio::sync::Mutex::new(()),
        proxy,
        session,
    });

    let mut activated = portal.proxy.receive_activated().await?;
    let mut changed = portal.proxy.receive_shortcuts_changed().await?;
    let mut closed = portal.session.receive_closed().await?;

    // La sessione è già disponibile mentre il desktop chiede conferma: chi
    // cambia le azioni intanto (`refresh`, `set`) aspetta il suo turno e poi
    // le ricollega aggiornate
    let changing = portal.changing.lock().await;
    set_current(app, Some(Arc::clone(&portal)));
    let first = async {
        let _changing = changing;
        // per le azioni già note il desktop tiene i tasti scelti in precedenza
        let shortcuts = requested(app, None, None);
        if shortcuts.is_empty() {
            return Ok(());
        }
        portal.bind(&shortcuts).await
    };
    tokio::pin!(first);
    let mut bound = false;

    loop {
        tokio::select! {
            result = &mut first, if !bound => {
                bound = true;
                match result {
                    // riaprire la sessione ripeterebbe subito la domanda: i
                    // tasti si possono ancora scegliere nell'app
                    Err(Error::Portal(ashpd::Error::Response(e))) => {
                        log::warn!("portale GlobalShortcuts: scorciatoie non confermate: {e}");
                    }
                    result => result?,
                }
                let _ = app.emit(CHANGED_EVENT, ());
            }
            Some(event) = activated.next() => {
                if let Ok(action) = find(app, event.shortcut_id()) {
                    execute(app, action);
                }
            }
            Some(event) = changed.next() => {
                portal.update(event.shortcuts());
                let _ = app.emit(CHANGED_EVENT, ());
            }
            _ = closed.next() => break,
            else => break,
        }
    }
    Ok(())
}

/// Combinazione attuale di ogni azione; vuota finché la sessione non è pronta
/// o se l'utente non ne ha assegnata una
pub(crate) fn triggers(app: &AppHandle) -> HashMap<&'static str, String> {
    let current = current(app).map_or_else(HashMap::new, |p| lock(&p.triggers).clone());
    customization::actions(app)
        .into_iter()
        .map(|a| (a.id(), current.get(a.id()).cloned().unwrap_or_default()))
        .collect()
}

/// Collega di nuovo le azioni attive, dopo che una personalizzazione si è
/// attivata o disattivata: il desktop chiede conferma per quelle nuove.
/// Se la sessione non è pronta lo farà lei quando si apre.
pub(crate) async fn refresh(app: &AppHandle) {
    let Some(portal) = current(app) else {
        return;
    };
    let _changing = portal.changing.lock().await;
    if let Err(e) = portal.bind(&requested(app, None, None)).await {
        log::error!("portale GlobalShortcuts: {e}");
    }
}

/// Cambia il tasto di un'azione con quello scelto nell'app (formato del plugin,
/// `shift+super+KeyC`). Il desktop mostra la richiesta di conferma; ritorna
/// quando l'utente ha risposto.
pub(crate) async fn set(app: &AppHandle, id: &str, keys: &str) -> Result<()> {
    let action = find(app, id)?;
    let hotkey: HotKey = keys.parse().map_err(|_| Error::InvalidShortcut)?;
    let trigger = xdg_trigger(&hotkey).ok_or(Error::UnsupportedKey)?;

    let portal = current(app).ok_or(Error::PortalNotReady)?;
    let _changing = portal.changing.lock().await;

    // il desktop chiede conferma solo per scorciatoie nuove: prima la si toglie,
    // poi la si ricollega proponendo il tasto scelto
    let result = async {
        portal
            .bind(&requested(app, Some(action.id()), None))
            .await?;
        portal
            .bind(&requested(app, None, Some((action.id(), &trigger))))
            .await
    }
    .await;
    let _ = app.emit(CHANGED_EVENT, ());
    result?;

    let assigned = lock(&portal.triggers)
        .get(action.id())
        .is_some_and(|t| !t.is_empty());
    if assigned {
        Ok(())
    } else {
        Err(Error::NotConfirmed)
    }
}

/// Combinazione nel formato della specifica XDG "shortcuts":
/// modificatori `CTRL`, `ALT`, `SHIFT`, `LOGO` e il nome del keysym xkb.
fn xdg_trigger(keys: &HotKey) -> Option<String> {
    let mut parts: Vec<String> = [
        (Modifiers::CONTROL, "CTRL"),
        (Modifiers::ALT, "ALT"),
        (Modifiers::SHIFT, "SHIFT"),
        (Modifiers::SUPER, "LOGO"),
    ]
    .into_iter()
    .filter(|(m, _)| keys.mods.contains(*m))
    .map(|(_, name)| name.to_string())
    .collect();
    parts.push(keysym(keys.key)?);
    Some(parts.join("+"))
}

fn keysym(code: Code) -> Option<String> {
    let name = code.to_string();
    if let Some(letter) = name.strip_prefix("Key") {
        return Some(letter.to_lowercase());
    }
    if let Some(digit) = name.strip_prefix("Digit") {
        return Some(digit.into());
    }
    if name.len() > 1 && name.starts_with('F') && name[1..].chars().all(|c| c.is_ascii_digit()) {
        return Some(name);
    }
    let sym = match code {
        Code::ArrowUp => "Up",
        Code::ArrowDown => "Down",
        Code::ArrowLeft => "Left",
        Code::ArrowRight => "Right",
        Code::Space => "space",
        Code::Enter => "Return",
        Code::Escape => "Escape",
        Code::Tab => "Tab",
        Code::Backspace => "BackSpace",
        Code::Delete => "Delete",
        Code::Insert => "Insert",
        Code::Home => "Home",
        Code::End => "End",
        Code::PageUp => "Page_Up",
        Code::PageDown => "Page_Down",
        Code::PrintScreen => "Print",
        _ => return None,
    };
    Some(sym.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trigger(keys: &str) -> Option<String> {
        xdg_trigger(&keys.parse().unwrap())
    }

    #[test]
    fn modifiers_in_spec_order_and_lowercase_letter() {
        assert_eq!(trigger("shift+super+KeyC").as_deref(), Some("SHIFT+LOGO+c"));
        assert_eq!(trigger("control+alt+Digit5").as_deref(), Some("CTRL+ALT+5"));
    }

    #[test]
    fn named_keys() {
        assert_eq!(
            trigger("control+alt+ArrowUp").as_deref(),
            Some("CTRL+ALT+Up")
        );
        assert_eq!(trigger("control+alt+F11").as_deref(), Some("CTRL+ALT+F11"));
        assert_eq!(
            trigger("control+alt+PageDown").as_deref(),
            Some("CTRL+ALT+Page_Down")
        );
    }

    /// L'identifier deve valere sia come bundle identifier di Tauri (niente `_`)
    /// sia come id applicazione del portale (il `-` solo nell'ultimo segmento)
    #[test]
    fn identifier_valid_for_bundle_and_portal() {
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
        let identifier = conf["identifier"].as_str().unwrap();
        assert!(
            identifier
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.'),
            "bundle identifier non valido per Tauri: {identifier}"
        );
        assert!(
            identifier.parse::<AppID>().is_ok(),
            "id applicazione non valido per il portale: {identifier}"
        );
    }

    /// Ogni tasto predefinito deve avere un keysym, se no il portale non
    /// riceve nessuna proposta per quell'azione
    #[test]
    fn default_keys_supported_by_portal() {
        for action in crate::customization::tests::compiled_actions() {
            assert!(
                xdg_trigger(&shortcut(action.default_keys())).is_some(),
                "{}: tasto predefinito senza keysym per il portale",
                action.id()
            );
        }
    }

    #[test]
    fn unknown_key_has_no_preference() {
        assert_eq!(trigger("control+alt+NumpadAdd"), None);
    }
}
