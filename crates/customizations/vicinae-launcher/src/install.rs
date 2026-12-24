//! Vicinae nella cartella dei dati dell'app: un solo `AppImage`, senza
//! wrapper, file desktop, icone o servizi nel sistema.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use tools_core::{Context, Installer, Progress, Result};

use crate::PROGRAM;

/// Versione scaricata; aggiornarla insieme agli hash
const VERSION: &str = "v0.29.1";

/// File del rilascio e SHA-256 pubblicati da GitHub per `VERSION`
#[cfg(target_arch = "x86_64")]
const ASSET: (&str, &str) = (
    "Vicinae-x86_64.AppImage",
    "44906f2290f0934572f1977de8aa529c3b67d104025a489b32f226fe3b0f3dd9",
);
#[cfg(target_arch = "aarch64")]
const ASSET: (&str, &str) = (
    "Vicinae-aarch64.AppImage",
    "369feb20fe987d04ffb1a0b354f28773bd1a1a550a31cdcb22d968e39b141ec0",
);
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
compile_error!("Vicinae pubblica l'AppImage solo per x86_64 e aarch64");

/// `vicinae/` nella cartella dei dati dell'app
fn root(ctx: &dyn Context) -> Result<PathBuf> {
    Ok(ctx.data_dir()?.join(PROGRAM))
}

/// La copia dell'app per `VERSION`; quelle di altre versioni non contano
fn own_copy(ctx: &dyn Context) -> Result<PathBuf> {
    Ok(root(ctx)?.join(VERSION).join(ASSET.0))
}

/// Il programma da usare: solo la copia dell'app
pub(crate) fn program(ctx: &dyn Context) -> Option<PathBuf> {
    own_copy(ctx).ok().filter(|p| p.is_file())
}

pub(crate) struct Install;

impl Installer for Install {
    fn is_installed(&self, ctx: &dyn Context) -> bool {
        program(ctx).is_some()
    }

    fn conflicts(&self, _ctx: &dyn Context) -> Vec<String> {
        tools_platform::find_program(PROGRAM)
            .map(|p| {
                format!(
                    "C'è un'altra installazione di Vicinae ({}): \
                     il suo server o le sue scorciatoie possono entrare in conflitto",
                    p.display()
                )
            })
            .into_iter()
            .collect()
    }

    fn install(&self, ctx: &dyn Context, progress: &mut dyn FnMut(Progress)) -> Result<()> {
        // via le versioni precedenti: resta solo quella scaricata
        self.uninstall(ctx)?;
        let url = format!(
            "https://github.com/vicinaehq/vicinae/releases/download/{VERSION}/{}",
            ASSET.0
        );
        tools_platform::download(&url, ASSET.1, &own_copy(ctx)?, progress)
    }

    fn uninstall(&self, ctx: &dyn Context) -> Result<()> {
        match fs::remove_dir_all(root(ctx)?) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }
}
