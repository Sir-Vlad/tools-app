use std::env;

use tools_core::Desktop;

/// Desktop da `XDG_CURRENT_DESKTOP`; vuoto se la variabile manca
#[must_use]
pub fn desktops() -> Vec<Desktop> {
    env::var("XDG_CURRENT_DESKTOP").map_or_else(|_| Vec::new(), |v| parse(&v))
}

fn parse(value: &str) -> Vec<Desktop> {
    value
        .split(':')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|name| match name.to_ascii_uppercase().as_str() {
            "KDE" => Desktop::Kde,
            "GNOME" => Desktop::Gnome,
            _ => Desktop::Other(name.into()),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kde() {
        assert_eq!(parse("KDE"), [Desktop::Kde]);
    }

    #[test]
    fn list_with_distro_prefix() {
        assert_eq!(
            parse("ubuntu:GNOME"),
            [Desktop::Other("ubuntu".into()), Desktop::Gnome]
        );
    }
}
