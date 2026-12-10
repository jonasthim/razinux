//! One explicit DPI read per peer. The provider owns a bounded, cancellable
//! hardware worker. A terminal result can only be collected for its connection.
use super::{Client, FRAME_TIMEOUT};
use crate::inventory::Reader;
use razinux_core::{
    ProfileId,
    inventory::{InventoryPhase, UsbConnection, UsbConnectionId},
    ipc::{DpiObservation, ErrorCode, RequestBody, ResponseBody},
};
use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

type ResultData = Result<DpiObservation, String>;
pub(super) type Provider = Arc<dyn Fn(&UsbConnection, &AtomicBool) -> ResultData + Send + Sync>;
const RESULT_LIFETIME: Duration = Duration::from_secs(15);

#[derive(Default)]
pub(super) struct Session {
    job: Option<Job>,
}

struct Job {
    id: ProfileId,
    target: UsbConnection,
    inventory_revision: u64,
    expires: Instant,
    cancel: Arc<AtomicBool>,
    worker: Option<JoinHandle<ResultData>>,
}

impl Job {
    fn is_finished(&self) -> bool {
        self.worker.as_ref().expect("active DPI read").is_finished()
    }

    fn cancel_if_expired(&self, now: Instant) -> bool {
        let expired = now >= self.expires;
        if expired {
            self.cancel.store(true, Ordering::Release);
        }
        expired
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn error(code: ErrorCode, message: impl Into<String>) -> ResponseBody {
    ResponseBody::Error {
        code,
        message: message.into(),
    }
}

impl Session {
    pub fn start(
        &mut self,
        connection: UsbConnectionId,
        inventory: &Reader,
        provider: Option<&Provider>,
    ) -> ResponseBody {
        let now = Instant::now();
        if let Some(job) = &self.job {
            job.cancel_if_expired(now);
            if !job.cancel.load(Ordering::Acquire) || !job.is_finished() {
                return error(
                    ErrorCode::Busy,
                    "A DPI read is already active on this connection",
                );
            }
            self.job = None;
        }
        let Some(provider) = provider.cloned() else {
            return error(ErrorCode::Unavailable, "Native DPI reads are disabled");
        };
        let snapshot = inventory.freeze();
        let inventory_revision = snapshot.status.revision;
        let target = match snapshot.resolve_connection(connection) {
            Ok(target) if target.supports_naga_dpi_read() => target,
            Ok(_) => {
                return error(
                    ErrorCode::Unavailable,
                    "DPI reads are unavailable for this USB connection",
                );
            }
            Err(e) => return error(ErrorCode::Unavailable, e.to_string()),
        };
        let selected = target.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let stopping = cancel.clone();
        match thread::Builder::new()
            .name("razinux-dpi-read".into())
            .spawn(move || provider(&selected, &stopping))
        {
            Ok(worker) => {
                let id = ProfileId::new_v4();
                self.job = Some(Job {
                    id,
                    target,
                    inventory_revision,
                    expires: now + RESULT_LIFETIME,
                    cancel,
                    worker: Some(worker),
                });
                ResponseBody::DpiReadStarted {
                    connection,
                    job: id,
                }
            }
            Err(e) => error(ErrorCode::Unavailable, e.to_string()),
        }
    }

    pub fn poll(
        &mut self,
        connection: UsbConnectionId,
        id: ProfileId,
        inventory: &Reader,
    ) -> ResponseBody {
        let Some(job) = &mut self.job else {
            return error(ErrorCode::InvalidRequest, "No active DPI read");
        };
        if job.id != id || job.target.handle != connection {
            return error(
                ErrorCode::InvalidRequest,
                "DPI read identity does not match",
            );
        }
        if job.cancel_if_expired(Instant::now()) {
            return error(ErrorCode::Expired, "DPI read expired");
        }
        let finished = job.is_finished();
        let snapshot = inventory.freeze();
        let revision = snapshot.status.revision;
        if job.cancel.load(Ordering::Acquire)
            || snapshot.status.phase != InventoryPhase::Ready
            || (revision != job.inventory_revision
                && !snapshot
                    .resolve_connection(connection)
                    .is_ok_and(|current| current == job.target))
        {
            // Keep ownership until the worker exits. A poll must not join an
            // in-flight device operation on the IPC thread.
            job.cancel.store(true, Ordering::Release);
            return error(
                ErrorCode::Unavailable,
                "USB connection changed during the DPI read",
            );
        }
        job.inventory_revision = revision;
        if !finished {
            return ResponseBody::DpiReadStatus {
                connection,
                job: id,
                observation: None,
            };
        }
        let mut job = self.job.take().expect("active DPI read");
        match job.worker.take().expect("active DPI read").join() {
            Ok(Ok(data)) if data.is_valid() => ResponseBody::DpiReadStatus {
                connection,
                job: id,
                observation: Some(data),
            },
            Ok(Ok(_)) => error(ErrorCode::Unavailable, "Invalid DPI observation"),
            Ok(Err(message)) => error(
                ErrorCode::Unavailable,
                message.chars().take(512).collect::<String>(),
            ),
            Err(_) => error(
                ErrorCode::Unavailable,
                "DPI read worker stopped unexpectedly",
            ),
        }
    }
}

impl Client {
    /// Start and poll on the same socket. Each call waits for an IPC reply only.
    pub fn start_dpi_read(&mut self, connection: UsbConnectionId) -> io::Result<ProfileId> {
        match self.request_with_budget(RequestBody::DpiReadStart { connection }, FRAME_TIMEOUT)? {
            ResponseBody::DpiReadStarted {
                connection: target,
                job,
            } if target == connection && !job.is_nil() => Ok(job),
            _ => self.reject("Unexpected DPI read acknowledgement"),
        }
    }

    pub fn poll_dpi_read(
        &mut self,
        connection: UsbConnectionId,
        job: ProfileId,
    ) -> io::Result<Option<DpiObservation>> {
        match self
            .request_with_budget(RequestBody::DpiReadPoll { connection, job }, FRAME_TIMEOUT)?
        {
            ResponseBody::DpiReadStatus {
                connection: target,
                job: id,
                observation,
            } if target == connection
                && id == job
                && observation.as_ref().is_none_or(DpiObservation::is_valid) =>
            {
                Ok(observation)
            }
            _ => self.reject("Invalid DPI read response"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_core::inventory::{UsbGeneration, UsbParent};

    #[test]
    fn expired_read_returns_without_joining_and_holds_its_slot_until_exit() {
        let connection = UsbConnectionId::new_v4();
        let id = ProfileId::new_v4();
        // Expiry is independent of device type and takes precedence over lookup.
        let target = UsbConnection {
            handle: connection,
            parent: UsbParent {
                generation: UsbGeneration {
                    sysfs_path: Vec::new(),
                    device: 0,
                    inode: 0,
                    changed: 0,
                    changed_ns: 0,
                },
                vendor_id: 0,
                product_id: 0,
                product: None,
            },
            endpoints: vec![],
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let (release, gate) = std::sync::mpsc::channel();
        let worker = thread::spawn(move || {
            let _ = gate.recv_timeout(Duration::from_secs(2));
            Err("finished".into())
        });
        let mut session = Session {
            job: Some(Job {
                id,
                target,
                inventory_revision: 0,
                expires: Instant::now(),
                cancel: cancel.clone(),
                worker: Some(worker),
            }),
        };
        let inventory = Reader::disabled();
        assert!(matches!(
            session.poll(connection, id, &inventory),
            ResponseBody::Error {
                code: ErrorCode::Expired,
                ..
            }
        ));
        assert!(cancel.load(Ordering::Acquire));
        assert!(matches!(
            session.start(connection, &inventory, None),
            ResponseBody::Error {
                code: ErrorCode::Busy,
                ..
            }
        ));
        release.send(()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        while !session.job.as_ref().unwrap().is_finished() {
            assert!(Instant::now() < deadline);
            thread::yield_now();
        }
        assert!(matches!(
            session.start(connection, &inventory, None),
            ResponseBody::Error {
                code: ErrorCode::Unavailable,
                ..
            }
        ));
        assert!(session.job.is_none());
    }
}
