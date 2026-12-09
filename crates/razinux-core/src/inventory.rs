//! OS-reported Razer HID interfaces. These are not verified physical-device,
//! receiver-child, capability or settings identities.
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
pub const MAX_ENDPOINTS: usize = 1024;
pub const MAX_PATH_BYTES: usize = 4096;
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
        })
    }
}
impl std::error::Error for InventoryError {}
pub fn validate_endpoints(endpoints: &[HidEndpoint]) -> Result<(), InventoryError> {
    if endpoints.len() > MAX_ENDPOINTS {
        return Err(InventoryError::Limit);
    }
    let mut paths = HashSet::new();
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
    pub fn validate(&self) -> Result<(), InventoryError> {
        self.status.validate()?;
        validate_endpoints(&self.endpoints)?;
        if self.endpoints.len() != self.status.endpoints as usize {
            return Err(InventoryError::Status);
        }
        Ok(())
    }
}
