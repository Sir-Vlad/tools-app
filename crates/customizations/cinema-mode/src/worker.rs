//! Il thread che possiede tutto lo stato di cinema mode: riceve i comandi e gli
//! eventi degli schermi, uno alla volta.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use smithay_client_toolkit::reexports::calloop::EventLoop;
use smithay_client_toolkit::reexports::calloop::channel::{self, Channel, Sender};
use smithay_client_toolkit::reexports::calloop_wayland_source::WaylandSource;
use tools_core::Result;
use wayland_client::Connection;
use wayland_client::globals::registry_queue_init;

use crate::exceptions::{Exceptions, Plasma};
use crate::quiet::{self, Quiet};
use crate::screens::{Screens, host};
use crate::{State, WORKER, lock, publish};

/// Quanto si aspetta che il puntatore entri in una finestra trasparente. Durante
/// un trascinamento non entra: allora decide `KWin`.
const POINTER_TIMEOUT: Duration = Duration::from_millis(300);

pub(crate) enum Command {
    Toggle,
    SetScreen { id: String, dark: bool },
    SetApp { id: String, allowed: bool },
    Stop,
}

pub(crate) struct Request {
    command: Command,
    reply: mpsc::Sender<Result<()>>,
}

pub(crate) struct Handle {
    pub sender: Sender<Request>,
    pub settings: PathBuf,
}

/// Manda un comando al thread e aspetta l'esito
pub(crate) fn request(sender: &Sender<Request>, command: Command) -> Result<()> {
    let (reply, result) = mpsc::channel();
    sender.send(Request { command, reply }).map_err(host)?;
    result.recv().map_err(host)?
}

/// Ferma il thread, che prima spegne cinema mode
pub(crate) struct Worker(Option<JoinHandle<()>>);

impl Drop for Worker {
    fn drop(&mut self) {
        let handle = lock(&WORKER).take();
        // se il thread è già finito l'invio non riesce, e va bene così
        if let Some(handle) = handle {
            let _ = request(&handle.sender, Command::Stop);
        }
        if let Some(thread) = self.0.take() {
            let _ = thread.join();
        }
    }
}

pub(crate) fn start(settings: PathBuf) -> Result<Worker> {
    let (sender, requests) = channel::channel();
    let (ready, started) = mpsc::channel();
    let path = settings.clone();
    let thread =
        thread::Builder::new()
            .name("cinema-mode".into())
            .spawn(move || match Cinema::new(path, requests) {
                Ok(mut cinema) => {
                    cinema.publish();
                    let _ = ready.send(Ok(()));
                    if let Err(e) = cinema.run() {
                        log::error!("cinema mode: {e}");
                    }
                    cinema.turn_off_logged();
                    cinema.publish();
                }
                Err(e) => {
                    let _ = ready.send(Err(e));
                }
            })?;
    started.recv().map_err(host)??;
    *lock(&WORKER) = Some(Handle { sender, settings });
    Ok(Worker(Some(thread)))
}

/// Ciò che gli eventi modificano mentre il ciclo aspetta
struct Events {
    screens: Screens,
    requests: VecDeque<Request>,
}

struct Cinema {
    event_loop: EventLoop<'static, Events>,
    events: Events,
    exceptions: Exceptions<Plasma>,
    /// Presente quando è accesa
    quiet: Option<Quiet>,
}

impl Cinema {
    fn new(settings: PathBuf, requests: Channel<Request>) -> Result<Self> {
        let exceptions = Exceptions::load(settings, Plasma)?;
        let connection = Connection::connect_to_env().map_err(host)?;
        let (globals, mut queue) = registry_queue_init(&connection).map_err(host)?;
        let mut events = Events {
            screens: Screens::new(&globals, &queue.handle())?,
            requests: VecDeque::new(),
        };
        // il primo giro dà gli schermi, il secondo i loro nomi
        for _ in 0..2 {
            queue.roundtrip(&mut events.screens).map_err(host)?;
        }

        let event_loop = EventLoop::try_new().map_err(host)?;
        let handle = event_loop.handle();
        handle
            .insert_source(
                WaylandSource::new(connection, queue),
                |(), queue, events: &mut Events| queue.dispatch_pending(&mut events.screens),
            )
            .map_err(host)?;
        handle
            .insert_source(requests, |event, (), events| {
                if let channel::Event::Msg(request) = event {
                    events.requests.push_back(request);
                }
            })
            .map_err(host)?;
        Ok(Self {
            event_loop,
            events,
            exceptions,
            quiet: None,
        })
    }

    fn run(&mut self) -> Result<()> {
        loop {
            self.event_loop
                .dispatch(None, &mut self.events)
                .map_err(host)?;
            while let Some(Request { command, reply }) = self.events.requests.pop_front() {
                let result = match command {
                    Command::Stop => {
                        self.turn_off_logged();
                        let _ = reply.send(Ok(()));
                        return Ok(());
                    }
                    Command::Toggle if self.quiet.is_some() => self.turn_off(),
                    Command::Toggle => self.turn_on(),
                    Command::SetScreen { id, dark } => self.set_screen(&id, dark),
                    Command::SetApp { id, allowed } => {
                        self.exceptions.allow(id, allowed, self.quiet.is_some())
                    }
                };
                // prima della risposta: chi ha chiesto legge già lo stato nuovo
                self.publish();
                let _ = reply.send(result);
            }
            if self.events.screens.all_dark() {
                self.turn_off_logged();
            }
            self.publish();
        }
    }

    fn turn_on(&mut self) -> Result<()> {
        self.begin()?;
        let result = self.darken_others();
        if result.is_err() {
            self.turn_off_logged();
        }
        result
    }

    /// Tutto tranne gli schermi
    fn begin(&mut self) -> Result<()> {
        let quiet = Quiet::start()?;
        if let Err(e) = self.exceptions.apply() {
            self.turn_off_logged();
            return Err(e);
        }
        self.quiet = Some(quiet);
        Ok(())
    }

    fn darken_others(&mut self) -> Result<()> {
        if self.events.screens.list().len() < 2 {
            return Ok(());
        }
        let lit = self.pointer_screen()?;
        self.events.screens.darken_except(&lit)
    }

    /// Lo schermo del mouse. Lascia le finestre trasparenti, che poi diventano nere.
    fn pointer_screen(&mut self) -> Result<String> {
        self.events.screens.look_for_pointer();
        let deadline = Instant::now() + POINTER_TIMEOUT;
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            self.event_loop
                .dispatch(left, &mut self.events)
                .map_err(host)?;
            if let Some(id) = self.events.screens.pointed() {
                return Ok(id);
            }
        }
        quiet::active_screen()
    }

    fn set_screen(&mut self, id: &str, dark: bool) -> Result<()> {
        let was_on = self.quiet.is_some();
        if dark && !was_on {
            self.begin()?;
        }
        let result = self.events.screens.set(id, dark);
        if result.is_err() && !was_on {
            self.turn_off_logged();
        }
        result
    }

    fn turn_off(&mut self) -> Result<()> {
        self.events.screens.clear();
        self.quiet = None;
        self.exceptions.remove()
    }

    fn turn_off_logged(&mut self) {
        if let Err(e) = self.turn_off() {
            log::error!("cinema mode, spegnimento: {e}");
        }
    }

    fn publish(&self) {
        publish(State {
            on: self.quiet.is_some(),
            screens: self.events.screens.list(),
        });
    }
}
