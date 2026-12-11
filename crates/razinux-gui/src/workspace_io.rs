//! Workspace persistence is owned by the service; UI code only polls a channel.
use crate::workspace_connection::ServiceConfig;
use razinux_core::workspace::Workspace;
pub use razinux_service::workspace_repository::Snapshot;
use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, SyncSender, TryRecvError},
    thread::{self, JoinHandle},
};
#[derive(Debug)]
pub enum StoreEvent {
    Loaded(Result<Snapshot, String>),
    Committed(Result<u64, String>),
    ResidentRestarted(Result<Snapshot, String>),
    Stopped(String),
}
pub trait Persistence {
    fn poll(&mut self) -> Option<StoreEvent>;
    fn commit(&mut self, expected: u64, workspace: Workspace) -> Result<(), String>;
    /// Retry only a failed initial load; never replay a user commit.
    fn retry_initial_load(&mut self) -> Result<(), String> {
        Err("This workspace store cannot retry its initial load".into())
    }
    fn restart_resident(&mut self) -> Result<(), String> {
        Err("This workspace store does not own a resident.".into())
    }
    fn finish(&mut self) -> Vec<StoreEvent>;
}
enum Request {
    Commit(u64, Workspace),
    RetryInitialLoad,
    RestartResident,
    Close,
}
pub struct Worker {
    tx: SyncSender<Request>,
    rx: Receiver<StoreEvent>,
    thread: Option<JoinHandle<()>>,
    terminal: bool,
    pending: bool,
    ready: bool,
}
impl Worker {
    pub fn open(config: ServiceConfig, seed: Workspace) -> Result<Self, String> {
        let (tx, commands) = mpsc::sync_channel(1);
        let (events, rx) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("razinux-workspace-rpc".into())
            .spawn(move || {
                let mut initial_save_unconfirmed = false;
                let load = |initial_save_unconfirmed: &mut bool| {
                    let mut client = if *initial_save_unconfirmed {
                        config.connect()?
                    } else {
                        config.connect_initial()?
                    };
                    if let Some(snapshot) = client.load_workspace().map_err(|e| e.to_string())? {
                        return Ok(snapshot);
                    }
                    if *initial_save_unconfirmed {
                        return Err("The initial workspace save was not confirmed; reopen to inspect stored intent".into());
                    }
                    match client.save_workspace(None, &seed) {
                        Ok(generation) => Ok(Snapshot {
                            generation,
                            workspace: seed.clone(),
                        }),
                        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => config
                            .connect()?
                            .load_workspace()
                            .map_err(|e| e.to_string())?
                            .ok_or_else(|| "The initialised workspace disappeared".into()),
                        Err(e) => {
                            *initial_save_unconfirmed = true;
                            Err(format!("Initial workspace save was not confirmed; reopen to inspect stored intent: {e}"))
                        }
                    }
                };
                if events.send(StoreEvent::Loaded(load(&mut initial_save_unconfirmed))).is_err() {
                    return;
                }
                while let Ok(request) = commands.recv() {
                    let event = match request {
                        Request::Close => break,
                        Request::RetryInitialLoad => StoreEvent::Loaded(load(&mut initial_save_unconfirmed)),
                        Request::RestartResident => StoreEvent::ResidentRestarted(config.restart_resident().and_then(|mut client| {
                            client.load_workspace()
                                .map_err(|error| error.to_string())?
                                .ok_or_else(|| "The restarted resident reports no saved workspace.".into())
                        })),
                        Request::Commit(g, w) => StoreEvent::Committed(config.connect().and_then(|mut c| {
                            c.save_workspace(Some(g), &w).map_err(|e| format!("Workspace commit was not confirmed; reload before saving again: {e}"))
                        })),
                    };
                    if events.send(event).is_err() {
                        break;
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            tx,
            rx,
            thread: Some(thread),
            terminal: false,
            pending: true,
            ready: false,
        })
    }
    fn stop(&mut self) -> Result<(), String> {
        if let Some(thread) = self.thread.take() {
            let _ = self.tx.send(Request::Close);
            thread
                .join()
                .map_err(|_| "Workspace client worker stopped unexpectedly".to_owned())?;
        }
        Ok(())
    }
}
impl Persistence for Worker {
    fn poll(&mut self) -> Option<StoreEvent> {
        match self.rx.try_recv() {
            Ok(e) => {
                self.pending = false;
                match &e {
                    StoreEvent::Loaded(result) => self.ready = result.is_ok(),
                    StoreEvent::ResidentRestarted(Ok(_)) => self.ready = true,
                    _ => {}
                }
                Some(e)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) if !self.terminal => {
                self.terminal = true;
                self.pending = false;
                self.ready = false;
                Some(StoreEvent::Stopped(
                    "Workspace client worker disconnected".into(),
                ))
            }
            Err(_) => None,
        }
    }
    fn commit(&mut self, g: u64, w: Workspace) -> Result<(), String> {
        if self.pending || !self.ready || self.terminal {
            return Err("Wait for the current workspace operation to finish".into());
        }
        self.tx
            .try_send(Request::Commit(g, w))
            .map_err(|e| e.to_string())?;
        self.pending = true;
        Ok(())
    }
    fn retry_initial_load(&mut self) -> Result<(), String> {
        if self.pending || self.ready || self.terminal {
            return Err("Only a failed initial workspace load can be retried".into());
        }
        self.tx
            .try_send(Request::RetryInitialLoad)
            .map_err(|e| e.to_string())?;
        self.pending = true;
        Ok(())
    }
    fn restart_resident(&mut self) -> Result<(), String> {
        if self.pending || self.terminal {
            return Err("Wait for the current workspace operation to finish.".into());
        }
        self.tx
            .try_send(Request::RestartResident)
            .map_err(|error| error.to_string())?;
        self.pending = true;
        Ok(())
    }
    fn finish(&mut self) -> Vec<StoreEvent> {
        let result = self.stop();
        let mut events: Vec<_> = self.rx.try_iter().collect();
        if let Err(e) = result {
            events.push(StoreEvent::Stopped(e));
        }
        self.terminal = true;
        self.ready = false;
        self.pending = false;
        events
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
pub fn default_directory() -> Result<PathBuf, String> {
    razinux_service::session::state::default_directory().map_err(|e| e.to_string())
}
pub fn prepare_directory(path: &Path) -> Result<(), String> {
    razinux_service::session::state::StateDirectory::prepare(path)
        .map(|_| ())
        .map_err(|e| e.to_string())
}
