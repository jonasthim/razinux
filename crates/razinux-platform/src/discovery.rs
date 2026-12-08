//! Read-only enumeration of complete Linux USB sysfs entries.
//!
//! This establishes enumeration, not protocol or feature support. Individual
//! malformed/disappearing entries are skipped; an unreadable root is an error.

use std::{fs, io, path::Path};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsbDevice {
    pub sysfs_name: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
}

fn read_usb_id(path: &Path) -> Option<u16> {
    let text = fs::read_to_string(path).ok()?;
    let value = text.trim();
    if value.len() != 4 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    u16::from_str_radix(value, 16).ok()
}

fn read_optional_string(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let value = text.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

/// Read complete USB identity entries, sorted by their sysfs names.
///
/// Serial numbers and device nodes are not accessed. Per-entry failures may
/// reflect hot-unplug or malformed entries; an empty vector is not a health check.
pub fn discover_usb(root: &Path) -> io::Result<Vec<UsbDevice>> {
    let mut devices = Vec::new();
    for entry in fs::read_dir(root)? {
        let Ok(entry) = entry else { continue };
        let Ok(sysfs_name) = entry.file_name().into_string() else {
            continue;
        };
        let path = entry.path();
        let Some(vendor_id) = read_usb_id(&path.join("idVendor")) else {
            continue;
        };
        let Some(product_id) = read_usb_id(&path.join("idProduct")) else {
            continue;
        };
        devices.push(UsbDevice {
            sysfs_name,
            vendor_id,
            product_id,
            manufacturer: read_optional_string(&path.join("manufacturer")),
            product: read_optional_string(&path.join("product")),
        });
    }
    devices.sort_unstable_by(|a, b| a.sysfs_name.cmp(&b.sysfs_name));
    Ok(devices)
}

/// Filter actual USB vendor IDs for Razer, without assuming model support.
pub fn discover_razer_usb(root: &Path) -> io::Result<Vec<UsbDevice>> {
    Ok(discover_usb(root)?
        .into_iter()
        .filter(|device| device.vendor_id == 0x1532)
        .collect())
}
