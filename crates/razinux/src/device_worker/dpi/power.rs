use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::{NAGA_PRO_WIRED_PID, UsbConnection},
    ipc::NagaPowerObservation,
};
use razinux_protocol::naga_pro::{Query, Response};
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

pub(crate) fn observe_power(
    mut query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<NagaPowerObservation, String> {
    let mut query = |request| {
        query_device(request).map_err(|error| format!("Query {request:?} failed: {error}"))
    };
    if query(Query::FirmwareVersion {})? != (Response::Firmware { major: 2, minor: 1 }) {
        return Err("Power settings readout requires measured firmware 2.1".into());
    }
    let mode = Response::DeviceMode {
        mode: 0,
        parameter: 0,
    };
    if query(Query::DeviceMode {})? != mode {
        return Err("Power settings readout requires mode 0/0".into());
    }
    let Response::IdleSleepTimeout {
        seconds: idle_timeout_seconds,
    } = query(Query::IdleSleepTimeout {})?
    else {
        return Err("Unexpected idle timeout response".into());
    };
    let Response::CriticalBatteryThreshold {
        raw: critical_threshold_raw,
    } = query(Query::CriticalBatteryThreshold {})?
    else {
        return Err("Unexpected critical threshold response".into());
    };
    if query(Query::DeviceMode {})? != mode {
        return Err("Device mode changed during the power settings readout".into());
    }
    Ok(NagaPowerObservation {
        idle_timeout_seconds,
        critical_threshold_raw,
    })
}

impl Target {
    pub(in crate::device_worker) fn read_power(
        &self,
        runtime: &Path,
    ) -> Result<NagaPowerObservation, String> {
        if self.product_id != NAGA_PRO_WIRED_PID {
            return Err("Power reads require the wired Naga Pro connection".into());
        }
        let (candidate, _, mut session) = self.open(runtime)?;
        let observation = observe_power(|query| {
            self.verify(&candidate)?;
            session.query(query).map_err(|error| format!("{error:?}"))
        })?;
        self.verify(&candidate)?;
        Ok(observation)
    }
}

pub(crate) fn read_naga_power(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    cancel: &AtomicBool,
) -> Result<NagaPowerObservation, String> {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.supports_naga_power_read() || cancel.load(Ordering::Acquire) {
        return Err("Power read is unavailable for this connection".into());
    }
    let target = Target::from_connection(connection)?;
    let mut worker = start_worker(pool, connection, deadline, cancel)?;
    let reply = exchange_until(
        &mut worker,
        &Operation::ReadPower {
            target,
            runtime: runtime.into(),
        },
        deadline,
        cancel,
    )?;
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return Err("Power observation cancelled or expired".into());
    }
    match reply {
        Reply::Power { observation } => Ok(observation),
        _ => Err("Invalid power readback".into()),
    }
}
