use razinux_platform::discovery::{discover_razer_usb, discover_usb};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ROOT: AtomicU64 = AtomicU64::new(0);

struct SysfsFixture(PathBuf);

impl SysfsFixture {
    fn new() -> Self {
        loop {
            let path = std::env::temp_dir().join(format!(
                "razinux-sysfs-{}-{}",
                std::process::id(),
                NEXT_ROOT.fetch_add(1, Ordering::Relaxed),
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("cannot create test root: {e}"),
            }
        }
    }

    fn device(&self, name: &str, vendor: &str, product: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::create_dir(&path).unwrap();
        fs::write(path.join("idVendor"), vendor).unwrap();
        fs::write(path.join("idProduct"), product).unwrap();
        path
    }

    fn root(&self) -> &Path {
        &self.0
    }
}

impl Drop for SysfsFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn enumerates_valid_devices_in_deterministic_sysfs_order() {
    let fixture = SysfsFixture::new();
    let naga = fixture.device("2-1", "1532\n", "0090\n");
    fs::write(naga.join("manufacturer"), " Razer \n").unwrap();
    fs::write(naga.join("product"), "Razer Naga Pro\n").unwrap();
    fixture.device("1-9", "046D\n", "0AF7\n");
    fixture.device("3-1", "zzzz", "0001");
    fixture.device("3-2", "1532", "10000");
    fixture.device("3-3", "001532", "0090");
    fs::create_dir(fixture.root().join("2-1:1.0")).unwrap();

    let devices = discover_usb(fixture.root()).unwrap();
    assert_eq!(devices.len(), 2);
    assert_eq!(
        (
            &devices[0].sysfs_name,
            devices[0].vendor_id,
            devices[0].product_id
        ),
        (&"1-9".to_string(), 0x046d, 0x0af7)
    );
    assert_eq!(
        (
            &devices[1].sysfs_name,
            devices[1].vendor_id,
            devices[1].product_id
        ),
        (&"2-1".to_string(), 0x1532, 0x0090)
    );
    assert_eq!(devices[1].manufacturer.as_deref(), Some("Razer"));
    assert_eq!(devices[1].product.as_deref(), Some("Razer Naga Pro"));
}

#[test]
fn razer_filter_uses_usb_vendor_identity_instead_of_friendly_name() {
    let fixture = SysfsFixture::new();
    let real = fixture.device("1-1", "1532", "ffff");
    fs::write(real.join("product"), "Unknown model").unwrap();
    let other = fixture.device("1-2", "046d", "0090");
    fs::write(other.join("product"), "Razer Naga Pro").unwrap();
    let devices = discover_razer_usb(fixture.root()).unwrap();
    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].sysfs_name, "1-1");
    assert_eq!(devices[0].product_id, 0xffff);
}

#[test]
fn missing_empty_or_unreadable_optional_strings_do_not_drop_devices() {
    let fixture = SysfsFixture::new();
    fixture.device("1-1", "1532", "0090");
    let empty = fixture.device("1-2", "1532", "0091");
    fs::write(empty.join("manufacturer"), "\n \t").unwrap();
    fs::write(empty.join("product"), [0xff]).unwrap();
    let devices = discover_usb(fixture.root()).unwrap();
    assert_eq!(devices.len(), 2);
    for device in devices {
        assert_eq!(device.manufacturer, None);
        assert_eq!(device.product, None);
    }
}

#[cfg(unix)]
#[test]
fn a_disappeared_device_symlink_does_not_hide_a_healthy_sibling() {
    let fixture = SysfsFixture::new();
    fixture.device("1-1", "1532", "0090");
    std::os::unix::fs::symlink(
        fixture.root().join("already-disconnected"),
        fixture.root().join("1-2"),
    )
    .unwrap();
    let devices = discover_usb(fixture.root()).unwrap();
    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].sysfs_name, "1-1");
}

#[test]
fn unreadable_roots_are_errors_instead_of_empty_inventories() {
    let fixture = SysfsFixture::new();
    assert!(discover_usb(&fixture.root().join("missing-root")).is_err());
    let file = fixture.root().join("regular-file");
    fs::write(&file, "not a sysfs directory").unwrap();
    assert!(discover_razer_usb(&file).is_err());
}
