//! Combinazioni di tasti, con i tipi di `keyboard-types` usati anche dal
//! plugin `global-shortcut`: il compilatore controlla i nomi dei tasti.

pub use keyboard_types::{Code, Modifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Keys {
    pub mods: Modifiers,
    pub code: Code,
}

impl Keys {
    #[must_use]
    pub const fn new(mods: Modifiers, code: Code) -> Self {
        Self { mods, code }
    }
}
