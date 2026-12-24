//! Ricerca globale con Vicinae: una scorciatoia apre e chiude la sua finestra.
//!
//! Non modifica il sistema: la scorciatoia vive con l'app e chiede la
//! finestra al server di Vicinae con il suo comando `vicinae toggle`.

use std::process::{Command, Stdio};

use tools_core::{
    Action, Code, Context, Customization, Error, Keys, Modifiers, Requirements, Result,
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

    fn requires(&self) -> Requirements {
        Requirements {
            programs: &[PROGRAM],
            ..Requirements::ANY
        }
    }

    fn actions(&self) -> &'static [&'static dyn Action] {
        &[&Toggle]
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

    fn run(&self, _ctx: &dyn Context) -> Result<()> {
        let program = tools_platform::find_program(PROGRAM).ok_or(Error::Program {
            program: PROGRAM,
            reason: "non installato".into(),
        })?;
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
