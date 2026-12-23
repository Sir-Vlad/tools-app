use std::env;

use tools_core::Session;

/// Tipo di sessione grafica
#[must_use]
pub fn session() -> Session {
    match env::var("XDG_SESSION_TYPE").as_deref() {
        Ok("wayland") => Session::Wayland,
        Ok("x11") => Session::X11,
        // fallback: Wayland va controllato per primo, perché con
        // XWayland anche DISPLAY risulta impostata
        _ if env::var_os("WAYLAND_DISPLAY").is_some() => Session::Wayland,
        _ if env::var_os("DISPLAY").is_some() => Session::X11,
        _ => Session::Unknown,
    }
}
