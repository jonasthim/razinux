use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::{NAGA_PRO_WIRED_PID, UsbConnection},
    ipc::{SideButtonApplyDraft, SideButtonApplyOutcome, SideButtonApplyScope},
};
use razinux_protocol::naga_pro::wired_edit::ApplyError;
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

impl Target {
    pub(in crate::device_worker) fn apply_wired_side_button(
        &self,
        runtime: &Path,
        draft: &SideButtonApplyDraft,
    ) -> SideButtonApplyOutcome {
        if self.product_id != NAGA_PRO_WIRED_PID {
            return before_write("Side-button Apply requires the wired Naga Pro connection");
        }
        let Some(edit) = draft.plan() else {
            return before_write("Invalid side-button assignment draft");
        };
        let (_, parent, mut session) = match self.open(runtime) {
            Ok(open) => open,
            Err(error) => return before_write(&error),
        };
        match session.apply_wired_side_button_edit(&parent, &edit) {
            Ok(()) => SideButtonApplyOutcome::Verified {
                button: draft.button,
                layer: draft.layer,
                assignment: draft.target,
            },
            Err(ApplyError::BeforeWrite(error)) => before_write(&format!("{error:?}")),
            Err(ApplyError::BaselineChanged) => SideButtonApplyOutcome::BaselineChanged {},
            Err(ApplyError::Unconfirmed(error)) => unconfirmed(&format!("{error:?}")),
        }
    }
}

pub(crate) fn apply_naga_side_button(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    draft: &SideButtonApplyDraft,
    cancel: &AtomicBool,
) -> SideButtonApplyOutcome {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !SideButtonApplyScope::for_connection(connection).permits(*draft) {
        return before_write("Side-button Apply is unavailable for this assignment and connection");
    }
    let target = match Target::from_connection(connection) {
        Ok(target) => target,
        Err(error) => return before_write(&error),
    };
    if cancel.load(Ordering::Acquire) {
        return before_write("Side-button Apply cancelled before dispatch");
    }
    let mut worker = match start_worker(pool, connection, deadline, cancel) {
        Ok(worker) => worker,
        Err(error) => return before_write(&error),
    };
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return before_write("Side-button Apply cancelled or expired before dispatch");
    }
    match exchange_until(
        &mut worker,
        &Operation::ApplyWiredSideButton {
            target,
            runtime: runtime.into(),
            draft: *draft,
        },
        deadline,
        cancel,
    ) {
        Ok(Reply::SideButtonApplied { outcome }) if draft.accepts_outcome(&outcome) => {
            match worker.finish_one_shot(deadline, cancel) {
                Ok(()) => outcome,
                Err(error) => unconfirmed(&error.to_string()),
            }
        }
        Ok(_) => unconfirmed("Invalid side-button assignment readback from the worker"),
        Err(error) => unconfirmed(&error),
    }
}

fn before_write(message: &str) -> SideButtonApplyOutcome {
    SideButtonApplyOutcome::BeforeWrite {
        message: message.chars().take(256).collect(),
    }
}

fn unconfirmed(message: &str) -> SideButtonApplyOutcome {
    SideButtonApplyOutcome::Unconfirmed {
        message: message.chars().take(256).collect(),
    }
}
