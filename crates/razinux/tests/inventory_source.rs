//! Real metadata parser + real service cache; all paths are private inert fixtures.
use razinux_core::inventory::{HidEndpoint, HidTransport, InventoryPhase};
use razinux_platform::hid::{HidBus, discover_razer_hid_from_sysfs};
use razinux_service::inventory::Monitor;
use std::{
    fs,
    os::unix::fs::{DirBuilderExt, symlink},
    thread,
    time::{Duration, Instant},
};
#[test]
fn a_production_parser_error_cannot_replace_the_last_observation_with_ready_empty() {
    let root = std::env::temp_dir().join(format!(
        "rz-source-cache-{}",
        razinux_core::ProfileId::new_v4()
    ));
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    let class = root.join("class");
    let hid = root.join("hid");
    fs::create_dir(&class).unwrap();
    fs::create_dir(&hid).unwrap();
    let node = class.join("hidraw1");
    fs::create_dir(&node).unwrap();
    symlink(&hid, node.join("device")).unwrap();
    fs::write(node.join("uevent"), "DEVNAME=hidraw1\n").unwrap();
    fs::write(hid.join("uevent"), "HID_ID=00FF:00001532:0000FFFF\n").unwrap();
    let source = class.clone();
    let monitor = Monitor::start(
        move |_| {
            let entries = discover_razer_hid_from_sysfs(&source).map_err(|e| e.to_string())?;
            Ok(entries
                .into_iter()
                .map(|e| HidEndpoint {
                    association: razinux_core::inventory::HidAssociation::Unresolved,
                    path: e.path.to_bytes().to_vec(),
                    vendor_id: e.vendor_id,
                    product_id: e.product_id,
                    interface: e.interface,
                    transport: match e.bus {
                        HidBus::Usb => HidTransport::Usb,
                        HidBus::Bluetooth => HidTransport::Bluetooth,
                        HidBus::I2c => HidTransport::I2c,
                        HidBus::Spi => HidTransport::Spi,
                        HidBus::Unknown => HidTransport::Unknown,
                    },
                    product: e.product,
                })
                .collect())
        },
        Duration::from_secs(60),
    )
    .unwrap();
    let reader = monitor.reader();
    let wait = |phase| {
        let until = Instant::now() + Duration::from_secs(3);
        loop {
            let view = reader.snapshot();
            if view.status.phase == phase {
                return view;
            }
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(5));
        }
    };
    let first = wait(InventoryPhase::Ready);
    assert_eq!(first.endpoints.len(), 1);
    assert_eq!(first.endpoints[0].transport, HidTransport::Unknown);
    assert_eq!(first.endpoints[0].product, None);
    fs::remove_file(hid.join("uevent")).unwrap();
    reader.refresh().unwrap();
    let failed = wait(InventoryPhase::Unavailable);
    assert_eq!(failed.endpoints, first.endpoints);
    assert_eq!(failed.status.revision, 1);
    assert!(failed.status.error.is_some());
    drop(monitor);
    fs::remove_dir_all(root).unwrap();
}
