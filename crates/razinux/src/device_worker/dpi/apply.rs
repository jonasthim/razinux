use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::UsbConnection,
    ipc::{DpiApplyDraft, DpiApplyOutcome},
};
use razinux_protocol::naga_pro::wired_edit::ApplyError;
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
        draft: &DpiApplyDraft,
    ) -> DpiApplyOutcome {
        #[cfg(feature = "viper-dpi-write-lab")]
        if self.product_id == razinux_core::inventory::VIPER_MINI_PID {
            let edit = match draft.viper_plan() {
                Ok(edit) => edit,
                Err(error) => {
                    return before_write(format!("Invalid Viper Mini DPI draft: {error:?}"));
                }
            };
            let (candidate, parent, mut session) = match self.open(runtime) {
                Ok(open) => open,
                Err(error) => return before_write(error),
            };
            return match session.apply_pinned_viper_stage_edit(&parent, &edit) {
                Ok(bank) => match self.verify(&candidate) {
                    Ok(_) => DpiApplyOutcome::Verified { bank },
                    Err(error) => unconfirmed(error),
                },
                Err(error) => apply_error(error),
            };
        }
        #[cfg(feature = "naga-dpi-wired")]
        if self.product_id == razinux_core::inventory::NAGA_PRO_WIRED_PID
            && self.generation.sysfs_path.starts_with(b"/sys/devices/pci")
        {
            let Ok(edit) = draft.wired_dpi_plan() else {
                return before_write(
                    "The wired Naga supports a coupled edit of the selected stage",
                );
            };
            let (candidate, parent, mut session) = match self.open(runtime) {
                Ok(open) => open,
                Err(message) => return before_write(message),
            };
            return match session.apply_wired_active_dpi(&parent, &edit) {
                Ok(bank) => match self.verify(&candidate) {
                    Ok(_) => DpiApplyOutcome::Verified { bank },
                    Err(error) => unconfirmed(error),
                },
                Err(error) => apply_error(error),
            };
        }
        #[cfg(feature = "naga-dpi-write-lab")]
        if self.product_id == razinux_core::inventory::NAGA_PRO_WIRED_PID {
            let edit = match draft.plan() {
                Ok(edit) => edit,
                Err(error) => return before_write(format!("Invalid DPI draft: {error:?}")),
            };
            let (_, parent, mut session) = match self.open(runtime) {
                Ok(open) => open,
                Err(message) => return before_write(message),
            };
            return match session.apply_wired_stage_edit(&parent, &edit) {
                Ok(bank) => DpiApplyOutcome::Verified { bank },
                Err(error) => apply_error(error),
            };
        }
        before_write("DPI Apply is unavailable for this connection")
    }
}

fn apply_error(error: ApplyError<razinux_platform::hid::DiagnosticError>) -> DpiApplyOutcome {
    match error {
        ApplyError::BeforeWrite(error) => before_write(format!("{error:?}")),
        ApplyError::BaselineChanged => DpiApplyOutcome::BaselineChanged {},
        ApplyError::Unconfirmed(error) => unconfirmed(format!("{error:?}")),
    }
}

fn admits_dpi_draft(connection: &UsbConnection, _draft: &DpiApplyDraft) -> bool {
    #[cfg(feature = "naga-dpi-wired")]
    if connection.is_naga_dpi_wired_connection() {
        return _draft.wired_dpi_plan().is_ok();
    }
    #[cfg(feature = "naga-dpi-write-lab")]
    if connection.is_naga_dpi_lab_connection() {
        return true;
    }
    #[cfg(feature = "viper-dpi-write-lab")]
    if connection.is_viper_dpi_lab_connection() {
        return true;
    }
    false
}

pub(crate) fn apply_mouse_dpi(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    draft: &DpiApplyDraft,
    cancel: &AtomicBool,
) -> DpiApplyOutcome {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !admits_dpi_draft(connection, draft) {
        return before_write("DPI Apply is unavailable for this draft and connection");
    }
    let target = match Target::bind(connection) {
        Ok(target) => target,
        Err(error) => return before_write(error),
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
            draft: draft.clone(),
        },
        deadline,
        cancel,
    ) {
        Ok(Reply::DpiApplied { outcome }) if draft.accepts_outcome(&outcome) => {
            #[cfg(any(feature = "naga-dpi-wired", feature = "viper-dpi-write-lab"))]
            {
                let one_shot = cfg!(feature = "viper-dpi-write-lab")
                    && connection.parent.product_id == razinux_core::inventory::VIPER_MINI_PID;
                #[cfg(feature = "naga-dpi-wired")]
                let one_shot = one_shot || connection.is_naga_dpi_wired_connection();
                if one_shot && let Err(error) = worker.finish_one_shot(deadline, cancel) {
                    return unconfirmed(error.to_string());
                }
            }
            outcome
        }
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
