//! Boundary shared by demonstration and real daemon clients. GUI code never owns USB.
use crate::{
    device::{Capability, Device, DeviceId},
    settings::{DeviceSettings, LightingSettings, SettingsError},
};
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackendError {
    NotFound,
    Disconnected,
    WrongKind,
    Invalid(SettingsError),
    PreviewUnavailable,
}
impl std::fmt::Display for BackendError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => f.write_str("Device not found"),
            Self::Disconnected => f.write_str("Device not connected"),
            Self::WrongKind => f.write_str("Settings belong to a different device type"),
            Self::Invalid(e) => write!(f, "Invalid settings: {e:?}"),
            Self::PreviewUnavailable => f.write_str("Lighting preview unavailable"),
        }
    }
}
impl std::error::Error for BackendError {}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyOutcome {
    Applied,
    NotMapped,
    Failed(String),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityOutcome {
    pub capability: Capability,
    pub outcome: ApplyOutcome,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyReport {
    pub device: DeviceId,
    pub capabilities: Vec<CapabilityOutcome>,
}
pub trait DeviceBackend {
    fn devices(&self) -> Vec<Device>;
    fn read(&self, id: DeviceId) -> Result<DeviceSettings, BackendError>;
    fn apply(
        &mut self,
        id: DeviceId,
        settings: &DeviceSettings,
    ) -> Result<ApplyReport, BackendError>;
    fn preview_lighting(
        &mut self,
        id: DeviceId,
        lighting: &LightingSettings,
    ) -> Result<(), BackendError>;
    fn restore_lighting(&mut self, id: DeviceId) -> Result<(), BackendError>;
}
