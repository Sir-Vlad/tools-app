//! Il server di Vicinae, che tiene la finestra e risponde a `vicinae toggle`.
//! L'app lo avvia solo se non è già attivo, e ferma solo quello che ha avviato.

use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, kill_process};
use tools_core::{Error, Result, Running};

/// Quanto aspettare che il server si chiuda da solo prima di forzarlo
const STOP_TIMEOUT: Duration = Duration::from_secs(3);

fn command(program: &Path, arg: &str) -> Command {
    let mut command = Command::new(program);
    command
        .arg(arg)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

pub(crate) fn start(program: &Path) -> Result<Option<Running>> {
    // un server avviato da altri: l'app non lo ferma e non ne avvia un altro;
    // la scorciatoia funziona con quello, e il conflitto si segnala
    if command(program, "ping").status().is_ok_and(|s| s.success()) {
        return Err(Error::Conflict(
            "Un altro server di Vicinae è già attivo: Tools non avvia il suo e la \
             scorciatoia apre la finestra di quello"
                .into(),
        ));
    }
    let child = command(program, "server").spawn()?;
    Ok(Some(Box::new(Server(child))))
}

/// Server avviato dall'app: si ferma quando l'app lo lascia
struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        // SIGTERM, come systemd: il server chiude i suoi processi da solo
        let _ = kill_process(Pid::from_child(&self.0), Signal::TERM);
        let deadline = Instant::now() + STOP_TIMEOUT;
        while Instant::now() < deadline {
            if !matches!(self.0.try_wait(), Ok(None)) {
                return;
            }
            thread::sleep(Duration::from_millis(50));
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
