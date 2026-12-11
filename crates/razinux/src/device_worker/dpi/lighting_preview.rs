use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::UsbConnection,
    ipc::{LightingPreviewOutcome, PreviewStep},
};
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

const PREVIEW_HOLD: Duration = Duration::from_millis(100);
// The worker can use a full batch of bounded feature-report readbacks before
// and after the frame. The peer expiry is not a hardware cleanup deadline.
const WORKER_BUDGET: Duration = Duration::from_secs(20);

impl Target {
    pub(in crate::device_worker) fn preview_wired_lighting(
        &self,
        runtime: &Path,
        colour: [u8; 3],
    ) -> LightingPreviewOutcome {
        let (_, parent, mut session) = match self.open(runtime) {
            Ok(open) => open,
            Err(message) => return before_write(message),
        };
        match session.preview_wired_static(&parent, colour, PREVIEW_HOLD) {
            Ok(attempt) => LightingPreviewOutcome::Attempted {
                stream: step(attempt.stream),
                reset: step(attempt.reset),
                restored: step(attempt.restored),
            },
            Err(error) => before_write(format!("{error:?}")),
        }
    }
}

pub(crate) fn preview_naga_lighting(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    colour: [u8; 3],
    cancel: &AtomicBool,
) -> LightingPreviewOutcome {
    if !connection.is_naga_lighting_lab_connection() {
        return before_write("Lighting preview requires the simulated wired Naga Pro");
    }
    if cancel.load(Ordering::Acquire) {
        return before_write("Lighting preview cancelled before dispatch");
    }
    let target = match Target::from_connection(connection) {
        Ok(target) => target,
        Err(message) => return before_write(message),
    };
    let deadline = Instant::now() + WORKER_BUDGET;
    let mut worker = match start_worker(pool, connection, deadline, cancel) {
        Ok(worker) => worker,
        Err(message) => return before_write(message),
    };
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return before_write("Lighting preview cancelled or expired before dispatch");
    }
    // The pair of worker and device locks stays owned through cleanup after
    // dispatch, even if the request socket closes or its result expires.
    let wait_through_cleanup = AtomicBool::new(false);
    match exchange_until(
        &mut worker,
        &Operation::PreviewWiredLighting {
            target,
            runtime: runtime.into(),
            colour,
        },
        deadline,
        &wait_through_cleanup,
    ) {
        Ok(Reply::LightingPreviewed { outcome }) if outcome.is_valid() => outcome,
        Ok(_) => unconfirmed("Invalid lighting preview reply from worker"),
        Err(message) => unconfirmed(message),
    }
}

fn step<E: std::fmt::Debug>(result: Result<(), E>) -> PreviewStep {
    match result {
        Ok(()) => PreviewStep::Completed {},
        Err(error) => PreviewStep::Failed {
            message: bounded(&format!("{error:?}")),
        },
    }
}

fn before_write(message: impl AsRef<str>) -> LightingPreviewOutcome {
    LightingPreviewOutcome::BeforeWrite {
        message: bounded(message.as_ref()),
    }
}

fn unconfirmed(message: impl AsRef<str>) -> LightingPreviewOutcome {
    LightingPreviewOutcome::Unconfirmed {
        message: bounded(message.as_ref()),
    }
}

fn bounded(message: &str) -> String {
    message.chars().take(256).collect()
}
