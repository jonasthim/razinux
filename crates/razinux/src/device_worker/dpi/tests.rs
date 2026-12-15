use super::*;
use razinux_core::inventory::NAGA_PRO_WIRED_PID;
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

#[cfg(feature = "naga-dpi-write-lab")]
#[test]
fn lab_applier_rejects_a_usb_parent_outside_the_guest_controller() {
    let pool = WorkerPool::new(1).unwrap();
    let draft = razinux_core::ipc::DpiApplyDraft {
        baseline: responses()
            .into_iter()
            .find_map(|(_, response)| match response {
                Response::NormalStages { bank } => Some(bank),
                _ => None,
            })
            .unwrap(),
        change: razinux_core::ipc::DpiApplyChange::ActiveStage { dpi: 1650 },
    };
    assert!(matches!(
        apply_mouse_dpi(
            &pool,
            &wired_connection(),
            Path::new("/unused-test-runtime"),
            &draft,
            &AtomicBool::new(false),
        ),
        razinux_core::ipc::DpiApplyOutcome::BeforeWrite { message }
            if message.contains("simulated USB controller")
    ));
    assert_eq!(pool.active_count(), 0);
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

#[test]
fn viper_mini_discards_the_sample_when_mode_changes_after_the_bank_read() {
    let mut replies = responses();
    replies[0].1 = Response::Firmware { major: 1, minor: 3 };
    replies.insert(
        2,
        (
            Query::Polling {},
            Response::Polling {
                rate: PollingRate::Hz500,
            },
        ),
    );
    replies[4].1 = Response::DeviceMode {
        mode: 3,
        parameter: 0,
    };
    let mut replies = replies.into_iter();
    let result = observe_viper_mini(|query| {
        let (expected, reply) = replies.next().expect("unexpected extra getter");
        assert_eq!(query, expected);
        Ok(reply)
    });
    assert!(replies.next().is_none());
    assert_eq!(
        result.unwrap_err(),
        "Device mode changed during the Viper Mini observation"
    );
}

fn run_expected(
    product_id: u16,
    expected: Vec<(Query, Response)>,
) -> Result<DpiObservation, String> {
    let mut it = expected.into_iter();
    let out = observe(product_id, |q| {
        let (want, reply) = it.next().expect("unplanned getter");
        assert_eq!(q, want);
        Ok(reply)
    });
    assert!(it.next().is_none());
    out
}

fn without_profile_one(mut batch: Vec<(Query, Response)>) -> Vec<(Query, Response)> {
    batch.insert(
        3,
        (
            Query::ActiveProfile {},
            Response::ActiveProfile { profile_id: 2 },
        ),
    );
    batch
}

#[test]
fn returns_the_complete_observed_bank_only_between_matching_mode_reads() {
    let observation = run_expected(NAGA_PRO_WIRED_PID, without_profile_one(responses())).unwrap();
    assert_eq!(observation.profile_one_polling_rate, None);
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
    assert!(run_expected(NAGA_PRO_WIRED_PID, without_profile_one(changed)).is_err());
    let mut unsupported = responses();
    unsupported.truncate(1);
    unsupported[0].1 = Response::Firmware { major: 2, minor: 2 };
    assert!(run_expected(NAGA_PRO_WIRED_PID, unsupported).is_err());
    let mut unsupported = responses();
    unsupported.truncate(2);
    unsupported[1].1 = Response::DeviceMode {
        mode: 0,
        parameter: 1,
    };
    assert!(run_expected(NAGA_PRO_WIRED_PID, unsupported).is_err());
}

#[test]
fn wired_polling_requires_profile_one_on_both_sides_of_the_read() {
    let profile = (
        Query::ActiveProfile {},
        Response::ActiveProfile { profile_id: 1 },
    );
    let polling = (
        Query::ProfilePolling { profile_id: 1 },
        Response::ProfilePolling {
            profile_id: 1,
            rate: PollingRate::Hz500,
        },
    );
    let other = (
        Query::ActiveProfile {},
        Response::ActiveProfile { profile_id: 2 },
    );
    let unrelated = (
        Query::ProfilePolling { profile_id: 1 },
        Response::ProfilePolling {
            profile_id: 2,
            rate: PollingRate::Hz1000,
        },
    );
    for (reads, expected) in [
        (
            vec![profile.clone(), polling.clone(), profile.clone()],
            Some(PollingRate::Hz500),
        ),
        (vec![other.clone()], None),
        (vec![profile.clone(), unrelated], None),
        (vec![profile, polling, other], None),
    ] {
        let mut batch = responses();
        batch.splice(3..3, reads);
        let observation = run_expected(NAGA_PRO_WIRED_PID, batch).unwrap();
        assert_eq!(observation.profile_one_polling_rate, expected);
        assert_eq!(observation.bank.active_stage, 3);
    }
}

#[test]
fn receiver_performance_requires_an_active_link_before_and_after_the_read() {
    let link = (Query::ReceiverLink {}, Response::ReceiverLink { raw: 1 });
    let profile = (
        Query::ActiveProfile {},
        Response::ActiveProfile { profile_id: 1 },
    );
    let polling = (
        Query::ProfilePolling { profile_id: 1 },
        Response::ProfilePolling {
            profile_id: 1,
            rate: PollingRate::Hz500,
        },
    );
    let mut replies = responses();
    replies.insert(0, link.clone());
    replies.splice(4..4, [profile.clone(), polling, profile, link]);
    for final_link in [1, 0] {
        let mut batch = replies.clone();
        batch[7].1 = Response::ReceiverLink { raw: final_link };
        if final_link == 0 {
            batch.pop();
        }
        let result = run_expected(NAGA_PRO_RECEIVER_PID, batch);
        if final_link == 1 {
            let observation = result.unwrap();
            assert_eq!(
                observation.profile_one_polling_rate,
                Some(PollingRate::Hz500)
            );
            assert_eq!(observation.bank.active_stage, 3);
        } else {
            assert!(result.unwrap_err().contains("confirm receiver link"));
        }
    }
    let initially_inactive = vec![(Query::ReceiverLink {}, Response::ReceiverLink { raw: 0 })];
    assert!(run_expected(NAGA_PRO_RECEIVER_PID, initially_inactive).is_err());
}
