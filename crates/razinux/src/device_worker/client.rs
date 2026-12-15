use super::protocol::{Operation, Reply};
use razinux_platform::hid::{ControlDevice, ControlToken};
use razinux_protocol::naga_pro::{Query, Response};
use razinux_service::isolated_worker::{ProcessWorker, WorkerPool};
use std::{
    path::Path,
    process::Command,
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};
pub(crate) struct Session {
    worker: Option<ProcessWorker>,
}
impl Session {
    pub(crate) fn open(candidate: &ControlDevice, runtime: &Path) -> Result<Self, String> {
        let expected = candidate.token();
        let command = command()?;
        let pool = WorkerPool::new(1).map_err(|e| e.to_string())?;
        let worker = pool
            .spawn(&expected.generation_key(), command)
            .map_err(|e| e.to_string())?;
        Self::from_worker(worker, &expected, runtime)
    }
    pub(super) fn from_worker(
        worker: ProcessWorker,
        expected: &ControlToken,
        runtime: &Path,
    ) -> Result<Self, String> {
        let mut session = Self {
            worker: Some(worker),
        };
        match session.request(&Operation::Hello {})? {
            Reply::Hello {
                parent_pid,
                termination_guard: true,
            } if parent_pid == std::process::id() => {}
            _ => return Err("Getter worker did not confirm its parent termination guard".into()),
        }
        match session.request(&Operation::Open {
            expected: expected.clone(),
            runtime: runtime.into(),
        })? {
            Reply::Ready {} => Ok(session),
            _ => Err("Getter worker did not confirm initialisation".into()),
        }
    }
    fn request(&mut self, request: &Operation) -> Result<Reply, String> {
        let result = (|| {
            let worker = self
                .worker
                .as_mut()
                .ok_or("Getter worker is no longer usable; do not replay uncertain operations")?;
            exchange_until(
                worker,
                request,
                Instant::now() + Duration::from_secs(2),
                &AtomicBool::new(false),
            )
        })();
        if result.is_err() {
            self.worker = None;
        }
        result
    }
    pub(crate) fn query(&mut self, query: Query) -> Result<Response, String> {
        match self.request(&Operation::Query { query })? {
            Reply::Data { value } if query.matches_response(&value) => Ok(value),
            _ => {
                self.worker = None;
                Err("Getter reply kind or selector did not match; worker invalidated".into())
            }
        }
    }
}

pub(super) fn command() -> Result<Command, String> {
    if razinux_platform::hid::current_user_id() == 0 {
        return Err("Run device workers as your ordinary desktop user".into());
    }
    let mut command = Command::new(crate::worker_executable().map_err(|e| e.to_string())?);
    command
        .arg("--internal-device-worker")
        .arg(std::process::id().to_string());
    Ok(command)
}
pub(super) fn exchange_until(
    worker: &mut ProcessWorker,
    request: &Operation,
    deadline: Instant,
    cancel: &AtomicBool,
) -> Result<Reply, String> {
    let bytes = serde_json::to_vec(request).map_err(|e| e.to_string())?;
    let reply = worker
        .exchange_until(&bytes, deadline, cancel)
        .map_err(|e| format!("Worker operation was not confirmed: {e}"))?;
    decode_reply(&reply)
}

#[cfg(feature = "naga-lighting-write-lab")]
pub(super) fn exchange_one_shot_until(
    worker: ProcessWorker,
    request: &Operation,
    deadline: Instant,
    cancel: &AtomicBool,
) -> Result<Reply, String> {
    let bytes = serde_json::to_vec(request).map_err(|e| e.to_string())?;
    let reply = worker
        .exchange_one_shot_until(&bytes, deadline, cancel)
        .map_err(|e| format!("Worker operation was not confirmed: {e}"))?;
    decode_reply(&reply)
}

fn decode_reply(reply: &[u8]) -> Result<Reply, String> {
    match serde_json::from_slice(reply)
        .map_err(|e| format!("Invalid typed worker response: {e}"))?
    {
        Reply::Failed { message } => Err(message),
        reply => Ok(reply),
    }
}
