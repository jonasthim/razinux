//! General Razer HID metadata discovery and separately gated Naga diagnostic sessions.
use crate::{
    session_lock::SessionLock,
    transport25::{ExchangeError, exchange},
};
pub use razinux_protocol::naga_pro::Query;
use razinux_protocol::{
    frame25::{Protocol25Encoder, ReplyError, decode_reply},
    naga_pro::{
        Command, Error as CommandError, RECEIVER_PRODUCT_ID, Response, VIPER_MINI_PRODUCT_ID,
        WIRED_PRODUCT_ID,
    },
};
use serde::{Deserialize, Serialize};
use std::{
    ffi::{CStr, CString, OsStr},
    fs, io,
    os::unix::{
        ffi::OsStrExt,
        fs::{FileTypeExt, MetadataExt},
    },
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
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct UsbParentObservation {
    pub sysfs_path: PathBuf,
    pub device: u64,
    pub inode: u64,
    pub changed: i64,
    pub changed_ns: i64,
    pub vendor_id: u16,
    pub product_id: u16,
    pub product: Option<String>,
}
pub(crate) use metadata::usb_parent as observe_usb_parent;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HidEntry {
    pub usb_parent: Option<UsbParentObservation>,
    pub path: CString,
    pub vendor_id: u16,
    pub product_id: u16,
    pub interface: i32,
    pub bus: HidBus,
    pub product: Option<String>,
}
mod handle;
#[cfg(feature = "keyboard-onboard-key-write-lab")]
mod keyboard_onboard;
#[cfg(feature = "keyboard-onboard-key-write-lab")]
pub use keyboard_onboard::{
    HuntsmanAnalogSlot, HuntsmanSnapTapSlot, KeyboardActuationApplyError, KeyboardEdition,
    KeyboardLayoutSlot, KeyboardLayoutSlotError, KeyboardSlotApplyError, KeyboardSlotReadError,
    KeyboardSnapTapApplyError,
};
mod metadata;
#[cfg(feature = "viper-button-research")]
mod viper_buttons;
#[cfg(feature = "viper-button-research")]
pub use viper_buttons::ViperButtonCapture;
#[cfg(feature = "viper-lighting-write-lab")]
mod viper_lighting;
#[cfg(feature = "viper-polling-write-lab")]
mod viper_polling;
#[cfg(feature = "viper-dpi-write-lab")]
mod viper_stages;
#[cfg(any(feature = "naga-dpi-write-lab", feature = "naga-dpi-wired"))]
mod wired_dpi;
#[cfg(feature = "naga-lighting-write-lab")]
mod wired_lighting;
#[cfg(feature = "naga-onboard-profile-write-lab")]
mod wired_onboard_profile;
#[cfg(feature = "naga-polling-write-lab")]
mod wired_polling;
#[cfg(feature = "naga-power-write-lab")]
mod wired_power;
#[cfg(any(
    feature = "naga-side-button-write-lab",
    feature = "naga-side-button-wired-trial"
))]
mod wired_side_button;
#[cfg(feature = "naga-wired-wheel-lighting-trial")]
mod wired_wheel_lighting_trial;
use handle::HidHandle;
pub use metadata::discover_razer_hid_from_sysfs;
/// Metadata-only kernel scan. It never opens a device node.
pub fn discover_razer_hid() -> io::Result<Vec<HidEntry>> {
    discover_razer_hid_from_sysfs(Path::new("/sys/class/hidraw"))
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

impl Identity {
    fn is_usb_control(self) -> bool {
        self.usb && self.vendor == 0x1532 && self.interface == 0
    }
}

fn is_naga_control(identity: Identity) -> bool {
    identity.is_usb_control() && matches!(identity.product, WIRED_PRODUCT_ID | RECEIVER_PRODUCT_ID)
}

// The Viper Mini and Naga Pro receiver both report this interface 00 descriptor.
// See docs/research/viper-mini-assignment-capture.md and docs/research/naga-lighting.md.
// SHA-256 7617239978ffd0d1a82b5d22ee7038ccc51881e019af72cb4d78185db54ad9b4.
#[cfg(any(
    feature = "naga-lighting-write-lab",
    feature = "naga-side-button-wired-trial",
    feature = "naga-dpi-wired",
    feature = "naga-wired-wheel-lighting-trial",
    feature = "viper-button-research",
    feature = "viper-lighting-write-lab",
    feature = "viper-dpi-write-lab",
    feature = "viper-polling-write-lab"
))]
const MOUSE_CONTROL_DESCRIPTOR: [u8; 94] = [
    0x05, 0x01, 0x09, 0x02, 0xa1, 0x01, 0x09, 0x01, 0xa1, 0x00, 0x05, 0x09, 0x19, 0x01, 0x29, 0x05,
    0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x05, 0x81, 0x02, 0x75, 0x01, 0x95, 0x03, 0x81, 0x03,
    0x06, 0x00, 0xff, 0x09, 0x40, 0x75, 0x08, 0x95, 0x02, 0x15, 0x81, 0x25, 0x7f, 0x81, 0x02, 0x05,
    0x01, 0x09, 0x38, 0x15, 0x81, 0x25, 0x7f, 0x75, 0x08, 0x95, 0x01, 0x81, 0x06, 0x09, 0x30, 0x09,
    0x31, 0x16, 0x00, 0x80, 0x26, 0xff, 0x7f, 0x75, 0x10, 0x95, 0x02, 0x81, 0x06, 0xc0, 0x06, 0x00,
    0xff, 0x09, 0x02, 0x15, 0x00, 0x25, 0x01, 0x75, 0x08, 0x95, 0x5a, 0xb1, 0x01, 0xc0,
];

fn is_viper_control(identity: Identity) -> bool {
    identity.is_usb_control() && identity.product == VIPER_MINI_PRODUCT_ID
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
    /// Read the current kernel USB ancestor of this exact control interface.
    pub fn usb_parent(&self) -> io::Result<UsbParentObservation> {
        self.generation.validate()?;
        let target = &self.generation.sysfs_target;
        if metadata::interface(target)? != self.identity.interface {
            return Err(io::Error::other("USB control interface changed"));
        }
        let parent = metadata::usb_parent(target, self.identity.vendor, self.identity.product)?
            .ok_or_else(|| io::Error::other("USB control parent unavailable"))?;
        self.generation.validate()?;
        Ok(parent)
    }

    pub fn path(&self) -> &CStr {
        &self.path
    }
    pub fn product_id(&self) -> u16 {
        self.identity.product
    }
}

/// Enumerate actual USB Naga control interfaces. A result is a candidate, not a
/// connected-child identity or a claim that its features have been verified.
pub fn discover_naga_controls() -> io::Result<Vec<ControlDevice>> {
    discover_controls(is_naga_control)
}

/// The measured Viper Mini USB interface 0. Other endpoints remain metadata only.
pub fn discover_viper_mini_controls() -> io::Result<Vec<ControlDevice>> {
    discover_controls(is_viper_control)
}

fn discover_controls(eligible: fn(Identity) -> bool) -> io::Result<Vec<ControlDevice>> {
    let class = Path::new("/sys/class/hidraw");
    match fs::metadata(class) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        other => other?,
    };
    let mut devices = Vec::new();
    for entry in discover_razer_hid_from_sysfs(class)? {
        let identity = Identity {
            vendor: entry.vendor_id,
            product: entry.product_id,
            interface: entry.interface,
            usb: entry.bus == HidBus::Usb,
        };
        if !eligible(identity) {
            continue;
        }
        let node = Path::new(OsStr::from_bytes(entry.path.to_bytes()));
        let Some(name) = node.file_name() else {
            continue;
        };
        if !fs::symlink_metadata(node).is_ok_and(|m| m.file_type().is_char_device()) {
            continue;
        }
        let Ok(generation) = Generation::capture(node, &class.join(name)) else {
            continue;
        };
        let candidate = ControlDevice {
            path: entry.path,
            identity,
            generation,
        };
        if let Some(parent) = entry.usb_parent.as_ref()
            && candidate
                .usb_parent()
                .is_ok_and(|observed| &observed == parent)
        {
            devices.push(candidate);
        }
    }
    devices.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    devices.dedup_by(|a, b| a.path == b.path);
    Ok(devices)
}

#[derive(Debug)]
pub enum DiagnosticError {
    Io(io::Error),
    Hid(hidapi::HidError),
    IdentityChanged,
    Unusable,
    UnsupportedTransport,
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    KeyboardEditionChanged {
        expected: KeyboardEdition,
        reported: KeyboardEdition,
    },
    Exchange(ExchangeError),
    Frame(ReplyError),
    Command(CommandError),
}
impl From<io::Error> for DiagnosticError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
/// Owns the advisory lock and pinned device handle. Native builds use it for queries.
pub struct DiagnosticSession {
    _lock: SessionLock,
    device: HidHandle,
    control: ControlDevice,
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
        let device = HidHandle::open(candidate)?;
        Ok(Self {
            _lock: lock,
            device,
            control: candidate.clone(),
            encoder: Protocol25Encoder::default(),
            usable: true,
        })
    }

    pub fn query(&mut self, query: Query) -> Result<Response, DiagnosticError> {
        if !self.usable {
            return Err(DiagnosticError::Unusable);
        }
        let result = (|| {
            if !query.supports_usb_product(self.control.product_id()) {
                return Err(DiagnosticError::UnsupportedTransport);
            }
            let command = Command::from(query);
            let request = command
                .encode(&mut self.encoder)
                .map_err(DiagnosticError::Command)?;
            let response = pinned_exchange(&self.control, &mut self.device, &request)?;
            let reply = decode_reply(&response, &request).map_err(DiagnosticError::Frame)?;
            command.decode(reply).map_err(DiagnosticError::Command)
        })();
        if result.is_err() {
            self.usable = false;
        }
        result
    }

    #[cfg(any(
        feature = "keyboard-onboard-key-write-lab",
        feature = "naga-lighting-write-lab",
        feature = "naga-dpi-write-lab",
        feature = "naga-onboard-profile-write-lab",
        feature = "naga-polling-write-lab",
        feature = "naga-power-write-lab",
        feature = "naga-side-button-write-lab"
    ))]
    fn admit_wired_lab(
        &self,
        expected_parent: &UsbParentObservation,
    ) -> Result<(), DiagnosticError> {
        if !self.usable {
            return Err(DiagnosticError::Unusable);
        }
        if self.control.product_id() != WIRED_PRODUCT_ID {
            return Err(DiagnosticError::UnsupportedTransport);
        }
        validate_dummy_usb_parent(&self.control, expected_parent)
    }

    #[cfg(any(
        feature = "naga-side-button-wired-trial",
        feature = "naga-dpi-wired",
        feature = "naga-wired-wheel-lighting-trial"
    ))]
    fn admit_pinned_wired_naga(
        &mut self,
        parent: &UsbParentObservation,
    ) -> Result<(), DiagnosticError> {
        if !self.usable {
            return Err(DiagnosticError::Unusable);
        }
        if current_user_id() == 0
            || self.control.product_id() != WIRED_PRODUCT_ID
            || !is_naga_control(self.control.identity)
            || !parent
                .sysfs_path
                .as_os_str()
                .as_bytes()
                .starts_with(b"/sys/devices/pci")
        {
            return Err(DiagnosticError::UnsupportedTransport);
        }
        validate_parent(&self.control, parent)?;
        if self.device.report_descriptor()? != MOUSE_CONTROL_DESCRIPTOR {
            return Err(DiagnosticError::IdentityChanged);
        }
        Ok(())
    }

    #[cfg(any(
        feature = "viper-button-write-lab",
        feature = "viper-lighting-write-lab",
        feature = "viper-polling-write-lab",
        feature = "viper-dpi-write-lab"
    ))]
    fn admit_viper_lab(
        &mut self,
        expected_parent: &UsbParentObservation,
        reference_descriptor: &[u8],
    ) -> Result<(), DiagnosticError> {
        if !self.usable {
            return Err(DiagnosticError::Unusable);
        }
        if !is_viper_control(self.control.identity) {
            return Err(DiagnosticError::UnsupportedTransport);
        }
        validate_dummy_usb_parent(&self.control, expected_parent)?;
        let descriptor = self.device.report_descriptor()?;
        if descriptor.is_empty() || descriptor != reference_descriptor {
            return Err(DiagnosticError::IdentityChanged);
        }
        Ok(())
    }
}

#[cfg(any(
    feature = "keyboard-onboard-key-write-lab",
    feature = "naga-lighting-write-lab",
    feature = "naga-dpi-write-lab",
    feature = "naga-onboard-profile-write-lab",
    feature = "naga-polling-write-lab",
    feature = "naga-power-write-lab",
    feature = "naga-side-button-write-lab",
    feature = "viper-button-write-lab",
    feature = "viper-polling-write-lab",
    feature = "viper-dpi-write-lab",
    feature = "viper-lighting-write-lab",
    feature = "viper-button-research"
))]
fn validate_dummy_usb_parent(
    control: &ControlDevice,
    expected: &UsbParentObservation,
) -> Result<(), DiagnosticError> {
    validate_parent(control, expected)?;
    if !expected
        .sysfs_path
        .starts_with(Path::new("/sys/devices/platform/dummy_hcd.0"))
    {
        return Err(DiagnosticError::UnsupportedTransport);
    }
    Ok(())
}

fn pinned_exchange(
    control: &ControlDevice,
    device: &mut HidHandle,
    request: &[u8; 90],
) -> Result<[u8; 91], DiagnosticError> {
    control.generation.validate()?;
    let response =
        exchange(device, request, &mut std::thread::sleep).map_err(DiagnosticError::Exchange)?;
    control.generation.validate()?;
    Ok(response)
}

#[cfg(any(
    feature = "keyboard-onboard-key-write-lab",
    feature = "naga-dpi-write-lab",
    feature = "naga-lighting-write-lab",
    feature = "naga-onboard-profile-write-lab",
    feature = "naga-polling-write-lab",
    feature = "naga-power-write-lab",
    feature = "naga-side-button-write-lab",
    feature = "naga-side-button-wired-trial",
    feature = "naga-wired-wheel-lighting-trial",
    feature = "viper-button-research",
    feature = "viper-lighting-write-lab",
    feature = "viper-polling-write-lab",
    feature = "viper-dpi-write-lab"
))]
fn validate_parent(
    control: &ControlDevice,
    expected: &UsbParentObservation,
) -> Result<(), DiagnosticError> {
    if &control.usb_parent()? != expected {
        return Err(DiagnosticError::IdentityChanged);
    }
    Ok(())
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
