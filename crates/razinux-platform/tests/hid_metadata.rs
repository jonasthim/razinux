//! Exercise the production filesystem parser using private, inert kernel fixtures.
use razinux_platform::hid::{HidBus, discover_razer_hid_from_sysfs};
use std::{
    fs,
    io::ErrorKind,
    os::unix::fs::{DirBuilderExt, symlink},
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_ROOT: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        loop {
            let root = std::env::temp_dir().join(format!(
                "rz-hid-metadata-{}-{}",
                std::process::id(),
                NEXT_ROOT.fetch_add(1, Ordering::Relaxed),
            ));
            match fs::DirBuilder::new().mode(0o700).create(&root) {
                Ok(()) => {
                    fs::create_dir(root.join("class")).unwrap();
                    return Self(root);
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => panic!("cannot create test root: {error}"),
            }
        }
    }
    fn root(&self) -> PathBuf {
        self.0.join("class")
    }
    fn entry(&self, index: u8, bus: u16, vendor: u16, product: u16, name: Option<&str>) -> PathBuf {
        let interface = self.0.join(format!("devices/{index}/interface"));
        let hid = interface.join("hid-device");
        fs::create_dir_all(&hid).unwrap();
        let class = self.root().join(format!("hidraw{index}"));
        fs::create_dir(&class).unwrap();
        fs::write(
            class.join("uevent"),
            format!("MAJOR=1\nMINOR=1\nDEVNAME=hidraw{index}\n"),
        )
        .unwrap();
        symlink(&hid, class.join("device")).unwrap();
        let mut event = format!(
            "HID_ID={bus:04X}:{vendor:08X}:{product:08X}\nHID_UNIQ=private-unused-fixture\n"
        );
        if let Some(name) = name {
            event.push_str(&format!("HID_NAME={name}\n"));
        }
        fs::write(hid.join("uevent"), event).unwrap();
        if bus == 3 {
            fs::write(interface.join("bInterfaceNumber"), "02\n").unwrap();
        }
        hid
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[test]
fn actual_parser_retains_unknown_bus_missing_name_and_all_razer_product_ids() {
    let f = Fixture::new();
    f.entry(2, 0xff, 0x1532, 0xffff, None);
    f.entry(1, 3, 0x1532, 0x0090, Some("Razer fixture"));
    f.entry(3, 5, 0x1532, 0x0092, Some("Bluetooth fixture"));
    f.entry(4, 0x18, 0x1532, 1, None);
    f.entry(5, 0x1c, 0x1532, 2, None);
    f.entry(6, 3, 0x046d, 0x1532, Some("Razer misleading name"));
    let entries = discover_razer_hid_from_sysfs(&f.root()).unwrap();
    assert_eq!(entries.len(), 5);
    assert_eq!(entries[0].path.to_bytes(), b"/dev/hidraw1");
    assert_eq!(entries[0].interface, 2);
    assert_eq!(entries[1].bus, HidBus::Unknown);
    assert_eq!(entries[1].product, None);
    assert_eq!(entries[1].product_id, 0xffff);
    assert_eq!(entries[1].interface, -1);
    assert_eq!(entries[2].bus, HidBus::Bluetooth);
    assert_eq!(entries[3].bus, HidBus::I2c);
    assert_eq!(entries[4].bus, HidBus::Spi);
}
#[test]
fn empty_success_is_distinct_from_root_entry_or_identity_failure() {
    let f = Fixture::new();
    assert!(discover_razer_hid_from_sysfs(&f.root()).unwrap().is_empty());
    assert!(discover_razer_hid_from_sysfs(&f.0.join("missing")).is_err());
    let hid = f.entry(1, 3, 0x1532, 0x0090, None);
    assert_eq!(discover_razer_hid_from_sysfs(&f.root()).unwrap().len(), 1);
    fs::remove_file(hid.join("uevent")).unwrap();
    assert!(discover_razer_hid_from_sysfs(&f.root()).is_err());
    for invalid in [
        "HID_ID=bad\n",
        "HID_ID=0003:00001532:00000090\nHID_ID=0003:00001532:00000090\n",
        "HID_NAME=missing identity\n",
    ] {
        fs::write(hid.join("uevent"), invalid).unwrap();
        assert!(discover_razer_hid_from_sysfs(&f.root()).is_err());
    }
}
#[test]
fn malformed_device_paths_attributes_and_oversized_metadata_are_not_silently_dropped() {
    let f = Fixture::new();
    let hid = f.entry(1, 3, 0x1532, 0xffff, Some("fixture"));
    let class = f.root().join("hidraw1");
    fs::write(class.join("uevent"), "DEVNAME=../../unrelated\n").unwrap();
    assert!(discover_razer_hid_from_sysfs(&f.root()).is_err());
    fs::write(class.join("uevent"), "DEVNAME=hidraw1\n").unwrap();
    fs::write(hid.parent().unwrap().join("bInterfaceNumber"), "invalid\n").unwrap();
    assert!(discover_razer_hid_from_sysfs(&f.root()).is_err());
    fs::write(hid.parent().unwrap().join("bInterfaceNumber"), "00\n").unwrap();
    fs::write(hid.join("uevent"), vec![b'x'; 65537]).unwrap();
    assert!(discover_razer_hid_from_sysfs(&f.root()).is_err());
}

impl Fixture {
    // Measured Linux shape: canonical USB device -> USB interface -> HID -> class link.
    fn usb_entry(&self, index: u8, port: &str, product: u16, interface: u8) -> PathBuf {
        let parent = self.0.join(format!("devices/pci/usb1/{port}"));
        let hid = parent.join(format!(
            "{port}:1.{interface}/0003:1532:{product:04X}.{index:04X}"
        ));
        fs::create_dir_all(&hid).unwrap();
        fs::write(parent.join("uevent"), "DEVTYPE=usb_device\n").unwrap();
        fs::write(parent.join("idVendor"), "1532\n").unwrap();
        fs::write(parent.join("idProduct"), format!("{product:04x}\n")).unwrap();
        fs::write(parent.join("product"), "Razer USB product\n").unwrap();
        fs::write(
            hid.parent().unwrap().join("bInterfaceNumber"),
            format!("{interface:02x}\n"),
        )
        .unwrap();
        fs::write(
            hid.join("uevent"),
            format!("HID_ID=0003:00001532:{product:08X}\nHID_NAME=Razer Razer raw product\n"),
        )
        .unwrap();
        let class = self.root().join(format!("hidraw{index}"));
        fs::create_dir(&class).unwrap();
        fs::write(class.join("uevent"), format!("DEVNAME=hidraw{index}\n")).unwrap();
        symlink(&hid, class.join("device")).unwrap();
        parent
    }
}
#[test]
fn measured_usb_topology_associates_five_naga_and_three_viper_nodes_by_parent() {
    let f = Fixture::new();
    for i in 0..5 {
        f.usb_entry(i, "1-2.3.2", 0x0090, i);
    }
    for i in 5..8 {
        f.usb_entry(i, "1-4", 0x008a, i - 5);
    }
    let entries = discover_razer_hid_from_sysfs(&f.root()).unwrap();
    assert_eq!(entries.len(), 8);
    let naga = entries[0]
        .usb_parent
        .as_ref()
        .expect("observed Naga USB parent");
    let viper = entries[5]
        .usb_parent
        .as_ref()
        .expect("observed Viper USB parent");
    assert_ne!(naga.sysfs_path, viper.sysfs_path);
    assert_ne!(naga.inode, viper.inode);
    assert_eq!(naga.product.as_deref(), Some("Razer USB product"));
    for e in &entries[..5] {
        assert_eq!(e.usb_parent.as_ref(), Some(naga));
        assert_eq!(e.product.as_deref(), Some("Razer Razer raw product"));
    }
    for e in &entries[5..] {
        assert_eq!(e.usb_parent.as_ref(), Some(viper));
    }
}
#[test]
fn identical_model_and_label_at_two_ports_are_distinct_and_unresolved_stays_explicit() {
    let f = Fixture::new();
    f.usb_entry(0, "1-2", 0x0090, 0);
    f.usb_entry(1, "1-3", 0x0090, 0);
    f.entry(2, 3, 0x1532, 0x0090, None);
    f.entry(3, 5, 0x1532, 0x0090, None);
    let entries = discover_razer_hid_from_sysfs(&f.root()).unwrap();
    assert_ne!(entries[0].usb_parent, entries[1].usb_parent);
    assert!(entries[2].usb_parent.is_none());
    assert!(entries[3].usb_parent.is_none());
}
#[test]
fn malformed_or_conflicting_observed_usb_parent_is_an_error_not_an_unresolved_device() {
    let f = Fixture::new();
    let parent = f.usb_entry(0, "1-2", 0x0090, 0);
    for (file, value) in [
        ("idProduct", "008a\n"),
        ("idVendor", "broken\n"),
        ("uevent", "DEVTYPE=usb_device\nDEVTYPE=usb_device\n"),
        ("product", &"x".repeat(257)),
    ] {
        let path = parent.join(file);
        let original = fs::read(&path).unwrap();
        fs::write(&path, value).unwrap();
        assert!(
            discover_razer_hid_from_sysfs(&f.root()).is_err(),
            "accepted {file}"
        );
        fs::write(path, original).unwrap();
    }
}

#[test]
fn a_replaced_parent_at_the_same_port_has_a_new_observed_generation() {
    let f = Fixture::new();
    let path = f.usb_entry(0, "1-2.3.2", 0x0090, 0);
    let before = discover_razer_hid_from_sysfs(&f.root())
        .unwrap()
        .remove(0)
        .usb_parent
        .unwrap();
    // Keep the old directory alive to prevent inode reuse by this private fixture.
    fs::rename(&path, f.0.join("retired-parent")).unwrap();
    fs::remove_dir_all(f.root().join("hidraw0")).unwrap();
    f.usb_entry(0, "1-2.3.2", 0x0090, 0);
    let after = discover_razer_hid_from_sysfs(&f.root())
        .unwrap()
        .remove(0)
        .usb_parent
        .unwrap();
    assert_eq!(before.sysfs_path, after.sysfs_path);
    assert_ne!(before.inode, after.inode);
    fs::remove_file(path.join("product")).unwrap();
    assert_eq!(
        discover_razer_hid_from_sysfs(&f.root()).unwrap()[0]
            .usb_parent
            .as_ref()
            .unwrap()
            .product,
        None
    );
}
