//! Modello comune delle personalizzazioni. Non dipende da Tauri né dagli altri
//! crate del workspace: le personalizzazioni lo usano per descriversi, l'app
//! per registrarle ed eseguirle.

mod customization;
mod error;
mod keys;
mod requirements;
mod system;

pub use customization::{Action, Context, Customization};
pub use error::{Error, Result};
pub use keys::{Code, Keys, Modifiers};
pub use requirements::Requirements;
pub use system::{Desktop, Distro, Session, System};
