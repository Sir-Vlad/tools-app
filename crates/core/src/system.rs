//! Descrizione del sistema su cui gira l'app. La rileva il crate `platform`.

/// Distribuzione, da `os-release`
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Distro {
    /// `ID`, per esempio `ubuntu`
    pub id: String,
    /// `ID_LIKE`: le distro da cui deriva, per esempio `debian`
    pub id_like: Vec<String>,
    /// `VERSION_ID`, per esempio `25.10`
    pub version_id: Option<String>,
    /// `PRETTY_NAME` o `NAME`, da mostrare
    pub name: String,
}

impl Distro {
    /// La distro è `id` o deriva da `id` (confronto senza maiuscole)
    #[must_use]
    pub fn is(&self, id: &str) -> bool {
        self.id.eq_ignore_ascii_case(id) || self.id_like.iter().any(|l| l.eq_ignore_ascii_case(id))
    }
}

/// Ambiente desktop, da `XDG_CURRENT_DESKTOP`
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Desktop {
    Kde,
    Gnome,
    Other(String),
}

impl Desktop {
    #[must_use]
    pub fn label(&self) -> &str {
        match self {
            Self::Kde => "KDE Plasma",
            Self::Gnome => "GNOME",
            Self::Other(name) => name,
        }
    }
}

/// Tipo di sessione grafica
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Session {
    Wayland,
    X11,
    Unknown,
}

impl Session {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Wayland => "Wayland",
            Self::X11 => "X11",
            Self::Unknown => "sconosciuta",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct System {
    pub distro: Distro,
    /// `XDG_CURRENT_DESKTOP` può elencarne più d'uno, per esempio `ubuntu:GNOME`
    pub desktops: Vec<Desktop>,
    pub session: Session,
}
