use crate::system::{Desktop, Session, System};

/// Cosa serve a una personalizzazione per funzionare. Un elenco vuoto vuol dire
/// "qualsiasi".
#[derive(Debug, Clone, Copy, Default)]
pub struct Requirements {
    /// distro ammesse, confrontate con `ID` e `ID_LIKE`
    pub distros: &'static [&'static str],
    pub desktops: &'static [Desktop],
    pub sessions: &'static [Session],
    /// programmi che devono essere installati, cercati nel `PATH`
    pub programs: &'static [&'static str],
}

impl Requirements {
    /// Nessun requisito
    pub const ANY: Self = Self {
        distros: &[],
        desktops: &[],
        sessions: &[],
        programs: &[],
    };

    /// Il motivo per cui il sistema non va bene, o `None` se va bene.
    /// `installed` dice se un programma è installato.
    #[must_use]
    pub fn missing(&self, system: &System, installed: impl Fn(&str) -> bool) -> Option<String> {
        let mut reasons = Vec::new();
        if !self.desktops.is_empty() && !self.desktops.iter().any(|d| system.desktops.contains(d)) {
            reasons.push(list(self.desktops.iter().map(Desktop::label)));
        }
        if !self.sessions.is_empty() && !self.sessions.contains(&system.session) {
            reasons.push(format!(
                "sessione {}",
                list(self.sessions.iter().map(|s| s.label()))
            ));
        }
        if !self.distros.is_empty() && !self.distros.iter().any(|d| system.distro.is(d)) {
            reasons.push(list(self.distros.iter().copied()));
        }
        let absent: Vec<_> = self
            .programs
            .iter()
            .copied()
            .filter(|p| !installed(p))
            .collect();
        if !absent.is_empty() {
            reasons.push(format!("il programma {}", absent.join(", ")));
        }
        (!reasons.is_empty()).then(|| format!("Richiede {}", reasons.join(", ")))
    }
}

fn list<'a>(items: impl Iterator<Item = &'a str>) -> String {
    items.collect::<Vec<_>>().join(" o ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::Distro;

    fn kubuntu_wayland() -> System {
        System {
            distro: Distro {
                id: "ubuntu".into(),
                id_like: vec!["debian".into()],
                version_id: Some("25.10".into()),
                name: "Ubuntu 25.10".into(),
            },
            desktops: vec![Desktop::Kde],
            session: Session::Wayland,
        }
    }

    #[test]
    fn any_fits_every_system() {
        assert_eq!(
            Requirements::ANY.missing(&kubuntu_wayland(), |_| false),
            None
        );
    }

    #[test]
    fn matching_requirements_fit() {
        let req = Requirements {
            distros: &["debian"],
            desktops: &[Desktop::Kde],
            sessions: &[Session::Wayland],
            programs: &["vicinae"],
        };
        assert_eq!(req.missing(&kubuntu_wayland(), |_| true), None);
    }

    #[test]
    fn missing_desktop_and_session_are_reported() {
        let req = Requirements {
            desktops: &[Desktop::Gnome],
            sessions: &[Session::X11],
            ..Requirements::ANY
        };
        assert_eq!(
            req.missing(&kubuntu_wayland(), |_| true).as_deref(),
            Some("Richiede GNOME, sessione X11")
        );
    }

    #[test]
    fn missing_distro_is_reported() {
        let req = Requirements {
            distros: &["fedora"],
            ..Requirements::ANY
        };
        assert_eq!(
            req.missing(&kubuntu_wayland(), |_| true).as_deref(),
            Some("Richiede fedora")
        );
    }

    #[test]
    fn missing_program_is_reported() {
        let req = Requirements {
            programs: &["vicinae", "kwin"],
            ..Requirements::ANY
        };
        assert_eq!(
            req.missing(&kubuntu_wayland(), |p| p == "kwin").as_deref(),
            Some("Richiede il programma vicinae")
        );
    }
}
