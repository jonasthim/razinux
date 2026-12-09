//! Kernel metadata only. Never open hidraw, read descriptors or extract serials.
use super::{HidBus, HidEntry};
use std::{
    ffi::CString,
    fs,
    io::{self, Read},
    os::unix::ffi::OsStrExt,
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
fn interface(hid: &Path) -> io::Result<i32> {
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
        entries.push(HidEntry {
            path: CString::new([b"/dev/".as_slice(), bytes].concat())
                .map_err(|_| invalid("Invalid kernel hidraw path"))?,
            vendor_id: vendor as u16,
            product_id: product as u16,
            interface: if bus == HidBus::Usb {
                interface(&hid)?
            } else {
                -1
            },
            bus,
            product: product_name,
        });
    }
    entries.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    Ok(entries)
}
