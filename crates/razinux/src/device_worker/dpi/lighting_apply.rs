use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::{NAGA_PRO_RECEIVER_PID, NAGA_PRO_WIRED_PID, UsbConnection},
    ipc::{BrightnessTarget, LightingApplyDraft, LightingApplyOutcome},
};
use razinux_protocol::naga_pro::wired_edit::ApplyError;
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

impl Target {
    pub(in crate::device_worker) fn apply_lighting(
        &self,
        runtime: &Path,
        draft: &LightingApplyDraft,
    ) -> LightingApplyOutcome {
        let model = match self.product_id {
            #[cfg(feature = "naga-wired-brightness-trial")]
            NAGA_PRO_WIRED_PID if self.generation.sysfs_path.starts_with(b"/sys/devices/pci") => {
                BrightnessTarget::NagaProWheelTrial
            }
            NAGA_PRO_WIRED_PID => BrightnessTarget::NagaPro,
            NAGA_PRO_RECEIVER_PID => BrightnessTarget::NagaProReceiver,
            #[cfg(feature = "viper-lighting-write-lab")]
            razinux_core::inventory::VIPER_MINI_PID => BrightnessTarget::ViperMini,
            _ => return before_write("Brightness Apply requires a supported mouse"),
        };
        let edit = match draft.plan(model) {
            Ok(edit) => edit,
            Err(error) => return before_write(format!("Invalid brightness draft: {error:?}")),
        };
        let (_, parent, mut session) = match self.open(runtime) {
            Ok(open) => open,
            Err(message) => return before_write(message),
        };
        let outcome = match model {
            #[cfg(feature = "naga-wired-brightness-trial")]
            BrightnessTarget::NagaProWheelTrial => {
                session.apply_naga_brightness_edit(&parent, &edit)
            }
            BrightnessTarget::NagaPro | BrightnessTarget::NagaProReceiver => {
                session.apply_naga_brightness_edit(&parent, &edit)
            }
            #[cfg(feature = "viper-lighting-write-lab")]
            BrightnessTarget::ViperMini => {
                session.apply_pinned_viper_brightness_edit(&parent, &edit)
            }
            #[cfg(not(feature = "viper-lighting-write-lab"))]
            BrightnessTarget::ViperMini => {
                return before_write("Viper Mini brightness Apply is disabled");
            }
        };
        match outcome {
            Ok(observation) => LightingApplyOutcome::Verified { observation },
            Err(ApplyError::BeforeWrite(error)) => before_write(format!("{error:?}")),
            Err(ApplyError::BaselineChanged) => LightingApplyOutcome::BaselineChanged {},
            Err(ApplyError::Unconfirmed(error)) => unconfirmed(format!("{error:?}")),
        }
    }
}

pub(crate) fn apply_mouse_lighting(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    draft: &LightingApplyDraft,
    cancel: &AtomicBool,
) -> LightingApplyOutcome {
    let deadline = Instant::now() + Duration::from_secs(8);
    let Some(model) = connection.lighting_apply_target() else {
        return before_write("Brightness Apply is unavailable for this connection");
    };
    let target = match Target::bind(connection) {
        Ok(target) => target,
        Err(message) => return before_write(message),
    };
    if cancel.load(Ordering::Acquire) {
        return before_write("Lighting Apply cancelled before dispatch");
    }
    let mut worker = match start_worker(pool, connection, deadline, cancel) {
        Ok(worker) => worker,
        Err(message) => return before_write(message),
    };
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return before_write("Lighting Apply cancelled or expired before dispatch");
    }
    match exchange_until(
        &mut worker,
        &Operation::ApplyLighting {
            target,
            runtime: runtime.into(),
            draft: draft.clone(),
        },
        deadline,
        cancel,
    ) {
        Ok(Reply::LightingApplied { outcome }) if draft.accepts_outcome(model, &outcome) => {
            match worker.finish_one_shot(deadline, cancel) {
                Ok(()) => outcome,
                Err(error) => unconfirmed(error.to_string()),
            }
        }
        Ok(_) => unconfirmed("Invalid lighting Apply reply from worker"),
        Err(message) => unconfirmed(message),
    }
}

fn before_write(message: impl AsRef<str>) -> LightingApplyOutcome {
    LightingApplyOutcome::BeforeWrite {
        message: message.as_ref().chars().take(256).collect(),
    }
}

fn unconfirmed(message: impl AsRef<str>) -> LightingApplyOutcome {
    LightingApplyOutcome::Unconfirmed {
        message: message.as_ref().chars().take(256).collect(),
    }
}
