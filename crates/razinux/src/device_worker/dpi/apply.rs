use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::{NAGA_PRO_WIRED_PID, UsbConnection},
    ipc::{DpiApplyDraft, DpiApplyOutcome, DpiStageBank},
};
use razinux_protocol::naga_pro::wired_edit::{ApplyError, WiredStageEdit};
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

impl Target {
    pub(in crate::device_worker) fn apply_wired(
        &self,
        runtime: &Path,
        baseline: &DpiStageBank,
        dpi: u16,
    ) -> DpiApplyOutcome {
        if self.product_id != NAGA_PRO_WIRED_PID {
            return before_write("DPI Apply requires the wired Naga Pro connection");
        }
        let edit = match WiredStageEdit::new(baseline, dpi) {
            Ok(edit) => edit,
            Err(error) => return before_write(format!("Invalid DPI draft: {error:?}")),
        };
        let (_, parent, mut session) = match self.open(runtime) {
            Ok(open) => open,
            Err(message) => return before_write(message),
        };
        match session.apply_wired_stage_edit(&parent, &edit) {
            Ok(bank) => DpiApplyOutcome::Verified { bank },
            Err(ApplyError::BeforeWrite(error)) => before_write(format!("{error:?}")),
            Err(ApplyError::BaselineChanged) => DpiApplyOutcome::BaselineChanged {},
            Err(ApplyError::Unconfirmed(error)) => unconfirmed(format!("{error:?}")),
        }
    }
}

pub(crate) fn apply_naga_dpi(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    draft: &DpiApplyDraft,
    cancel: &AtomicBool,
) -> DpiApplyOutcome {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.is_naga_dpi_lab_connection() {
        return before_write("This lab build accepts only the simulated USB controller");
    }
    let target = match Target::from_connection(connection) {
        Ok(target) if target.product_id == NAGA_PRO_WIRED_PID => target,
        _ => return before_write("DPI Apply requires the wired Naga Pro connection"),
    };
    if cancel.load(Ordering::Acquire) {
        return before_write("DPI Apply cancelled before dispatch");
    }
    let mut worker = match start_worker(pool, connection, deadline, cancel) {
        Ok(worker) => worker,
        Err(message) => return before_write(message),
    };
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return before_write("DPI Apply cancelled or expired before dispatch");
    }
    match exchange_until(
        &mut worker,
        &Operation::ApplyWiredDpi {
            target,
            runtime: runtime.into(),
            baseline: draft.baseline.clone(),
            dpi: draft.dpi,
        },
        deadline,
        cancel,
    ) {
        Ok(Reply::DpiApplied { outcome }) if draft.accepts_outcome(&outcome) => outcome,
        Ok(_) => unconfirmed("Invalid DPI Apply reply from worker"),
        Err(message) => unconfirmed(message),
    }
}

fn before_write(message: impl AsRef<str>) -> DpiApplyOutcome {
    DpiApplyOutcome::BeforeWrite {
        message: message.as_ref().chars().take(256).collect(),
    }
}
fn unconfirmed(message: impl AsRef<str>) -> DpiApplyOutcome {
    DpiApplyOutcome::Unconfirmed {
        message: message.as_ref().chars().take(256).collect(),
    }
}
