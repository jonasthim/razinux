#[cfg(feature = "naga-dpi-write-lab")]
pub(super) use razinux_core::ipc::DpiApplyOutcome;
use razinux_core::{
    ProfileId,
    ipc::{AssignmentLayer, ButtonAssignmentReport, ButtonAssignmentSample, NagaButton},
};
use razinux_platform::hid::ControlToken;
use razinux_protocol::naga_pro::{Query, Response};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Operation {
    ReadDpi {
        target: super::dpi::Target,
        runtime: PathBuf,
    },
    ReadLighting {
        target: super::dpi::Target,
        runtime: PathBuf,
    },
    ReadButtons {
        target: super::dpi::Target,
        runtime: PathBuf,
    },
    ReadReceiverLink {
        target: super::dpi::Target,
        runtime: PathBuf,
    },
    ReadBattery {
        target: super::dpi::Target,
        runtime: PathBuf,
    },
    ReadPower {
        target: super::dpi::Target,
        runtime: PathBuf,
    },
    ReadOnboard {
        target: super::dpi::Target,
        runtime: PathBuf,
    },
    #[cfg(feature = "naga-dpi-write-lab")]
    ApplyWiredDpi {
        target: super::dpi::Target,
        runtime: PathBuf,
        baseline: razinux_core::ipc::DpiStageBank,
        dpi: u16,
    },
    #[cfg(feature = "naga-polling-write-lab")]
    ApplyWiredPolling {
        target: super::dpi::Target,
        runtime: PathBuf,
        draft: razinux_core::ipc::PollingApplyDraft,
    },
    #[cfg(feature = "naga-lighting-write-lab")]
    ApplyWiredLighting {
        target: super::dpi::Target,
        runtime: PathBuf,
        draft: razinux_core::ipc::LightingApplyDraft,
    },
    #[cfg(feature = "naga-lighting-write-lab")]
    PreviewWiredLighting {
        target: super::dpi::Target,
        runtime: PathBuf,
        colour: [u8; 3],
    },
    InventoryBegin {},
    InventoryRead {
        snapshot: ProfileId,
        offset: u32,
    },
    Hello {},
    Open {
        expected: ControlToken,
        runtime: PathBuf,
    },
    Query {
        query: Query,
    },
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Reply {
    Dpi {
        observation: razinux_core::ipc::DpiObservation,
    },
    Lighting {
        observation: razinux_core::ipc::NagaLightingObservation,
    },
    Buttons {
        samples: Vec<WorkerButtonSample>,
    },
    ReceiverLink {
        raw: u8,
    },
    Battery {
        observation: razinux_core::ipc::NagaBatteryObservation,
    },
    Power {
        observation: razinux_core::ipc::NagaPowerObservation,
    },
    Onboard {
        observation: razinux_core::ipc::NagaOnboardObservation,
    },
    #[cfg(feature = "naga-dpi-write-lab")]
    DpiApplied {
        outcome: DpiApplyOutcome,
    },
    #[cfg(feature = "naga-polling-write-lab")]
    PollingApplied {
        outcome: razinux_core::ipc::PollingApplyOutcome,
    },
    #[cfg(feature = "naga-lighting-write-lab")]
    LightingApplied {
        outcome: razinux_core::ipc::LightingApplyOutcome,
    },
    #[cfg(feature = "naga-lighting-write-lab")]
    LightingPreviewed {
        outcome: razinux_core::ipc::LightingPreviewOutcome,
    },
    InventoryStarted {
        snapshot: ProfileId,
        length: u32,
    },
    InventoryChunk {
        snapshot: ProfileId,
        offset: u32,
        bytes: Vec<u8>,
        finished: bool,
    },
    Hello {
        parent_pid: u32,
        termination_guard: bool,
    },
    Ready {},
    Data {
        value: Response,
    },
    Failed {
        message: String,
    },
}

/// Positional samples keep the complete readback within the private worker budget.
#[derive(Debug, Deserialize, Serialize)]
pub(super) struct WorkerButtonSample(NagaButton, AssignmentLayer, ButtonAssignmentReport);

impl From<ButtonAssignmentSample> for WorkerButtonSample {
    fn from(sample: ButtonAssignmentSample) -> Self {
        Self(sample.button, sample.requested_layer, sample.report)
    }
}

impl From<WorkerButtonSample> for ButtonAssignmentSample {
    fn from(WorkerButtonSample(button, requested_layer, report): WorkerButtonSample) -> Self {
        Self {
            button,
            requested_layer,
            report,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_core::{inventory::NAGA_PRO_WIRED_PID, ipc::NagaButtonObservation};
    use razinux_service::isolated_worker::MAX_BODY;

    #[test]
    fn complete_six_key_button_readback_fits_the_worker_message_limit() {
        let buttons = NagaButtonObservation::buttons_for_product(NAGA_PRO_WIRED_PID);
        let report = ButtonAssignmentReport {
            reported_mode: u8::MAX,
            function_id: u8::MAX,
            data_size: 5,
            data: [u8::MAX; 5],
        };
        let samples = AssignmentLayer::READBACK_ORDER
            .into_iter()
            .flat_map(|layer| {
                buttons.iter().copied().map({
                    let report = report.clone();
                    move |button| WorkerButtonSample(button, layer, report.clone())
                })
            })
            .collect();
        let encoded = serde_json::to_vec(&Reply::Buttons { samples }).unwrap();
        assert!(encoded.len() <= MAX_BODY, "{} bytes", encoded.len());
        let Reply::Buttons { samples } = serde_json::from_slice(&encoded).unwrap() else {
            panic!("expected a button readback");
        };
        let observation = NagaButtonObservation {
            samples: samples.into_iter().map(Into::into).collect(),
        };
        assert!(observation.is_valid_for(NAGA_PRO_WIRED_PID));
    }
}
