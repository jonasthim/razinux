use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
    wired_slot_one,
};
use razinux_core::{inventory::UsbConnection, ipc::NagaEffectsObservation};
use razinux_protocol::naga_pro::{Query, RECEIVER_PRODUCT_ID, Response, WIRED_PRODUCT_ID, effects};
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

pub(crate) fn observe_effects(
    product_id: u16,
    mut query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<NagaEffectsObservation, String> {
    if !matches!(product_id, WIRED_PRODUCT_ID | RECEIVER_PRODUCT_ID) {
        return Err("Effect reads require a measured Naga Pro connection".into());
    }
    let receiver = product_id == RECEIVER_PRODUCT_ID;
    let linked = Response::ReceiverLink { raw: 1 };
    if receiver && query_device(Query::ReceiverLink {})? != linked {
        return Err("The receiver did not report an active mouse link".into());
    }
    let observation = wired_slot_one::observe("Lighting effects", &mut query_device, |device| {
        let identity = if receiver {
            let response = device(Query::Serial {})?;
            let Response::Serial { value } = &response else {
                return Err("The receiver did not report a mouse serial".into());
            };
            let serial_len = value
                .raw
                .iter()
                .rposition(|&byte| byte != 0)
                .map_or(0, |index| index + 1);
            if serial_len == 0
                || !value.raw[..serial_len]
                    .iter()
                    .all(|byte| (32..=126).contains(byte))
            {
                return Err("The receiver reported an empty or invalid mouse serial".into());
            }
            Some(response)
        } else {
            None
        };
        let samples = effects::read(&mut *device).map_err(|error| error.to_string())?;
        if let Some(identity) = identity
            && device(Query::Serial {})? != identity
        {
            return Err(
                "The reported receiver mouse identity changed during the effect read".into(),
            );
        }
        Ok(NagaEffectsObservation { samples })
    })?;
    if receiver && query_device(Query::ReceiverLink {})? != linked {
        return Err("Receiver link changed during the effect read".into());
    }
    Ok(observation)
}

impl Target {
    pub(in crate::device_worker) fn read_effects(
        &self,
        runtime: &Path,
    ) -> Result<NagaEffectsObservation, String> {
        if !matches!(self.product_id, WIRED_PRODUCT_ID | RECEIVER_PRODUCT_ID) {
            return Err("Effect reads require a measured Naga Pro connection".into());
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

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_protocol::{
        frame25::Reply,
        naga_pro::{Command, ReportedSerial, effects::ProfileSelector},
        protocol25::CommandStatus,
    };
    use std::collections::BTreeMap;

    #[test]
    fn receiver_effects_require_the_measured_link_and_stable_reported_identity() {
        let captured: BTreeMap<String, String> = serde_json::from_str(include_str!(
            "../../../tests/fixtures/naga-receiver-effect-getters.json"
        ))
        .unwrap();
        for (link_loss, identity_change, sideplate_change) in [
            (false, false, false),
            (true, false, false),
            (false, true, false),
            (false, false, true),
        ] {
            let mut link_queries = 0;
            let mut serial_queries = 0;
            let mut sideplate_queries = 0;
            let mut region_queries = 0;
            let result = observe_effects(RECEIVER_PRODUCT_ID, |query| {
                let key = match &query {
                    Query::ReceiverLink {} => {
                        link_queries += 1;
                        if link_queries == 2 && link_loss {
                            return Ok(Response::ReceiverLink { raw: 0 });
                        }
                        "link-before".into()
                    }
                    Query::FirmwareVersion {} => "firmware".into(),
                    Query::DeviceMode {} => "mode-before".into(),
                    Query::ActiveProfile {} => "active-profile-before".into(),
                    Query::Sideplate {} => {
                        sideplate_queries += 1;
                        if sideplate_queries == 2 && sideplate_change {
                            return Ok(Response::Sideplate { status: 3 });
                        }
                        "sideplate-before".into()
                    }
                    Query::Serial {} => {
                        serial_queries += 1;
                        // Real device serial bytes were excluded from the fixture.
                        let raw = if serial_queries == 2 && identity_change {
                            [b'B'; 22]
                        } else {
                            [b'A'; 22]
                        };
                        return Ok(Response::Serial {
                            value: ReportedSerial { raw },
                        });
                    }
                    Query::LightingRegions {} => {
                        region_queries += 1;
                        if region_queries == 1 {
                            "region-list".into()
                        } else {
                            "region-list-repeated".into()
                        }
                    }
                    Query::LightingEffectList { region } => format!("effect-list-region-{region}"),
                    Query::LightingEffect { region, profile } => {
                        let selector = match profile {
                            ProfileSelector::Zero => 0,
                            ProfileSelector::One => 1,
                        };
                        format!("selector-{selector}-effect-region-{region}")
                    }
                    _ => return Err(format!("Unexpected query {query:?}")),
                };
                let hex = captured.get(&key).expect("recorded getter payload");
                let payload: Vec<u8> = (0..hex.len())
                    .step_by(2)
                    .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap())
                    .collect();
                let response = Command::from(query)
                    .decode(Reply {
                        status: CommandStatus::Success,
                        payload: &payload,
                    })
                    .map_err(|error| format!("{error:?}"))?;
                assert!(query.matches_response(&response));
                Ok(response)
            });
            if link_loss || identity_change || sideplate_change {
                assert!(result.is_err());
            } else {
                let observation = result.unwrap();
                assert_eq!(observation.samples.len(), 3);
                assert_eq!(
                    observation
                        .samples
                        .iter()
                        .map(|sample| sample.region.id.get())
                        .collect::<Vec<_>>(),
                    [1, 4, 5]
                );
                assert_eq!(
                    observation
                        .samples
                        .iter()
                        .map(|sample| sample.selector_one.effect_id)
                        .collect::<Vec<_>>(),
                    [0, 0, 3]
                );
                assert_eq!(
                    (
                        link_queries,
                        serial_queries,
                        sideplate_queries,
                        region_queries
                    ),
                    (2, 2, 2, 2)
                );
                assert!(
                    observation
                        .samples
                        .iter()
                        .all(|sample| sample.available_ids == [0, 1, 2, 3, 5, 8])
                );
            }
        }
    }
}
