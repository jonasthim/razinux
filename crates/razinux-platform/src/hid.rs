//! General Razer HID metadata discovery and separately gated Naga diagnostic sessions.
use crate::{
    session_lock::SessionLock,
    transport25::{ExchangeError, FeatureReports, exchange},
};
use hidapi::{BusType, HidApi, HidDevice, HidError};
pub use razinux_protocol::naga_pro::Query;
use razinux_protocol::{
    frame25::{Protocol25Encoder, ReplyError, decode_reply},
    naga_pro::{Command, Error as CommandError, Response},
};
use serde::{Deserialize, Serialize};
use std::{
    ffi::{CStr, CString},
    fs, io,
    os::unix::fs::{FileTypeExt, MetadataExt},
    path::{Path, PathBuf},
};

/// Metadata only. Enumeration never opens a HID control session or dispatches a protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HidBus {
    Usb,
    Bluetooth,
    I2c,
    Spi,
    Unknown,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HidEntry {
    pub path: CString,
    pub vendor_id: u16,
    pub product_id: u16,
    pub interface: i32,
    pub bus: HidBus,
    pub product: Option<String>,
}
fn collect_razer_hid(entries: impl IntoIterator<Item = HidEntry>) -> Vec<HidEntry> {
    let mut entries: Vec<_> = entries
        .into_iter()
        .filter(|entry| entry.vendor_id == 0x1532)
        .collect();
    entries.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    entries.dedup_by(|a, b| a.path == b.path);
    entries
}
/// Enumerate every Razer-vendor HID interface reported by the OS, for any product or bus.
pub fn discover_razer_hid() -> Result<Vec<HidEntry>, HidError> {
    let api = HidApi::new()?;
    Ok(collect_razer_hid(api.device_list().map(|info| HidEntry {
        path: info.path().into(),
        vendor_id: info.vendor_id(),
        product_id: info.product_id(),
        interface: info.interface_number(),
        bus: match info.bus_type() {
            BusType::Usb => HidBus::Usb,
            BusType::Bluetooth => HidBus::Bluetooth,
            BusType::I2c => HidBus::I2c,
            BusType::Spi => HidBus::Spi,
            BusType::Unknown => HidBus::Unknown,
        },
        product: info.product_string().map(str::to_owned),
    })))
}

pub fn current_user_id() -> u32 {
    nix::unistd::geteuid().as_raw()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Identity {
    vendor: u16,
    product: u16,
    interface: i32,
    usb: bool,
}

fn is_naga_control(identity: Identity) -> bool {
    identity.usb
        && identity.vendor == 0x1532
        && matches!(identity.product, 0x008f | 0x0090)
        && identity.interface == 0
}

#[derive(Debug, Clone)]
struct Generation {
    node: PathBuf,
    class: PathBuf,
    sysfs_target: PathBuf,
    node_identity: (u64, u64, u64),
    sysfs_identity: (u64, u64),
}
impl Generation {
    fn capture(node: &Path, class: &Path) -> io::Result<Self> {
        let metadata = fs::symlink_metadata(node)?;
        let target = fs::canonicalize(class)?;
        let sysfs = fs::metadata(&target)?;
        Ok(Self {
            node: node.into(),
            class: class.into(),
            sysfs_target: target,
            node_identity: (metadata.dev(), metadata.ino(), metadata.rdev()),
            sysfs_identity: (sysfs.dev(), sysfs.ino()),
        })
    }
    fn validate(&self) -> io::Result<()> {
        let current = Self::capture(&self.node, &self.class)?;
        if current.node_identity != self.node_identity
            || current.sysfs_identity != self.sysfs_identity
            || current.sysfs_target != self.sysfs_target
        {
            return Err(io::Error::new(
                io::ErrorKind::NotConnected,
                "HID device generation changed; rediscover before opening a new session",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct ControlDevice {
    path: CString,
    identity: Identity,
    generation: Generation,
}
/// Frozen metadata for selecting the same control generation in another process.
/// It is not a stable receiver/child or physical-device identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ControlToken {
    pub product_id: u16,
    pub node: PathBuf,
    pub sysfs_target: PathBuf,
    pub node_identity: (u64, u64, u64),
    pub sysfs_identity: (u64, u64),
}
impl ControlToken {
    pub fn generation_key(&self) -> String {
        format!(
            "naga:{:x}:{:x}:{:x}:{:x}:{:x}:{:x}",
            self.product_id,
            self.node_identity.0,
            self.node_identity.1,
            self.node_identity.2,
            self.sysfs_identity.0,
            self.sysfs_identity.1
        )
    }
}
impl ControlDevice {
    pub fn token(&self) -> ControlToken {
        ControlToken {
            product_id: self.identity.product,
            node: self.generation.node.clone(),
            sysfs_target: self.generation.sysfs_target.clone(),
            node_identity: self.generation.node_identity,
            sysfs_identity: self.generation.sysfs_identity,
        }
    }
    pub fn path(&self) -> &CStr {
        &self.path
    }
    pub fn product_id(&self) -> u16 {
        self.identity.product
    }
}

fn identity(info: &hidapi::DeviceInfo) -> Identity {
    Identity {
        vendor: info.vendor_id(),
        product: info.product_id(),
        interface: info.interface_number(),
        usb: matches!(info.bus_type(), BusType::Usb),
    }
}

/// Enumerate actual USB Naga control interfaces. A result is a candidate, not a
/// connected-child identity or a claim that its features have been verified.
pub fn discover_naga_controls() -> Result<Vec<ControlDevice>, HidError> {
    let api = HidApi::new()?;
    let mut devices = Vec::new();
    for info in api
        .device_list()
        .filter(|info| is_naga_control(identity(info)))
    {
        let Ok(path) = info.path().to_str() else {
            continue;
        };
        let node = Path::new(path);
        let Some(name) = node.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if node.parent() != Some(Path::new("/dev"))
            || !name.strip_prefix("hidraw").is_some_and(|suffix| {
                !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit())
            })
        {
            continue;
        }
        if !fs::symlink_metadata(node).is_ok_and(|m| m.file_type().is_char_device()) {
            continue;
        }
        let Ok(generation) = Generation::capture(node, &Path::new("/sys/class/hidraw").join(name))
        else {
            continue;
        };
        devices.push(ControlDevice {
            path: info.path().into(),
            identity: identity(info),
            generation,
        });
    }
    devices.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    devices.dedup_by(|a, b| a.path == b.path);
    Ok(devices)
}

#[derive(Debug)]
pub enum DiagnosticError {
    Io(io::Error),
    Hid(HidError),
    IdentityChanged,
    Unusable,
    Exchange(ExchangeError),
    Frame(ReplyError),
    Command(CommandError),
}
impl From<io::Error> for DiagnosticError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
impl From<HidError> for DiagnosticError {
    fn from(error: HidError) -> Self {
        Self::Hid(error)
    }
}

impl FeatureReports for HidDevice {
    fn send(&mut self, report: &[u8]) -> io::Result<()> {
        self.send_feature_report(report)
            .map_err(|e| io::Error::other(e.to_string()))
    }
    fn receive(&mut self, report: &mut [u8]) -> io::Result<usize> {
        self.get_feature_report(report)
            .map_err(|e| io::Error::other(e.to_string()))
    }
}

/// Owns the advisory lock and pinned device handle. Only query operations are
/// exposed while the independent setting/readback workflows remain unverified.
pub struct DiagnosticSession {
    _lock: SessionLock,
    device: HidDevice,
    generation: Generation,
    encoder: Protocol25Encoder,
    usable: bool,
}
impl DiagnosticSession {
    pub fn open(candidate: &ControlDevice, runtime: &Path) -> Result<Self, DiagnosticError> {
        candidate.generation.validate()?;
        let key = candidate
            .generation
            .node
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or(DiagnosticError::IdentityChanged)?;
        let lock = SessionLock::acquire(runtime, key)?;
        let api = HidApi::new()?;
        let device = api.open_path(&candidate.path)?;
        let actual = device.get_device_info()?;
        if identity(&actual) != candidate.identity || actual.path() != candidate.path.as_c_str() {
            return Err(DiagnosticError::IdentityChanged);
        }
        candidate.generation.validate()?;
        Ok(Self {
            _lock: lock,
            device,
            generation: candidate.generation.clone(),
            encoder: Protocol25Encoder::default(),
            usable: true,
        })
    }

    pub fn query(&mut self, query: Query) -> Result<Response, DiagnosticError> {
        if !self.usable {
            return Err(DiagnosticError::Unusable);
        }
        let result = (|| {
            self.generation.validate()?;
            let command = Command::from(query);
            let request = command
                .encode(&mut self.encoder)
                .map_err(DiagnosticError::Command)?;
            let response = exchange(&mut self.device, &request, &mut std::thread::sleep)
                .map_err(DiagnosticError::Exchange)?;
            let reply = decode_reply(&response, &request).map_err(DiagnosticError::Frame)?;
            command.decode(reply).map_err(DiagnosticError::Command)
        })();
        if result.is_err() {
            self.usable = false;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        os::unix::fs::symlink,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let p = std::env::temp_dir().join(format!(
                "razinux-hid-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&p).unwrap();
            fs::write(p.join("node"), "").unwrap();
            fs::create_dir(p.join("first")).unwrap();
            fs::create_dir(p.join("second")).unwrap();
            symlink(p.join("first"), p.join("class")).unwrap();
            Self(p)
        }
        fn capture(&self) -> Generation {
            Generation::capture(&self.0.join("node"), &self.0.join("class")).unwrap()
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn selects_only_the_usb_naga_mouse_or_receiver_control_interface() {
        let base = Identity {
            vendor: 0x1532,
            product: 0x0090,
            interface: 0,
            usb: true,
        };
        assert!(is_naga_control(base));
        assert!(is_naga_control(Identity {
            product: 0x008f,
            ..base
        }));
        for id in [
            Identity {
                vendor: 0x046d,
                ..base
            },
            Identity {
                product: 0x0092,
                ..base
            },
            Identity {
                interface: 1,
                ..base
            },
            Identity {
                interface: -1,
                ..base
            },
            Identity { usb: false, ..base },
        ] {
            assert!(!is_naga_control(id));
        }
    }

    #[test]
    fn a_worker_token_pins_the_selected_product_node_and_sysfs_generation() {
        let f = Fixture::new();
        let candidate = ControlDevice {
            path: CString::new(f.0.join("node").as_os_str().as_encoded_bytes()).unwrap(),
            identity: Identity {
                vendor: 0x1532,
                product: 0x0090,
                interface: 0,
                usb: true,
            },
            generation: f.capture(),
        };
        let token = candidate.token();
        assert_eq!(token, candidate.clone().token());
        let _held = fs::File::open(f.0.join("node")).unwrap();
        fs::remove_file(f.0.join("node")).unwrap();
        fs::write(f.0.join("node"), "replacement").unwrap();
        let replacement = ControlDevice {
            generation: f.capture(),
            ..candidate
        };
        assert_ne!(token, replacement.token());
        assert_ne!(token.generation_key(), replacement.token().generation_key());
    }

    #[test]
    fn unchanged_node_and_sysfs_generation_remain_usable() {
        let f = Fixture::new();
        assert!(f.capture().validate().is_ok());
    }

    #[test]
    fn replaced_device_node_is_rejected_even_when_its_name_is_reused() {
        let f = Fixture::new();
        let generation = f.capture();
        let _held = fs::File::open(f.0.join("node")).unwrap();
        fs::remove_file(f.0.join("node")).unwrap();
        fs::write(f.0.join("node"), "replacement").unwrap();
        assert!(generation.validate().is_err());
    }

    #[test]
    fn retargeted_sysfs_class_link_is_rejected_without_using_a_new_device() {
        let f = Fixture::new();
        let generation = f.capture();
        fs::remove_file(f.0.join("class")).unwrap();
        symlink(f.0.join("second"), f.0.join("class")).unwrap();
        assert!(generation.validate().is_err());
    }

    #[test]
    fn disconnect_and_missing_nodes_are_errors() {
        let f = Fixture::new();
        let generation = f.capture();
        fs::remove_file(f.0.join("node")).unwrap();
        assert!(generation.validate().is_err());
        assert!(Generation::capture(&f.0.join("node"), &f.0.join("class")).is_err());
    }
}

#[cfg(test)]
mod inventory_tests {
    use super::*;
    fn entry(path: &str, vendor: u16, product: u16, interface: i32, bus: HidBus) -> HidEntry {
        HidEntry {
            path: CString::new(path).unwrap(),
            vendor_id: vendor,
            product_id: product,
            interface,
            bus,
            product: None,
        }
    }
    #[test]
    fn inventory_keeps_all_razer_products_interfaces_and_reported_buses() {
        let keyboard = entry("/dev/hidraw2", 0x1532, 0x026b, 2, HidBus::Usb);
        let result = collect_razer_hid(vec![
            entry("/dev/hidraw9", 0x046d, 0xc52b, 0, HidBus::Usb),
            keyboard.clone(),
            entry("/dev/hidraw4", 0x1532, 0xffff, 7, HidBus::Unknown),
            entry("/dev/hidraw3", 0x1532, 0x0092, -1, HidBus::Bluetooth),
            entry("/dev/hidraw1", 0x1532, 0x0090, 0, HidBus::Usb),
            keyboard,
        ]);
        assert_eq!(
            result
                .iter()
                .map(|d| (d.product_id, d.interface, d.bus))
                .collect::<Vec<_>>(),
            vec![
                (0x0090, 0, HidBus::Usb),
                (0x026b, 2, HidBus::Usb),
                (0x0092, -1, HidBus::Bluetooth),
                (0xffff, 7, HidBus::Unknown)
            ]
        );
    }
}
