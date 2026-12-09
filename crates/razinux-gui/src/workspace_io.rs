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
    Stopped(String),
}
pub trait Persistence {
    fn poll(&mut self) -> Option<StoreEvent>;
    fn commit(&mut self, expected: u64, workspace: Workspace) -> Result<(), String>;
    fn finish(&mut self) -> Vec<StoreEvent>;
}
enum Request {
    Commit(u64, Workspace),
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
        let thread=thread::Builder::new().name("razinux-workspace-rpc".into()).spawn(move||{
   let loaded=(||{let mut client=config.connect()?;if let Some(snapshot)=client.load_workspace().map_err(|e|e.to_string())?{return Ok(snapshot);}match client.save_workspace(None,&seed){Ok(generation)=>Ok(Snapshot{generation,workspace:seed}),Err(e)if e.kind()==std::io::ErrorKind::AlreadyExists=>config.connect()?.load_workspace().map_err(|e|e.to_string())?.ok_or_else(||"The initialised workspace disappeared".into()),Err(e)=>Err(format!("Initial workspace save was not confirmed; reopen to inspect stored intent: {e}"))}})();
   let failed=loaded.is_err();if events.send(StoreEvent::Loaded(loaded)).is_err()||failed{return;}
   while let Ok(request)=commands.recv(){match request {Request::Close=>break,Request::Commit(g,w)=>{let result=config.connect().and_then(|mut c|c.save_workspace(Some(g),&w).map_err(|e|format!("Workspace commit was not confirmed; reload before saving again: {e}")));if events.send(StoreEvent::Committed(result)).is_err(){break;}}}}
  }).map_err(|e|e.to_string())?;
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
                if let StoreEvent::Loaded(result) = &e {
                    self.ready = result.is_ok();
                    if !self.ready {
                        self.terminal = true;
                    }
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
