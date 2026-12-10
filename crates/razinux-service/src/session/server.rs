use super::{
    FRAME_TIMEOUT, MAX_CLIENTS,
    deadline::Deadline,
    endpoint::{Endpoint, peer},
};
use crate::wire::{read_message, write_message};
use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use razinux_core::{ProfileId, ipc::*};
use std::{
    io::{self, Write},
    os::{fd::AsFd, unix::net::UnixStream},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread::{self, JoinHandle},
    time::Instant,
};
#[derive(Clone)]
pub struct Shutdown {
    stopped: Arc<AtomicBool>,
    wake: Arc<UnixStream>,
    active: Arc<AtomicUsize>,
}
impl Shutdown {
    pub fn stop(&self) -> io::Result<()> {
        if self.stopped.swap(true, Ordering::AcqRel) {
            return Ok(());
        }
        let mut wake = &*self.wake;
        match wake.write(&[1]) {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(()),
            Err(e) => Err(e),
        }
    }
    pub fn active_connections(&self) -> usize {
        self.active.load(Ordering::Acquire)
    }
}
struct Lease(Arc<AtomicUsize>);
impl Drop for Lease {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}
pub struct Server {
    // Stop owned discovery before releasing the endpoint for another service.
    _inventory_monitor: Option<crate::inventory::Monitor>,
    inventory: super::inventory::Access,
    recording: super::recording::Access,
    endpoint: Endpoint,
    stop: Shutdown,
    wake: UnixStream,
    instance: ProfileId,
    started: Instant,
    workspace: Option<Arc<super::workspace::Store>>,
}
impl Server {
    pub fn bind(runtime: &Path) -> io::Result<Self> {
        let endpoint = Endpoint::bind(runtime)?;
        let (send, wake) = UnixStream::pair()?;
        send.set_nonblocking(true)?;
        wake.set_nonblocking(true)?;
        Ok(Self {
            _inventory_monitor: None,
            inventory: super::inventory::Access::new(crate::inventory::Reader::disabled()),
            recording: super::recording::Access::default(),
            endpoint,
            stop: Shutdown {
                stopped: Arc::new(AtomicBool::new(false)),
                wake: Arc::new(send),
                active: Arc::new(AtomicUsize::new(0)),
            },
            wake,
            instance: ProfileId::new_v4(),
            started: Instant::now(),
            workspace: None,
        })
    }
    pub fn bind_state(runtime: &Path, state: &Path) -> io::Result<Self> {
        let mut server = Self::bind(runtime)?;
        let (owner, repository) = super::state::Owner::open(state)?;
        server.workspace = Some(Arc::new(super::workspace::Store::owned(repository, owner)));
        Ok(server)
    }
    pub fn with_workspace(mut self, repository: crate::workspace_repository::Repository) -> Self {
        self.workspace = Some(Arc::new(super::workspace::Store::new(repository)));
        self
    }
    pub fn with_inventory(mut self, monitor: crate::inventory::Monitor) -> Self {
        self.inventory = super::inventory::Access::new(monitor.reader());
        self._inventory_monitor = Some(monitor);
        self
    }
    pub fn socket_path(&self) -> PathBuf {
        self.endpoint.display()
    }
    pub fn with_recording(mut self, provider: Arc<dyn crate::recording::Provider>) -> Self {
        self.recording = super::recording::Access::new(provider);
        self
    }
    pub fn shutdown_handle(&self) -> Shutdown {
        self.stop.clone()
    }
    pub fn run(self) -> io::Result<()> {
        let mut workers: Vec<JoinHandle<()>> = vec![];
        let result = (|| {
            while !self.stop.stopped.load(Ordering::Acquire) {
                let mut fds = [
                    PollFd::new(self.endpoint.listener.as_fd(), PollFlags::POLLIN),
                    PollFd::new(self.wake.as_fd(), PollFlags::POLLIN),
                ];
                match poll(&mut fds, PollTimeout::NONE) {
                    Ok(_) => {}
                    Err(nix::errno::Errno::EINTR) => continue,
                    Err(e) => return Err(e.into()),
                }
                if self.stop.stopped.load(Ordering::Acquire) {
                    break;
                }
                let mut index = 0;
                while index < workers.len() {
                    if workers[index].is_finished() {
                        workers
                            .swap_remove(index)
                            .join()
                            .map_err(|_| io::Error::other("Session worker panicked"))?;
                    } else {
                        index += 1;
                    }
                }
                let (stream, _) = match self.endpoint.listener.accept() {
                    Ok(pair) => pair,
                    Err(e)
                        if matches!(
                            e.kind(),
                            io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                        ) =>
                    {
                        continue;
                    }
                    Err(e) => return Err(e),
                };
                if peer(&stream).is_err() || workers.len() >= MAX_CLIENTS {
                    continue;
                }
                self.stop.active.fetch_add(1, Ordering::AcqRel);
                let lease = Lease(self.stop.active.clone());
                let stop = self.stop.clone();
                let instance = self.instance;
                let started = self.started;
                let workspace = self.workspace.clone();
                let inventory = self.inventory.clone();
                let recording = self.recording.clone();
                workers.push(
                    thread::Builder::new()
                        .name("razinux-session-peer".into())
                        .spawn(move || {
                            let _lease = lease;
                            serve(
                                stream, stop, instance, started, workspace, inventory, recording,
                            );
                        })?,
                );
            }
            Ok(())
        })();
        let _ = self.stop.stop();
        join_workers(workers)?;
        result
    }
}
fn join_workers(workers: Vec<JoinHandle<()>>) -> io::Result<()> {
    let mut failed = false;
    for worker in workers {
        if worker.join().is_err() {
            failed = true;
        }
    }
    if failed {
        Err(io::Error::other("Session worker panicked"))
    } else {
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)] // Each access port has separate per-peer ownership.
fn serve(
    mut stream: UnixStream,
    stop: Shutdown,
    instance: ProfileId,
    started: Instant,
    workspace: Option<Arc<super::workspace::Store>>,
    inventory: super::inventory::Access,
    recording: super::recording::Access,
) {
    let mut recording = super::recording::Session::new(recording);
    let mut inventory_reads = super::inventory::Session::new(inventory.clone());
    let workspace_ready = workspace.is_some();
    let workspace_directory = workspace.as_ref().and_then(|w| w.identity());
    let mut transfers = super::workspace::Session::new(workspace);
    while !stop.stopped.load(Ordering::Acquire) {
        let until = recording.frame_deadline(Instant::now() + FRAME_TIMEOUT);
        let request = match read_message::<Request>(&mut Deadline::until(&mut stream, until)) {
            Ok(Some(r)) => r,
            _ => return,
        };
        let now = Instant::now();
        recording.expire(now);
        transfers.expire(now);
        inventory_reads.expire(now);
        let shutdown = request.version == VERSION && matches!(request.body, RequestBody::Shutdown);
        let body = if request.version != VERSION {
            ResponseBody::Error {
                code: ErrorCode::UnsupportedVersion,
                message: "Unsupported session protocol version".into(),
            }
        } else if recording.live()
            && !matches!(
                &request.body,
                RequestBody::Ping
                    | RequestBody::Status
                    | RequestBody::Shutdown
                    | RequestBody::RecordingSources {}
                    | RequestBody::RecordingSource { .. }
                    | RequestBody::RecordingStart { .. }
                    | RequestBody::RecordingStop { .. }
                    | RequestBody::RecordingPoll { .. }
                    | RequestBody::RecordingSteps { .. }
                    | RequestBody::RecordingCancel { .. }
            )
        {
            // SQLite, inventory and other unrelated work cannot occupy the
            // socket owner while it must retire a live input by its deadline.
            recording.reject_unrelated()
        } else {
            match request.body {
                RequestBody::Ping => ResponseBody::Pong { instance },
                RequestBody::Status => ResponseBody::Status(SessionStatus {
                    instance,
                    uptime_ms: started.elapsed().as_millis().min(u64::MAX as u128) as u64,
                    active_connections: stop.active_connections() as u16,
                    workspace_ready,
                    workspace_directory: workspace_directory.clone(),
                    device_control_ready: false,
                    inventory: inventory.reader.freeze().status,
                }),
                RequestBody::Shutdown => ResponseBody::ShutdownAccepted,
                operation @ (RequestBody::RecordingSources {}
                | RequestBody::RecordingSource { .. }
                | RequestBody::RecordingStart { .. }
                | RequestBody::RecordingStop { .. }
                | RequestBody::RecordingPoll { .. }
                | RequestBody::RecordingSteps { .. }
                | RequestBody::RecordingCancel { .. }) => {
                    recording.handle(operation, &stop.stopped)
                }
                operation @ (RequestBody::InventoryBeginRead {}
                | RequestBody::InventoryRead { .. }
                | RequestBody::InventoryRefresh {}) => inventory_reads.handle(operation, now),
                operation => transfers.handle(operation, now),
            }
        };
        let until = recording.frame_deadline(Instant::now() + FRAME_TIMEOUT);
        let result = write_message(
            &mut Deadline::until(&mut stream, until),
            &Response {
                version: VERSION,
                request_id: request.request_id,
                body,
            },
        );
        if shutdown {
            let _ = stop.stop();
            return;
        }
        if result.is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shutdown_joins_every_owned_worker_even_when_one_panics() {
        let finished = Arc::new(AtomicBool::new(false));
        let observed = finished.clone();
        let failed = thread::spawn(|| panic!("deliberate test worker failure"));
        let delayed = thread::spawn(move || {
            thread::sleep(std::time::Duration::from_millis(25));
            observed.store(true, Ordering::Release);
        });
        assert!(join_workers(vec![failed, delayed]).is_err());
        assert!(finished.load(Ordering::Acquire));
    }
}
