//! Exercise the production filesystem parser using private, inert kernel fixtures.
use razinux_platform::hid::{HidBus, discover_razer_hid_from_sysfs};
use std::{
    fs,
    os::unix::fs::{DirBuilderExt, symlink},
    path::PathBuf,
};
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "rz-hid-metadata-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        fs::create_dir(root.join("class")).unwrap();
        Self(root)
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
