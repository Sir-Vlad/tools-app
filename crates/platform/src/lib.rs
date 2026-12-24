//! Rilevamento del sistema, un livello dopo l'altro: il sistema operativo si
//! sceglie a compilazione (`cfg(target_os)`), distro, desktop e sessione si
//! leggono all'avvio da file e variabili d'ambiente.

mod desktop;
mod download;
mod os_release;
mod program;
mod session;

use tools_core::System;

pub use desktop::desktops;
pub use download::download;
pub use os_release::distro;
pub use program::find_program;
pub use session::session;

/// Sistema attuale
#[must_use]
pub fn detect() -> System {
    System {
        distro: distro(),
        desktops: desktops(),
        session: session(),
    }
}
