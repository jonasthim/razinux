use super::{Operation, Reply, Target, exchange_until, start_worker};
use razinux_core::{
    inventory::UsbConnection,
    ipc::{NagaConnectionObservation, NagaIdentityKey},
};
use razinux_protocol::naga_pro::{Query, RECEIVER_PRODUCT_ID, WIRED_PRODUCT_ID};
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

impl Target {
    pub(in crate::device_worker) fn read_naga_identity(
        &self,
        runtime: &Path,
    ) -> Result<NagaIdentityKey, String> {
        if self.product_id != WIRED_PRODUCT_ID {
            return Err("Identity reads require a wired Naga Pro".into());
        }
        let (candidate, _, mut session) = self.open(runtime)?;
        let key = crate::naga_connections::wired_identity(|query| {
            self.verify(&candidate)?;
            session
                .query(query)
                .map_err(|_| "Wired Naga identity query failed".into())
        })?;
        self.verify(&candidate)?;
        Ok(key)
    }

    pub(in crate::device_worker) fn compare_naga_connections(
        &self,
        wired: &Self,
        runtime: &Path,
    ) -> Result<NagaConnectionObservation, String> {
        if self.product_id != RECEIVER_PRODUCT_ID || wired.product_id != WIRED_PRODUCT_ID {
            return Err(
                "Connection comparison requires a wired Naga Pro and its USB receiver".into(),
            );
        }
        let (receiver, _, mut session) = self.open(runtime)?;
        let mut wired_session = None;
        let observation = crate::naga_connections::observe(
            |query| {
                self.verify(&receiver)?;
                session
                    .query(query)
                    .map_err(|_| "Receiver identity query failed".into())
            },
            || {
                let (candidate, _, mut session) = wired.open(runtime)?;
                let response = session
                    .query(Query::Serial {})
                    .map_err(|_| "Wired mouse identity query failed")?;
                wired_session = Some((candidate, session));
                Ok(response)
            },
        )?;
        self.verify(&receiver)?;
        if let Some((candidate, _session)) = wired_session {
            wired.verify(&candidate)?;
        }
        Ok(observation)
    }
}

pub(crate) fn read_naga_identity(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    cancel: &AtomicBool,
) -> Result<NagaIdentityKey, String> {
    if !connection.supports_naga_wired_identity_read() || cancel.load(Ordering::Acquire) {
        return Err("Naga identity read is unavailable for this connection".into());
    }
    let deadline = Instant::now() + Duration::from_secs(8);
    let operation = Operation::ReadNagaIdentity {
        target: Target::from_connection(connection)?,
        runtime: runtime.into(),
    };
    let mut worker = start_worker(pool, connection, deadline, cancel)?;
    let reply = exchange_until(&mut worker, &operation, deadline, cancel)?;
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return Err("Naga identity read cancelled or expired".into());
    }
    match reply {
        Reply::NagaIdentity { key } => Ok(key),
        _ => Err("Invalid Naga identity readback".into()),
    }
}

pub(crate) fn read_naga_connections(
    pool: &WorkerPool,
    wired: &UsbConnection,
    receiver: &UsbConnection,
    runtime: &Path,
    cancel: &AtomicBool,
) -> Result<NagaConnectionObservation, String> {
    if !wired.supports_naga_wired_identity_read() || !receiver.supports_naga_receiver_link_read() {
        return Err("Invalid Naga connection pair".into());
    }
    if cancel.load(Ordering::Acquire) {
        return Err("Naga connection comparison cancelled".into());
    }
    let deadline = Instant::now() + Duration::from_secs(8);
    let operation = Operation::ReadNagaConnections {
        wired: Target::from_connection(wired)?,
        receiver: Target::from_connection(receiver)?,
        runtime: runtime.into(),
    };
    let mut worker = start_worker(pool, receiver, deadline, cancel)?;
    let reply = exchange_until(&mut worker, &operation, deadline, cancel)?;
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return Err("Naga connection comparison cancelled or expired".into());
    }
    match reply {
        Reply::NagaConnections { observation } => Ok(observation),
        _ => Err("Invalid Naga connection comparison from worker".into()),
    }
}
