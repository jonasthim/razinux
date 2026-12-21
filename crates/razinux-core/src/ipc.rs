//! Internal session protocol. Readiness is distinct from device support.
pub use crate::device::NagaIdentityKey;
use crate::{
    ProfileId,
    device::DeviceId,
    workspace::{MouseBindingInput, MouseButtonLayer},
};
pub use razinux_protocol::naga_pro::PollingRate;
pub use razinux_protocol::naga_pro::stages::{
    Observation as DpiStageBank, StageRecord as DpiStage,
};
use serde::{Deserialize, Serialize};
// The new resident accepts the verified embedded Leviathan configuration. An
// idle protocol-185 process may predate that admission and must be replaced.
pub const VERSION: u16 = 188;

mod equalizer;
pub use equalizer::{
    EQUALIZER_BANDS, EqualizerGains, EqualizerRoutePhase, EqualizerRouteRequest,
    EqualizerRouteStatus, LeviathanStereoRouteRequest, PlaybackEqualizerSettings,
    PlaybackRouteKind,
};

/// The exact saved mouse assignment to play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedTextAssignment {
    pub profile: ProfileId,
    pub device: DeviceId,
    pub input: MouseBindingInput,
    pub layer: MouseButtonLayer,
}

/// The resident’s transient selection from the saved workspace and current desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum ForegroundProfile {
    Disabled,
    NoEnabledRules,
    WorkspaceChanged,
    Waiting,
    Unavailable,
    Resolved { profile: Option<ProfileId> },
}

/// Browsing preferences resolved from the active saved profile and a desktop
/// sample. Entry IDs identify saved settings, without binding a physical wheel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum ForegroundWheelBrowsing {
    Inactive,
    WorkspaceChanged,
    Waiting,
    Unavailable,
    Resolved {
        profile: ProfileId,
        entries: Vec<WheelBrowsingEntry>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WheelBrowsingEntry {
    pub entry: DeviceId,
    pub browsing: bool,
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NagaConnectionPair {
    pub wired: crate::inventory::UsbConnectionId,
    pub receiver: crate::inventory::UsbConnectionId,
}

/// A transient comparison of two connections. Raw device serials stay in the
/// worker, and the result does not confer authority to route device operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum NagaConnectionObservation {
    ReceiverInactive,
    ReceiverLinkUnknown { raw: u8 },
    ReceiverLinkChanged,
    ReceiverSerialChanged,
    SerialUnavailable,
    MatchingSerials,
    DifferentSerials,
}

/// An explicit read on a measured mouse firmware and mode. The bank contains
/// raw device rows. Its active byte identifies a reported stage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DpiObservation {
    pub firmware: [u8; 2],
    pub mode: [u8; 2],
    pub bank: DpiStageBank,
    /// Stored profile 1 rate sampled while that profile was active on the
    /// measured wired connection. This is not a measurement of report timing.
    pub profile_one_polling_rate: Option<PollingRate>,
    /// Device-wide polling setting sampled on the measured Viper Mini.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_polling_rate: Option<PollingRate>,
    /// A pinned native read confirmed the wired trial's device context and bank.
    #[cfg(feature = "naga-dpi-wired")]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub wired_dpi_ready: bool,
}

impl DpiObservation {
    pub fn is_valid(&self) -> bool {
        self.mode == [0, 0]
            && self.bank.is_structurally_valid()
            && match self.firmware {
                [2, 1] => self.device_polling_rate.is_none(),
                [1, 3] => {
                    self.profile_one_polling_rate.is_none() && self.device_polling_rate.is_some()
                }
                _ => false,
            }
    }

    pub fn is_valid_for(&self, connection: &crate::inventory::UsbConnection) -> bool {
        #[cfg(feature = "naga-dpi-wired")]
        if self.wired_dpi_ready
            && !(connection.is_naga_dpi_wired_connection()
                && DpiApplyDraft::supports_wired_dpi_baseline(&self.bank))
        {
            return false;
        }
        self.is_valid()
            && match self.firmware {
                [2, 1] => {
                    connection.supports_naga_dpi_read()
                        && (self.profile_one_polling_rate.is_none()
                            || connection.supports_naga_polling_read())
                }
                [1, 3] => connection.supports_viper_mini_read(),
                _ => false,
            }
    }
}

#[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
mod dpi_apply;
#[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
pub use dpi_apply::{DpiApplyChange, DpiApplyDraft, DpiApplyOutcome, DpiApplyScope};
#[cfg(any(
    feature = "naga-polling-write-lab",
    feature = "viper-polling-write-lab"
))]
mod polling_apply;
#[cfg(any(
    feature = "naga-polling-write-lab",
    feature = "viper-polling-write-lab"
))]
pub use polling_apply::{PollingApplyDraft, PollingApplyOutcome};
#[cfg(feature = "naga-side-button-editor")]
mod side_button_apply;
#[cfg(feature = "naga-side-button-editor")]
pub use side_button_apply::{
    SideButtonApplyDraft, SideButtonApplyOutcome, SideButtonApplyScope, SideButtonAssignment,
    SideButtonClick, SideButtonKey,
};
#[cfg(feature = "keyboard-onboard-key-write-lab")]
pub mod keyboard_slot;
#[cfg(feature = "naga-power-write-lab")]
mod power_apply;
#[cfg(feature = "naga-power-write-lab")]
pub use power_apply::{PowerApplyDraft, PowerApplyOutcome, PowerSetting};
mod naga_buttons;
pub use naga_buttons::{
    AssignmentLayer, ButtonAssignmentReport, ButtonAssignmentSample, ButtonBankRow, NagaButton,
    NagaButtonObservation, NagaKeyModifier, NagaWheelBanks,
};
#[cfg(feature = "viper-button-read-lab")]
pub use razinux_protocol::viper_buttons::{
    Observation as ViperButtonObservation, Sample as ViperButtonSample,
};

#[cfg(feature = "viper-button-write-lab")]
mod viper_button_apply;
#[cfg(feature = "viper-button-write-lab")]
pub use viper_button_apply::{ViperButtonApplyOutcome, ViperButtonEdit};

#[cfg(feature = "naga-wired-wheel-lighting-trial")]
pub mod wheel_lighting_trial;

mod naga_lighting;
pub use naga_lighting::{
    BrightnessSample, LightingRegion, NagaLightingObservation, brightness_percent,
};
pub use razinux_protocol::naga_pro::effects::{
    EffectReport, Observation as NagaEffectsObservation, RegionEffects,
    effect_label as naga_effect_label,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NagaSensorObservation {
    pub sensor_id: u8,
    pub state_raw: u8,
    pub parameters: [u8; 8],
}

impl NagaSensorObservation {
    pub const fn is_valid(&self) -> bool {
        self.sensor_id == 4
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NagaReceiverRead {
    Link,
    Firmware,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NagaReceiverObservation {
    pub link: u8,
    pub firmware: Option<[u8; 4]>,
}

impl NagaReceiverRead {
    pub fn matches(self, observation: NagaReceiverObservation) -> bool {
        match self {
            Self::Link => observation.firmware.is_none(),
            Self::Firmware => observation.link == 0 && observation.firmware.is_some(),
        }
    }
}

mod naga_onboard;
pub use naga_onboard::{NagaOnboardObservation, ProfileListObservation};

#[cfg(feature = "naga-onboard-profile-write-lab")]
mod onboard_apply;
#[cfg(feature = "naga-onboard-profile-write-lab")]
pub use onboard_apply::{OnboardApplyDraft, OnboardApplyOutcome};

#[cfg(feature = "naga-lighting-editor")]
mod lighting_apply;
#[cfg(feature = "naga-lighting-editor")]
pub use lighting_apply::{
    BrightnessDraft, BrightnessSelection, BrightnessTarget, LightingApplyDraft,
    LightingApplyOutcome,
};
#[cfg(feature = "naga-lighting-editor")]
mod lighting_preview;
#[cfg(feature = "naga-lighting-editor")]
pub use lighting_preview::{
    LightingPreviewBreathing, LightingPreviewEffect, LightingPreviewOutcome, LightingPreviewTidal,
    PreviewStep,
};

/// Raw values from a guarded Naga Pro battery read. The charging code remains available
/// even when its meaning has not been measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NagaBatteryObservation {
    pub firmware: [u8; 2],
    pub level_raw: u8,
    pub charging_raw: u8,
}

impl NagaBatteryObservation {
    pub fn is_valid(&self) -> bool {
        self.firmware == [2, 1]
    }

    pub fn percent(self) -> u8 {
        razinux_protocol::naga_pro::battery_percent(self.level_raw)
    }
}

/// Settings observed together on the guarded power read. The timeout is the
/// stored value for on-battery operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NagaPowerObservation {
    pub idle_timeout_seconds: u16,
    pub critical_threshold_raw: u8,
}

impl NagaPowerObservation {
    pub fn critical_threshold_percent(self) -> u8 {
        razinux_protocol::naga_pro::battery_percent(self.critical_threshold_raw)
    }
}

pub const MAX_FRAME: usize = 65_536;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub version: u16,
    pub request_id: u64,
    pub body: RequestBody,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "operation",
    content = "arguments",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum RequestBody {
    AudioPlaybackObserve,
    EqualizerRouteStart {
        request: EqualizerRouteRequest,
        consent: bool,
    },
    UsbEqualizerRouteStart {
        device: crate::inventory::UsbParent,
        request: EqualizerRouteRequest,
        consent: bool,
    },
    LeviathanStereoRouteStart {
        request: LeviathanStereoRouteRequest,
        consent: bool,
    },
    UsbLeviathanStereoRouteStart {
        device: crate::inventory::UsbParent,
        request: LeviathanStereoRouteRequest,
        consent: bool,
    },
    EqualizerRouteObserve,
    EqualizerRouteStop {
        job: ProfileId,
    },
    ForegroundProfileObserve {
        generation: Option<u64>,
    },
    ForegroundWheelBrowsingObserve {
        generation: Option<u64>,
    },
    MacroPlaybackStart {
        macro_id: ProfileId,
        generation: u64,
        consent: bool,
    },
    SavedTextPlaybackStart {
        assignment: SavedTextAssignment,
        generation: u64,
        consent: bool,
    },
    MacroPlaybackPoll {
        job: ProfileId,
    },
    MacroPlaybackStop {
        job: ProfileId,
    },
    DpiReadStart {
        connection: crate::inventory::UsbConnectionId,
    },
    DpiReadPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaLightingReadStart {
        connection: crate::inventory::UsbConnectionId,
    },
    NagaLightingReadPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaEffectsReadStart {
        connection: crate::inventory::UsbConnectionId,
    },
    NagaEffectsReadPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    WheelLightingTrialStart {
        connection: crate::inventory::UsbConnectionId,
        request: wheel_lighting_trial::Request,
    },
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    WheelLightingTrialPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaSensorReadStart {
        connection: crate::inventory::UsbConnectionId,
    },
    NagaSensorReadPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "viper-button-read-lab")]
    ViperButtonReadStart {
        connection: crate::inventory::UsbConnectionId,
    },
    #[cfg(feature = "viper-button-read-lab")]
    ViperButtonReadPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "viper-button-write-lab")]
    ViperButtonApplyCapability {
        connection: crate::inventory::UsbConnectionId,
    },
    #[cfg(feature = "viper-button-write-lab")]
    ViperButtonApplyStart {
        connection: crate::inventory::UsbConnectionId,
        edit: ViperButtonEdit,
    },
    #[cfg(feature = "viper-button-write-lab")]
    ViperButtonApplyPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaButtonReadStart {
        connection: crate::inventory::UsbConnectionId,
    },
    NagaButtonReadPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaSideplateReadStart {
        connection: crate::inventory::UsbConnectionId,
    },
    NagaSideplateReadPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaReceiverLinkReadStart {
        connection: crate::inventory::UsbConnectionId,
        read: NagaReceiverRead,
    },
    NagaReceiverLinkReadPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaIdentityReadStart {
        connection: crate::inventory::UsbConnectionId,
    },
    NagaIdentityReadPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaConnectionReadStart {
        pair: NagaConnectionPair,
    },
    NagaConnectionReadPoll {
        pair: NagaConnectionPair,
        job: ProfileId,
    },
    NagaBatteryReadStart {
        connection: crate::inventory::UsbConnectionId,
    },
    NagaBatteryReadPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaPowerReadStart {
        connection: crate::inventory::UsbConnectionId,
    },
    NagaPowerReadPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    OnboardApplyCapability {
        connection: crate::inventory::UsbConnectionId,
    },
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    OnboardApplyStart {
        connection: crate::inventory::UsbConnectionId,
        draft: OnboardApplyDraft,
    },
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    OnboardApplyPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaOnboardReadStart {
        connection: crate::inventory::UsbConnectionId,
    },
    NagaOnboardReadPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "naga-lighting-editor")]
    LightingApplyCapability {
        connection: crate::inventory::UsbConnectionId,
    },
    #[cfg(feature = "naga-lighting-editor")]
    LightingApplyStart {
        connection: crate::inventory::UsbConnectionId,
        draft: LightingApplyDraft,
    },
    #[cfg(feature = "naga-lighting-editor")]
    LightingApplyPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "naga-lighting-editor")]
    LightingPreviewCapability {
        connection: crate::inventory::UsbConnectionId,
    },
    #[cfg(feature = "naga-lighting-editor")]
    LightingPreviewStart {
        connection: crate::inventory::UsbConnectionId,
        effect: LightingPreviewEffect,
    },
    #[cfg(feature = "naga-lighting-editor")]
    LightingPreviewPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "naga-lighting-editor")]
    LightingPreviewStop {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    DpiApplyCapability {
        connection: crate::inventory::UsbConnectionId,
    },
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    DpiApplyStart {
        connection: crate::inventory::UsbConnectionId,
        draft: DpiApplyDraft,
    },
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    DpiApplyPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    PollingApplyCapability {
        connection: crate::inventory::UsbConnectionId,
    },
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    PollingApplyStart {
        connection: crate::inventory::UsbConnectionId,
        draft: PollingApplyDraft,
    },
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    PollingApplyPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "naga-side-button-editor")]
    SideButtonApplyCapability {
        connection: crate::inventory::UsbConnectionId,
    },
    #[cfg(feature = "naga-side-button-editor")]
    SideButtonApplyStart {
        connection: crate::inventory::UsbConnectionId,
        draft: SideButtonApplyDraft,
    },
    #[cfg(feature = "naga-side-button-editor")]
    SideButtonApplyPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    KeyboardSlotCapability {
        connection: crate::inventory::UsbConnectionId,
    },
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    KeyboardSlotStart {
        connection: crate::inventory::UsbConnectionId,
        request: Box<keyboard_slot::Request>,
    },
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    KeyboardSlotPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "naga-power-write-lab")]
    PowerApplyCapability {
        connection: crate::inventory::UsbConnectionId,
    },
    #[cfg(feature = "naga-power-write-lab")]
    PowerApplyStart {
        connection: crate::inventory::UsbConnectionId,
        draft: PowerApplyDraft,
    },
    #[cfg(feature = "naga-power-write-lab")]
    PowerApplyPoll {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    RecordingSources {},
    RecordingSource {
        catalogue: ProfileId,
        offset: u16,
    },
    RecordingStart {
        source: ProfileId,
        consent: bool,
        stop: crate::recording::StopTrigger,
    },
    RecordingStop {
        recording: ProfileId,
    },
    RecordingPoll {
        recording: ProfileId,
    },
    RecordingChunk {
        recording: ProfileId,
        offset: u32,
    },
    RecordingCancel {
        recording: ProfileId,
    },
    InventoryBeginRead {},
    InventoryRead {
        transfer: ProfileId,
        offset: u32,
    },
    InventoryRefresh {},
    Ping,
    Status,
    Shutdown,
    ShutdownIdle {
        instance: ProfileId,
        workspace: DirectoryIdentity,
    },
    WorkspaceBeginRead,
    WorkspaceRead {
        transfer: ProfileId,
        offset: u32,
    },
    WorkspaceBeginWrite {
        expected: Option<u64>,
        length: u32,
    },
    WorkspaceWrite {
        transfer: ProfileId,
        offset: u32,
        bytes: Vec<u8>,
    },
    WorkspaceCommit {
        transfer: ProfileId,
    },
    WorkspaceAbort {
        transfer: ProfileId,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Response {
    pub version: u16,
    pub request_id: u64,
    pub body: ResponseBody,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectoryIdentity {
    pub device: u64,
    pub inode: u64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionStatus {
    pub instance: ProfileId,
    pub uptime_ms: u64,
    pub active_connections: u16,
    pub workspace_ready: bool,
    pub workspace_directory: Option<DirectoryIdentity>,
    pub device_control_ready: bool,
    pub inventory: crate::inventory::InventoryStatus,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "result",
    content = "data",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum ResponseBody {
    AudioPlaybackObserved(crate::audio_inventory::PlaybackObservation),
    EqualizerRouteStarted {
        status: EqualizerRouteStatus,
    },
    EqualizerRouteObserved {
        status: Option<EqualizerRouteStatus>,
    },
    EqualizerRouteStopAccepted {
        status: EqualizerRouteStatus,
    },
    ForegroundProfileObserved(ForegroundProfile),
    ForegroundWheelBrowsingObserved(ForegroundWheelBrowsing),
    MacroPlaybackStarted {
        job: ProfileId,
    },
    MacroPlaybackStatus {
        job: ProfileId,
        phase: MacroPlaybackPhase,
    },
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    PollingApplyCapability {
        connection: crate::inventory::UsbConnectionId,
        rates: Option<[PollingRate; 3]>,
    },
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    PollingApplyStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    PollingApplyStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        outcome: Option<PollingApplyOutcome>,
    },
    #[cfg(feature = "naga-side-button-editor")]
    SideButtonApplyCapability {
        connection: crate::inventory::UsbConnectionId,
        scope: SideButtonApplyScope,
    },
    #[cfg(feature = "naga-side-button-editor")]
    SideButtonApplyStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "naga-side-button-editor")]
    SideButtonApplyStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        outcome: Option<SideButtonApplyOutcome>,
    },
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    KeyboardSlotCapability {
        connection: crate::inventory::UsbConnectionId,
        enabled: bool,
    },
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    KeyboardSlotStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    KeyboardSlotStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        outcome: Option<keyboard_slot::Outcome>,
    },
    #[cfg(feature = "naga-power-write-lab")]
    PowerApplyCapability {
        connection: crate::inventory::UsbConnectionId,
        enabled: bool,
    },
    #[cfg(feature = "naga-power-write-lab")]
    PowerApplyStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "naga-power-write-lab")]
    PowerApplyStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        outcome: Option<PowerApplyOutcome>,
    },
    DpiReadStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    DpiReadStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        observation: Option<DpiObservation>,
    },
    NagaLightingReadStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaLightingReadStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        observation: Option<NagaLightingObservation>,
    },
    NagaEffectsReadStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaEffectsReadStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        observation: Option<NagaEffectsObservation>,
    },
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    WheelLightingTrialStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    WheelLightingTrialStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        outcome: Option<wheel_lighting_trial::Outcome>,
    },
    NagaSensorReadStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaSensorReadStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        observation: Option<NagaSensorObservation>,
    },
    #[cfg(feature = "viper-button-read-lab")]
    ViperButtonReadStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "viper-button-read-lab")]
    ViperButtonReadStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        observation: Option<ViperButtonObservation>,
    },
    #[cfg(feature = "viper-button-write-lab")]
    ViperButtonApplyCapability {
        connection: crate::inventory::UsbConnectionId,
        enabled: bool,
    },
    #[cfg(feature = "viper-button-write-lab")]
    ViperButtonApplyStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "viper-button-write-lab")]
    ViperButtonApplyStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        outcome: Option<ViperButtonApplyOutcome>,
    },
    NagaButtonReadStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaButtonReadStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        observation: Option<NagaButtonObservation>,
    },
    NagaSideplateReadStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaSideplateReadStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        status: Option<u8>,
    },
    NagaReceiverLinkReadStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaReceiverLinkReadStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        observation: Option<NagaReceiverObservation>,
    },
    NagaIdentityReadStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaIdentityReadStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        key: Option<NagaIdentityKey>,
    },
    NagaConnectionReadStarted {
        pair: NagaConnectionPair,
        job: ProfileId,
    },
    NagaConnectionReadStatus {
        pair: NagaConnectionPair,
        job: ProfileId,
        observation: Option<NagaConnectionObservation>,
    },
    NagaBatteryReadStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaBatteryReadStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        observation: Option<NagaBatteryObservation>,
    },
    NagaPowerReadStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaPowerReadStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        observation: Option<NagaPowerObservation>,
    },
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    OnboardApplyCapability {
        connection: crate::inventory::UsbConnectionId,
        enabled: bool,
    },
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    OnboardApplyStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    OnboardApplyStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        outcome: Option<OnboardApplyOutcome>,
    },
    NagaOnboardReadStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    NagaOnboardReadStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        observation: Option<NagaOnboardObservation>,
    },
    #[cfg(feature = "naga-lighting-editor")]
    LightingApplyCapability {
        connection: crate::inventory::UsbConnectionId,
        enabled: bool,
    },
    #[cfg(feature = "naga-lighting-editor")]
    LightingApplyStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "naga-lighting-editor")]
    LightingApplyStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        outcome: Option<LightingApplyOutcome>,
    },
    #[cfg(feature = "naga-lighting-editor")]
    LightingPreviewCapability {
        connection: crate::inventory::UsbConnectionId,
        enabled: bool,
    },
    #[cfg(feature = "naga-lighting-editor")]
    LightingPreviewStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(feature = "naga-lighting-editor")]
    LightingPreviewStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        outcome: Option<LightingPreviewOutcome>,
    },
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    DpiApplyCapability {
        connection: crate::inventory::UsbConnectionId,
        scope: Option<DpiApplyScope>,
    },
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    DpiApplyStarted {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
    },
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    DpiApplyStatus {
        connection: crate::inventory::UsbConnectionId,
        job: ProfileId,
        outcome: Option<DpiApplyOutcome>,
    },
    RecordingSources {
        catalogue: ProfileId,
        count: u16,
    },
    RecordingSource {
        catalogue: ProfileId,
        offset: u16,
        source: crate::recording::RecordingSource,
    },
    RecordingStarted {
        recording: ProfileId,
    },
    RecordingStatus(crate::recording::RecordingStatus),
    RecordingChunk {
        recording: ProfileId,
        offset: u32,
        total: u32,
        bytes: Vec<u8>,
    },
    RecordingCancelled {},
    InventoryReadStarted {
        transfer: ProfileId,
        status: crate::inventory::InventoryStatus,
    },
    InventoryEntry {
        transfer: ProfileId,
        offset: u32,
        entry: crate::inventory::HidEndpoint,
    },
    InventoryRefreshQueued {},
    Pong {
        instance: ProfileId,
    },
    Status(SessionStatus),
    ShutdownAccepted,
    WorkspaceEmpty,
    WorkspaceReadStarted {
        transfer: ProfileId,
        generation: u64,
        length: u32,
    },
    WorkspaceWriteStarted {
        transfer: ProfileId,
        length: u32,
    },
    WorkspaceChunk {
        transfer: ProfileId,
        offset: u32,
        bytes: Vec<u8>,
    },
    WorkspaceOffset {
        transfer: ProfileId,
        next_offset: u32,
    },
    WorkspaceSaved {
        generation: u64,
    },
    WorkspaceAborted,
    Error {
        code: ErrorCode,
        message: String,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum MacroPlaybackPhase {
    Running,
    Stopping,
    Completed,
    Cancelled,
    Failed { message: String },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    UnsupportedVersion,
    InvalidRequest,
    Unavailable,
    Busy,
    Conflict,
    Storage,
    Limit,
    Expired,
}
