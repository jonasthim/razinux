//! UI state transitions shared by controls and headless interaction tests.
use razinux_core::{
    backend::*,
    device::{Capability, Device, DeviceId, DeviceKind},
    settings::DeviceSettings,
    workspace::SavedProfile,
};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RailPage {
    Gear,
    Profiles,
    Macros,
    Devices,
    Settings,
}
impl RailPage {
    pub const ALL: [Self; 5] = [
        Self::Gear,
        Self::Profiles,
        Self::Macros,
        Self::Devices,
        Self::Settings,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Gear => "Gear",
            Self::Profiles => "Profiles",
            Self::Macros => "Macros",
            Self::Devices => "Devices",
            Self::Settings => "Settings",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeviceSection {
    Overview,
    Performance,
    Buttons,
    Lighting,
    Keys,
    Audio,
    Device,
}
impl DeviceSection {
    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Performance => "Performance",
            Self::Buttons => "Buttons",
            Self::Lighting => "Lighting",
            Self::Keys => "Keys",
            Self::Audio => "Audio",
            Self::Device => "Device",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Route {
    Setup,
    Capture(DeviceId),
    Page(RailPage),
    Device(DeviceId, DeviceSection),
    SavedMouseButtons(razinux_core::ProfileId, DeviceId),
    SavedMousePerformance(razinux_core::ProfileId, DeviceId),
    SavedMouseLighting(razinux_core::ProfileId, DeviceId),
    SavedKeyboardKeys(razinux_core::ProfileId, DeviceId),
    SavedKeyboardOverview(razinux_core::ProfileId, DeviceId),
    SavedKeyboardLighting(razinux_core::ProfileId, DeviceId),
    SavedHeadsetAudio(razinux_core::ProfileId, DeviceId),
    SavedMatLighting(razinux_core::ProfileId, DeviceId),
    NativePerformance(razinux_core::inventory::UsbConnectionId),
    NativeButtons(razinux_core::inventory::UsbConnectionId),
    NativeLighting(razinux_core::inventory::UsbConnectionId),
    NativeDevice(razinux_core::inventory::UsbConnectionId),
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    NativeKeyboardKeys(razinux_core::inventory::UsbConnectionId),
}
pub fn sections(device: &Device) -> Vec<DeviceSection> {
    let has = |cap| device.level(cap) != razinux_core::device::CapLevel::Absent;
    let mut sections = vec![DeviceSection::Overview];
    match device.kind {
        DeviceKind::Mouse => {
            if [
                Capability::Sensitivity,
                Capability::PollingRate,
                Capability::LiftOff,
                Capability::Power,
            ]
            .into_iter()
            .any(has)
            {
                sections.push(DeviceSection::Performance);
            }
            if has(Capability::Buttons) {
                sections.push(DeviceSection::Buttons);
            }
        }
        DeviceKind::Keyboard
        | DeviceKind::Headset
        | DeviceKind::Mat
        | DeviceKind::Dock
        | DeviceKind::Other => {}
    }
    if has(Capability::Lighting) {
        sections.push(DeviceSection::Lighting);
    }
    if device.kind == DeviceKind::Keyboard && (has(Capability::Keys) || has(Capability::FnLayer)) {
        sections.push(DeviceSection::Keys);
    }
    if device.kind == DeviceKind::Headset && has(Capability::Audio) {
        sections.push(DeviceSection::Audio);
    }
    sections.push(DeviceSection::Device);
    sections
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockState {
    Hidden,
    Unsaved { changes: usize, can_apply: bool },
    AppliedNotSaved,
}
#[derive(Debug, Clone)]
pub struct Draft {
    pub edited: DeviceSettings,
    saved: DeviceSettings,
    last_applied: Option<DeviceSettings>,
    rollback: Option<DeviceSettings>,
    preview_active: bool,
    retry_token: razinux_core::ProfileId,
}
impl Draft {
    pub fn new(saved: DeviceSettings) -> Self {
        Self {
            edited: saved.clone(),
            saved,
            last_applied: None,
            rollback: None,
            preview_active: false,
            retry_token: razinux_core::ProfileId::new_v4(),
        }
    }
    pub fn has_preview(&self) -> bool {
        self.preview_active
    }
    pub fn preview(
        &mut self,
        id: DeviceId,
        backend: &mut dyn DeviceBackend,
    ) -> Result<(), BackendError> {
        self.retry_token = razinux_core::ProfileId::new_v4();
        if self.edited.lighting() == self.saved.lighting() {
            return self.stop_preview(id, backend);
        }
        backend.preview_lighting(id, self.edited.lighting())?;
        self.preview_active = true;
        Ok(())
    }
    pub fn stop_preview(
        &mut self,
        id: DeviceId,
        backend: &mut dyn DeviceBackend,
    ) -> Result<(), BackendError> {
        if self.preview_active {
            backend.restore_lighting(id)?;
            self.preview_active = false;
        }
        Ok(())
    }
    pub fn retry_token(&self) -> razinux_core::ProfileId {
        self.retry_token
    }
    pub fn dock(&self, connected: bool) -> DockState {
        let changes = self
            .saved
            .changed_capabilities(&self.edited)
            .map_or(1, |c| c.len());
        if changes == 0 && self.rollback.is_none() && !self.preview_active {
            DockState::Hidden
        } else if changes > 0 && connected && self.last_applied.as_ref() == Some(&self.edited) {
            DockState::AppliedNotSaved
        } else {
            DockState::Unsaved {
                changes: changes.max(1),
                can_apply: connected,
            }
        }
    }
    pub fn apply(
        &mut self,
        id: DeviceId,
        backend: &mut dyn DeviceBackend,
    ) -> Result<ApplyReport, BackendError> {
        self.retry_token = razinux_core::ProfileId::new_v4();
        self.last_applied = None;
        backend.restore_lighting(id)?;
        self.preview_active = false;
        let before = backend.read(id)?;
        let report = backend.apply(id, &self.edited)?;
        if self.rollback.is_none()
            && report
                .capabilities
                .iter()
                .any(|c| c.outcome == ApplyOutcome::Applied)
        {
            self.rollback = Some(before);
        }
        self.last_applied = report
            .capabilities
            .iter()
            .all(|c| c.outcome == ApplyOutcome::Applied)
            .then(|| self.edited.clone());
        if self.last_applied.is_some() && self.edited == self.saved {
            self.rollback = None;
        }
        Ok(report)
    }
    pub fn acknowledge_saved(&mut self, settings: DeviceSettings) {
        self.saved = settings;
        self.rollback = None;
    }
    pub fn save(
        &mut self,
        id: DeviceId,
        profile: &mut SavedProfile,
        backend: &mut dyn DeviceBackend,
    ) -> Result<ApplyReport, BackendError> {
        let device = backend
            .devices()
            .into_iter()
            .find(|d| d.id == id)
            .ok_or(BackendError::NotFound)?;
        self.edited
            .validate(&device)
            .map_err(BackendError::Invalid)?;
        profile.devices.insert(id, self.edited.clone());
        self.saved = self.edited.clone();
        let result = self.apply(id, backend);
        self.rollback = None;
        result
    }
    pub fn discard(
        &mut self,
        id: DeviceId,
        backend: &mut dyn DeviceBackend,
    ) -> Result<(), BackendError> {
        self.retry_token = razinux_core::ProfileId::new_v4();
        match backend.restore_lighting(id) {
            Err(BackendError::Disconnected) if self.rollback.is_none() && !self.preview_active => {}
            other => other?,
        }
        self.preview_active = false;
        if let Some(before) = &self.rollback {
            let report = backend.apply(id, before)?;
            if let Some(failed) = report
                .capabilities
                .iter()
                .find(|c| c.outcome != ApplyOutcome::Applied)
            {
                return Err(BackendError::Invalid(
                    razinux_core::settings::SettingsError::Invalid(
                        failed.capability,
                        "Previous settings could not be restored".into(),
                    ),
                ));
            }
        }
        self.edited = self.saved.clone();
        self.last_applied = None;
        self.rollback = None;
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Information,
    Success,
    Partial,
    Failure,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryKind {
    Preview,
    StopPreview,
    Apply,
    Save,
    Discard,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetryAction {
    pub device: DeviceId,
    pub profile: Option<razinux_core::ProfileId>,
    pub draft_token: razinux_core::ProfileId,
    pub kind: RetryKind,
    pub settings: DeviceSettings,
}
#[derive(Debug, Clone)]
pub struct Notice {
    pub id: u64,
    pub kind: NoticeKind,
    pub title: String,
    pub message: String,
    pub created_ms: u64,
    pub retry: Option<RetryAction>,
}
#[derive(Default)]
pub struct Notices {
    next: u64,
    pub items: Vec<Notice>,
}
impl Notices {
    pub fn push(&mut self, kind: NoticeKind, title: String, message: String, now: u64) -> u64 {
        let id = self.next;
        self.next = self.next.wrapping_add(1);
        self.items.push(Notice {
            id,
            kind,
            title,
            message,
            created_ms: now,
            retry: None,
        });
        id
    }
    pub fn expire(&mut self, now: u64) {
        self.items
            .retain(|n| n.kind == NoticeKind::Failure || now.saturating_sub(n.created_ms) < 5000);
    }
    pub fn dismiss(&mut self, id: u64) {
        self.items.retain(|n| n.id != id);
    }
}
/// Failed writes must remain visible even when another capability applied successfully.
pub fn report_kind(result: &Result<ApplyReport, BackendError>) -> NoticeKind {
    match result {
        Err(_) => NoticeKind::Failure,
        Ok(report)
            if report
                .capabilities
                .iter()
                .any(|c| matches!(c.outcome, ApplyOutcome::Failed(_))) =>
        {
            NoticeKind::Failure
        }
        Ok(report)
            if report
                .capabilities
                .iter()
                .any(|c| c.outcome == ApplyOutcome::NotMapped) =>
        {
            NoticeKind::Partial
        }
        Ok(_) => NoticeKind::Success,
    }
}
