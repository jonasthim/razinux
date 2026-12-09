//! Boundary shared by demonstration and real daemon clients. GUI code never owns USB.
use crate::{
    device::{Capability, Device, DeviceId},
    settings::{DeviceSettings, LightingSettings, SettingsError},
};
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackendError {
    Busy,
    Stale,
    NotFound,
    Disconnected,
    WrongKind,
    Invalid(SettingsError),
    PreviewUnavailable,
}
impl std::fmt::Display for BackendError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Stale => f.write_str("Settings changed during the operation"),
            Self::Busy => f.write_str("Another operation is in progress"),
            Self::NotFound => f.write_str("Device not found"),
            Self::Disconnected => f.write_str("Device not connected"),
            Self::WrongKind => f.write_str("Settings belong to a different device type"),
            Self::Invalid(e) => write!(f, "Invalid settings: {e}"),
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupKind {
    UsbPolicy,
    InputAccess,
    SessionService,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckState {
    Done,
    Needed,
    NotYet,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetupCheck {
    pub kind: SetupKind,
    pub state: CheckState,
    pub detail: String,
    pub command: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetupReport {
    pub demonstration: bool,
    pub checks: Vec<SetupCheck>,
}
pub trait DeviceBackend {
    fn rescan(&mut self) -> Result<Vec<Device>, BackendError> {
        Ok(self.devices())
    }
    fn setup_checks(&mut self) -> Result<SetupReport, BackendError> {
        Ok(SetupReport::default())
    }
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
