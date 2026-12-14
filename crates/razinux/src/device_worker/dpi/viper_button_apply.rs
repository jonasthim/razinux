use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::{UsbConnection, VIPER_MINI_PID},
    ipc::{ViperButtonApplyOutcome as Outcome, ViperButtonEdit},
};
use razinux_protocol::viper_buttons::edit::ApplyError;
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

impl Target {
    pub(in crate::device_worker) fn apply_viper_button(
        &self,
        runtime: &Path,
        edit: ViperButtonEdit,
    ) -> Outcome {
        if self.product_id != VIPER_MINI_PID {
            return before_write("Viper Mini Apply requires the wired Viper Mini");
        }
        let (candidate, parent, mut session) = match self.open(runtime) {
            Ok(open) => open,
            Err(error) => return before_write(&error),
        };
        match session.apply_pinned_viper_button_edit(&parent, edit) {
            Ok(report) => match self.verify(&candidate) {
                Ok(_) => Outcome::Verified { report },
                Err(error) => unconfirmed(&error),
            },
            Err(ApplyError::BeforeWrite(error)) => before_write(&format!("{error:?}")),
            Err(ApplyError::BaselineChanged) => Outcome::BaselineChanged {},
            Err(ApplyError::Unconfirmed(error)) => unconfirmed(&format!("{error:?}")),
        }
    }
}

pub(crate) fn apply_viper_button(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    edit: ViperButtonEdit,
    cancel: &AtomicBool,
) -> Outcome {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.supports_viper_button_lab_read() || cancel.load(Ordering::Acquire) {
        return before_write("Viper Mini Apply is unavailable for this connection");
    }
    let target = match Target::bind(connection) {
        Ok(target) => target,
        Err(error) => return before_write(&error),
    };
    let mut worker = match start_worker(pool, connection, deadline, cancel) {
        Ok(worker) => worker,
        Err(error) => return before_write(&error),
    };
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return before_write("Viper Mini Apply cancelled or expired before dispatch");
    }
    let reply = exchange_until(
        &mut worker,
        &Operation::ApplyViperButton {
            target,
            runtime: runtime.into(),
            edit,
        },
        deadline,
        cancel,
    );
    match reply {
        Ok(Reply::ViperButtonApplied { outcome }) if outcome.is_valid_for(edit) => {
            match worker.finish_one_shot(deadline, cancel) {
                Ok(()) => outcome,
                Err(error) => unconfirmed(&error.to_string()),
            }
        }
        Ok(_) => unconfirmed("Invalid Viper Mini assignment readback from the worker"),
        Err(error) => unconfirmed(&error),
    }
}

fn before_write(message: &str) -> Outcome {
    Outcome::BeforeWrite {
        message: message.chars().take(256).collect(),
    }
}

fn unconfirmed(message: &str) -> Outcome {
    Outcome::Unconfirmed {
        message: message.chars().take(256).collect(),
    }
}
