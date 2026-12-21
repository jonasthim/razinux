//! OS-reported Razer HID interfaces. These are not verified physical-device,
//! receiver-child, capability or settings identities.
#[cfg(feature = "naga-lighting-editor")]
use crate::ipc::BrightnessTarget;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
pub const MAX_ENDPOINTS: usize = 1024;
pub const MAX_PATH_BYTES: usize = 4096;
pub use razinux_protocol::naga_pro::{
    RECEIVER_PRODUCT_ID as NAGA_PRO_RECEIVER_PID, VIPER_MINI_PRODUCT_ID as VIPER_MINI_PID,
    WIRED_PRODUCT_ID as NAGA_PRO_WIRED_PID,
};
/// Ephemeral observed-connection handle, unrelated to saved software profiles.
pub use uuid::Uuid as UsbConnectionId;
/// One observed canonical kernel node generation, never a stable device identity.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UsbGeneration {
    pub sysfs_path: Vec<u8>,
    pub device: u64,
    pub inode: u64,
    pub changed: i64,
    pub changed_ns: i64,
}
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UsbParent {
    pub generation: UsbGeneration,
    pub vendor_id: u16,
    pub product_id: u16,
    /// USB product text, separate from the unchanged raw HID product field.
    pub product: Option<String>,
}
impl UsbParent {
    /// A kernel USB generation identifies a connection independently of display text.
    pub fn same_connection(&self, other: &Self) -> bool {
        self.vendor_id == other.vendor_id
            && self.product_id == other.product_id
            && self.generation == other.generation
    }

    pub fn is_valid(&self) -> bool {
        let generation = &self.generation;
        generation.inode != 0
            && (0..1_000_000_000).contains(&generation.changed_ns)
            && generation.sysfs_path.first() == Some(&b'/')
            && generation.sysfs_path.len() <= MAX_PATH_BYTES
            && !generation.sysfs_path.contains(&0)
            && generation.sysfs_path[1..]
                .split(|b| *b == b'/')
                .all(|part| !part.is_empty() && part != b"." && part != b"..")
            && self
                .product
                .as_ref()
                .is_none_or(|name| name.len() <= 1024 && name.chars().count() <= 256)
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum HidAssociation {
    Unresolved,
    Usb {
        handle: UsbConnectionId,
        parent: UsbParent,
    },
}
/// A read-only observation, never permission or authority to control a device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsbConnection {
    pub handle: UsbConnectionId,
    pub parent: UsbParent,
    pub endpoints: Vec<HidEndpoint>,
}
impl UsbConnection {
    /// Metadata eligibility for requesting a read. The worker must still bind
    /// the current interface and validate the firmware and operating mode.
    pub fn supports_naga_dpi_read(&self) -> bool {
        matches!(
            self.parent.product_id,
            NAGA_PRO_WIRED_PID | NAGA_PRO_RECEIVER_PID
        ) && self.has_control_interface()
    }

    pub fn supports_viper_mini_read(&self) -> bool {
        self.parent.product_id == VIPER_MINI_PID && self.has_control_interface()
    }

    pub fn supports_mouse_dpi_read(&self) -> bool {
        self.supports_naga_dpi_read() || self.supports_viper_mini_read()
    }

    fn has_control_interface(&self) -> bool {
        self.parent.vendor_id == 0x1532
            && self.endpoints.iter().filter(|e| e.interface == 0).count() == 1
    }

    pub fn supports_naga_wired_identity_read(&self) -> bool {
        self.parent.product_id == NAGA_PRO_WIRED_PID && self.supports_naga_dpi_read()
    }

    pub fn supports_naga_receiver_link_read(&self) -> bool {
        self.parent.product_id == NAGA_PRO_RECEIVER_PID && self.supports_naga_dpi_read()
    }

    pub fn supports_naga_polling_read(&self) -> bool {
        self.supports_naga_dpi_read()
    }

    pub fn supports_naga_button_read(&self) -> bool {
        self.supports_naga_dpi_read()
    }

    #[cfg(feature = "viper-button-read-lab")]
    pub fn supports_viper_button_lab_read(&self) -> bool {
        self.supports_viper_mini_read() && self.has_dummy_usb_parent()
    }

    pub fn supports_mouse_button_read(&self) -> bool {
        #[cfg(feature = "viper-button-read-lab")]
        if self.supports_viper_button_lab_read() {
            return true;
        }
        self.supports_naga_button_read()
    }

    pub fn supports_naga_lighting_read(&self) -> bool {
        self.supports_naga_dpi_read()
    }

    pub fn supports_mouse_lighting_read(&self) -> bool {
        self.supports_naga_lighting_read() || self.supports_viper_mini_read()
    }

    pub fn supports_naga_effect_read(&self) -> bool {
        self.supports_naga_lighting_read()
    }

    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    pub fn is_naga_wheel_lighting_trial_connection(&self) -> bool {
        self.parent.product_id == NAGA_PRO_WIRED_PID
            && self.supports_naga_effect_read()
            && self
                .parent
                .generation
                .sysfs_path
                .starts_with(b"/sys/devices/pci")
    }

    pub fn supports_naga_sensor_read(&self) -> bool {
        self.parent.product_id == NAGA_PRO_WIRED_PID && self.supports_naga_dpi_read()
    }

    pub fn supports_naga_battery_read(&self) -> bool {
        self.supports_naga_dpi_read()
    }

    pub fn supports_naga_power_read(&self) -> bool {
        self.supports_naga_dpi_read()
    }

    pub fn supports_naga_onboard_read(&self) -> bool {
        self.supports_naga_dpi_read()
    }

    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    pub fn is_keyboard_slot_lab_connection(&self) -> bool {
        self.parent.product_id == NAGA_PRO_WIRED_PID
            && self.supports_naga_dpi_read()
            && self.has_dummy_usb_parent()
    }

    #[cfg(feature = "naga-dpi-write-lab")]
    pub fn is_naga_dpi_lab_connection(&self) -> bool {
        self.parent.product_id == NAGA_PRO_WIRED_PID
            && self.supports_naga_polling_read()
            && self.has_dummy_usb_parent()
    }

    #[cfg(feature = "naga-dpi-wired")]
    pub fn is_naga_dpi_wired_connection(&self) -> bool {
        self.parent.product_id == NAGA_PRO_WIRED_PID
            && self.supports_naga_polling_read()
            && self
                .parent
                .generation
                .sysfs_path
                .starts_with(b"/sys/devices/pci")
    }

    #[cfg(feature = "viper-dpi-write-lab")]
    pub fn is_viper_dpi_lab_connection(&self) -> bool {
        self.supports_viper_mini_read() && self.has_dummy_usb_parent()
    }

    #[cfg(feature = "naga-lighting-editor")]
    pub fn is_naga_lighting_lab_connection(&self) -> bool {
        cfg!(feature = "naga-lighting-write-lab")
            && self.parent.product_id == NAGA_PRO_WIRED_PID
            && self.supports_naga_lighting_read()
            && self.has_dummy_usb_parent()
    }

    #[cfg(feature = "naga-lighting-editor")]
    pub fn lighting_apply_target(&self) -> Option<BrightnessTarget> {
        #[cfg(feature = "naga-wired-brightness-trial")]
        if self.is_naga_wheel_lighting_trial_connection() {
            return Some(BrightnessTarget::NagaProWheelTrial);
        }
        self.lighting_apply_lab_target()
    }

    #[cfg(feature = "naga-lighting-editor")]
    pub fn lighting_apply_lab_target(&self) -> Option<BrightnessTarget> {
        if !cfg!(feature = "naga-lighting-write-lab") {
            return None;
        }
        if self.is_naga_lighting_lab_connection() {
            return Some(BrightnessTarget::NagaPro);
        }
        if self.supports_naga_receiver_link_read() && self.has_dummy_usb_parent() {
            return Some(BrightnessTarget::NagaProReceiver);
        }
        #[cfg(feature = "viper-lighting-write-lab")]
        if self.supports_viper_mini_read() && self.has_dummy_usb_parent() {
            return Some(BrightnessTarget::ViperMini);
        }
        None
    }

    #[cfg(feature = "naga-onboard-profile-write-lab")]
    pub fn is_naga_onboard_lab_connection(&self) -> bool {
        self.parent.product_id == NAGA_PRO_WIRED_PID
            && self.supports_naga_onboard_read()
            && self.has_dummy_usb_parent()
    }

    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    pub fn is_mouse_polling_lab_connection(&self) -> bool {
        #[cfg(feature = "naga-polling-write-lab")]
        if self.is_naga_polling_lab_connection() {
            return true;
        }
        #[cfg(feature = "viper-polling-write-lab")]
        if self.supports_viper_mini_read() && self.has_dummy_usb_parent() {
            return true;
        }
        false
    }

    #[cfg(feature = "naga-polling-write-lab")]
    pub fn is_naga_polling_lab_connection(&self) -> bool {
        self.parent.product_id == NAGA_PRO_WIRED_PID
            && self.supports_naga_polling_read()
            && self.has_dummy_usb_parent()
    }

    #[cfg(feature = "naga-side-button-write-lab")]
    pub fn is_naga_side_button_lab_connection(&self) -> bool {
        self.parent.product_id == NAGA_PRO_WIRED_PID
            && self.supports_naga_button_read()
            && self.has_dummy_usb_parent()
    }

    #[cfg(feature = "naga-side-button-wired-trial")]
    pub fn is_naga_side_button_wired_trial_connection(&self) -> bool {
        self.parent.product_id == NAGA_PRO_WIRED_PID
            && self.supports_naga_button_read()
            && self
                .parent
                .generation
                .sysfs_path
                .starts_with(b"/sys/devices/pci")
    }

    #[cfg(feature = "naga-power-write-lab")]
    pub fn is_naga_power_lab_connection(&self) -> bool {
        self.parent.product_id == NAGA_PRO_WIRED_PID
            && self.supports_naga_power_read()
            && self.has_dummy_usb_parent()
    }

    #[cfg(any(
        feature = "keyboard-onboard-key-write-lab",
        feature = "naga-dpi-write-lab",
        feature = "viper-dpi-write-lab",
        feature = "naga-lighting-editor",
        feature = "naga-onboard-profile-write-lab",
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab",
        feature = "naga-power-write-lab",
        feature = "naga-side-button-write-lab",
        feature = "viper-button-read-lab"
    ))]
    fn has_dummy_usb_parent(&self) -> bool {
        let path = &self.parent.generation.sysfs_path;
        path == b"/sys/devices/platform/dummy_hcd.0"
            || path.starts_with(b"/sys/devices/platform/dummy_hcd.0/")
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HidTransport {
    Usb,
    Bluetooth,
    I2c,
    Spi,
    Unknown,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HidEndpoint {
    pub path: Vec<u8>,
    pub vendor_id: u16,
    pub product_id: u16,
    pub interface: i32,
    pub transport: HidTransport,
    /// Device-controlled text, retained as data. Escape controls before display.
    pub product: Option<String>,
    pub association: HidAssociation,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InventoryError {
    Limit,
    Vendor,
    Path,
    Interface,
    Name,
    Duplicate,
    Status,
    Association,
}
impl std::fmt::Display for InventoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Limit => "Inventory exceeds the endpoint limit",
            Self::Vendor => "Inventory contains a non-Razer vendor",
            Self::Path => "Inventory contains an invalid or oversized endpoint path",
            Self::Interface => "Inventory interface number is outside the OS range",
            Self::Name => "Inventory product name exceeds the limit",
            Self::Duplicate => "Inventory contains duplicate endpoint paths",
            Self::Status => "Inventory status is inconsistent or exceeds its bound",
            Self::Association => "Inventory USB association is inconsistent or invalid",
        })
    }
}
impl std::error::Error for InventoryError {}
pub fn validate_endpoints(endpoints: &[HidEndpoint]) -> Result<(), InventoryError> {
    if endpoints.len() > MAX_ENDPOINTS {
        return Err(InventoryError::Limit);
    }
    let mut paths = HashSet::new();
    let mut handles = HashMap::new();
    let mut generations = HashMap::new();
    let mut parents = HashMap::new();
    for e in endpoints {
        if e.vendor_id != 0x1532 {
            return Err(InventoryError::Vendor);
        }
        if e.path.first() != Some(&b'/') || e.path.len() > MAX_PATH_BYTES || e.path.contains(&0) {
            return Err(InventoryError::Path);
        }
        if !(-1..=255).contains(&e.interface) {
            return Err(InventoryError::Interface);
        }
        if e.product
            .as_ref()
            .is_some_and(|p| p.len() > 1024 || p.chars().count() > 256)
        {
            return Err(InventoryError::Name);
        }
        if let HidAssociation::Usb { handle, parent } = &e.association {
            let generation = &parent.generation;
            if e.transport != HidTransport::Usb
                || handle.is_nil()
                || parent.vendor_id != e.vendor_id
                || parent.product_id != e.product_id
                || !parent.is_valid()
                || handles
                    .insert(*handle, parent)
                    .is_some_and(|previous| previous != parent)
                || generations
                    .insert(generation, (*handle, parent))
                    .is_some_and(|previous| previous != (*handle, parent))
                || parents
                    .insert(&generation.sysfs_path, generation)
                    .is_some_and(|previous| previous != generation)
            {
                return Err(InventoryError::Association);
            }
        }
        if !paths.insert(e.path.as_slice()) {
            return Err(InventoryError::Duplicate);
        }
    }
    Ok(())
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InventoryPhase {
    Disabled,
    Pending,
    Ready,
    Unavailable,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InventoryStatus {
    pub phase: InventoryPhase,
    pub revision: u64,
    pub endpoints: u32,
    pub observed_ago_ms: Option<u64>,
    pub refreshing: bool,
    pub error: Option<String>,
}
impl InventoryStatus {
    pub fn disabled() -> Self {
        Self {
            phase: InventoryPhase::Disabled,
            revision: 0,
            endpoints: 0,
            observed_ago_ms: None,
            refreshing: false,
            error: None,
        }
    }
    pub fn validate(&self) -> Result<(), InventoryError> {
        let empty = self.revision == 0 && self.endpoints == 0 && self.observed_ago_ms.is_none();
        let observed = self.revision > 0 && self.observed_ago_ms.is_some();
        let error = self
            .error
            .as_ref()
            .is_some_and(|s| !s.is_empty() && s.chars().count() <= 1024 && s.len() <= 4096);
        let valid = self.endpoints as usize <= MAX_ENDPOINTS
            && match self.phase {
                InventoryPhase::Disabled => empty && !self.refreshing && self.error.is_none(),
                InventoryPhase::Pending => empty && self.error.is_none(),
                InventoryPhase::Ready => observed && self.error.is_none(),
                InventoryPhase::Unavailable => (empty || observed) && error,
            };
        if valid {
            Ok(())
        } else {
            Err(InventoryError::Status)
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventoryView {
    pub status: InventoryStatus,
    pub endpoints: Vec<HidEndpoint>,
}
impl InventoryView {
    pub fn usb_connections(&self) -> Result<Vec<UsbConnection>, InventoryError> {
        self.validate()?;
        let mut groups: Vec<UsbConnection> = Vec::new();
        let mut indices = HashMap::new();
        for entry in &self.endpoints {
            if let HidAssociation::Usb { handle, parent } = &entry.association {
                let index = *indices.entry(*handle).or_insert_with(|| {
                    groups.push(UsbConnection {
                        handle: *handle,
                        parent: parent.clone(),
                        endpoints: vec![],
                    });
                    groups.len() - 1
                });
                groups[index].endpoints.push(entry.clone());
            }
        }
        Ok(groups)
    }
    pub fn validate(&self) -> Result<(), InventoryError> {
        self.status.validate()?;
        validate_endpoints(&self.endpoints)?;
        if self.endpoints.len() != self.status.endpoints as usize {
            return Err(InventoryError::Status);
        }
        Ok(())
    }
}
