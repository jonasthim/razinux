use crate::device_worker::wired_slot_one;
use razinux_core::ipc::NagaLightingObservation;
use razinux_protocol::naga_pro::{
    Query, Response, VIPER_MINI_PRODUCT_ID, WIRED_PRODUCT_ID, lighting::read_slot_one,
};

pub(crate) fn observe_lighting(
    product_id: u16,
    mut query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<NagaLightingObservation, String> {
    if product_id == WIRED_PRODUCT_ID {
        return wired_slot_one::observe_with_sideplates(
            "Lighting",
            query_device,
            &[3, 4],
            |query_device, _| read_slot_one(query_device).map_err(|error| error.to_string()),
        );
    }
    if product_id != VIPER_MINI_PRODUCT_ID {
        return Err("Lighting reads require a measured wired mouse connection".into());
    }
    if query_device(Query::FirmwareVersion {})? != (Response::Firmware { major: 1, minor: 3 }) {
        return Err("Viper Mini brightness requires measured firmware 1.3".into());
    }
    let mode = Response::DeviceMode {
        mode: 0,
        parameter: 0,
    };
    if query_device(Query::DeviceMode {})? != mode {
        return Err("Viper Mini brightness requires mode 0/0".into());
    }
    let observation = read_slot_one(&mut query_device).map_err(|error| error.to_string())?;
    if query_device(Query::DeviceMode {})? != mode {
        return Err("Device mode changed during the brightness readout".into());
    }
    Ok(observation)
}

impl super::Target {
    pub(in crate::device_worker) fn read_lighting(
        &self,
        runtime: &std::path::Path,
    ) -> Result<NagaLightingObservation, String> {
        let (candidate, _, mut session) = self.open(runtime)?;
        let observation = observe_lighting(self.product_id, |query| {
            self.verify(&candidate)?;
            session
                .query(query)
                .map_err(|error| format!("Lighting observation failed: {error:?}"))
        })?;
        self.verify(&candidate)?;
        Ok(observation)
    }
}

pub(crate) fn read_mouse_lighting(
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
    if !connection.supports_mouse_lighting_read() || cancel.load(Ordering::Acquire) {
        return Err("Lighting read is unavailable for this connection".into());
    }
    let target = Target::bind(connection)?;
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
