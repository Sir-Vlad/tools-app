//! Cinema mode: oscura gli schermi tranne quello del mouse, attiva "Non
//! disturbare" e impedisce blocco dello schermo e sospensione.
//!
//! Tutto vale finché è accesa. Finestre nere e inibizioni appartengono a due
//! connessioni (Wayland e D-Bus): il desktop le toglie da solo se l'app muore.
//! Solo le eccezioni per app restano scritte in KDE: un registro dice quali
//! togliere all'avvio successivo (`exceptions`).

mod apps;
mod exceptions;
mod quiet;
mod screens;
mod worker;

use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use serde::Serialize;
use tools_core::{
    Action, Code, Context, Customization, Desktop, Error, Keys, Modifiers, Requirements, Result,
    Running, Session,
};

pub use apps::App;

use worker::{Command, Handle};

pub struct CinemaMode;

/// Uno schermo collegato
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Screen {
    /// Nome del connettore, per esempio `HDMI-A-1`
    pub id: String,
    pub label: String,
    pub dark: bool,
    /// Angolo in alto a sinistra e dimensioni, nello spazio di tutti gli schermi
    pub position: (i32, i32),
    pub size: (i32, i32),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct State {
    pub on: bool,
    pub screens: Vec<Screen>,
}

static WORKER: Mutex<Option<Handle>> = Mutex::new(None);
static STATE: Mutex<State> = Mutex::new(State {
    on: false,
    screens: Vec::new(),
});
static LISTENER: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Chiama `listener` a ogni cambio di stato. Vale solo la prima chiamata.
pub fn on_change(listener: impl Fn() + Send + Sync + 'static) {
    let _ = LISTENER.set(Box::new(listener));
}

#[must_use]
pub fn state() -> State {
    lock(&STATE).clone()
}

fn publish(state: State) {
    let changed = {
        let mut current = lock(&STATE);
        let changed = *current != state;
        *current = state;
        changed
    };
    if changed && let Some(listener) = LISTENER.get() {
        listener();
    }
}

/// Accende (oscurando tutti gli schermi tranne quello del mouse) o spegne
///
/// # Errors
/// Se il desktop non risponde: allora resta spenta
pub fn toggle() -> Result<()> {
    send(Command::Toggle)
}

/// Oscura o illumina subito uno schermo; oscurarne uno accende cinema mode
///
/// # Errors
/// Se lo schermo non c'è più o è l'ultimo illuminato
pub fn set_screen(id: String, dark: bool) -> Result<()> {
    send(Command::SetScreen { id, dark })
}

/// App installate, con quelle che possono notificare durante cinema mode
///
/// # Errors
/// Se la personalizzazione non è attiva o le impostazioni non si leggono
pub fn apps() -> Result<Vec<App>> {
    let path = lock(&WORKER)
        .as_ref()
        .map(|w| w.settings.clone())
        .ok_or_else(inactive)?;
    Ok(apps::list(&exceptions::Settings::load(&path)?.allowed))
}

/// Permette o no a un'app di notificare durante cinema mode
///
/// # Errors
/// Se le impostazioni non si possono scrivere
pub fn set_app(id: String, allowed: bool) -> Result<()> {
    send(Command::SetApp { id, allowed })
}

fn send(command: Command) -> Result<()> {
    let sender = lock(&WORKER)
        .as_ref()
        .map(|w| w.sender.clone())
        .ok_or_else(inactive)?;
    worker::request(&sender, command)
}

fn inactive() -> Error {
    Error::Host("Cinema mode non è attiva".into())
}

impl Customization for CinemaMode {
    fn id(&self) -> &'static str {
        "cinema-mode"
    }

    fn name(&self) -> &'static str {
        "Cinema mode"
    }

    fn description(&self) -> &'static str {
        "Oscura gli altri schermi e silenzia le notifiche mentre guardi un film"
    }

    fn requires(&self) -> Requirements {
        Requirements {
            desktops: &[Desktop::Kde],
            sessions: &[Session::Wayland],
            programs: &["kreadconfig6", "kwriteconfig6"],
            ..Requirements::ANY
        }
    }

    fn actions(&self) -> &'static [&'static dyn Action] {
        &[&Toggle]
    }

    fn start(&self, ctx: &dyn Context) -> Result<Option<Running>> {
        let settings = ctx.data_dir()?.join("cinema-mode.json");
        let running = worker::start(settings)?;
        Ok(Some(Box::new(running)))
    }
}

struct Toggle;

impl Action for Toggle {
    fn id(&self) -> &'static str {
        "cinema-toggle"
    }

    fn label(&self) -> &'static str {
        "Accendi o spegni cinema mode"
    }

    fn default_keys(&self) -> Keys {
        Keys::new(Modifiers::CONTROL.union(Modifiers::ALT), Code::KeyC)
    }

    fn run(&self, _ctx: &dyn Context) -> Result<()> {
        toggle()
    }
}
