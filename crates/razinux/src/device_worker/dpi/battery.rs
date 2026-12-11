use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{inventory::UsbConnection, ipc::NagaBatteryObservation};
use razinux_protocol::naga_pro::{Query, RECEIVER_PRODUCT_ID, Response};
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

pub(crate) fn observe_battery(
    product_id: u16,
    mut query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<NagaBatteryObservation, String> {
    if !(Query::BatteryLevel {}).supports_usb_product(product_id) {
        return Err("Battery reads require a supported Naga Pro connection".into());
    }
    let mut query = |request| {
        query_device(request).map_err(|error| format!("Query {request:?} failed: {error}"))
    };
    let receiver = product_id == RECEIVER_PRODUCT_ID;
    if receiver {
        match query(Query::ReceiverLink {})? {
            Response::ReceiverLink { raw: 1 } => {}
            Response::ReceiverLink { raw: 0 } => {
                return Err("The receiver has no active mouse link".into());
            }
            Response::ReceiverLink { raw } => {
                return Err(format!("Unrecognised receiver link status (raw {raw})"));
            }
            _ => return Err("Unexpected receiver link response".into()),
        }
    }
    if query(Query::FirmwareVersion {})? != (Response::Firmware { major: 2, minor: 1 }) {
        return Err("Battery readout requires measured firmware 2.1".into());
    }
    let mode = Response::DeviceMode {
        mode: 0,
        parameter: 0,
    };
    if query(Query::DeviceMode {})? != mode {
        return Err("Battery readout requires mode 0/0".into());
    }
    let Response::ChargingStatus { raw: charging_raw } = query(Query::ChargingStatus {})? else {
        return Err("Unexpected charging status response".into());
    };
    let Response::BatteryLevel { raw: level_raw } = query(Query::BatteryLevel {})? else {
        return Err("Unexpected battery level response".into());
    };
    if receiver && query(Query::ReceiverLink {})? != (Response::ReceiverLink { raw: 1 }) {
        return Err("Receiver link changed during the battery readout".into());
    }
    if query(Query::DeviceMode {})? != mode {
        return Err("Device mode changed during the battery readout".into());
    }
    Ok(NagaBatteryObservation {
        level_raw,
        charging_raw,
    })
}

impl Target {
    pub(in crate::device_worker) fn read_battery(
        &self,
        runtime: &Path,
    ) -> Result<NagaBatteryObservation, String> {
        let (candidate, _, mut session) = self.open(runtime)?;
        let observation = observe_battery(self.product_id, |query| {
            self.verify(&candidate)?;
            session.query(query).map_err(|error| format!("{error:?}"))
        })?;
        self.verify(&candidate)?;
        Ok(observation)
    }
}

pub(crate) fn read_naga_battery(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    cancel: &AtomicBool,
) -> Result<NagaBatteryObservation, String> {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.supports_naga_battery_read() || cancel.load(Ordering::Acquire) {
        return Err("Battery read is unavailable for this connection".into());
    }
    let target = Target::from_connection(connection)?;
    let mut worker = start_worker(pool, connection, deadline, cancel)?;
    let reply = exchange_until(
        &mut worker,
        &Operation::ReadBattery {
            target,
            runtime: runtime.into(),
        },
        deadline,
        cancel,
    )?;
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return Err("Battery observation cancelled or expired".into());
    }
    match reply {
        Reply::Battery { observation } => Ok(observation),
        _ => Err("Invalid battery readback".into()),
    }
}
