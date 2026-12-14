use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::{NAGA_PRO_RECEIVER_PID, NAGA_PRO_WIRED_PID, UsbConnection},
    ipc::{
        AssignmentLayer, ButtonAssignmentSample, NagaButton, NagaButtonObservation, NagaWheelBanks,
    },
};
use razinux_protocol::naga_pro::{ButtonBankRow, Query, Response};
use razinux_service::isolated_worker::WorkerPool;
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

pub(crate) fn observe_button_assignments(
    product_id: u16,
    only: Option<NagaButton>,
    mut query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<NagaButtonObservation, String> {
    if !matches!(product_id, NAGA_PRO_WIRED_PID | NAGA_PRO_RECEIVER_PID) {
        return Err("Button reads require a supported Naga Pro connection".into());
    }
    let receiver = product_id == NAGA_PRO_RECEIVER_PID;
    let active_link = Response::ReceiverLink { raw: 1 };
    if receiver && query_device(Query::ReceiverLink {})? != active_link {
        return Err("The receiver did not report an active mouse link".into());
    }
    crate::device_worker::wired_slot_one::observe_with_sideplates(
        "Button assignment",
        query_device,
        &[3, 4],
        |query_device, sideplate_status| {
            let buttons = if let Some(button) = only {
                vec![button]
            } else {
                NagaButtonObservation::buttons_for_context(product_id, sideplate_status)
                    .ok_or("Button reads require a measured sideplate")?
            };
            let mut samples =
                Vec::with_capacity(buttons.len() * AssignmentLayer::READBACK_ORDER.len());
            for layer in AssignmentLayer::READBACK_ORDER {
                for &button in &buttons {
                    let query = Query::SlotOneButtonAssignment { button, layer };
                    let response = query_device(query)?;
                    match response {
                        Response::SlotOneButtonAssignment {
                            button: returned,
                            requested_layer,
                            report,
                        } if returned == button
                            && requested_layer == layer
                            && report.is_valid() =>
                        {
                            samples.push(ButtonAssignmentSample {
                                button,
                                requested_layer,
                                report,
                            });
                        }
                        _ => {
                            return Err(format!(
                                "Unexpected {} assignment response",
                                button.label()
                            ));
                        }
                    }
                }
            }
            if receiver && query_device(Query::ReceiverLink {})? != active_link {
                return Err("Receiver link changed during the button assignment readout".into());
            }
            Ok(NagaButtonObservation {
                sideplate_status,
                samples,
                bank_verified: Vec::new(),
                wheel_banks: None,
                profile_button_rows: None,
            })
        },
    )
}

fn observe_sideplate(
    product_id: u16,
    mut query_device: impl FnMut(Query) -> Result<Response, String>,
) -> Result<u8, String> {
    if !matches!(product_id, NAGA_PRO_WIRED_PID | NAGA_PRO_RECEIVER_PID) {
        return Err("Sideplate reads require a supported Naga Pro connection".into());
    }
    let receiver = product_id == NAGA_PRO_RECEIVER_PID;
    if receiver {
        super::require_active_receiver(&mut query_device)?;
    }
    let status = crate::device_worker::wired_slot_one::observe_slot_one_context(
        "Sideplate",
        &mut query_device,
        |_, status| Ok(status),
    )?;
    if receiver {
        super::require_active_receiver(&mut query_device)?;
    }
    Ok(status)
}

impl Target {
    pub(in crate::device_worker) fn read_sideplate(&self, runtime: &Path) -> Result<u8, String> {
        let (candidate, _, mut session) = self.open(runtime)?;
        let status = observe_sideplate(self.product_id, |query| {
            self.verify(&candidate)?;
            session
                .query(query)
                .map_err(|error| format!("Sideplate observation failed: {error:?}"))
        })?;
        self.verify(&candidate)?;
        Ok(status)
    }

    pub(in crate::device_worker) fn read_buttons(
        &self,
        runtime: &Path,
    ) -> Result<NagaButtonObservation, String> {
        let (candidate, _, mut session) = self.open(runtime)?;
        let mut query_device = |query| {
            self.verify(&candidate)?;
            session
                .query(query)
                .map_err(|error| format!("Button observation failed: {error:?}"))
        };
        let mut observation = observe_button_assignments(self.product_id, None, &mut query_device)?;
        if self.product_id == NAGA_PRO_WIRED_PID
            && observation.sideplate_status == 4
            && let Ok(banks) =
                crate::device_worker::wired_slot_one::observe_button_banks(query_device)
        {
            observation.bank_verified = verified_buttons(&observation, &banks);
            observation.wheel_banks = NagaWheelBanks::from_banks(&banks);
            observation.profile_button_rows =
                ButtonBankRow::profile_button_pair(&banks[0], &banks[1])
                    .map(|pair| pair.map(ButtonBankRow::clone));
        }
        self.verify(&candidate)?;
        Ok(observation)
    }
}

fn verified_buttons(
    observation: &NagaButtonObservation,
    banks: &[Vec<ButtonBankRow>; 2],
) -> Vec<NagaButton> {
    observation
        .rows(AssignmentLayer::Normal)
        .iter()
        .zip(observation.rows(AssignmentLayer::Hypershift))
        .filter_map(|(base, second)| {
            let verified = banks.iter().zip([base, second]).all(|(bank, sample)| {
                bank.iter()
                    .any(|row| row.matches_assignment(sample.button.selector(), &sample.report))
            });
            (verified && base.button == second.button).then_some(base.button)
        })
        .collect()
}

pub(crate) fn read_naga_buttons(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    cancel: &AtomicBool,
) -> Result<NagaButtonObservation, String> {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.supports_naga_button_read() || cancel.load(Ordering::Acquire) {
        return Err("Button read is unavailable for this connection".into());
    }
    let target = Target::from_connection(connection)?;
    let mut worker = start_worker(pool, connection, deadline, cancel)?;
    let reply = exchange_until(
        &mut worker,
        &Operation::ReadButtons {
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
        return Err("Button observation cancelled or expired".into());
    }
    if let Reply::Buttons {
        sideplate_status,
        samples,
        bank_verified,
        wheel_banks,
        profile_button_rows,
    } = reply
    {
        let observation = NagaButtonObservation {
            sideplate_status,
            samples: samples.into_iter().map(Into::into).collect(),
            bank_verified,
            wheel_banks,
            profile_button_rows,
        };
        if observation.is_valid_for(connection.parent.product_id) {
            return Ok(observation);
        }
    }
    Err("Button readback was incomplete or changed during the observation".into())
}

pub(crate) fn read_naga_sideplate(
    pool: &WorkerPool,
    connection: &UsbConnection,
    runtime: &Path,
    cancel: &AtomicBool,
) -> Result<u8, String> {
    let deadline = Instant::now() + Duration::from_secs(8);
    if !connection.supports_naga_button_read() || cancel.load(Ordering::Acquire) {
        return Err("Sideplate read is unavailable for this connection".into());
    }
    let target = Target::from_connection(connection)?;
    let mut worker = start_worker(pool, connection, deadline, cancel)?;
    let reply = exchange_until(
        &mut worker,
        &Operation::ReadSideplate {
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
        return Err("Sideplate observation cancelled or expired".into());
    }
    match reply {
        Reply::Sideplate { status } => Ok(status),
        _ => Err("Invalid sideplate observation".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_buttons_matched_in_both_banks_are_verified() {
        // The wired capture returned clicks 1 and 2 in both banks and a shared mode byte.
        let buttons = [(NagaButton::Primary, 1), (NagaButton::Secondary, 2)];
        let observation = NagaButtonObservation {
            sideplate_status: 4,
            samples: AssignmentLayer::READBACK_ORDER
                .into_iter()
                .flat_map(|requested_layer| {
                    buttons.map(|(button, action)| ButtonAssignmentSample {
                        button,
                        requested_layer,
                        report: razinux_core::ipc::ButtonAssignmentReport {
                            reported_mode: 1,
                            function_id: 1,
                            data_size: 1,
                            data: [action, 0, 0, 0, 0],
                        },
                    })
                })
                .collect(),
            bank_verified: Vec::new(),
            wheel_banks: None,
            profile_button_rows: None,
        };
        let bank: Vec<_> = buttons
            .into_iter()
            .map(|(button, action)| ButtonBankRow {
                selector: button.selector(),
                function_id: 1,
                data_size: 1,
                data: [action, 0, 0, 0, 0],
            })
            .collect();
        let mut banks = [bank.clone(), bank];
        assert_eq!(
            verified_buttons(&observation, &banks),
            [NagaButton::Primary, NagaButton::Secondary]
        );
        banks[1][1].data[0] = 3;
        assert_eq!(
            verified_buttons(&observation, &banks),
            [NagaButton::Primary]
        );
    }

    #[test]
    fn sideplate_watch_uses_only_guarded_getters_and_rejects_a_changed_link_or_plate() {
        let mode = (
            Query::DeviceMode {},
            Response::DeviceMode {
                mode: 0,
                parameter: 0,
            },
        );
        let slot = (
            Query::ActiveProfile {},
            Response::ActiveProfile { profile_id: 1 },
        );
        let firmware = (
            Query::FirmwareVersion {},
            Response::Firmware { major: 2, minor: 1 },
        );
        let plate = |status| (Query::Sideplate {}, Response::Sideplate { status });
        let link = |raw| (Query::ReceiverLink {}, Response::ReceiverLink { raw });
        // Firmware, mode and slot context come from the physical button captures.
        for (product, initial, final_plate, final_link, expected) in [
            (NAGA_PRO_WIRED_PID, 3, 3, 1, Ok(3)),
            (NAGA_PRO_WIRED_PID, 3, 4, 1, Err("scope changed")),
            (NAGA_PRO_RECEIVER_PID, 3, 3, 1, Ok(3)),
            (NAGA_PRO_RECEIVER_PID, 3, 3, 0, Err("no active mouse link")),
        ] {
            let mut replies = vec![
                firmware.clone(),
                mode.clone(),
                slot.clone(),
                plate(initial),
                mode.clone(),
                slot.clone(),
                plate(final_plate),
            ];
            if product == NAGA_PRO_RECEIVER_PID {
                replies.insert(0, link(1));
                replies.push(link(final_link));
            }
            let mut replies = replies.into_iter();
            let observed = observe_sideplate(product, |query| {
                let (wanted, answer) = replies.next().expect("unplanned getter");
                assert_eq!(query, wanted);
                Ok(answer)
            });
            assert!(replies.next().is_none());
            match expected {
                Ok(status) => assert_eq!(observed.unwrap(), status),
                Err(message) => assert!(observed.unwrap_err().contains(message)),
            }
        }
        let mut queries = Vec::new();
        let error = observe_sideplate(NAGA_PRO_RECEIVER_PID, |query| {
            queries.push(query);
            Ok(Response::ReceiverLink { raw: 0 })
        })
        .unwrap_err();
        assert_eq!(queries, [Query::ReceiverLink {}]);
        assert!(error.contains("no active mouse link"));
    }
}
