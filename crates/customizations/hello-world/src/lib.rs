//! Personalizzazione di prova: non tocca il sistema, verifica che scorciatoie
//! e notifiche funzionino.

use tools_core::{Action, Code, Context, Customization, Keys, Modifiers, Result};

pub struct HelloWorld;

impl Customization for HelloWorld {
    fn id(&self) -> &'static str {
        "hello-world"
    }

    fn name(&self) -> &'static str {
        "Prova"
    }

    fn description(&self) -> &'static str {
        "Una scorciatoia che mostra una notifica, per verificare che tutto funzioni"
    }

    fn actions(&self) -> &'static [&'static dyn Action] {
        &[&Greet]
    }
}

/// Mostra la notifica "Hello world"
struct Greet;

impl Action for Greet {
    // id invariato: tasti già scelti in shortcuts.json e nel desktop restano validi
    fn id(&self) -> &'static str {
        "hello-world"
    }

    fn label(&self) -> &'static str {
        "Hello world"
    }

    fn default_keys(&self) -> Keys {
        Keys::new(Modifiers::CONTROL | Modifiers::ALT, Code::KeyH)
    }

    fn run(&self, ctx: &dyn Context) -> Result<()> {
        ctx.notify("Tools", "Hello world")
    }
}
