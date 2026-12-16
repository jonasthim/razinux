#[cfg(any(
    feature = "naga-dpi-write-lab",
    feature = "viper-dpi-write-lab",
    feature = "naga-dpi-wired"
))]
pub(super) use razinux_core::ipc::DpiApplyOutcome;
use razinux_core::{
    ProfileId,
    ipc::{
        AssignmentLayer, ButtonAssignmentReport, ButtonAssignmentSample, ButtonBankRow, NagaButton,
        NagaReceiverObservation, NagaReceiverRead, NagaWheelBanks,
    },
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
    ReadEffects {
        target: super::dpi::Target,
        runtime: PathBuf,
    },
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    WheelLightingTrial {
        target: super::dpi::Target,
        runtime: PathBuf,
        request: razinux_core::ipc::wheel_lighting_trial::Request,
    },
    ReadSensor {
        target: super::dpi::Target,
        runtime: PathBuf,
    },
    ReadButtons {
        target: super::dpi::Target,
        runtime: PathBuf,
    },
    #[cfg(feature = "viper-button-read-lab")]
    ReadViperButtons {
        target: super::dpi::Target,
        runtime: PathBuf,
    },
    #[cfg(feature = "viper-button-write-lab")]
    ApplyViperButton {
        target: super::dpi::Target,
        runtime: PathBuf,
        edit: razinux_core::ipc::ViperButtonEdit,
    },
    ReadSideplate {
        target: super::dpi::Target,
        runtime: PathBuf,
    },
    ReadReceiverLink {
        target: super::dpi::Target,
        runtime: PathBuf,
        read: NagaReceiverRead,
    },
    ReadNagaIdentity {
        target: super::dpi::Target,
        runtime: PathBuf,
    },
    ReadNagaConnections {
        wired: super::dpi::Target,
        receiver: super::dpi::Target,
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
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    KeyboardSlotLab {
        expected: ControlToken,
        runtime: PathBuf,
        request: Box<razinux_core::ipc::keyboard_slot::Request>,
    },
    #[cfg(any(
        feature = "naga-dpi-write-lab",
        feature = "viper-dpi-write-lab",
        feature = "naga-dpi-wired"
    ))]
    ApplyWiredDpi {
        target: super::dpi::Target,
        runtime: PathBuf,
        draft: razinux_core::ipc::DpiApplyDraft,
    },
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    ApplyWiredOnboard {
        target: super::dpi::Target,
        runtime: PathBuf,
        draft: razinux_core::ipc::OnboardApplyDraft,
    },
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    ApplyWiredPolling {
        target: super::dpi::Target,
        runtime: PathBuf,
        draft: razinux_core::ipc::PollingApplyDraft,
    },
    #[cfg(any(
        feature = "naga-side-button-write-lab",
        feature = "naga-side-button-wired-trial"
    ))]
    ApplyWiredSideButton {
        target: super::dpi::Target,
        runtime: PathBuf,
        draft: razinux_core::ipc::SideButtonApplyDraft,
    },
    #[cfg(feature = "naga-power-write-lab")]
    ApplyWiredPower {
        target: super::dpi::Target,
        runtime: PathBuf,
        draft: razinux_core::ipc::PowerApplyDraft,
    },
    #[cfg(feature = "naga-lighting-write-lab")]
    ApplyLighting {
        target: super::dpi::Target,
        runtime: PathBuf,
        draft: razinux_core::ipc::LightingApplyDraft,
    },
    #[cfg(feature = "naga-lighting-write-lab")]
    PreviewWiredLighting {
        target: super::dpi::Target,
        runtime: PathBuf,
        effect: razinux_core::ipc::LightingPreviewEffect,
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
    Effects {
        observation: razinux_core::ipc::NagaEffectsObservation,
    },
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    WheelLightingTrial {
        outcome: razinux_core::ipc::wheel_lighting_trial::Outcome,
    },
    Sensor {
        observation: razinux_core::ipc::NagaSensorObservation,
    },
    Buttons {
        sideplate_status: u8,
        samples: Vec<WorkerButtonSample>,
        bank_verified: Vec<NagaButton>,
        wheel_banks: Option<NagaWheelBanks>,
        profile_button_rows: Option<[ButtonBankRow; 2]>,
    },
    #[cfg(feature = "viper-button-read-lab")]
    ViperButtons {
        observation: razinux_core::ipc::ViperButtonObservation,
    },
    #[cfg(feature = "viper-button-write-lab")]
    ViperButtonApplied {
        outcome: razinux_core::ipc::ViperButtonApplyOutcome,
    },
    Sideplate {
        status: u8,
    },
    ReceiverLink {
        observation: NagaReceiverObservation,
    },
    NagaIdentity {
        key: razinux_core::ipc::NagaIdentityKey,
    },
    NagaConnections {
        observation: razinux_core::ipc::NagaConnectionObservation,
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
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    KeyboardSlotLab {
        outcome: razinux_core::ipc::keyboard_slot::Outcome,
    },
    #[cfg(any(
        feature = "naga-dpi-write-lab",
        feature = "viper-dpi-write-lab",
        feature = "naga-dpi-wired"
    ))]
    DpiApplied {
        outcome: DpiApplyOutcome,
    },
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    OnboardApplied {
        outcome: razinux_core::ipc::OnboardApplyOutcome,
    },
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    PollingApplied {
        outcome: razinux_core::ipc::PollingApplyOutcome,
    },
    #[cfg(any(
        feature = "naga-side-button-write-lab",
        feature = "naga-side-button-wired-trial"
    ))]
    SideButtonApplied {
        outcome: razinux_core::ipc::SideButtonApplyOutcome,
    },
    #[cfg(feature = "naga-power-write-lab")]
    PowerApplied {
        outcome: razinux_core::ipc::PowerApplyOutcome,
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
pub(super) struct WorkerButtonSample(NagaButton, AssignmentLayer, u8, u8, u8, [u8; 5]);

impl From<ButtonAssignmentSample> for WorkerButtonSample {
    fn from(sample: ButtonAssignmentSample) -> Self {
        Self(
            sample.button,
            sample.requested_layer,
            sample.report.reported_mode,
            sample.report.function_id,
            sample.report.data_size,
            sample.report.data,
        )
    }
}

impl From<WorkerButtonSample> for ButtonAssignmentSample {
    fn from(
        WorkerButtonSample(button, requested_layer, reported_mode, function_id, data_size, data): WorkerButtonSample,
    ) -> Self {
        Self {
            button,
            requested_layer,
            report: ButtonAssignmentReport {
                reported_mode,
                function_id,
                data_size,
                data,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_core::{
        inventory::{NAGA_PRO_RECEIVER_PID, NAGA_PRO_WIRED_PID},
        ipc::NagaButtonObservation,
    };
    use razinux_service::isolated_worker::MAX_BODY;

    #[test]
    fn complete_twelve_button_readback_fits_the_worker_message_limit() {
        let buttons = NagaButtonObservation::buttons_for_context(NAGA_PRO_WIRED_PID, 3).unwrap();
        assert_eq!(
            buttons
                .iter()
                .copied()
                .map(NagaButton::selector)
                .collect::<Vec<_>>(),
            [1, 2, 3, 11, 12]
                .into_iter()
                .chain(64..76)
                .collect::<Vec<_>>()
        );
        let report = ButtonAssignmentReport {
            reported_mode: u8::MAX,
            function_id: u8::MAX,
            data_size: 5,
            data: [u8::MAX; 5],
        };
        let samples = AssignmentLayer::READBACK_ORDER
            .into_iter()
            .flat_map(|layer| {
                let report = &report;
                buttons.iter().copied().map(move |button| {
                    ButtonAssignmentSample {
                        button,
                        requested_layer: layer,
                        report: report.clone(),
                    }
                    .into()
                })
            })
            .collect();
        let encoded = serde_json::to_vec(&Reply::Buttons {
            sideplate_status: 3,
            samples,
            bank_verified: Vec::new(),
            wheel_banks: None,
            profile_button_rows: None,
        })
        .unwrap();
        assert!(encoded.len() <= MAX_BODY, "{} bytes", encoded.len());
        let Reply::Buttons {
            sideplate_status,
            samples,
            bank_verified,
            wheel_banks,
            profile_button_rows,
        } = serde_json::from_slice(&encoded).unwrap()
        else {
            panic!("expected a button readback");
        };
        let mut observation = NagaButtonObservation {
            sideplate_status,
            samples: samples.into_iter().map(Into::into).collect(),
            bank_verified,
            wheel_banks,
            profile_button_rows,
        };
        assert!(observation.is_valid_for(NAGA_PRO_WIRED_PID));
        assert!(observation.is_valid_for(NAGA_PRO_RECEIVER_PID));
        observation.sideplate_status = 4;
        assert!(!observation.is_valid());
    }

    #[test]
    fn complete_six_key_button_readback_fits_the_worker_message_limit() {
        let buttons = NagaButtonObservation::buttons_for_context(NAGA_PRO_WIRED_PID, 4).unwrap();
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
                    move |button| {
                        ButtonAssignmentSample {
                            button,
                            requested_layer: layer,
                            report: report.clone(),
                        }
                        .into()
                    }
                })
            })
            .collect();
        let rows = ButtonBankRow::WHEEL_INPUTS.map(|(selector, _)| ButtonBankRow {
            selector,
            function_id: u8::MAX,
            data_size: 5,
            data: [u8::MAX; 5],
        });
        let wheel_banks = NagaWheelBanks::from_banks(&[rows.to_vec(), rows.to_vec()]);
        assert!(wheel_banks.is_some());
        let profile_button = ButtonBankRow {
            selector: ButtonBankRow::PROFILE_BUTTON_SELECTOR,
            ..rows[0].clone()
        };
        let profile_button_rows = Some([profile_button.clone(), profile_button]);
        let encoded = serde_json::to_vec(&Reply::Buttons {
            sideplate_status: 4,
            samples,
            bank_verified: buttons.clone(),
            wheel_banks: wheel_banks.clone(),
            profile_button_rows: profile_button_rows.clone(),
        })
        .unwrap();
        assert!(encoded.len() <= MAX_BODY, "{} bytes", encoded.len());
        let Reply::Buttons {
            sideplate_status,
            samples,
            bank_verified,
            wheel_banks: returned_wheel_banks,
            profile_button_rows: returned_profile_button,
        } = serde_json::from_slice(&encoded).unwrap()
        else {
            panic!("expected a button readback");
        };
        let observation = NagaButtonObservation {
            sideplate_status,
            samples: samples.into_iter().map(Into::into).collect(),
            bank_verified,
            wheel_banks: returned_wheel_banks,
            profile_button_rows: returned_profile_button,
        };
        assert!(observation.is_valid_for(NAGA_PRO_WIRED_PID));
        assert_eq!(observation.bank_verified, buttons);
        assert_eq!(observation.wheel_banks, wheel_banks);
        assert_eq!(observation.profile_button_rows, profile_button_rows);
        let mut duplicate = observation;
        duplicate.bank_verified.push(NagaButton::Primary);
        assert!(!duplicate.is_valid_for(NAGA_PRO_WIRED_PID));
    }
}
