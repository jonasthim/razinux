use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{inventory::UsbConnection, ipc::NagaSensorObservation};
use razinux_protocol::naga_pro::{Query, Response, WIRED_PRODUCT_ID};
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

pub(crate) fn observe_sensor(
    product_id: u16,
    mut query: impl FnMut(Query) -> Result<Response, String>,
) -> Result<NagaSensorObservation, String> {
    if product_id != WIRED_PRODUCT_ID {
        return Err("Sensor reads require the measured wired Naga Pro connection".into());
    }
    if query(Query::FirmwareVersion {})? != (Response::Firmware { major: 2, minor: 1 }) {
        return Err("Sensor readout requires measured firmware 2.1".into());
    }
    let mode = Response::DeviceMode {
        mode: 0,
        parameter: 0,
    };
    if query(Query::DeviceMode {})? != mode {
        return Err("Sensor readout requires mode 0/0".into());
    }
    let list = query(Query::ProximitySensorList {})?;
    let Response::ProximitySensorList {
        reported_total: 1,
        sensor_id: sensor_id @ 4,
    } = list
    else {
        return Err(format!(
            "Sensor readout requires one reported proximity sensor with ID 4, got {list:?}"
        ));
    };
    let Response::ProximitySensorState { raw: state_raw } = query(Query::ProximitySensorState {})?
    else {
        return Err("Unexpected proximity sensor state response".into());
    };
    let Response::ProximitySensorConfiguration { parameters } =
        query(Query::ProximitySensorConfiguration {})?
    else {
        return Err("Unexpected proximity sensor configuration response".into());
    };
    if query(Query::DeviceMode {})? != mode {
        return Err("Device mode changed during the sensor readout".into());
    }
    Ok(NagaSensorObservation {
        sensor_id,
        state_raw,
        parameters,
    })
}

impl Target {
    pub(in crate::device_worker) fn read_sensor(
        &self,
        runtime: &Path,
    ) -> Result<NagaSensorObservation, String> {
        if self.product_id != WIRED_PRODUCT_ID {
            return Err("Sensor reads require the measured wired Naga Pro connection".into());
        }
        let (candidate, _, mut session) = self.open(runtime)?;
        let observation = observe_sensor(self.product_id, |query| {
            self.verify(&candidate)?;
            session
                .query(query)
                .map_err(|error| format!("Sensor observation failed: {error:?}"))
        })?;
        self.verify(&candidate)?;
        Ok(observation)
    }
}

pub(crate) fn read_naga_sensor(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    cancel: &AtomicBool,
) -> Result<NagaSensorObservation, String> {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.supports_naga_sensor_read() || cancel.load(Ordering::Acquire) {
        return Err("Sensor read is unavailable for this connection".into());
    }
    let target = Target::from_connection(connection)?;
    let mut worker = start_worker(pool, connection, deadline, cancel)?;
    let reply = exchange_until(
        &mut worker,
        &Operation::ReadSensor {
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
        return Err("Sensor observation cancelled or expired".into());
    }
    match reply {
        Reply::Sensor { observation } if observation.is_valid() => Ok(observation),
        _ => Err("Invalid sensor observation from worker".into()),
    }
}
