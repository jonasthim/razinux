use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::{NAGA_PRO_WIRED_PID, UsbConnection},
    ipc::{PowerApplyDraft, PowerApplyOutcome},
};
use razinux_protocol::naga_pro::wired_edit::ApplyError;
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

impl Target {
    pub(in crate::device_worker) fn apply_wired_power(
        &self,
        runtime: &Path,
        draft: &PowerApplyDraft,
    ) -> PowerApplyOutcome {
        if self.product_id != NAGA_PRO_WIRED_PID {
            return before_write("Power Apply requires the wired Naga Pro connection");
        }
        let Some(edit) = draft.plan() else {
            return before_write("The power draft is unchanged or outside the lab range");
        };
        let (_, parent, mut session) = match self.open(runtime) {
            Ok(open) => open,
            Err(error) => return before_write(&error),
        };
        match session.apply_wired_power_edit(&parent, &edit) {
            Ok(()) => PowerApplyOutcome::Verified {
                value: edit.target(),
            },
            Err(ApplyError::BeforeWrite(error)) => before_write(&format!("{error:?}")),
            Err(ApplyError::BaselineChanged) => PowerApplyOutcome::BaselineChanged {},
            Err(ApplyError::Unconfirmed(error)) => unconfirmed(&format!("{error:?}")),
        }
    }
}

pub(crate) fn apply_naga_power(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    draft: &PowerApplyDraft,
    cancel: &AtomicBool,
) -> PowerApplyOutcome {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.is_naga_power_lab_connection() {
        return before_write("Power Apply requires the simulated wired Naga Pro connection");
    }
    let target = match Target::from_connection(connection) {
        Ok(target) => target,
        Err(error) => return before_write(&error),
    };
    if cancel.load(Ordering::Acquire) {
        return before_write("Power Apply cancelled before dispatch");
    }
    let mut worker = match start_worker(pool, connection, deadline, cancel) {
        Ok(worker) => worker,
        Err(error) => return before_write(&error),
    };
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return before_write("Power Apply cancelled or expired before dispatch");
    }
    match exchange_until(
        &mut worker,
        &Operation::ApplyWiredPower {
            target,
            runtime: runtime.into(),
            draft: *draft,
        },
        deadline,
        cancel,
    ) {
        Ok(Reply::PowerApplied { outcome }) if draft.accepts_outcome(&outcome) => {
            match worker.finish_one_shot(deadline, cancel) {
                Ok(()) => outcome,
                Err(error) => unconfirmed(&error.to_string()),
            }
        }
        Ok(_) => unconfirmed("Invalid power setting readback from the worker"),
        Err(error) => unconfirmed(&error),
    }
}

fn before_write(message: &str) -> PowerApplyOutcome {
    PowerApplyOutcome::BeforeWrite {
        message: message.chars().take(256).collect(),
    }
}

fn unconfirmed(message: &str) -> PowerApplyOutcome {
    PowerApplyOutcome::Unconfirmed {
        message: message.chars().take(256).collect(),
    }
}
