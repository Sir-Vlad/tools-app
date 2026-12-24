//! "Non disturbare" e blocco dello schermo e della sospensione. Il desktop li
//! lega alla connessione D-Bus: chiuderla li annulla tutti.

use std::time::Duration;

use tools_core::{Error, Result};
use zbus::blocking::{Connection, connection::Builder};
use zbus::zvariant::Value;

const APP: &str = "tools-app";
const REASON: &str = "Cinema mode";
/// Un servizio bloccato non deve fermare tutto
const TIMEOUT: Duration = Duration::from_secs(5);
/// `InterruptSession`: niente sospensione automatica
const NO_SLEEP: u32 = 1;

pub(crate) struct Quiet(Connection);

impl Quiet {
    pub(crate) fn start() -> Result<Self> {
        let quiet = Self(connect().map_err(host)?);
        quiet.inhibit().map_err(host)?;
        Ok(quiet)
    }

    fn inhibit(&self) -> zbus::Result<()> {
        let hints = std::collections::HashMap::<&str, Value<'_>>::new();
        self.0.call_method(
            Some("org.freedesktop.Notifications"),
            "/org/freedesktop/Notifications",
            Some("org.freedesktop.Notifications"),
            "Inhibit",
            &(APP, REASON, hints),
        )?;
        self.0.call_method(
            Some("org.freedesktop.ScreenSaver"),
            "/ScreenSaver",
            Some("org.freedesktop.ScreenSaver"),
            "Inhibit",
            &(APP, REASON),
        )?;
        self.0.call_method(
            Some("org.kde.Solid.PowerManagement.PolicyAgent"),
            "/org/kde/Solid/PowerManagement/PolicyAgent",
            Some("org.kde.Solid.PowerManagement.PolicyAgent"),
            "AddInhibition",
            &(NO_SLEEP, APP, REASON),
        )?;
        Ok(())
    }
}

impl Drop for Quiet {
    fn drop(&mut self) {
        if let Err(e) = self.0.clone().close() {
            log::error!("cinema mode, chiusura di D-Bus: {e}");
        }
    }
}

/// Lo schermo attivo secondo `KWin`: di solito quello del mouse
pub(crate) fn active_screen() -> Result<String> {
    connect()
        .and_then(|c| {
            c.call_method(
                Some("org.kde.KWin"),
                "/KWin",
                Some("org.kde.KWin"),
                "activeOutputName",
                &(),
            )?
            .body()
            .deserialize()
        })
        .map_err(host)
}

fn connect() -> zbus::Result<Connection> {
    Builder::session()?.method_timeout(TIMEOUT).build()
}

#[expect(clippy::needless_pass_by_value, reason = "usata in `map_err`")]
fn host(e: zbus::Error) -> Error {
    Error::Host(e.to_string())
}
