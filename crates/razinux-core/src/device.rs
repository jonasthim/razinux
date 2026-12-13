//! Device identity, advertised limits and honest capability support.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub type DeviceId = uuid::Uuid;

/// Digest of a validated device-reported serial. It does not authorise USB operations.
#[derive(Debug, Clone, Copy, Hash, PartialOrd, Ord, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NagaIdentityKey(pub [u8; 32]);

impl std::fmt::Display for NagaIdentityKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for byte in self.0 {
            write!(formatter, "{byte:02x}")?;
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceKind {
    Mouse,
    Keyboard,
    Headset,
    Mat,
    Dock,
    Other,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Connection {
    Usb,
    Dongle,
    Bluetooth,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Support {
    FullyMapped,
    PartlyMapped,
    RecognisedOnly,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CapLevel {
    Full,
    Partial,
    NotYet,
    Absent,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Capability {
    Lighting,
    Sensitivity,
    PollingRate,
    LiftOff,
    Power,
    Buttons,
    Keys,
    Macros,
    Battery,
    OnboardProfiles,
    Audio,
    GameMode,
    Layout,
    VolumeDial,
    FnLayer,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Range {
    pub min: u16,
    pub max: u16,
    pub step: u16,
}
impl Range {
    pub fn contains(self, value: u16) -> bool {
        self.step > 0
            && self.min <= self.max
            && (self.min..=self.max).contains(&value)
            && (value - self.min).is_multiple_of(self.step)
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ButtonDefinition {
    pub label: String,
    pub default_assignment: crate::settings::Assignment,
    /// Callout centre in thousandths of the original device artwork bounds.
    pub diagram_anchor: Option<[u16; 2]>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeyDefinition {
    pub code: String,
    pub name: String,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    #[serde(default = "one_key_unit")]
    pub height: f32,
    /// A one-row extension to the left of the main keycap, in key units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_overhang: Option<f32>,
}

fn one_key_unit() -> f32 {
    1.
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LightingZone {
    pub id: String,
    pub label: String,
    pub effects: Vec<crate::settings::Effect>,
}
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Limits {
    pub sensitivity: Option<Range>,
    pub max_stages: usize,
    pub polling_hz: Vec<u16>,
    pub lift_off: Vec<crate::settings::LiftOff>,
    pub asymmetric_cutoff: bool,
    pub buttons: Vec<ButtonDefinition>,
    pub keys: Vec<KeyDefinition>,
    pub zones: Vec<LightingZone>,
    pub per_key_effects: Vec<crate::settings::Effect>,
    pub max_light_layers: usize,
    pub layer_directions: Vec<crate::settings::Direction>,
    pub onboard_slots: u8,
    pub layouts: Vec<String>,
    pub sleep_minutes: Option<Range>,
    pub low_battery_pct: Option<Range>,
    pub period_ms: Option<Range>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GapState {
    NoProtocolData,
    ObservedNotDecoded,
    NotYet,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissingFeature {
    pub label: String,
    pub state: GapState,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityGap {
    pub description: String,
    pub summary: String,
    pub overview_hint: String,
    pub features: Vec<MissingFeature>,
    pub still_works: Option<String>,
    /// True only for authored demonstration data, not physical/reference evidence.
    pub demonstration: bool,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Device {
    pub id: DeviceId,
    pub model: String,
    pub kind: DeviceKind,
    pub connection: Connection,
    pub connected: bool,
    pub battery_pct: Option<u8>,
    pub firmware: Option<String>,
    pub receiver_firmware: Option<String>,
    pub capabilities: BTreeMap<Capability, CapLevel>,
    pub gaps: BTreeMap<Capability, CapabilityGap>,
    pub limits: Limits,
}
impl Device {
    pub fn level(&self, cap: Capability) -> CapLevel {
        self.capabilities
            .get(&cap)
            .copied()
            .unwrap_or(CapLevel::Absent)
    }
    pub fn support(&self) -> Support {
        let levels: Vec<_> = self
            .capabilities
            .values()
            .filter(|l| **l != CapLevel::Absent)
            .collect();
        if !levels.is_empty() && levels.iter().all(|l| **l == CapLevel::Full) {
            Support::FullyMapped
        } else if levels
            .iter()
            .any(|l| matches!(l, CapLevel::Full | CapLevel::Partial))
        {
            Support::PartlyMapped
        } else {
            Support::RecognisedOnly
        }
    }
}
