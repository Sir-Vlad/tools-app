//! App che possono notificare durante cinema mode. L'elenco sta nei dati
//! dell'app; in KDE diventa l'eccezione "mostra in Non disturbare", scritta solo
//! mentre cinema mode è accesa.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};
use tools_core::{Error, Result};

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    /// Scelte dall'utente
    pub allowed: Vec<String>,
    /// Scritte in KDE da noi e ancora da togliere
    applied: Vec<String>,
}

impl Settings {
    pub(crate) fn load(path: &Path) -> Result<Self> {
        match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| Error::Host(format!("{}: {e}", path.display()))),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| Error::Host(e.to_string()))?;
        // mai un file a metà: dice cosa togliere da KDE
        let temporary = path.with_extension("json.tmp");
        fs::write(&temporary, bytes)?;
        fs::rename(temporary, path)?;
        Ok(())
    }
}

/// Dove KDE tiene le eccezioni
pub(crate) trait Store {
    fn is_set(&self, app: &str) -> Result<bool>;
    fn set(&self, app: &str) -> Result<()>;
    fn unset(&self, app: &str) -> Result<()>;
}

pub(crate) struct Exceptions<S> {
    path: PathBuf,
    settings: Settings,
    store: S,
}

impl<S: Store> Exceptions<S> {
    /// Toglie anche ciò che una chiusura forzata ha lasciato in KDE
    pub(crate) fn load(path: PathBuf, store: S) -> Result<Self> {
        let settings = Settings::load(&path)?;
        let mut exceptions = Self {
            path,
            settings,
            store,
        };
        exceptions.remove()?;
        Ok(exceptions)
    }

    /// Cinema mode si accende
    pub(crate) fn apply(&mut self) -> Result<()> {
        for app in self.settings.allowed.clone() {
            self.apply_one(app)?;
        }
        Ok(())
    }

    fn apply_one(&mut self, app: String) -> Result<()> {
        // una già messa dall'utente in KDE è sua: non va tolta dopo
        if self.settings.applied.contains(&app) || self.store.is_set(&app)? {
            return Ok(());
        }
        // prima nel registro: se l'app muore subito dopo, si sa cosa togliere
        self.settings.applied.push(app);
        self.settings.save(&self.path)?;
        self.settings
            .applied
            .last()
            .map_or(Ok(()), |app| self.store.set(app))
    }

    /// Cinema mode si spegne
    pub(crate) fn remove(&mut self) -> Result<()> {
        while let Some(app) = self.settings.applied.last() {
            self.store.unset(app)?;
            self.settings.applied.pop();
            self.settings.save(&self.path)?;
        }
        Ok(())
    }

    /// `on`: cinema mode è accesa, quindi vale subito
    pub(crate) fn allow(&mut self, app: String, allowed: bool, on: bool) -> Result<()> {
        self.settings.allowed.retain(|a| *a != app);
        if allowed {
            self.settings.allowed.push(app.clone());
        }
        self.settings.save(&self.path)?;
        if allowed && on {
            self.apply_one(app)?;
        } else if !allowed && self.settings.applied.contains(&app) {
            self.store.unset(&app)?;
            self.settings.applied.retain(|a| *a != app);
            self.settings.save(&self.path)?;
        }
        Ok(())
    }
}

/// `plasmanotifyrc`, con i programmi di KDE: `--notify` avvisa Plasma, che
/// altrimenti leggerebbe il cambio solo al riavvio
pub(crate) struct Plasma;

impl Plasma {
    fn command(program: &'static str, app: &str, args: &[&str]) -> Result<String> {
        let output = Command::new(program)
            .args(["--file", "plasmanotifyrc", "--group", "Applications"])
            .args(["--group", app, "--key", "ShowPopupsInDndMode"])
            .args(args)
            .stdin(Stdio::null())
            .output()?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
        } else {
            Err(Error::Program {
                program,
                reason: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            })
        }
    }
}

impl Store for Plasma {
    fn is_set(&self, app: &str) -> Result<bool> {
        Ok(Self::command("kreadconfig6", app, &[])? == "true")
    }

    fn set(&self, app: &str) -> Result<()> {
        Self::command(
            "kwriteconfig6",
            app,
            &["--type", "bool", "--notify", "true"],
        )
        .map(drop)
    }

    fn unset(&self, app: &str) -> Result<()> {
        Self::command("kwriteconfig6", app, &["--notify", "--delete"]).map(drop)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeSet;
    use std::rc::Rc;

    use super::*;

    #[derive(Clone, Default)]
    struct Fake(Rc<RefCell<BTreeSet<String>>>);

    impl Fake {
        fn apps(&self) -> Vec<String> {
            self.0.borrow().iter().cloned().collect()
        }
    }

    impl Store for Fake {
        fn is_set(&self, app: &str) -> Result<bool> {
            Ok(self.0.borrow().contains(app))
        }
        fn set(&self, app: &str) -> Result<()> {
            self.0.borrow_mut().insert(app.into());
            Ok(())
        }
        fn unset(&self, app: &str) -> Result<()> {
            self.0.borrow_mut().remove(app);
            Ok(())
        }
    }

    fn file(name: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("tools-cinema-{}-{name}.json", std::process::id()));
        let _ = fs::remove_file(&path);
        path
    }

    #[test]
    fn exceptions_last_while_on_and_keep_the_users_own() {
        let (path, kde) = (file("on"), Fake::default());
        kde.set("mia").unwrap();
        let mut e = Exceptions::load(path.clone(), kde.clone()).unwrap();
        e.allow("mia".into(), true, false).unwrap();
        e.allow("chat".into(), true, false).unwrap();
        assert_eq!(kde.apps(), ["mia"]);
        e.apply().unwrap();
        assert_eq!(kde.apps(), ["chat", "mia"]);
        e.allow("posta".into(), true, true).unwrap();
        e.allow("chat".into(), false, true).unwrap();
        assert_eq!(kde.apps(), ["mia", "posta"]);
        e.remove().unwrap();
        assert_eq!(kde.apps(), ["mia"]);
        assert_eq!(Settings::load(&path).unwrap().allowed, ["mia", "posta"]);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn leftovers_of_a_crash_are_removed_on_load() {
        let (path, kde) = (file("crash"), Fake::default());
        let mut e = Exceptions::load(path.clone(), kde.clone()).unwrap();
        e.allow("chat".into(), true, true).unwrap();
        drop(e);
        assert_eq!(kde.apps(), ["chat"]);
        Exceptions::load(path.clone(), kde.clone()).unwrap();
        assert_eq!(kde.apps(), Vec::<String>::new());
        fs::remove_file(path).unwrap();
    }
}
