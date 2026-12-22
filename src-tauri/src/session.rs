use std::env;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Session {
    Wayland,
    X11,
    Unknown,
}

pub(crate) fn detect() -> Session {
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
