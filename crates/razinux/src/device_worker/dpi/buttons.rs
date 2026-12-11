use super::{Target, start_worker};
use crate::device_worker::{
    client::exchange_until,
    protocol::{Operation, Reply},
};
use razinux_core::{
    inventory::{NAGA_PRO_RECEIVER_PID, NAGA_PRO_WIRED_PID, UsbConnection},
    ipc::{AssignmentLayer, ButtonAssignmentSample, NagaButton, NagaButtonObservation},
};
use razinux_protocol::naga_pro::{Query, Response};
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
    let supported: &[u8] = if receiver { &[4] } else { &[3, 4] };
    crate::device_worker::wired_slot_one::observe_with_sideplates(
        "Button assignment",
        query_device,
        supported,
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
            })
        },
    )
}

impl Target {
    pub(in crate::device_worker) fn read_buttons(
        &self,
        runtime: &Path,
    ) -> Result<NagaButtonObservation, String> {
        let (candidate, _, mut session) = self.open(runtime)?;
        let observation = observe_button_assignments(self.product_id, None, |query| {
            self.verify(&candidate)?;
            session
                .query(query)
                .map_err(|error| format!("Button observation failed: {error:?}"))
        })?;
        self.verify(&candidate)?;
        Ok(observation)
    }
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
    if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
        return Err("Button observation cancelled or expired".into());
    }
    if let Reply::Buttons {
        sideplate_status,
        samples,
    } = reply
    {
        let observation = NagaButtonObservation {
            sideplate_status,
            samples: samples.into_iter().map(Into::into).collect(),
        };
        if observation.is_valid_for(connection.parent.product_id) {
            return Ok(observation);
        }
    }
    Err("Button readback was incomplete or changed during the observation".into())
}
