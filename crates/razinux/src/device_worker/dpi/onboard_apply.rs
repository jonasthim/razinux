use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::{NAGA_PRO_WIRED_PID, UsbConnection},
    ipc::{OnboardApplyDraft, OnboardApplyOutcome},
};
use razinux_protocol::naga_pro::wired_edit::ApplyError;
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

impl Target {
    pub(in crate::device_worker) fn apply_wired_onboard(
        &self,
        runtime: &Path,
        draft: &OnboardApplyDraft,
    ) -> OnboardApplyOutcome {
        if self.product_id != NAGA_PRO_WIRED_PID {
            return before_write(
                "On-board profile selection requires the wired Naga Pro connection",
            );
        }
        let Some(edit) = draft.plan() else {
            return before_write(
                "The active and requested profile IDs must be different and nonzero",
            );
        };
        let (_, parent, mut session) = match self.open(runtime) {
            Ok(open) => open,
            Err(error) => return before_write(&error),
        };
        match session.select_wired_onboard_profile_in_lab(&parent, &edit) {
            Ok(()) => OnboardApplyOutcome::Verified {
                active_id: draft.target,
            },
            Err(ApplyError::BeforeWrite(error)) => before_write(&format!("{error:?}")),
            Err(ApplyError::BaselineChanged) => OnboardApplyOutcome::BaselineChanged {},
            Err(ApplyError::Unconfirmed(error)) => unconfirmed(&format!("{error:?}")),
        }
    }
}

pub(crate) fn apply_naga_onboard(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    draft: &OnboardApplyDraft,
    cancel: &AtomicBool,
) -> OnboardApplyOutcome {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.is_naga_onboard_lab_connection() {
        return before_write(
            "On-board profile selection requires the simulated wired Naga Pro connection",
        );
    }
    let target = match Target::from_connection(connection) {
        Ok(target) => target,
        Err(error) => return before_write(&error),
    };
    if cancel.load(Ordering::Acquire) {
        return before_write("On-board profile selection cancelled before dispatch");
    }
    let mut worker = match start_worker(pool, connection, deadline, cancel) {
        Ok(worker) => worker,
        Err(error) => return before_write(&error),
    };
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return before_write("On-board profile selection cancelled or expired before dispatch");
    }
    match exchange_until(
        &mut worker,
        &Operation::ApplyWiredOnboard {
            target,
            runtime: runtime.into(),
            draft: *draft,
        },
        deadline,
        cancel,
    ) {
        Ok(Reply::OnboardApplied { outcome }) if draft.accepts_outcome(&outcome) => outcome,
        Ok(_) => unconfirmed("Invalid on-board profile readback from the worker"),
        Err(error) => unconfirmed(&error),
    }
}

fn before_write(message: &str) -> OnboardApplyOutcome {
    OnboardApplyOutcome::BeforeWrite {
        message: message.chars().take(256).collect(),
    }
}

fn unconfirmed(message: &str) -> OnboardApplyOutcome {
    OnboardApplyOutcome::Unconfirmed {
        message: message.chars().take(256).collect(),
    }
}
