//! Ricerca globale con Vicinae: una scorciatoia apre e chiude la sua finestra.
//!
//! Non modifica il sistema. Vicinae si installa nella cartella dei dati
//! dell'app (`install`), il suo server gira solo mentre l'app è aperta
//! (`server`) e la scorciatoia vive con l'app.

mod install;
mod server;

use std::process::{Command, Stdio};

use tools_core::{
    Action, Code, Context, Customization, Error, Installer, Keys, Modifiers, Result, Running,
};

const PROGRAM: &str = "vicinae";

pub struct VicinaeLauncher;

impl Customization for VicinaeLauncher {
    fn id(&self) -> &'static str {
        "vicinae-launcher"
    }

    fn name(&self) -> &'static str {
        "Ricerca con Vicinae"
    }

    fn description(&self) -> &'static str {
        "Una scorciatoia apre e chiude la ricerca globale di Vicinae"
    }

    fn actions(&self) -> &'static [&'static dyn Action] {
        &[&Toggle]
    }

    fn installer(&self) -> Option<&'static dyn Installer> {
        Some(&install::Install)
    }

    fn start(&self, ctx: &dyn Context) -> Result<Option<Running>> {
        server::start(&install::program(ctx).ok_or_else(not_installed)?)
    }
}

fn not_installed() -> Error {
    Error::Program {
        program: PROGRAM,
        reason: "non installato".into(),
    }
}

/// Apre la finestra di Vicinae se è chiusa, la chiude se è aperta
struct Toggle;

impl Action for Toggle {
    fn id(&self) -> &'static str {
        "vicinae-toggle"
    }

    fn label(&self) -> &'static str {
        "Ricerca globale"
    }

    fn default_keys(&self) -> Keys {
        Keys::new(Modifiers::CONTROL, Code::Space)
    }

    fn run(&self, ctx: &dyn Context) -> Result<()> {
        let program = install::program(ctx).ok_or_else(not_installed)?;
        let status = Command::new(program)
            .arg("toggle")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(Error::Program {
                program: PROGRAM,
                reason: format!("toggle non riuscito ({status})"),
            })
        }
    }
}
