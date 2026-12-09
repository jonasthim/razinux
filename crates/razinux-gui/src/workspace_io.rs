//! Workspace I/O runs on one worker. UI code only polls a channel.
use razinux_core::workspace::Workspace;
use razinux_service::workspace_repository::Repository;
pub use razinux_service::workspace_repository::Snapshot;
use std::{
    fs,
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, Sender, TryRecvError},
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
    tx: Sender<Request>,
    rx: Receiver<StoreEvent>,
    thread: Option<JoinHandle<()>>,
    disconnected: bool,
}
impl Worker {
    pub fn open(path: PathBuf, seed: Workspace) -> Result<Self, String> {
        let (tx, commands) = mpsc::channel();
        let (events, rx) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("razinux-workspace".into())
            .spawn(move || {
                let opened = (|| {
                    if !path.is_absolute() {
                        return Err("Workspace database path must be absolute".into());
                    }
                    prepare_directory(path.parent().ok_or("Workspace directory is unavailable")?)?;
                    let mut repo = Repository::open(&path).map_err(|e| e.to_string())?;
                    let snapshot = match repo.load().map_err(|e| e.to_string())? {
                        Some(s) => s,
                        None => repo.save(None, &seed).map_err(|e| e.to_string())?,
                    };
                    Ok::<_, String>((repo, snapshot))
                })();
                let (mut repo, snapshot) = match opened {
                    Ok(value) => value,
                    Err(e) => {
                        let _ = events.send(StoreEvent::Loaded(Err(e)));
                        return;
                    }
                };
                if events.send(StoreEvent::Loaded(Ok(snapshot))).is_err() {
                    return;
                }
                while let Ok(request) = commands.recv() {
                    match request {
                        Request::Close => break,
                        Request::Commit(g, w) => {
                            let result = repo
                                .save(Some(g), &w)
                                .map(|s| s.generation)
                                .map_err(|e| e.to_string());
                            if events.send(StoreEvent::Committed(result)).is_err() {
                                break;
                            }
                        }
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            tx,
            rx,
            thread: Some(thread),
            disconnected: false,
        })
    }
    fn stop(&mut self) -> Result<(), String> {
        if let Some(thread) = self.thread.take() {
            let _ = self.tx.send(Request::Close);
            thread
                .join()
                .map_err(|_| "Workspace worker stopped unexpectedly".to_owned())?;
        }
        Ok(())
    }
}
impl Persistence for Worker {
    fn poll(&mut self) -> Option<StoreEvent> {
        match self.rx.try_recv() {
            Ok(e) => Some(e),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) if !self.disconnected => {
                self.disconnected = true;
                Some(StoreEvent::Stopped("Workspace worker disconnected".into()))
            }
            Err(_) => None,
        }
    }
    fn commit(&mut self, g: u64, w: Workspace) -> Result<(), String> {
        self.tx
            .send(Request::Commit(g, w))
            .map_err(|_| "Workspace worker disconnected".into())
    }
    fn finish(&mut self) -> Vec<StoreEvent> {
        let result = self.stop();
        let mut events: Vec<_> = self.rx.try_iter().collect();
        if let Err(e) = result {
            events.push(StoreEvent::Stopped(e));
        }
        self.disconnected = true;
        events
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
pub fn default_directory() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("XDG_STATE_HOME") {
        let path = PathBuf::from(path);
        if !path.is_absolute() {
            return Err("XDG_STATE_HOME must be absolute".into());
        }
        return Ok(path.join("razinux"));
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or("A user state directory is unavailable")?;
    Ok(home.join(".local/state/razinux"))
}
/// Creates only the application state directory; never changes an existing
/// directory's permissions or adopts a symlink.
pub fn prepare_directory(path: &Path) -> Result<(), String> {
    if !path.is_absolute() {
        return Err("Workspace state directory must be absolute".into());
    }
    if !path.exists() {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(path)
            .map_err(|e| e.to_string())?;
    }
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_dir() || meta.file_type().is_symlink() || meta.permissions().mode() & 0o077 != 0 {
        return Err("Workspace state directory must be a private directory, not a symlink".into());
    }
    Ok(())
}
