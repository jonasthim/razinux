use crate::device_worker::wired_slot_one;
use razinux_core::ipc::NagaLightingObservation;
use razinux_protocol::naga_pro::{Query, Response, lighting::read_slot_one};

pub(crate) fn observe_lighting(
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<NagaLightingObservation, String> {
    wired_slot_one::observe("Lighting", query_device, |query_device| {
        read_slot_one(query_device).map_err(|error| error.to_string())
    })
}

impl super::Target {
    pub(in crate::device_worker) fn read_lighting(
        &self,
        runtime: &std::path::Path,
    ) -> Result<NagaLightingObservation, String> {
        if self.product_id != razinux_core::inventory::NAGA_PRO_WIRED_PID {
            return Err("Lighting reads require the wired Naga Pro connection".into());
        }
        let (candidate, _, mut session) = self.open(runtime)?;
        let observation = observe_lighting(|query| {
            self.verify(&candidate)?;
            session
                .query(query)
                .map_err(|error| format!("Lighting observation failed: {error:?}"))
        })?;
        self.verify(&candidate)?;
        Ok(observation)
    }
}

pub(crate) fn read_naga_lighting(
    pool: &razinux_service::isolated_worker::WorkerPool,
    connection: &razinux_core::inventory::UsbConnection,
    runtime: &std::path::Path,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<NagaLightingObservation, String> {
    use super::{Target, start_worker};
    use crate::device_worker::{
        client::exchange_until,
        protocol::{Operation, Reply},
    };
    use std::{
        sync::atomic::Ordering,
        time::{Duration, Instant},
    };

    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.supports_naga_lighting_read() || cancel.load(Ordering::Acquire) {
        return Err("Lighting read is unavailable for this connection".into());
    }
    let target = Target::from_connection(connection)?;
    let mut worker = start_worker(pool, connection, deadline, cancel)?;
    let reply = exchange_until(
        &mut worker,
        &Operation::ReadLighting {
            target,
            runtime: runtime.into(),
        },
        deadline,
        cancel,
    )?;
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return Err("Lighting observation cancelled or expired".into());
    }
    match reply {
        Reply::Lighting { observation } if observation.is_valid() => Ok(observation),
        _ => Err("Invalid lighting observation from worker".into()),
    }
}
