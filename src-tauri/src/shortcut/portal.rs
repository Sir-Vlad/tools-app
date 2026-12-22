//! Scorciatoie su Wayland con il portale GlobalShortcuts di xdg-desktop-portal.
//!
//! Le scorciatoie appartengono alla sessione del portale: esistono finché
//! l'app è in esecuzione e spariscono quando la sua connessione D-Bus si chiude.
//! Il portale non permette di impostare i tasti: l'app li *propone* e il
//! desktop chiede conferma all'utente, ma solo per scorciatoie nuove. Per
//! cambiare il tasto di un'azione la si scollega e la si ricollega con il
//! tasto scelto nell'app (vedi `set`).

use std::collections::HashMap;
use std::sync::Mutex;

use ashpd::desktop::Session;
use ashpd::desktop::global_shortcuts::{
    BindShortcutsOptions, GlobalShortcuts, NewShortcut, Shortcut,
};
use ashpd::{AppID, register_host_app};
use futures_util::StreamExt;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut as HotKey};

use crate::shortcut::{ACTIONS, CHANGED_EVENT, Keys, desktop_entry, execute, find};

/// Sessione aperta; registrata come stato dell'app quando è pronta
pub struct Portal {
    proxy: GlobalShortcuts,
    session: Session<GlobalShortcuts>,
    /// id dell'azione -> combinazione descritta dal desktop
    triggers: Mutex<HashMap<String, String>>,
    /// un solo cambio di tasti alla volta: è fatto di due collegamenti
    changing: tokio::sync::Mutex<()>,
}

impl Portal {
    fn update(&self, shortcuts: &[Shortcut]) {
        *self.triggers.lock().unwrap() = shortcuts
            .iter()
            .map(|s| (s.id().into(), s.trigger_description().into()))
            .collect();
    }

    /// Collega esattamente queste scorciatoie: il portale toglie quelle
    /// omesse e chiede conferma per quelle nuove
    async fn bind(&self, shortcuts: &[NewShortcut]) -> Result<(), ashpd::Error> {
        let bound = self
            .proxy
            .bind_shortcuts(&self.session, shortcuts, None, BindShortcutsOptions::default())
            .await?
            .response()?;
        self.update(bound.shortcuts());
        Ok(())
    }
}

/// Scorciatoie da chiedere al portale: tutte le azioni con il tasto predefinito,
/// tranne `skip`; `choice` sostituisce il tasto proposto per un'azione
fn requested(skip: Option<&str>, choice: Option<(&str, &str)>) -> Vec<NewShortcut> {
    ACTIONS
        .iter()
        .filter(|a| Some(a.name) != skip)
        .map(|a| {
            let trigger = match choice {
                Some((name, trigger)) if name == a.name => Some(trigger.to_string()),
                _ => xdg_trigger(&a.keys),
            };
            NewShortcut::new(a.name, a.name).preferred_trigger(trigger.as_deref())
        })
        .collect()
}

/// Il portale legge le applicazioni da una cache che si aggiorna in modo
/// asincrono: subito dopo aver scritto il file desktop può non vederlo ancora
/// (succede al primo avvio dopo il login). Si riprova per qualche secondo.
async fn register(id: AppID) -> Result<(), ashpd::Error> {
    const ATTEMPTS: u32 = 10;
    let mut attempt = 1;
    loop {
        match register_host_app(id.clone()).await {
            Err(e) if attempt < ATTEMPTS && e.to_string().contains("App info not found") => {
                tokio::time::sleep(std::time::Duration::from_millis(300 * u64::from(attempt))).await;
                attempt += 1;
            }
            result => return result,
        }
    }
}

/// Apre la sessione in background: il desktop può chiedere conferma all'utente
pub fn start(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = run(&app).await {
            eprintln!("portale GlobalShortcuts: {e}");
        }
    });
}

async fn run(app: &AppHandle) -> Result<(), ashpd::Error> {
    // senza registrazione il portale attribuirebbe le scorciatoie a chi ha
    // lanciato l'app (per esempio il terminale): meglio non partire
    let identifier = &app.config().identifier;
    let id = identifier.parse::<AppID>().inspect_err(|_| {
        eprintln!(
            "identifier \"{identifier}\" non valido come id applicazione: \
             lettere, cifre e _ in ogni segmento, il - solo nell'ultimo"
        );
    })?;
    // fuori da Flatpak il portale non sa chi è l'app: va dichiarato l'id,
    // e il portale lo accetta solo se esiste il file <id>.desktop.
    // Si scrive solo dopo aver controllato l'id, per non lasciare file inutili.
    if let Err(e) = desktop_entry::install(app) {
        eprintln!("file desktop per il portale: {e}");
    }
    register(id).await?;

    let proxy = GlobalShortcuts::new().await?;
    let session = proxy.create_session(Default::default()).await?;
    let portal = Portal {
        triggers: Mutex::new(HashMap::new()),
        changing: tokio::sync::Mutex::new(()),
        proxy,
        session,
    };

    // per le azioni già note il desktop tiene i tasti scelti in precedenza
    if !ACTIONS.is_empty() {
        portal.bind(&requested(None, None)).await?;
    }

    let mut activated = portal.proxy.receive_activated().await?;
    let mut changed = portal.proxy.receive_shortcuts_changed().await?;

    app.manage(portal);
    let _ = app.emit(CHANGED_EVENT, ());

    loop {
        tokio::select! {
            Some(event) = activated.next() => {
                if let Ok(action) = find(event.shortcut_id()) {
                    execute(app, action);
                }
            }
            Some(event) = changed.next() => {
                app.state::<Portal>().update(event.shortcuts());
                let _ = app.emit(CHANGED_EVENT, ());
            }
            else => break,
        }
    }
    Ok(())
}

/// Combinazione attuale di ogni azione; vuota finché la sessione non è pronta
/// o se l'utente non ne ha assegnata una
pub fn triggers(app: &AppHandle) -> HashMap<&'static str, String> {
    let current = app
        .try_state::<Portal>()
        .map(|p| p.triggers.lock().unwrap().clone())
        .unwrap_or_default();
    ACTIONS
        .iter()
        .map(|a| (a.name, current.get(a.name).cloned().unwrap_or_default()))
        .collect()
}

/// Cambia il tasto di un'azione con quello scelto nell'app (formato del plugin,
/// "shift+super+KeyC"). Il desktop mostra la richiesta di conferma; ritorna
/// quando l'utente ha risposto.
pub async fn set(app: &AppHandle, name: &str, keys: &str) -> Result<(), String> {
    let action = find(name)?;
    let hotkey: HotKey = keys.parse().map_err(|_| "Combinazione non valida")?;
    let trigger = xdg_trigger(&Keys {
        mods: hotkey.mods,
        code: hotkey.key,
    })
    .ok_or("Tasto non supportato dal portale")?;

    let portal = app
        .try_state::<Portal>()
        .ok_or("Il portale delle scorciatoie non è ancora pronto")?;
    let _changing = portal.changing.lock().await;

    // il desktop chiede conferma solo per scorciatoie nuove: prima la si toglie,
    // poi la si ricollega proponendo il tasto scelto
    let result = async {
        portal.bind(&requested(Some(action.name), None)).await?;
        portal.bind(&requested(None, Some((action.name, &trigger)))).await
    }
    .await;
    let _ = app.emit(CHANGED_EVENT, ());
    result.map_err(|e| e.to_string())?;

    let assigned = portal
        .triggers
        .lock()
        .unwrap()
        .get(action.name)
        .is_some_and(|t| !t.is_empty());
    if assigned {
        Ok(())
    } else {
        Err("Scorciatoia non confermata: l'azione è rimasta senza tasto".into())
    }
}

/// Combinazione nel formato della specifica XDG "shortcuts":
/// modificatori CTRL, ALT, SHIFT, LOGO e il nome del keysym xkb.
fn xdg_trigger(keys: &Keys) -> Option<String> {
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
    parts.push(keysym(keys.code)?);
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

    #[test]
    fn modifiers_in_spec_order_and_lowercase_letter() {
        assert_eq!(
            xdg_trigger(&Keys::super_shift(Code::KeyC)).as_deref(),
            Some("SHIFT+LOGO+c")
        );
        assert_eq!(
            xdg_trigger(&Keys::ctrl_alt(Code::Digit5)).as_deref(),
            Some("CTRL+ALT+5")
        );
    }

    #[test]
    fn named_keys() {
        assert_eq!(
            xdg_trigger(&Keys::ctrl_alt(Code::ArrowUp)).as_deref(),
            Some("CTRL+ALT+Up")
        );
        assert_eq!(
            xdg_trigger(&Keys::ctrl_alt(Code::F11)).as_deref(),
            Some("CTRL+ALT+F11")
        );
        assert_eq!(
            xdg_trigger(&Keys::ctrl_alt(Code::PageDown)).as_deref(),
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

    #[test]
    fn unknown_key_has_no_preference() {
        assert_eq!(xdg_trigger(&Keys::ctrl_alt(Code::NumpadAdd)), None);
    }
}
