//! Backend support metadata, independent of connected inventory.
//! Demonstration entries never establish physical device support.
use crate::device::{CapLevel, Capability, Connection, Device, DeviceKind, Support};
use std::collections::BTreeMap;

mod reference;

/// A vendor-declared model association for an OS-reported Razer USB endpoint.
/// This is metadata only. It cannot establish an active receiver link,
/// physical identity, capabilities, or permission to send reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReferenceUsbModel {
    pub catalogue_product_id: u16,
    pub name: Option<&'static str>,
    pub connection: Connection,
}

pub fn reference_usb_model(vendor: u16, product: u16) -> Option<ReferenceUsbModel> {
    (vendor == 0x1532)
        .then(|| reference::usb_model(product))
        .flatten()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Catalogue {
    pub demonstration: bool,
    pub models: Vec<ModelSupport>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelSupport {
    pub model: String,
    pub kind: DeviceKind,
    pub capabilities: BTreeMap<Capability, CapLevel>,
}
impl From<&Device> for ModelSupport {
    fn from(device: &Device) -> Self {
        Self {
            model: device.model.clone(),
            kind: device.kind,
            capabilities: device.capabilities.clone(),
        }
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TypeFilter {
    #[default]
    All,
    Mice,
    Keyboards,
    Headsets,
    Other,
}
impl TypeFilter {
    pub fn matches(self, kind: DeviceKind) -> bool {
        match self {
            Self::All => true,
            Self::Mice => kind == DeviceKind::Mouse,
            Self::Keyboards => kind == DeviceKind::Keyboard,
            Self::Headsets => kind == DeviceKind::Headset,
            Self::Other => matches!(kind, DeviceKind::Mat | DeviceKind::Dock | DeviceKind::Other),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Area {
    Lighting,
    Performance,
    Assignments,
    Battery,
}
impl Catalogue {
    /// Reference model names with support scoped to verified native readouts.
    pub fn native() -> &'static Self {
        reference::catalogue()
    }

    pub fn matching(&self, kind: TypeFilter, query: &str) -> Vec<&ModelSupport> {
        let query = query.trim().to_lowercase();
        self.models
            .iter()
            .filter(|m| kind.matches(m.kind) && m.model.to_lowercase().contains(&query))
            .collect()
    }
}
impl ModelSupport {
    pub fn level(&self, area: Area) -> CapLevel {
        use Capability::*;
        let capabilities: &[Capability] = match area {
            Area::Lighting => &[Lighting],
            Area::Performance => &[Sensitivity, PollingRate, LiftOff, Power, Audio],
            Area::Assignments => &[Buttons, Keys, FnLayer],
            Area::Battery => &[Battery],
        };
        let mut mapped = false;
        let mut missing = false;
        for capability in capabilities {
            match self
                .capabilities
                .get(capability)
                .copied()
                .unwrap_or(CapLevel::Absent)
            {
                CapLevel::Partial => return CapLevel::Partial,
                CapLevel::Full => mapped = true,
                CapLevel::NotYet => missing = true,
                CapLevel::Absent => {}
            }
        }
        match (mapped, missing) {
            (true, true) => CapLevel::Partial,
            (true, false) => CapLevel::Full,
            (false, true) => CapLevel::NotYet,
            (false, false) => CapLevel::Absent,
        }
    }
    pub fn support(&self) -> Support {
        let mut mapped = false;
        let mut missing = false;
        for level in self.capabilities.values() {
            match level {
                CapLevel::Full => mapped = true,
                CapLevel::Partial => {
                    mapped = true;
                    missing = true
                }
                CapLevel::NotYet => missing = true,
                CapLevel::Absent => {}
            }
        }
        match (mapped, missing) {
            (true, false) => Support::FullyMapped,
            (true, true) => Support::PartlyMapped,
            (false, _) => Support::RecognisedOnly,
        }
    }
}
