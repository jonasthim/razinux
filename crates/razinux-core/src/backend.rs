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
    CaptureUnavailable,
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
            Self::CaptureUnavailable => {
                f.write_str("Report capture is unavailable for this backend")
            }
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
#[derive(Debug, Clone, PartialEq)]
pub enum RescanOutcome {
    Complete(Vec<Device>),
    Queued,
}
pub trait DeviceBackend {
    /// Poll cached background work only; never perform transport IO in a UI frame.
    fn poll(&mut self) {}
    /// Reported interfaces are distinct from resolved physical devices.
    fn inventory(&self) -> Option<&crate::inventory::InventoryView> {
        None
    }
    fn capture_available(&self, _device: DeviceId) -> bool {
        false
    }
    fn start_capture(
        &mut self,
        _device: DeviceId,
    ) -> Result<crate::capture::CaptureHandle, BackendError> {
        Err(BackendError::CaptureUnavailable)
    }
    /// Relative session timestamps, with at most MAX_CAPTURE_POLL reports returned.
    /// Calls must not perform unbounded blocking IO on the GUI thread.
    fn poll_capture(
        &mut self,
        _handle: crate::capture::CaptureHandle,
        _now_ms: u64,
        _limit: usize,
    ) -> Result<Vec<crate::workspace::Report>, BackendError> {
        Err(BackendError::CaptureUnavailable)
    }
    fn stop_capture(&mut self, _handle: crate::capture::CaptureHandle) -> Result<(), BackendError> {
        Err(BackendError::CaptureUnavailable)
    }

    /// All known models; absence of metadata must not become an inferred support claim.
    fn catalogue(&self) -> crate::catalogue::Catalogue {
        crate::catalogue::Catalogue::default()
    }
    fn rescan(&mut self) -> Result<RescanOutcome, BackendError> {
        Ok(RescanOutcome::Complete(self.devices()))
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
