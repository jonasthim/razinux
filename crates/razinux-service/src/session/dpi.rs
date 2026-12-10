//! One explicit DPI read per peer. The provider owns a bounded, cancellable
//! hardware worker. A terminal result can only be collected for its connection.
use super::{Client, FRAME_TIMEOUT};
use crate::inventory::Reader;
use razinux_core::{
    ProfileId,
    inventory::{UsbConnection, UsbConnectionId},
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
    expires: Instant,
    cancel: Arc<AtomicBool>,
    worker: Option<JoinHandle<ResultData>>,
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
        if self.job.as_ref().is_some_and(|job| now >= job.expires) {
            self.job = None;
        }
        if self.job.is_some() {
            return error(
                ErrorCode::Busy,
                "A DPI read is already active on this connection",
            );
        }
        let Some(provider) = provider.cloned() else {
            return error(ErrorCode::Unavailable, "Native DPI reads are disabled");
        };
        let target = match inventory.resolve_connection(connection) {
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
        let Some(job) = &self.job else {
            return error(ErrorCode::InvalidRequest, "No active DPI read");
        };
        if job.id != id || job.target.handle != connection {
            return error(
                ErrorCode::InvalidRequest,
                "DPI read identity does not match",
            );
        }
        if Instant::now() >= job.expires {
            self.job = None;
            return error(ErrorCode::Expired, "DPI read expired");
        }
        if !job.worker.as_ref().expect("active DPI read").is_finished() {
            return ResponseBody::DpiReadStatus {
                connection,
                job: id,
                observation: None,
            };
        }
        let mut job = self.job.take().expect("active DPI read");
        if !inventory
            .resolve_connection(connection)
            .is_ok_and(|current| current == job.target)
        {
            return error(
                ErrorCode::Unavailable,
                "USB connection changed during the DPI read",
            );
        }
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
