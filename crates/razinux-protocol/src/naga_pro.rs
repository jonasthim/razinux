//! Recovered Naga Pro operations; transport and physical acceptance are separate.
use crate::{
    frame25::{EncodeError, Protocol25Encoder, Reply},
    protocol25::CommandStatus,
};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU8;

#[cfg(feature = "naga-lighting-write-lab")]
pub mod audio_meter;
mod button_bank;
pub use button_bank::{
    ButtonBankPage, ButtonBankReadError, ButtonBankRow, ScrollDirection, StoredProfileSwitch,
    StoredScroll, read_slot_one_button_banks,
};
pub mod effects;
pub mod lighting;
mod read_state;
pub mod stages;
#[cfg(feature = "viper-polling-write-lab")]
pub mod viper_polling_edit;
#[cfg(feature = "viper-dpi-write-lab")]
pub mod viper_stage_edit;
pub mod wired_edit;
#[cfg(any(
    feature = "naga-lighting-write-lab",
    feature = "naga-wired-wheel-lighting-trial"
))]
pub mod wired_effect_edit;
#[cfg(any(
    feature = "naga-lighting-write-lab",
    feature = "naga-wired-wheel-lighting-trial",
    feature = "viper-lighting-write-lab"
))]
pub mod wired_lighting_edit;
#[cfg(feature = "naga-lighting-write-lab")]
pub mod wired_lighting_frame;
#[cfg(feature = "naga-lighting-write-lab")]
pub mod wired_lighting_preview;
#[cfg(feature = "naga-onboard-profile-write-lab")]
pub mod wired_onboard_profile;
#[cfg(feature = "naga-polling-write-lab")]
pub mod wired_polling_edit;
#[cfg(feature = "naga-power-write-lab")]
pub mod wired_power_edit;
#[cfg(feature = "naga-side-button-editor")]
pub mod wired_side_button_edit;
pub use read_state::{ProfileListObservation, ReportedSerial, battery_percent};
pub const WIRED_PRODUCT_ID: u16 = 0x008f;
pub const RECEIVER_PRODUCT_ID: u16 = 0x0090;
/// Independently observed USB Protocol 2.5 getter endpoint.
pub const VIPER_MINI_PRODUCT_ID: u16 = 0x008a;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssignmentLayer {
    Normal,
    Hypershift,
}

impl AssignmentLayer {
    pub const READBACK_ORDER: [Self; 3] = [Self::Normal, Self::Hypershift, Self::Normal];

    pub fn selector(self) -> u8 {
        match self {
            Self::Normal => 0,
            Self::Hypershift => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NagaButton {
    Primary,
    Secondary,
    WheelClick,
    SensitivityUp,
    SensitivityDown,
    Side1,
    Side2,
    Side3,
    Side4,
    Side5,
    Side6,
    TwelveSide1,
    TwelveSide2,
    TwelveSide3,
    TwelveSide4,
    TwelveSide5,
    TwelveSide6,
    TwelveSide7,
    TwelveSide8,
    TwelveSide9,
    TwelveSide10,
    TwelveSide11,
    TwelveSide12,
}

impl NagaButton {
    pub const TOP: [Self; 5] = [
        Self::Primary,
        Self::Secondary,
        Self::WheelClick,
        Self::SensitivityUp,
        Self::SensitivityDown,
    ];

    /// Selectors observed on the wired six-button plate.
    pub const SIX_KEY_SIDE: [Self; 6] = [
        Self::Side1,
        Self::Side2,
        Self::Side3,
        Self::Side4,
        Self::Side5,
        Self::Side6,
    ];

    /// Selectors observed on the wired twelve-button plate.
    pub const TWELVE_KEY_SIDE: [Self; 12] = [
        Self::TwelveSide1,
        Self::TwelveSide2,
        Self::TwelveSide3,
        Self::TwelveSide4,
        Self::TwelveSide5,
        Self::TwelveSide6,
        Self::TwelveSide7,
        Self::TwelveSide8,
        Self::TwelveSide9,
        Self::TwelveSide10,
        Self::TwelveSide11,
        Self::TwelveSide12,
    ];

    pub const fn selector(self) -> u8 {
        match self {
            Self::Primary => 1,
            Self::Secondary => 2,
            Self::WheelClick => 3,
            Self::SensitivityUp => 11,
            Self::SensitivityDown => 12,
            Self::Side1 => 80,
            Self::Side2 => 81,
            Self::Side3 => 82,
            Self::Side4 => 83,
            Self::Side5 => 84,
            Self::Side6 => 85,
            Self::TwelveSide1 => 64,
            Self::TwelveSide2 => 65,
            Self::TwelveSide3 => 66,
            Self::TwelveSide4 => 67,
            Self::TwelveSide5 => 68,
            Self::TwelveSide6 => 69,
            Self::TwelveSide7 => 70,
            Self::TwelveSide8 => 71,
            Self::TwelveSide9 => 72,
            Self::TwelveSide10 => 73,
            Self::TwelveSide11 => 74,
            Self::TwelveSide12 => 75,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Primary => "Primary click",
            Self::Secondary => "Secondary click",
            Self::WheelClick => "Wheel click",
            Self::SensitivityUp => "Sensitivity up",
            Self::SensitivityDown => "Sensitivity down",
            Self::Side1 => "Side button 1",
            Self::Side2 => "Side button 2",
            Self::Side3 => "Side button 3",
            Self::Side4 => "Side button 4",
            Self::Side5 => "Side button 5",
            Self::Side6 => "Side button 6",
            Self::TwelveSide1 => "Side button 1",
            Self::TwelveSide2 => "Side button 2",
            Self::TwelveSide3 => "Side button 3",
            Self::TwelveSide4 => "Side button 4",
            Self::TwelveSide5 => "Side button 5",
            Self::TwelveSide6 => "Side button 6",
            Self::TwelveSide7 => "Side button 7",
            Self::TwelveSide8 => "Side button 8",
            Self::TwelveSide9 => "Side button 9",
            Self::TwelveSide10 => "Side button 10",
            Self::TwelveSide11 => "Side button 11",
            Self::TwelveSide12 => "Side button 12",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum NagaKeyModifier {
    LeftControl = 1,
    LeftShift = 2,
    LeftAlt = 4,
    LeftMeta = 8,
    RightControl = 16,
    RightShift = 32,
    RightAlt = 64,
    RightMeta = 128,
}

impl NagaKeyModifier {
    /// The order returned by the Synapse onboard assignment decoder.
    pub const DECODE_ORDER: [Self; 8] = [
        Self::LeftAlt,
        Self::LeftControl,
        Self::LeftShift,
        Self::RightAlt,
        Self::RightControl,
        Self::RightShift,
        Self::LeftMeta,
        Self::RightMeta,
    ];

    pub const fn bit(self) -> u8 {
        self as u8
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ButtonAssignmentReport {
    /// The observed byte can differ from the requested layer selector.
    pub reported_mode: u8,
    pub function_id: u8,
    pub data_size: u8,
    pub data: [u8; 5],
}
impl ButtonAssignmentReport {
    pub fn is_valid(&self) -> bool {
        usize::from(self.data_size) <= self.data.len()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PollingRate {
    Hz125,
    Hz500,
    Hz1000,
}

const AVAGO_PROXIMITY_SELECTOR: [u8; 2] = [0, 4];

/// Getter-only operations admitted by an isolated diagnostic worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "query", rename_all = "snake_case", deny_unknown_fields)]
pub enum Query {
    FirmwareVersion {},
    ExtendedFirmwareVersion {},
    ReceiverFirmwareVersion {},
    ReceiverExtendedFirmwareVersion {},
    DeviceMode {},
    ReceiverLink {},
    Polling {},
    Dpi {
        class_id: u8,
    },
    ProfilePolling {
        profile_id: u8,
    },
    Serial {},
    Edition {},
    Sideplate {},
    ActiveProfile {},
    ProfileCount {},
    ProfileCapacity {},
    ProfileList {},
    BatteryLevel {},
    ChargingStatus {},
    IdleSleepTimeout {},
    CriticalBatteryThreshold {},
    NormalStages {},
    ProximitySensorList {},
    ProximitySensorState {},
    ProximitySensorConfiguration {},
    LightingRegions {},
    LightingEffectList {
        region: NonZeroU8,
    },
    LightingEffect {
        region: NonZeroU8,
        profile: effects::ProfileSelector,
    },
    ForceChromaControl {},
    SlotOneBrightness {
        region: NonZeroU8,
    },
    LiveBrightness {
        region: NonZeroU8,
    },
    SlotOneButtonAssignment {
        button: NagaButton,
        layer: AssignmentLayer,
    },
    SlotOneButtonBankPage {
        layer: AssignmentLayer,
        page: ButtonBankPage,
    },
}
impl Query {
    pub fn supports_usb_product(self, product_id: u16) -> bool {
        match self {
            // Viper Mini admits only the four getters independently observed on firmware 1.3.
            Self::FirmwareVersion {}
            | Self::DeviceMode {}
            | Self::Polling {}
            | Self::NormalStages {} => {
                matches!(
                    product_id,
                    WIRED_PRODUCT_ID | RECEIVER_PRODUCT_ID | VIPER_MINI_PRODUCT_ID
                )
            }
            Self::ReceiverLink {}
            | Self::ReceiverFirmwareVersion {}
            | Self::ReceiverExtendedFirmwareVersion {} => product_id == RECEIVER_PRODUCT_ID,
            Self::SlotOneButtonAssignment { button, .. }
                if NagaButton::SIX_KEY_SIDE.contains(&button) =>
            {
                product_id == WIRED_PRODUCT_ID
            }
            // Viper Mini slot 1 brightness and its reported zone list were measured separately.
            Self::LightingRegions {} | Self::SlotOneBrightness { .. } => {
                matches!(
                    product_id,
                    WIRED_PRODUCT_ID | RECEIVER_PRODUCT_ID | VIPER_MINI_PRODUCT_ID
                )
            }
            Self::ExtendedFirmwareVersion {}
            | Self::SlotOneButtonBankPage { .. }
            | Self::LightingEffectList { .. }
            | Self::LightingEffect { .. }
            | Self::LiveBrightness { .. }
            | Self::ForceChromaControl {}
            | Self::ProfileCapacity {}
            | Self::ProximitySensorList {}
            | Self::ProximitySensorState {}
            | Self::ProximitySensorConfiguration {} => product_id == WIRED_PRODUCT_ID,
            _ => matches!(product_id, WIRED_PRODUCT_ID | RECEIVER_PRODUCT_ID),
        }
    }

    pub fn matches_response(self, response: &Response) -> bool {
        match (self, response) {
            (Self::FirmwareVersion {}, Response::Firmware { .. })
            | (Self::ExtendedFirmwareVersion {}, Response::ExtendedFirmware { .. })
            | (Self::ReceiverFirmwareVersion {}, Response::ReceiverFirmware { .. })
            | (
                Self::ReceiverExtendedFirmwareVersion {},
                Response::ReceiverExtendedFirmware { .. },
            )
            | (Self::DeviceMode {}, Response::DeviceMode { .. })
            | (Self::ReceiverLink {}, Response::ReceiverLink { .. })
            | (Self::ForceChromaControl {}, Response::ForceChromaControl { .. })
            | (Self::Polling {}, Response::Polling { .. }) => true,
            (Self::Serial {}, Response::Serial { .. })
            | (Self::Edition {}, Response::Edition { .. })
            | (Self::Sideplate {}, Response::Sideplate { .. })
            | (Self::ActiveProfile {}, Response::ActiveProfile { .. })
            | (Self::BatteryLevel {}, Response::BatteryLevel { .. })
            | (Self::ChargingStatus {}, Response::ChargingStatus { .. })
            | (Self::IdleSleepTimeout {}, Response::IdleSleepTimeout { .. })
            | (Self::CriticalBatteryThreshold {}, Response::CriticalBatteryThreshold { .. })
            | (Self::ProximitySensorList {}, Response::ProximitySensorList { .. })
            | (Self::ProximitySensorState {}, Response::ProximitySensorState { .. })
            | (
                Self::ProximitySensorConfiguration {},
                Response::ProximitySensorConfiguration { .. },
            )
            | (Self::ProfileCapacity {}, Response::ProfileCapacity { .. })
            | (Self::ProfileCount {}, Response::ProfileCount { .. }) => true,
            (Self::ProfileList {}, Response::ProfileList { value }) => {
                value.is_structurally_valid()
            }
            (Self::NormalStages {}, Response::NormalStages { bank }) => {
                bank.is_structurally_valid()
            }
            (Self::LightingRegions {}, Response::LightingRegions { regions }) => {
                lighting::valid_regions(regions)
            }
            (
                Self::LightingEffectList { region },
                Response::LightingEffectList {
                    region: returned,
                    ids,
                },
            ) => region == *returned && effects::valid_list(ids),
            (
                Self::LightingEffect { region, profile },
                Response::LightingEffect {
                    region: returned,
                    requested_profile,
                    report,
                },
            ) => region == *returned && profile == *requested_profile && report.is_valid(),
            (
                Self::SlotOneBrightness { region },
                Response::SlotOneBrightness {
                    region: returned, ..
                },
            )
            | (
                Self::LiveBrightness { region },
                Response::LiveBrightness {
                    region: returned, ..
                },
            ) => region == *returned,
            (
                Self::SlotOneButtonAssignment { button, layer },
                Response::SlotOneButtonAssignment {
                    button: returned_button,
                    requested_layer,
                    report,
                },
            ) => button == *returned_button && layer == *requested_layer && report.is_valid(),
            (
                Self::SlotOneButtonBankPage { layer, page },
                Response::SlotOneButtonBankPage {
                    layer: returned_layer,
                    page: returned_page,
                    rows,
                },
            ) => layer == *returned_layer && page == *returned_page && page.matches_rows(rows),
            (
                Self::Dpi { class_id },
                Response::Dpi {
                    class_id: returned, ..
                },
            ) => class_id == *returned,
            (
                Self::ProfilePolling { profile_id },
                Response::ProfilePolling {
                    profile_id: returned,
                    ..
                },
            ) => profile_id == *returned,
            _ => false,
        }
    }
}
impl From<Query> for Command {
    fn from(query: Query) -> Self {
        match query {
            Query::FirmwareVersion {} => Self::FirmwareVersion,
            Query::ExtendedFirmwareVersion {} => Self::ExtendedFirmwareVersion,
            Query::ReceiverFirmwareVersion {} => Self::ReceiverFirmwareVersion,
            Query::ReceiverExtendedFirmwareVersion {} => Self::ReceiverExtendedFirmwareVersion,
            Query::DeviceMode {} => Self::DeviceMode,
            Query::ReceiverLink {} => Self::ReceiverLink,
            Query::Polling {} => Self::Polling,
            Query::Dpi { class_id } => Self::Dpi { class_id },
            Query::ProfilePolling { profile_id } => Self::ProfilePolling { profile_id },
            Query::Serial {} => Self::Serial,
            Query::Edition {} => Self::Edition,
            Query::Sideplate {} => Self::Sideplate,
            Query::ActiveProfile {} => Self::ActiveProfile,
            Query::ProfileCount {} => Self::ProfileCount,
            Query::ProfileCapacity {} => Self::ProfileCapacity,
            Query::ProfileList {} => Self::ProfileList,
            Query::BatteryLevel {} => Self::BatteryLevel,
            Query::ChargingStatus {} => Self::ChargingStatus,
            Query::IdleSleepTimeout {} => Self::IdleSleepTimeout,
            Query::CriticalBatteryThreshold {} => Self::CriticalBatteryThreshold,
            Query::NormalStages {} => Self::NormalStages,
            Query::ProximitySensorList {} => Self::ProximitySensorList,
            Query::ProximitySensorState {} => Self::ProximitySensorState,
            Query::ProximitySensorConfiguration {} => Self::ProximitySensorConfiguration,
            Query::LightingRegions {} => Self::LightingRegions,
            Query::ForceChromaControl {} => Self::ForceChromaControl,
            Query::LightingEffectList { region } => Self::LightingEffectList { region },
            Query::LightingEffect { region, profile } => Self::LightingEffect { region, profile },
            Query::SlotOneBrightness { region } => Self::SlotOneBrightness { region },
            Query::LiveBrightness { region } => Self::LiveBrightness { region },
            Query::SlotOneButtonAssignment { button, layer } => {
                Self::SlotOneButtonAssignment { button, layer }
            }
            Query::SlotOneButtonBankPage { layer, page } => {
                Self::SlotOneButtonBankPage { layer, page }
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Command {
    FirmwareVersion,
    ExtendedFirmwareVersion,
    ReceiverFirmwareVersion,
    ReceiverExtendedFirmwareVersion,
    DeviceMode,
    ReceiverLink,
    Polling,
    Dpi {
        class_id: u8,
    },
    SetDpi {
        class_id: u8,
        x: u16,
        y: u16,
    },
    ProfilePolling {
        profile_id: u8,
    },
    SetProfilePolling {
        profile_id: u8,
        rate: PollingRate,
    },
    Serial,
    Edition,
    Sideplate,
    ActiveProfile,
    ProfileCount,
    ProfileCapacity,
    ProfileList,
    BatteryLevel,
    ChargingStatus,
    IdleSleepTimeout,
    CriticalBatteryThreshold,
    NormalStages,
    ProximitySensorList,
    ProximitySensorState,
    ProximitySensorConfiguration,
    LightingRegions,
    LightingEffectList {
        region: NonZeroU8,
    },
    LightingEffect {
        region: NonZeroU8,
        profile: effects::ProfileSelector,
    },
    ForceChromaControl,
    SlotOneBrightness {
        region: NonZeroU8,
    },
    LiveBrightness {
        region: NonZeroU8,
    },
    SlotOneButtonAssignment {
        button: NagaButton,
        layer: AssignmentLayer,
    },
    SlotOneButtonBankPage {
        layer: AssignmentLayer,
        page: ButtonBankPage,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "response", rename_all = "snake_case", deny_unknown_fields)]
pub enum Response {
    Serial {
        value: ReportedSerial,
    },
    Edition {
        keyboard_layout: u8,
        edition: u8,
        firmware_id: u8,
    },
    Sideplate {
        status: u8,
    },
    ActiveProfile {
        profile_id: u8,
    },
    ProfileCount {
        count: u8,
    },
    ProfileCapacity {
        maximum: u8,
    },
    ProfileList {
        value: ProfileListObservation,
    },
    BatteryLevel {
        raw: u8,
    },
    ChargingStatus {
        raw: u8,
    },
    ReceiverLink {
        raw: u8,
    },
    IdleSleepTimeout {
        seconds: u16,
    },
    CriticalBatteryThreshold {
        raw: u8,
    },
    NormalStages {
        bank: stages::Observation,
    },
    ProximitySensorList {
        reported_total: u8,
        sensor_id: u8,
    },
    ProximitySensorState {
        raw: u8,
    },
    ProximitySensorConfiguration {
        parameters: [u8; 8],
    },
    LightingRegions {
        regions: Vec<lighting::Region>,
    },
    LightingEffectList {
        region: NonZeroU8,
        ids: Vec<u8>,
    },
    LightingEffect {
        region: NonZeroU8,
        requested_profile: effects::ProfileSelector,
        report: effects::EffectReport,
    },
    ForceChromaControl {
        raw: u8,
    },
    SlotOneBrightness {
        region: NonZeroU8,
        raw: u8,
    },
    LiveBrightness {
        region: NonZeroU8,
        raw: u8,
    },
    SlotOneButtonAssignment {
        button: NagaButton,
        requested_layer: AssignmentLayer,
        report: ButtonAssignmentReport,
    },
    SlotOneButtonBankPage {
        layer: AssignmentLayer,
        page: ButtonBankPage,
        rows: Vec<ButtonBankRow>,
    },
    DeviceMode {
        mode: u8,
        parameter: u8,
    },
    Polling {
        rate: PollingRate,
    },
    Firmware {
        major: u8,
        minor: u8,
    },
    ExtendedFirmware {
        major: u8,
        minor: u8,
        internal: u8,
        reserved: u8,
    },
    ReceiverFirmware {
        version: [u8; 2],
    },
    ReceiverExtendedFirmware {
        version: [u8; 4],
    },
    Dpi {
        class_id: u8,
        x: u16,
        y: u16,
        z: u16,
    },
    ProfilePolling {
        profile_id: u8,
        rate: PollingRate,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Frame(EncodeError),
    DpiValue(u16),
    DeviceStatus(CommandStatus),
    PayloadLength { expected: usize, actual: usize },
    SelectorMismatch,
    PollingPeriod(u8),
    ProfileListLength(usize),
    LightingRegions,
    LightingEffectLength(usize),
    AssignmentDataSize(u8),
    InvalidButtonBankPage,
    Stages(stages::Error),
}

impl PollingRate {
    pub fn hertz(self) -> u16 {
        match self {
            Self::Hz125 => 125,
            Self::Hz500 => 500,
            Self::Hz1000 => 1000,
        }
    }
    fn period(self) -> u8 {
        match self {
            Self::Hz125 => 8,
            Self::Hz500 => 2,
            Self::Hz1000 => 1,
        }
    }
    fn from_period(value: u8) -> Result<Self, Error> {
        match value {
            8 => Ok(Self::Hz125),
            2 => Ok(Self::Hz500),
            1 => Ok(Self::Hz1000),
            other => Err(Error::PollingPeriod(other)),
        }
    }
}

fn slot_one_brightness(region_id: NonZeroU8) -> crate::lighting25::BrightnessQuery {
    crate::lighting25::BrightnessQuery::stored(NonZeroU8::MIN, region_id)
}

impl From<crate::lighting25::BrightnessReadError> for Error {
    fn from(error: crate::lighting25::BrightnessReadError) -> Self {
        use crate::lighting25::BrightnessReadError;
        match error {
            BrightnessReadError::DeviceStatus(status) => Self::DeviceStatus(status),
            BrightnessReadError::PayloadLength(actual) => Self::PayloadLength {
                expected: 3,
                actual,
            },
            BrightnessReadError::SelectorMismatch => Self::SelectorMismatch,
        }
    }
}

impl Command {
    /// Encode the operation body. Class/profile selectors are raw protocol IDs;
    /// choosing a software or onboard context requires separately traced state.
    pub fn encode(self, encoder: &mut Protocol25Encoder) -> Result<[u8; 90], Error> {
        if matches!(self, Self::NormalStages) {
            return stages::encode_query(encoder).map_err(Error::Stages);
        }
        let (header, payload) = match self {
            Self::Serial => ([22, 0, 0x82], [0; 7]),
            Self::Edition => ([3, 0, 0x86], [0; 7]),
            Self::Sideplate => ([1, 0, 0xb9], [0; 7]),
            Self::ActiveProfile => ([1, 5, 0x84], [0; 7]),
            Self::ProfileCount => ([1, 5, 0x80], [0; 7]),
            Self::ProfileCapacity => ([1, 5, 0x8a], [0; 7]),
            Self::ProfileList => ([80, 5, 0x81], [0; 7]),
            Self::BatteryLevel => ([2, 7, 0x80], [0; 7]),
            Self::ChargingStatus => ([2, 7, 0x84], [0; 7]),
            Self::ReceiverLink => ([1, 0, 0xb8], [0; 7]),
            Self::IdleSleepTimeout => ([2, 7, 0x83], [0; 7]),
            Self::CriticalBatteryThreshold => ([1, 7, 0x81], [0; 7]),
            Self::NormalStages => unreachable!("handled above"),
            Self::ProximitySensorList => ([2, 0x0b, 0x80], [0; 7]),
            Self::ProximitySensorState | Self::ProximitySensorConfiguration => {
                let mut payload = [0; 7];
                payload[..2].copy_from_slice(&AVAGO_PROXIMITY_SELECTOR);
                let header = if matches!(self, Self::ProximitySensorState) {
                    [3, 0x0b, 0x83]
                } else {
                    [10, 0x0b, 0x85]
                };
                (header, payload)
            }
            Self::LightingRegions => ([80, 0x0f, 0x80], [0; 7]),
            Self::ForceChromaControl => ([1, 0x0f, 0x90], [0; 7]),
            Self::LightingEffectList { region } => {
                ([80, 0x0f, 0x81], [region.get(), 0, 0, 0, 0, 0, 0])
            }
            Self::LightingEffect { region, profile } => (
                [80, 0x0f, 0x82],
                [profile.byte(), region.get(), 0, 0, 0, 0, 0],
            ),
            Self::SlotOneBrightness { region } => {
                return slot_one_brightness(region)
                    .encode(encoder)
                    .map_err(Error::Frame);
            }
            Self::LiveBrightness { region } => {
                return crate::lighting25::BrightnessQuery::live(region)
                    .encode(encoder)
                    .map_err(Error::Frame);
            }
            Self::SlotOneButtonAssignment { button, layer } => (
                [10, 2, 0x8c],
                [1, button.selector(), layer.selector(), 0, 0, 0, 0],
            ),
            Self::SlotOneButtonBankPage { layer, page } => {
                let [slot, bank, offset] = page.selectors(layer);
                (
                    [button_bank::PAYLOAD_LEN as u8, 2, 0x8e],
                    [slot, bank, offset, 0, 0, 0, 0],
                )
            }
            Self::DeviceMode => ([2, 0, 0x84], [0; 7]),
            Self::Polling => ([1, 0, 0x85], [0; 7]),
            Self::FirmwareVersion => ([2, 0, 0x81], [0; 7]),
            Self::ExtendedFirmwareVersion => ([4, 0, 0x87], [0; 7]),
            Self::ReceiverFirmwareVersion => ([2, 0, 0x91], [0; 7]),
            Self::ReceiverExtendedFirmwareVersion => ([4, 0, 0x93], [0; 7]),
            Self::Dpi { class_id } => ([7, 4, 0x85], [class_id, 0, 0, 0, 0, 0, 0]),
            Self::SetDpi { class_id, x, y } => {
                for value in [x, y] {
                    if !(100..=20_000).contains(&value) || value % 50 != 0 {
                        return Err(Error::DpiValue(value));
                    }
                }
                let [xh, xl] = x.to_be_bytes();
                let [yh, yl] = y.to_be_bytes();
                ([7, 4, 5], [class_id, xh, xl, yh, yl, 0, 0])
            }
            Self::ProfilePolling { profile_id } => ([2, 0, 0x8e], [profile_id, 0, 0, 0, 0, 0, 0]),
            Self::SetProfilePolling { profile_id, rate } => {
                ([2, 0, 14], [profile_id, rate.period(), 0, 0, 0, 0, 0])
            }
        };
        encoder.encode(header, &payload, None).map_err(Error::Frame)
    }

    /// Decode an already correlated successful operation response. A set response
    /// is an acknowledgement; independent readback is still required to establish
    /// observed state. Unknown polling periods are rejected, never guessed.
    pub fn decode(self, reply: Reply<'_>) -> Result<Response, Error> {
        if reply.status != CommandStatus::Success {
            return Err(Error::DeviceStatus(reply.status));
        }
        if matches!(self, Self::NormalStages) {
            return stages::decode_observation(reply)
                .map(|bank| Response::NormalStages { bank })
                .map_err(Error::Stages);
        }
        if matches!(self, Self::LightingRegions) {
            return lighting::decode_regions(reply.payload)
                .map(|regions| Response::LightingRegions { regions });
        }
        match self {
            Self::LightingEffectList { region } => {
                return effects::decode_list(region, reply.payload);
            }
            Self::LightingEffect { region, profile } => {
                return effects::decode_report(region, profile, reply.payload);
            }
            Self::SlotOneBrightness { region } => {
                return slot_one_brightness(region)
                    .decode(reply)
                    .map(|raw| Response::SlotOneBrightness { region, raw })
                    .map_err(Error::from);
            }
            Self::LiveBrightness { region } => {
                return crate::lighting25::BrightnessQuery::live(region)
                    .decode(reply)
                    .map(|raw| Response::LiveBrightness { region, raw })
                    .map_err(Error::from);
            }
            _ => {}
        }
        if matches!(self, Self::ProfileList) {
            let data = reply.payload;
            if !(1..=80).contains(&data.len()) {
                return Err(Error::ProfileListLength(data.len()));
            }
            return Ok(Response::ProfileList {
                value: ProfileListObservation {
                    reported_total: data[0],
                    returned: data[1..].to_vec(),
                },
            });
        }
        let expected = match self {
            Self::Serial => 22,
            Self::Edition | Self::ProximitySensorState => 3,
            Self::ExtendedFirmwareVersion | Self::ReceiverExtendedFirmwareVersion => 4,
            Self::Polling
            | Self::Sideplate
            | Self::ReceiverLink
            | Self::ForceChromaControl
            | Self::ActiveProfile
            | Self::ProfileCount
            | Self::ProfileCapacity
            | Self::CriticalBatteryThreshold => 1,
            Self::Dpi { .. } | Self::SetDpi { .. } => 7,
            Self::SlotOneButtonAssignment { .. } | Self::ProximitySensorConfiguration => 10,
            Self::SlotOneButtonBankPage { .. } => button_bank::PAYLOAD_LEN,
            _ => 2,
        };
        if reply.payload.len() != expected {
            return Err(Error::PayloadLength {
                expected,
                actual: reply.payload.len(),
            });
        }
        let data = reply.payload;
        match self {
            Self::Serial => {
                let mut raw = [0; 22];
                raw.copy_from_slice(data);
                Ok(Response::Serial {
                    value: ReportedSerial { raw },
                })
            }
            Self::Edition => Ok(Response::Edition {
                keyboard_layout: data[0],
                edition: data[1],
                firmware_id: data[2],
            }),
            Self::Sideplate => Ok(Response::Sideplate { status: data[0] }),
            Self::ReceiverLink => Ok(Response::ReceiverLink { raw: data[0] }),
            Self::ForceChromaControl => Ok(Response::ForceChromaControl { raw: data[0] }),
            Self::ActiveProfile => Ok(Response::ActiveProfile {
                profile_id: data[0],
            }),
            Self::ProfileCount => Ok(Response::ProfileCount { count: data[0] }),
            Self::ProfileCapacity => Ok(Response::ProfileCapacity { maximum: data[0] }),
            Self::IdleSleepTimeout => Ok(Response::IdleSleepTimeout {
                seconds: u16::from_be_bytes([data[0], data[1]]),
            }),
            Self::CriticalBatteryThreshold => {
                Ok(Response::CriticalBatteryThreshold { raw: data[0] })
            }
            Self::BatteryLevel | Self::ChargingStatus => {
                if data[0] != 0 {
                    return Err(Error::SelectorMismatch);
                }
                Ok(match self {
                    Self::BatteryLevel => Response::BatteryLevel { raw: data[1] },
                    _ => Response::ChargingStatus { raw: data[1] },
                })
            }
            Self::ProfileList
            | Self::NormalStages
            | Self::LightingRegions
            | Self::SlotOneBrightness { .. }
            | Self::LiveBrightness { .. }
            | Self::LightingEffectList { .. }
            | Self::LightingEffect { .. } => {
                unreachable!("handled above")
            }
            Self::ProximitySensorList => Ok(Response::ProximitySensorList {
                reported_total: data[0],
                sensor_id: data[1],
            }),
            Self::ProximitySensorState | Self::ProximitySensorConfiguration => {
                if data[..2] != AVAGO_PROXIMITY_SELECTOR {
                    return Err(Error::SelectorMismatch);
                }
                if matches!(self, Self::ProximitySensorState) {
                    Ok(Response::ProximitySensorState { raw: data[2] })
                } else {
                    let mut parameters = [0; 8];
                    parameters.copy_from_slice(&data[2..]);
                    Ok(Response::ProximitySensorConfiguration { parameters })
                }
            }
            Self::SlotOneButtonAssignment { button, layer } => {
                if data[..2] != [1, button.selector()] {
                    return Err(Error::SelectorMismatch);
                }
                let mut assignment_data = [0; 5];
                assignment_data.copy_from_slice(&data[5..10]);
                if usize::from(data[4]) > assignment_data.len() {
                    return Err(Error::AssignmentDataSize(data[4]));
                }
                Ok(Response::SlotOneButtonAssignment {
                    button,
                    requested_layer: layer,
                    report: ButtonAssignmentReport {
                        reported_mode: data[2],
                        function_id: data[3],
                        data_size: data[4],
                        data: assignment_data,
                    },
                })
            }
            Self::SlotOneButtonBankPage { layer, page } => Ok(Response::SlotOneButtonBankPage {
                layer,
                page,
                rows: page.decode(layer, data)?,
            }),
            Self::DeviceMode => Ok(Response::DeviceMode {
                mode: data[0],
                parameter: data[1],
            }),
            Self::Polling => Ok(Response::Polling {
                rate: PollingRate::from_period(data[0])?,
            }),
            Self::FirmwareVersion => Ok(Response::Firmware {
                major: data[0],
                minor: data[1],
            }),
            Self::ExtendedFirmwareVersion => Ok(Response::ExtendedFirmware {
                major: data[0],
                minor: data[1],
                internal: data[2],
                reserved: data[3],
            }),
            Self::ReceiverFirmwareVersion => Ok(Response::ReceiverFirmware {
                version: [data[0], data[1]],
            }),
            Self::ReceiverExtendedFirmwareVersion => Ok(Response::ReceiverExtendedFirmware {
                version: [data[0], data[1], data[2], data[3]],
            }),
            Self::Dpi { class_id } | Self::SetDpi { class_id, .. } => {
                if data[0] != class_id {
                    return Err(Error::SelectorMismatch);
                }
                Ok(Response::Dpi {
                    class_id,
                    x: u16::from_be_bytes([data[1], data[2]]),
                    y: u16::from_be_bytes([data[3], data[4]]),
                    z: u16::from_be_bytes([data[5], data[6]]),
                })
            }
            Self::ProfilePolling { profile_id } | Self::SetProfilePolling { profile_id, .. } => {
                if data[0] != profile_id {
                    return Err(Error::SelectorMismatch);
                }
                Ok(Response::ProfilePolling {
                    profile_id,
                    rate: PollingRate::from_period(data[1])?,
                })
            }
        }
    }
}
