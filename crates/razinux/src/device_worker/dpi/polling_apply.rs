use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::{NAGA_PRO_WIRED_PID, UsbConnection},
    ipc::{PollingApplyDraft, PollingApplyOutcome},
};
use razinux_protocol::naga_pro::wired_edit::ApplyError;
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

impl Target {
    pub(in crate::device_worker) fn apply_wired_polling(
        &self,
        runtime: &Path,
        draft: &PollingApplyDraft,
    ) -> PollingApplyOutcome {
        if self.product_id != NAGA_PRO_WIRED_PID {
            return before_write("Polling Apply requires the wired Naga Pro connection");
        }
        let Some(edit) = draft.plan() else {
            return before_write("The polling rate is unchanged");
        };
        let (_, parent, mut session) = match self.open(runtime) {
            Ok(open) => open,
            Err(error) => return before_write(&error),
        };
        match session.apply_wired_polling_edit(&parent, &edit) {
            Ok(rate) => PollingApplyOutcome::Verified { rate },
            Err(ApplyError::BeforeWrite(error)) => before_write(&format!("{error:?}")),
            Err(ApplyError::BaselineChanged) => PollingApplyOutcome::BaselineChanged {},
            Err(ApplyError::Unconfirmed(error)) => unconfirmed(&format!("{error:?}")),
        }
    }
}

pub(crate) fn apply_naga_polling(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    draft: &PollingApplyDraft,
    cancel: &AtomicBool,
) -> PollingApplyOutcome {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.is_naga_polling_lab_connection() {
        return before_write("Polling Apply requires the simulated wired Naga Pro connection");
    }
    let target = match Target::from_connection(connection) {
        Ok(target) => target,
        Err(error) => return before_write(&error),
    };
    if cancel.load(Ordering::Acquire) {
        return before_write("Polling Apply cancelled before dispatch");
    }
    let mut worker = match start_worker(pool, connection, deadline, cancel) {
        Ok(worker) => worker,
        Err(error) => return before_write(&error),
    };
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return before_write("Polling Apply cancelled or expired before dispatch");
    }
    match exchange_until(
        &mut worker,
        &Operation::ApplyWiredPolling {
            target,
            runtime: runtime.into(),
            draft: *draft,
        },
        deadline,
        cancel,
    ) {
        Ok(Reply::PollingApplied { outcome }) if draft.accepts_outcome(&outcome) => outcome,
        Ok(_) => unconfirmed("Invalid polling-rate readback from the worker"),
        Err(error) => unconfirmed(&error),
    }
}

fn before_write(message: &str) -> PollingApplyOutcome {
    PollingApplyOutcome::BeforeWrite {
        message: message.chars().take(256).collect(),
    }
}

fn unconfirmed(message: &str) -> PollingApplyOutcome {
    PollingApplyOutcome::Unconfirmed {
        message: message.chars().take(256).collect(),
    }
}
