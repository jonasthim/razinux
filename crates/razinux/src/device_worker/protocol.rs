use razinux_core::ProfileId;
#[cfg(feature = "naga-dpi-write-lab")]
pub(super) use razinux_core::ipc::DpiApplyOutcome;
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
        observation: razinux_core::ipc::NagaButtonObservation,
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
