use super::{Target, require_active_receiver, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::{NAGA_PRO_RECEIVER_PID, NAGA_PRO_WIRED_PID, UsbConnection},
    ipc::NagaOnboardObservation,
};
use razinux_protocol::naga_pro::{Query, Response};
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

pub(crate) fn observe_onboard(
    product_id: u16,
    query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<NagaOnboardObservation, String> {
    observe_onboard_in_context(product_id, query_device, false)
}

fn observe_onboard_in_context(
    product_id: u16,
    mut query_device: impl FnMut(Query) -> Result<Response, String>,
    isolated_lab: bool,
) -> Result<NagaOnboardObservation, String> {
    let mut query = |request| {
        let response =
            query_device(request).map_err(|error| format!("Query {request:?} failed: {error}"))?;
        if Query::matches_response(request, &response) {
            Ok(response)
        } else {
            Err(format!("Unexpected response for {request:?}"))
        }
    };
    let receiver = match product_id {
        NAGA_PRO_WIRED_PID => false,
        NAGA_PRO_RECEIVER_PID => true,
        _ => return Err("Onboard profile reads require a measured Naga Pro connection".into()),
    };
    if receiver {
        require_active_receiver(&mut query)?;
    }
    let Response::Firmware { major, minor } = query(Query::FirmwareVersion {})? else {
        return Err("Unexpected firmware response".into());
    };
    if [major, minor] != [2, 1] {
        return Err("Onboard profile readout requires measured firmware 2.1".into());
    }
    let mode = Response::DeviceMode {
        mode: 0,
        parameter: 0,
    };
    if query(Query::DeviceMode {})? != mode {
        return Err("Onboard profile readout requires mode 0/0".into());
    }
    let active = query(Query::ActiveProfile {})?;
    let Response::ActiveProfile {
        profile_id: active_id,
    } = active
    else {
        return Err("Unexpected onboard active profile response".into());
    };
    if active_id != 1 && (receiver || !isolated_lab) {
        return Err("Onboard profile readout requires active profile 1".into());
    }
    let [
        Response::ProfileCount { count },
        Response::ProfileList { value: profiles },
    ] = [
        query(Query::ProfileCount {})?,
        query(Query::ProfileList {})?,
    ]
    else {
        return Err("Unexpected onboard profile responses".into());
    };
    let capacity = if receiver {
        None
    } else {
        let Response::ProfileCapacity { maximum } = query(Query::ProfileCapacity {})? else {
            return Err("Unexpected onboard capacity response".into());
        };
        Some(maximum)
    };
    if query(Query::ActiveProfile {})? != active || query(Query::DeviceMode {})? != mode {
        return Err("Device mode or active profile changed during the onboard readout".into());
    }
    if receiver {
        require_active_receiver(&mut query).map_err(|error| {
            format!("Could not confirm receiver link after onboard read: {error}")
        })?;
    }
    let observation = NagaOnboardObservation {
        firmware: [major, minor],
        active_id,
        count,
        capacity,
        profiles,
    };
    if !observation.is_valid_for(product_id) {
        return Err("Invalid onboard profile readback".into());
    }
    Ok(observation)
}

impl Target {
    pub(in crate::device_worker) fn read_onboard(
        &self,
        runtime: &Path,
    ) -> Result<NagaOnboardObservation, String> {
        if !matches!(self.product_id, NAGA_PRO_WIRED_PID | NAGA_PRO_RECEIVER_PID) {
            return Err("Onboard profile reads require a measured Naga Pro connection".into());
        }
        let (candidate, _parent, mut session) = self.open(runtime)?;
        #[cfg(feature = "naga-onboard-profile-write-lab")]
        let isolated_lab = session.is_onboard_profile_lab(&_parent);
        #[cfg(not(feature = "naga-onboard-profile-write-lab"))]
        let isolated_lab = false;
        let observation = observe_onboard_in_context(
            self.product_id,
            |query| {
                self.verify(&candidate)?;
                session.query(query).map_err(|error| format!("{error:?}"))
            },
            isolated_lab,
        )?;
        self.verify(&candidate)?;
        Ok(observation)
    }
}

pub(crate) fn read_naga_onboard(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    cancel: &AtomicBool,
) -> Result<NagaOnboardObservation, String> {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.supports_naga_onboard_read() || cancel.load(Ordering::Acquire) {
        return Err("Onboard profile read is unavailable for this connection".into());
    }
    let target = Target::from_connection(connection)?;
    let mut worker = start_worker(pool, connection, deadline, cancel)?;
    let reply = exchange_until(
        &mut worker,
        &Operation::ReadOnboard {
            target,
            runtime: runtime.into(),
        },
        deadline,
        cancel,
    )?;
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return Err("Onboard profile observation cancelled or expired".into());
    }
    match reply {
        Reply::Onboard { observation }
            if observation.is_valid_for(connection.parent.product_id) =>
        {
            Ok(observation)
        }
        _ => Err("Invalid onboard profile readback".into()),
    }
}
