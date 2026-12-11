use razinux_core::inventory::{HidEndpoint, HidTransport, MAX_ENDPOINTS, validate_endpoints};
fn endpoint(path: Vec<u8>) -> HidEndpoint {
    HidEndpoint {
        association: razinux_core::inventory::HidAssociation::Unresolved,
        path,
        vendor_id: 0x1532,
        product_id: 0xffff,
        interface: -1,
        transport: HidTransport::Unknown,
        product: None,
    }
}
#[test]
fn inventory_admits_unknown_razer_models_and_transports_without_assuming_support() {
    for transport in [
        HidTransport::Usb,
        HidTransport::Bluetooth,
        HidTransport::I2c,
        HidTransport::Spi,
        HidTransport::Unknown,
    ] {
        let mut entry = endpoint(b"/dev/hidraw9".to_vec());
        entry.transport = transport;
        validate_endpoints(&[entry]).unwrap();
    }
    validate_endpoints(&[]).unwrap();
}
#[test]
fn inventory_rejects_foreign_duplicate_or_unbounded_endpoint_metadata() {
    let good = endpoint(b"/dev/hidraw9".to_vec());
    assert!(validate_endpoints(&[good.clone(), good.clone()]).is_err());
    let mut foreign = good.clone();
    foreign.vendor_id = 0x046d;
    assert!(validate_endpoints(&[foreign]).is_err());
    for path in [
        vec![],
        b"relative".to_vec(),
        b"/dev/hi\0draw".to_vec(),
        vec![b'/'; 4097],
    ] {
        assert!(validate_endpoints(&[endpoint(path)]).is_err());
    }
    let mut named = good.clone();
    named.product = Some("x".repeat(257));
    assert!(validate_endpoints(&[named]).is_err());
    assert!(validate_endpoints(&vec![good; MAX_ENDPOINTS + 1]).is_err());
}
#[test]
fn observation_status_distinguishes_empty_success_from_missing_or_failed_discovery() {
    use razinux_core::inventory::{InventoryPhase, InventoryStatus};
    InventoryStatus::disabled().validate().unwrap();
    let ready = InventoryStatus {
        phase: InventoryPhase::Ready,
        revision: 1,
        endpoints: 0,
        observed_ago_ms: Some(0),
        refreshing: false,
        error: None,
    };
    ready.validate().unwrap();
    let mut bad = ready.clone();
    bad.revision = 0;
    assert!(bad.validate().is_err());
    let mut failed = ready;
    failed.phase = InventoryPhase::Unavailable;
    assert!(failed.validate().is_err());
    failed.error = Some("metadata failed".into());
    failed.validate().unwrap();
    failed.error = Some("x".repeat(1025));
    assert!(failed.validate().is_err());
}

use razinux_core::inventory::{
    HidAssociation, InventoryPhase, InventoryStatus, InventoryView, UsbConnectionId, UsbGeneration,
    UsbParent,
};
#[cfg(all(feature = "naga-dpi-write-lab", feature = "naga-polling-write-lab"))]
#[test]
fn receiver_polling_read_does_not_enable_writes_on_dummy_usb() {
    use razinux_core::inventory::{NAGA_PRO_RECEIVER_PID, NAGA_PRO_WIRED_PID, UsbConnection};

    let handle = UsbConnectionId::new_v4();
    for (product_id, eligible_for_writes) in
        [(NAGA_PRO_WIRED_PID, true), (NAGA_PRO_RECEIVER_PID, false)]
    {
        let mut endpoint = usb(1, handle, 1);
        endpoint.interface = 0;
        endpoint.product_id = product_id;
        let HidAssociation::Usb { parent, .. } = &mut endpoint.association else {
            unreachable!("fixture USB association");
        };
        parent.product_id = product_id;
        parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec();
        let connection = UsbConnection {
            handle,
            parent: parent.clone(),
            endpoints: vec![endpoint],
        };
        assert!(connection.supports_naga_polling_read());
        assert_eq!(connection.is_naga_dpi_lab_connection(), eligible_for_writes);
        assert_eq!(
            connection.is_naga_polling_lab_connection(),
            eligible_for_writes
        );
    }
}

fn usb(index: u8, handle: UsbConnectionId, parent_index: u8) -> HidEndpoint {
    let mut entry = endpoint(format!("/dev/hidraw{index}").into_bytes());
    entry.transport = HidTransport::Usb;
    entry.association = HidAssociation::Usb {
        handle,
        parent: UsbParent {
            generation: UsbGeneration {
                sysfs_path: format!("/sys/devices/usb/{parent_index}").into_bytes(),
                device: 27,
                inode: parent_index as u64 + 1,
                changed: 123,
                changed_ns: 456,
            },
            vendor_id: entry.vendor_id,
            product_id: entry.product_id,
            product: Some("USB product".into()),
        },
    };
    entry
}
#[test]
fn groups_only_observed_parents_and_preserves_every_raw_endpoint() {
    let a = UsbConnectionId::new_v4();
    let b = UsbConnectionId::new_v4();
    let entries = vec![
        usb(1, a, 1),
        usb(2, a, 1),
        usb(3, b, 2),
        endpoint(b"/dev/hidraw4".to_vec()),
    ];
    let view = InventoryView {
        status: InventoryStatus {
            phase: InventoryPhase::Ready,
            revision: 1,
            endpoints: 4,
            observed_ago_ms: Some(0),
            refreshing: false,
            error: None,
        },
        endpoints: entries.clone(),
    };
    let groups = view.usb_connections().unwrap();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].handle, a);
    assert_eq!(groups[0].endpoints, entries[..2]);
    assert_eq!(groups[1].handle, b);
    assert_eq!(groups[1].endpoints, entries[2..3]);
}
#[test]
fn rejects_conflicting_handles_generations_labels_and_transport_claims() {
    let a = UsbConnectionId::new_v4();
    let good = usb(1, a, 1);
    let mut conflicts = vec![usb(2, a, 2), usb(2, UsbConnectionId::new_v4(), 1)];
    let mut same_port_new_generation = usb(2, UsbConnectionId::new_v4(), 1);
    if let HidAssociation::Usb { parent, .. } = &mut same_port_new_generation.association {
        parent.generation.inode += 1;
    }
    conflicts.push(same_port_new_generation);
    let mut bad = usb(2, a, 1);
    if let HidAssociation::Usb { parent, .. } = &mut bad.association {
        parent.product = Some("contradictory".into());
    }
    conflicts.push(bad);
    let mut bad = usb(2, a, 1);
    bad.transport = HidTransport::Bluetooth;
    conflicts.push(bad);
    let mut bad = usb(2, a, 1);
    bad.product_id = 0x0090;
    conflicts.push(bad);
    let mut bad = usb(2, a, 1);
    if let HidAssociation::Usb { handle, .. } = &mut bad.association {
        *handle = UsbConnectionId::nil();
    }
    conflicts.push(bad);
    let mut bad = usb(2, a, 1);
    if let HidAssociation::Usb { parent, .. } = &mut bad.association {
        parent.generation.changed_ns = 1_000_000_000;
    }
    conflicts.push(bad);
    let mut bad = usb(2, a, 1);
    if let HidAssociation::Usb { parent, .. } = &mut bad.association {
        parent.generation.sysfs_path = b"relative".to_vec();
    }
    conflicts.push(bad);
    for conflict in conflicts {
        assert!(
            validate_endpoints(&[good.clone(), conflict.clone()]).is_err(),
            "{conflict:?}"
        );
    }
}
