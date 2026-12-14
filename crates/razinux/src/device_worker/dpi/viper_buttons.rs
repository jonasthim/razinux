use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::{UsbConnection, VIPER_MINI_PID},
    ipc::ViperButtonObservation,
};
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

impl Target {
    pub(in crate::device_worker) fn read_viper_buttons(
        &self,
        runtime: &Path,
    ) -> Result<ViperButtonObservation, String> {
        if self.product_id != VIPER_MINI_PID {
            return Err("Viper Mini button read requires the wired Viper Mini".into());
        }
        let (candidate, parent, mut session) = self.open(runtime)?;
        let observation = session.read_viper_buttons_in_lab(&parent)?;
        self.verify(&candidate)?;
        Ok(observation)
    }
}

pub(crate) fn read_viper_buttons(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    cancel: &AtomicBool,
) -> Result<ViperButtonObservation, String> {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.supports_viper_button_lab_read() || cancel.load(Ordering::Acquire) {
        return Err("Viper Mini button read is unavailable for this connection".into());
    }
    let target = Target::bind(connection)?;
    let mut worker = start_worker(pool, connection, deadline, cancel)?;
    let reply = exchange_until(
        &mut worker,
        &Operation::ReadViperButtons {
            target,
            runtime: runtime.into(),
        },
        deadline,
        cancel,
    )?;
    worker
        .finish_one_shot(deadline, cancel)
        .map_err(|error| error.to_string())?;
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return Err("Viper Mini button read cancelled or expired".into());
    }
    match reply {
        Reply::ViperButtons { observation } if observation.is_valid() => Ok(observation),
        _ => Err("Invalid Viper Mini button observation from worker".into()),
    }
}
