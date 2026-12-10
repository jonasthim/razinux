use super::*;
use razinux_core::inventory::{HidEndpoint, UsbConnectionId, UsbParent};
use razinux_protocol::naga_pro::stages::{Observation, StageRecord};

fn wired_connection() -> UsbConnection {
    let parent = UsbParent {
        generation: UsbGeneration {
            sysfs_path: b"/test/usb6/6-2".to_vec(),
            device: 1,
            inode: 2,
            changed: 3,
            changed_ns: 4,
        },
        vendor_id: 0x1532,
        product_id: 0x008f,
        product: Some("Razer Naga Pro".into()),
    };
    let handle = UsbConnectionId::new_v4();
    // Endpoint numbers from the 2026-12-10 cabled measurement. No device I/O.
    let endpoints = [(15, 3), (11, 2), (14, 1), (10, 0)]
        .into_iter()
        .map(|(node, interface)| HidEndpoint {
            association: HidAssociation::Usb {
                handle,
                parent: parent.clone(),
            },
            interface,
            transport: HidTransport::Usb,
            path: format!("/dev/hidraw{node}").into_bytes(),
            vendor_id: parent.vendor_id,
            product_id: parent.product_id,
            product: None,
        })
        .collect();
    UsbConnection {
        handle,
        parent,
        endpoints,
    }
}

#[test]
fn targets_only_one_control_endpoint_associated_with_this_connection() {
    let mut group = wired_connection();
    assert_eq!(
        Target::from_connection(&group).unwrap().node,
        b"/dev/hidraw10"
    );
    let other_handle = UsbConnectionId::new_v4();
    group.endpoints.last_mut().unwrap().association = HidAssociation::Usb {
        handle: other_handle,
        parent: group.parent.clone(),
    };
    assert!(Target::from_connection(&group).is_err());
    let mut group = wired_connection();
    group.endpoints[0].interface = 0;
    assert!(Target::from_connection(&group).is_err());
    group.parent.product_id = 0x008a;
    assert!(Target::from_connection(&group).is_err());
}

#[test]
fn reused_device_and_interface_paths_do_not_match_a_new_kernel_generation() {
    let t = Target::from_connection(&wired_connection()).unwrap();
    let mut parent = UsbParentObservation {
        sysfs_path: "/test/usb6/6-2".into(),
        device: 1,
        inode: 2,
        changed: 3,
        changed_ns: 4,
        vendor_id: 0x1532,
        product_id: 0x008f,
        product: None,
    };
    assert!(t.matches_parent(&parent));
    parent.changed_ns += 1;
    assert!(!t.matches_parent(&parent));
    parent.changed_ns -= 1;
    parent.sysfs_path = "/test/usb6/6-3".into();
    assert!(!t.matches_parent(&parent));
}

fn responses() -> Vec<(Query, Response)> {
    let mode = Response::DeviceMode {
        mode: 0,
        parameter: 0,
    };
    let stages = [400, 800, 1600, 3200, 6400]
        .into_iter()
        .enumerate()
        .map(|(i, x)| StageRecord {
            id: (i + 1) as u8,
            x,
            y: x,
            z: 0,
        })
        .collect();
    vec![
        (
            Query::FirmwareVersion {},
            Response::Firmware { major: 2, minor: 1 },
        ),
        (Query::DeviceMode {}, mode.clone()),
        (
            Query::NormalStages {},
            Response::NormalStages {
                bank: Observation {
                    class_id: 1,
                    active_stage: 3,
                    stages,
                    padding_bytes: 42,
                },
            },
        ),
        (Query::DeviceMode {}, mode),
    ]
}

fn run_expected(expected: Vec<(Query, Response)>) -> Result<DpiObservation, String> {
    let mut it = expected.into_iter();
    let out = observe(|q| {
        let (want, reply) = it.next().expect("unplanned getter");
        assert_eq!(q, want);
        Ok(reply)
    });
    assert!(it.next().is_none());
    out
}

#[test]
fn returns_the_complete_observed_bank_only_between_matching_mode_reads() {
    let observation = run_expected(responses()).unwrap();
    assert_eq!(observation.bank.active_stage, 3);
    assert_eq!(observation.bank.stages.len(), 5);
    assert_eq!(
        observation.bank.stages[2],
        StageRecord {
            id: 3,
            x: 1600,
            y: 1600,
            z: 0
        }
    );
    assert_eq!(observation.bank.padding_bytes, 42);
    let mut changed = responses();
    changed.last_mut().unwrap().1 = Response::DeviceMode {
        mode: 3,
        parameter: 0,
    };
    assert!(run_expected(changed).is_err());
    let mut unsupported = responses();
    unsupported.truncate(1);
    unsupported[0].1 = Response::Firmware { major: 2, minor: 2 };
    assert!(run_expected(unsupported).is_err());
    let mut unsupported = responses();
    unsupported.truncate(2);
    unsupported[1].1 = Response::DeviceMode {
        mode: 0,
        parameter: 1,
    };
    assert!(run_expected(unsupported).is_err());
}
