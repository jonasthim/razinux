//! Kernel metadata only. Never open hidraw, read descriptors or extract serials.
use super::{HidBus, HidEntry, UsbParentObservation};
use std::{
    ffi::CString,
    fs,
    io::{self, Read},
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
    path::Path,
};
fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
fn read(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(invalid("Kernel HID metadata exceeds its bound"));
    }
    Ok(bytes)
}
fn property<'a>(bytes: &'a [u8], prefix: &[u8]) -> io::Result<Option<&'a [u8]>> {
    let mut result = None;
    for line in bytes.split(|b| *b == b'\n') {
        if let Some(value) = line.strip_prefix(prefix) {
            if result.replace(value).is_some() {
                return Err(invalid("Duplicate kernel HID metadata property"));
            }
        }
    }
    Ok(result)
}
fn hex(bytes: &[u8]) -> io::Result<u32> {
    if bytes.is_empty() || bytes.len() > 8 || !bytes.iter().all(u8::is_ascii_hexdigit) {
        return Err(invalid("Invalid kernel HID identity"));
    }
    u32::from_str_radix(
        std::str::from_utf8(bytes).map_err(|_| invalid("Invalid kernel HID identity"))?,
        16,
    )
    .map_err(|_| invalid("Invalid kernel HID identity"))
}
pub(super) fn interface(hid: &Path) -> io::Result<i32> {
    for parent in hid.ancestors() {
        match read(&parent.join("bInterfaceNumber"), 32) {
            Ok(bytes) => {
                let text = std::str::from_utf8(&bytes)
                    .map_err(|_| invalid("Invalid USB interface metadata"))?
                    .trim();
                let value = hex(text.as_bytes())?;
                return if value <= 255 {
                    Ok(value as i32)
                } else {
                    Err(invalid("Invalid USB interface metadata"))
                };
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    Ok(-1)
}
fn stamp(path: &Path) -> io::Result<(u64, u64, i64, i64)> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_dir() {
        return Err(invalid("Kernel device target is not a directory"));
    }
    Ok((
        metadata.dev(),
        metadata.ino(),
        metadata.ctime(),
        metadata.ctime_nsec(),
    ))
}
pub(crate) fn usb_parent(
    child: &Path,
    vendor: u16,
    product: u16,
) -> io::Result<Option<UsbParentObservation>> {
    for parent in child.ancestors().skip(1) {
        let event = match read(&parent.join("uevent"), 65536) {
            Ok(event) => event,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        if property(&event, b"DEVTYPE=")? != Some(b"usb_device") {
            continue;
        }
        let before = stamp(parent)?;
        let attribute = |name| -> io::Result<u32> {
            let bytes = read(&parent.join(name), 32)?;
            hex(bytes.trim_ascii())
        };
        if attribute("idVendor")? != u32::from(vendor)
            || attribute("idProduct")? != u32::from(product)
        {
            return Err(invalid(
                "USB parent identity disagrees with the observed identity",
            ));
        }
        let product_name = match read(&parent.join("product"), 1025) {
            Ok(mut bytes) => {
                if bytes.last() == Some(&b'\n') {
                    bytes.pop();
                }
                let text = String::from_utf8_lossy(&bytes).into_owned();
                if text.len() > 1024 || text.chars().count() > 256 {
                    return Err(invalid("USB product text exceeds its bound"));
                }
                Some(text)
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        if before != stamp(parent)? || parent.as_os_str().as_bytes().len() > 4096 {
            return Err(invalid(
                "USB parent generation changed or exceeds its bound",
            ));
        }
        return Ok(Some(UsbParentObservation {
            sysfs_path: parent.to_owned(),
            device: before.0,
            inode: before.1,
            changed: before.2,
            changed_ns: before.3,
            vendor_id: vendor,
            product_id: product,
            product: product_name,
        }));
    }
    Ok(None)
}
/// Scan an explicit hidraw class directory; the production caller fixes this to
/// /sys/class/hidraw. Tests supply only private inert filesystem trees.
pub fn discover_razer_hid_from_sysfs(root: &Path) -> io::Result<Vec<HidEntry>> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name();
        let bytes = name.as_bytes();
        bytes
            .strip_prefix(b"hidraw")
            .filter(|s| !s.is_empty() && s.iter().all(u8::is_ascii_digit))
            .ok_or_else(|| invalid("Unexpected hidraw class entry"))?;
        let hid = fs::canonicalize(entry.path().join("device"))?;
        let hid_stamp = stamp(&hid)?;
        let event = read(&hid.join("uevent"), 65536)?;
        let id =
            property(&event, b"HID_ID=")?.ok_or_else(|| invalid("Missing kernel HID identity"))?;
        let fields: Vec<_> = id.split(|b| *b == b':').collect();
        if fields.len() != 3 {
            return Err(invalid("Invalid kernel HID identity"));
        }
        let bus = hex(fields[0])?;
        let vendor = hex(fields[1])?;
        let product = hex(fields[2])?;
        if vendor != 0x1532 {
            continue;
        }
        if bus > u16::MAX as u32 || product > u16::MAX as u32 {
            return Err(invalid("Kernel HID identity exceeds its field width"));
        }
        let raw = read(&entry.path().join("uevent"), 65536)?;
        if property(&raw, b"DEVNAME=")? != Some(bytes) {
            return Err(invalid(
                "Kernel hidraw node name does not match its class entry",
            ));
        }
        let product_name =
            property(&event, b"HID_NAME=")?.map(|v| String::from_utf8_lossy(v).into_owned());
        if product_name
            .as_ref()
            .is_some_and(|s| s.len() > 1024 || s.chars().count() > 256)
        {
            return Err(invalid("Kernel HID product text exceeds its bound"));
        }
        let bus = match bus {
            3 => HidBus::Usb,
            5 => HidBus::Bluetooth,
            0x18 => HidBus::I2c,
            0x1c => HidBus::Spi,
            _ => HidBus::Unknown,
        };
        if entries.len() >= 1024 {
            return Err(invalid("Kernel HID inventory exceeds the endpoint bound"));
        }
        let usb = if bus == HidBus::Usb {
            usb_parent(&hid, vendor as u16, product as u16)?
        } else {
            None
        };
        let interface = if bus == HidBus::Usb {
            interface(&hid)?
        } else {
            -1
        };
        // Metadata is an observation, but never silently publish a changed binding.
        if fs::canonicalize(entry.path().join("device"))? != hid
            || stamp(&hid)? != hid_stamp
            || read(&hid.join("uevent"), 65536)? != event
            || read(&entry.path().join("uevent"), 65536)? != raw
            || (bus == HidBus::Usb && usb_parent(&hid, vendor as u16, product as u16)? != usb)
        {
            return Err(invalid(
                "Kernel HID/USB metadata changed during observation",
            ));
        }
        entries.push(HidEntry {
            usb_parent: usb,
            path: CString::new([b"/dev/".as_slice(), bytes].concat())
                .map_err(|_| invalid("Invalid kernel hidraw path"))?,
            vendor_id: vendor as u16,
            product_id: product as u16,
            interface,
            bus,
            product: product_name,
        });
    }
    entries.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    Ok(entries)
}
