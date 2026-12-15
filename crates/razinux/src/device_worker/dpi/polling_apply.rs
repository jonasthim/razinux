use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::UsbConnection,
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
        #[cfg(feature = "viper-polling-write-lab")]
        if self.product_id == razinux_core::inventory::VIPER_MINI_PID {
            use razinux_protocol::naga_pro::viper_polling_edit::ViperPollingEdit;
            let Some(edit) = ViperPollingEdit::new(draft.baseline, draft.target) else {
                return before_write("The polling rate is unchanged");
            };
            let (candidate, parent, mut session) = match self.open(runtime) {
                Ok(open) => open,
                Err(error) => return before_write(&error),
            };
            return match session.apply_pinned_viper_polling_edit(&parent, &edit) {
                Ok(rate) => match self.verify(&candidate) {
                    Ok(_) => PollingApplyOutcome::Verified { rate },
                    Err(error) => unconfirmed(&error),
                },
                Err(error) => apply_error(error),
            };
        }
        #[cfg(feature = "naga-polling-write-lab")]
        if self.product_id == razinux_core::inventory::NAGA_PRO_WIRED_PID {
            let Some(edit) = draft.plan() else {
                return before_write("The polling rate is unchanged");
            };
            let (_, parent, mut session) = match self.open(runtime) {
                Ok(open) => open,
                Err(error) => return before_write(&error),
            };
            return match session.apply_wired_polling_edit(&parent, &edit) {
                Ok(rate) => PollingApplyOutcome::Verified { rate },
                Err(error) => apply_error(error),
            };
        }
        before_write("Polling Apply is unavailable for this USB connection")
    }
}

fn apply_error(error: ApplyError<razinux_platform::hid::DiagnosticError>) -> PollingApplyOutcome {
    match error {
        ApplyError::BeforeWrite(error) => before_write(&format!("{error:?}")),
        ApplyError::BaselineChanged => PollingApplyOutcome::BaselineChanged {},
        ApplyError::Unconfirmed(error) => unconfirmed(&format!("{error:?}")),
    }
}

pub(crate) fn apply_mouse_polling(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    draft: &PollingApplyDraft,
    cancel: &AtomicBool,
) -> PollingApplyOutcome {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.is_mouse_polling_lab_connection() {
        return before_write("Polling Apply requires a supported simulated USB connection");
    }
    let target = match Target::bind(connection) {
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
        Ok(Reply::PollingApplied { outcome }) if draft.accepts_outcome(&outcome) => {
            match worker.finish_one_shot(deadline, cancel) {
                Ok(()) => outcome,
                Err(error) => unconfirmed(&error.to_string()),
            }
        }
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
