use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
    wired_slot_one,
};
use razinux_core::{inventory::UsbConnection, ipc::NagaEffectsObservation};
use razinux_protocol::naga_pro::{Query, Response, WIRED_PRODUCT_ID, effects};
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

pub(crate) fn observe_effects(
    product_id: u16,
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<NagaEffectsObservation, String> {
    if product_id != WIRED_PRODUCT_ID {
        return Err("Effect reads require the measured wired Naga Pro connection".into());
    }
    wired_slot_one::observe("Lighting effects", query_device, |query_device| {
        let samples = effects::read(query_device).map_err(|error| error.to_string())?;
        Ok(NagaEffectsObservation { samples })
    })
}

impl Target {
    pub(in crate::device_worker) fn read_effects(
        &self,
        runtime: &Path,
    ) -> Result<NagaEffectsObservation, String> {
        if self.product_id != WIRED_PRODUCT_ID {
            return Err("Effect reads require the measured wired Naga Pro connection".into());
        }
        let (candidate, _, mut session) = self.open(runtime)?;
        let observation = observe_effects(self.product_id, |query| {
            self.verify(&candidate)?;
            session
                .query(query)
                .map_err(|error| format!("Effect observation failed: {error:?}"))
        })?;
        self.verify(&candidate)?;
        Ok(observation)
    }
}

pub(crate) fn read_naga_effects(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    cancel: &AtomicBool,
) -> Result<NagaEffectsObservation, String> {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.supports_naga_effect_read() || cancel.load(Ordering::Acquire) {
        return Err("Effect read is unavailable for this connection".into());
    }
    let target = Target::from_connection(connection)?;
    let mut worker = start_worker(pool, connection, deadline, cancel)?;
    let reply = exchange_until(
        &mut worker,
        &Operation::ReadEffects {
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
        return Err("Effect observation cancelled or expired".into());
    }
    match reply {
        Reply::Effects { observation } if observation.is_valid() => Ok(observation),
        _ => Err("Invalid effect observation from worker".into()),
    }
}
