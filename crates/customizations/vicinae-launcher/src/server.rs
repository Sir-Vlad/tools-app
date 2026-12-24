//! Il server di Vicinae, che tiene la finestra e risponde a `vicinae toggle`.
//! L'app lo avvia solo se non è già attivo, e ferma solo quello che ha avviato.

use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, kill_process};
use tools_core::{Error, Result, Running};

/// Quanto aspettare che il server si chiuda da solo prima di forzarlo
const STOP_TIMEOUT: Duration = Duration::from_secs(3);

/// Quanto aspettare la risposta a `ping`: si chiede all'avvio dell'app, che un
/// server bloccato non deve fermare
const PING_TIMEOUT: Duration = Duration::from_secs(5);

/// Aspetta che il processo finisca; dopo `timeout` lo forza e dà `None`
fn wait(child: &mut Child, timeout: Duration) -> Option<ExitStatus> {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        match child.try_wait() {
            Ok(None) => thread::sleep(Duration::from_millis(50)),
            Ok(status) => return status,
            Err(_) => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    None
}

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
    let mut ping = command(program, "ping").spawn()?;
    if wait(&mut ping, PING_TIMEOUT).is_some_and(|s| s.success()) {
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
        wait(&mut self.0, STOP_TIMEOUT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finished_process_gives_its_status() {
        let mut child = Command::new("true").spawn().unwrap();
        assert!(wait(&mut child, PING_TIMEOUT).unwrap().success());
    }

    #[test]
    fn stuck_process_is_killed() {
        let mut child = Command::new("sleep").arg("60").spawn().unwrap();
        assert_eq!(wait(&mut child, Duration::from_millis(100)), None);
        assert!(child.try_wait().unwrap().is_some());
    }
}
