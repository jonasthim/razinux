use super::{Target, require_active_receiver, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{inventory::UsbConnection, ipc::NagaPowerObservation};
use razinux_protocol::naga_pro::{Query, RECEIVER_PRODUCT_ID, Response};
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

pub(crate) fn observe_power(
    product_id: u16,
    mut query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<NagaPowerObservation, String> {
    if !(Query::IdleSleepTimeout {}).supports_usb_product(product_id) {
        return Err("Power reads require a supported Naga Pro connection".into());
    }
    let mut query = |request| {
        query_device(request).map_err(|error| format!("Query {request:?} failed: {error}"))
    };
    let receiver = product_id == RECEIVER_PRODUCT_ID;
    if receiver {
        require_active_receiver(&mut query)?;
    }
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
    if receiver && query(Query::ReceiverLink {})? != (Response::ReceiverLink { raw: 1 }) {
        return Err("Receiver link changed during the power settings readout".into());
    }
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
        let (candidate, _, mut session) = self.open(runtime)?;
        let observation = observe_power(self.product_id, |query| {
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
    worker
        .finish_one_shot(deadline, cancel)
        .map_err(|error| error.to_string())?;
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return Err("Power observation cancelled or expired".into());
    }
    match reply {
        Reply::Power { observation } => Ok(observation),
        _ => Err("Invalid power readback".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receiver_power_reads_only_while_the_link_remains_active() {
        let mode = Response::DeviceMode {
            mode: 0,
            parameter: 0,
        };
        let firmware = Response::Firmware { major: 2, minor: 1 };
        for (first, last, error) in [
            (1, 1, None),
            (0, 0, Some("The receiver has no active mouse link")),
            (
                1,
                0,
                Some("Receiver link changed during the power settings readout"),
            ),
        ] {
            let mut replies = vec![(
                Query::ReceiverLink {},
                Response::ReceiverLink { raw: first },
            )];
            if first == 1 {
                replies.extend([
                    (Query::FirmwareVersion {}, firmware.clone()),
                    (Query::DeviceMode {}, mode.clone()),
                    (
                        Query::IdleSleepTimeout {},
                        Response::IdleSleepTimeout { seconds: 60 },
                    ),
                    (
                        Query::CriticalBatteryThreshold {},
                        Response::CriticalBatteryThreshold { raw: 13 },
                    ),
                    (Query::ReceiverLink {}, Response::ReceiverLink { raw: last }),
                ]);
                if last == 1 {
                    replies.push((Query::DeviceMode {}, mode.clone()));
                }
            }
            let mut replies = replies.into_iter();
            let result = observe_power(RECEIVER_PRODUCT_ID, |query| {
                let (expected, answer) = replies.next().expect("unexpected extra getter");
                assert_eq!(query, expected);
                Ok(answer)
            });
            assert!(replies.next().is_none());
            if let Some(error) = error {
                assert_eq!(result.unwrap_err(), error);
            } else {
                assert_eq!(
                    result.unwrap(),
                    NagaPowerObservation {
                        idle_timeout_seconds: 60,
                        critical_threshold_raw: 13
                    }
                );
            }
        }
    }
}
