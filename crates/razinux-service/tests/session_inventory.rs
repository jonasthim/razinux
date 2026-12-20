use razinux_core::{
    audio_inventory::{PlaybackObservation, PlaybackSink},
    inventory::{HidEndpoint, HidTransport, InventoryPhase},
    ipc::{Request, RequestBody, Response, ResponseBody, VERSION},
};
use razinux_service::{
    inventory::Monitor,
    session::{Client, Server, Shutdown},
    wire::{read_message, write_message},
};
use std::{
    fs,
    io::ErrorKind,
    os::unix::{fs::DirBuilderExt, net::UnixStream},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
fn entries() -> Vec<HidEndpoint> {
    (0..300)
        .map(|i| HidEndpoint {
            association: razinux_core::inventory::HidAssociation::Unresolved,
            path: format!("/dev/fixture-hidraw{i}").into_bytes(),
            vendor_id: 0x1532,
            product_id: 0xffff,
            interface: -1,
            transport: HidTransport::Unknown,
            product: Some("x".repeat(256)),
        })
        .collect()
}
struct Running {
    root: PathBuf,
    stop: Shutdown,
    thread: Option<thread::JoinHandle<std::io::Result<()>>>,
}
impl Running {
    fn new(monitor: Option<Monitor>) -> Self {
        Self::configured(monitor, |server| server)
    }
    fn configured(monitor: Option<Monitor>, configure: impl FnOnce(Server) -> Server) -> Self {
        let root = std::env::temp_dir().join(format!(
            "rz-inventory-rpc-{}",
            razinux_core::ProfileId::new_v4()
        ));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let server = Server::bind(&root).unwrap();
        let server = if let Some(m) = monitor {
            server.with_inventory(m)
        } else {
            server
        };
        let server = configure(server);
        let stop = server.shutdown_handle();
        let thread = Some(thread::spawn(move || server.run()));
        Self { root, stop, thread }
    }
    fn client(&self) -> Client {
        Client::connect(&self.root).unwrap()
    }
    fn raw(&self) -> UnixStream {
        let s = UnixStream::connect(self.root.join("razinux/session.sock")).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        s
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.stop.stop();
        if let Some(t) = self.thread.take() {
            t.join().unwrap().unwrap();
        }
        fs::remove_dir_all(&self.root).unwrap();
    }
}
fn rpc(stream: &mut UnixStream, id: u64, body: RequestBody) -> ResponseBody {
    write_message(
        stream,
        &Request {
            version: VERSION,
            request_id: id,
            body,
        },
    )
    .unwrap();
    read_message::<Response>(stream).unwrap().unwrap().body
}
fn ready(r: &Running) {
    let until = Instant::now() + Duration::from_secs(3);
    loop {
        if r.client().status().unwrap().inventory.phase == InventoryPhase::Ready {
            return;
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }
}
#[test]
fn actual_ipc_returns_a_valid_large_observation_and_explicit_disabled_status() {
    let disabled = Running::new(None);
    let view = disabled.client().load_inventory().unwrap();
    assert_eq!(view.status.phase, InventoryPhase::Disabled);
    assert!(view.endpoints.is_empty());
    assert!(disabled.client().refresh_inventory().is_err());
    let monitor = Monitor::start(|_: &AtomicBool| Ok(entries()), Duration::from_secs(60)).unwrap();
    let r = Running::new(Some(monitor));
    ready(&r);
    let view = r.client().load_inventory().unwrap();
    assert_eq!(view.status.phase, InventoryPhase::Ready);
    assert_eq!(view.endpoints, entries());
    assert_eq!(view.status.revision, 1);
    view.validate().unwrap();
    assert!(!r.client().status().unwrap().device_control_ready);
}
fn playback_snapshot() -> PlaybackObservation {
    PlaybackObservation {
        graph_cookie: 3739320268,
        sinks: vec![PlaybackSink {
            serial: 15,
            node_name: "first-playback".into(),
            stereo: true,
            usb: None,
        }],
    }
}

#[test]
fn playback_snapshot_round_trips_and_tracks_a_new_graph_with_the_same_serial() {
    let disabled = Running::new(None);
    assert_eq!(
        disabled
            .client()
            .observe_audio_playback()
            .unwrap_err()
            .kind(),
        ErrorKind::Unsupported
    );
    let next = AtomicUsize::new(0);
    let running = Running::configured(None, |server| {
        server.with_audio_playback_reader(move || {
            let mut observed = playback_snapshot();
            if next.fetch_add(1, Ordering::Relaxed) != 0 {
                observed.graph_cookie = 2675785483;
                observed.sinks[0].node_name = "second-playback".into();
            }
            Ok(observed)
        })
    });
    let mut client = running.client();
    let first = client.observe_audio_playback().unwrap();
    assert_eq!(first, playback_snapshot());
    let second = client.observe_audio_playback().unwrap();
    assert_eq!(second.sinks[0].serial, first.sinks[0].serial);
    assert_ne!(second.graph_cookie, first.graph_cookie);
    assert_eq!(second.sinks[0].node_name, "second-playback");
}

#[test]
fn oversized_playback_snapshot_returns_an_error_instead_of_truncating_the_frame() {
    let running = Running::configured(None, |server| {
        server.with_audio_playback_reader(|| {
            let mut observed = playback_snapshot();
            observed.sinks = (1..=100)
                .map(|serial| PlaybackSink {
                    serial,
                    node_name: "a".repeat(1024),
                    stereo: true,
                    usb: None,
                })
                .collect();
            Ok(observed)
        })
    });
    let error = running.client().observe_audio_playback().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    assert_eq!(
        error.to_string(),
        "Playback observation exceeds the session response limit"
    );
    assert!(running.client().status().is_ok());
}

#[test]
fn parallel_playback_discovery_returns_busy_without_blocking_status() {
    let (entered, wait) = std::sync::mpsc::channel();
    let (release, blocked) = std::sync::mpsc::channel();
    let blocked = std::sync::Mutex::new(blocked);
    let running = Running::configured(None, |server| {
        server.with_audio_playback_reader(move || {
            entered.send(()).unwrap();
            blocked
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(3))
                .unwrap();
            Ok(playback_snapshot())
        })
    });
    let mut original = running.client();
    let worker = thread::spawn(move || original.observe_audio_playback());
    wait.recv_timeout(Duration::from_secs(2)).unwrap();
    let concurrent = running.client().observe_audio_playback();
    let status = running.client().status();
    release.send(()).unwrap();
    assert_eq!(worker.join().unwrap().unwrap(), playback_snapshot());
    assert_eq!(concurrent.unwrap_err().kind(), ErrorKind::WouldBlock);
    assert!(status.is_ok());
}
#[test]
fn frozen_reads_keep_their_revision_while_refresh_errors_preserve_the_last_observation() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let monitor = Monitor::start(
        move |_: &AtomicBool| {
            if count.fetch_add(1, Ordering::AcqRel) == 0 {
                Ok(entries())
            } else {
                Err("fixture discovery failed".into())
            }
        },
        Duration::from_secs(60),
    )
    .unwrap();
    let r = Running::new(Some(monitor));
    ready(&r);
    let mut frozen = r.raw();
    let (transfer, status) = match rpc(&mut frozen, 1, RequestBody::InventoryBeginRead {}) {
        ResponseBody::InventoryReadStarted { transfer, status } => (transfer, status),
        other => panic!("{other:?}"),
    };
    assert_eq!(status.revision, 1);
    r.client().refresh_inventory().unwrap();
    let until = Instant::now() + Duration::from_secs(3);
    while r.client().status().unwrap().inventory.phase != InventoryPhase::Unavailable {
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }
    let cached = r.client().load_inventory().unwrap();
    assert_eq!(cached.status.phase, InventoryPhase::Unavailable);
    assert_eq!(cached.status.revision, 1);
    assert_eq!(cached.endpoints, entries());
    for (i, expected) in entries().into_iter().enumerate() {
        match rpc(
            &mut frozen,
            2 + i as u64,
            RequestBody::InventoryRead {
                transfer,
                offset: i as u32,
            },
        ) {
            ResponseBody::InventoryEntry { entry, offset, .. } => {
                assert_eq!(entry, expected);
                assert_eq!(offset, i as u32);
            }
            other => panic!("{other:?}"),
        }
    }
}
#[test]
fn reader_capacity_and_bad_request_cleanup_do_not_change_cached_data() {
    let monitor = Monitor::start(|_: &AtomicBool| Ok(entries()), Duration::from_secs(60)).unwrap();
    let r = Running::new(Some(monitor));
    ready(&r);
    let mut a = r.raw();
    let mut b = r.raw();
    let first = match rpc(&mut a, 1, RequestBody::InventoryBeginRead {}) {
        ResponseBody::InventoryReadStarted { transfer, .. } => transfer,
        other => panic!("{other:?}"),
    };
    assert!(matches!(
        rpc(&mut b, 1, RequestBody::InventoryBeginRead {}),
        ResponseBody::InventoryReadStarted { .. }
    ));
    assert_eq!(
        r.client().load_inventory().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert!(matches!(
        rpc(
            &mut a,
            2,
            RequestBody::InventoryRead {
                transfer: first,
                offset: 1
            }
        ),
        ResponseBody::Error { .. }
    ));
    let view = r.client().load_inventory().unwrap();
    assert_eq!(view.endpoints, entries());
    assert_eq!(view.status.revision, 1);
    drop(b);
}
#[test]
fn the_largest_allowed_endpoint_fits_a_single_ipc_page_without_truncation() {
    let mut path = vec![255; 4096];
    path[0] = b'/';
    let expected = HidEndpoint {
        association: razinux_core::inventory::HidAssociation::Unresolved,
        path,
        vendor_id: 0x1532,
        product_id: 0xffff,
        interface: 255,
        transport: HidTransport::Unknown,
        product: Some("\x01".repeat(256)),
    };
    let provided = expected.clone();
    let monitor = Monitor::start(
        move |_: &AtomicBool| Ok(vec![provided.clone()]),
        Duration::from_secs(60),
    )
    .unwrap();
    let r = Running::new(Some(monitor));
    ready(&r);
    let view = r.client().load_inventory().unwrap();
    assert_eq!(view.endpoints, vec![expected]);
}

#[test]
fn grouped_connections_and_maximal_parent_metadata_survive_actual_session_pages() {
    use razinux_core::inventory::{HidAssociation, UsbConnectionId, UsbGeneration, UsbParent};
    let a = UsbConnectionId::new_v4();
    let b = UsbConnectionId::new_v4();
    let provided: Vec<_> = (0..4)
        .map(|i| {
            let mut path = vec![255; 4096];
            path[0] = b'/';
            path[4095] = b'0' + i;
            let mut parent_path = vec![254; 4096];
            parent_path[0] = b'/';
            parent_path[4095] = if i < 2 { b'a' } else { b'b' };
            HidEndpoint {
                path,
                vendor_id: 0x1532,
                product_id: 0x0090,
                interface: i as i32,
                transport: HidTransport::Usb,
                product: Some("\x01".repeat(256)),
                association: if i == 3 {
                    HidAssociation::Unresolved
                } else {
                    HidAssociation::Usb {
                        handle: if i < 2 { a } else { b },
                        parent: UsbParent {
                            generation: UsbGeneration {
                                sysfs_path: parent_path,
                                device: 27,
                                inode: if i < 2 { 1 } else { 2 },
                                changed: 123,
                                changed_ns: 456,
                            },
                            vendor_id: 0x1532,
                            product_id: 0x0090,
                            product: Some("\x01".repeat(256)),
                        },
                    }
                },
            }
        })
        .collect();
    let source = provided.clone();
    let monitor = Monitor::start(move |_| Ok(source.clone()), Duration::from_secs(60)).unwrap();
    let r = Running::new(Some(monitor));
    ready(&r);
    let view = r.client().load_inventory().unwrap();
    let groups = view.usb_connections().unwrap();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].endpoints.len(), 2);
    assert_eq!(groups[1].endpoints.len(), 1);
    assert_ne!(groups[0].handle, groups[1].handle);
    for (actual, expected) in view.endpoints.iter().zip(provided) {
        assert_eq!(actual.path, expected.path);
        assert_eq!(actual.product, expected.product);
        match (&actual.association, &expected.association) {
            (
                HidAssociation::Usb { parent, .. },
                HidAssociation::Usb {
                    parent: expected, ..
                },
            ) => assert_eq!(parent, expected),
            (HidAssociation::Unresolved, HidAssociation::Unresolved) => {}
            _ => panic!("association changed"),
        }
    }
}

#[test]
fn previous_session_wire_is_refused_without_an_inventory_adapter() {
    let r = Running::new(None);
    let mut stream = r.raw();
    write_message(
        &mut stream,
        &Request {
            version: VERSION - 1,
            request_id: 1,
            body: RequestBody::InventoryBeginRead {},
        },
    )
    .unwrap();
    let response: Response = read_message(&mut stream).unwrap().unwrap();
    assert_eq!(response.version, VERSION);
    assert!(matches!(
        response.body,
        ResponseBody::Error {
            code: razinux_core::ipc::ErrorCode::UnsupportedVersion,
            ..
        }
    ));
}

/// Synthetic snapshot follows the wired Naga observation on interface zero.
/// The provider never opens the path or sends hardware reports.
fn wired_control() -> HidEndpoint {
    use razinux_core::inventory::{HidAssociation, UsbConnectionId, UsbGeneration, UsbParent};
    HidEndpoint {
        path: b"/dev/hidraw10".to_vec(),
        vendor_id: 0x1532,
        product_id: 0x008f,
        interface: 0,
        transport: HidTransport::Usb,
        product: Some("Razer Naga Pro".into()),
        association: HidAssociation::Usb {
            handle: UsbConnectionId::new_v4(),
            parent: UsbParent {
                generation: UsbGeneration {
                    sysfs_path: b"/sys/devices/test/usb6/6-2".to_vec(),
                    device: 27,
                    inode: 123,
                    changed: 123,
                    changed_ns: 456,
                },
                vendor_id: 0x1532,
                product_id: 0x008f,
                product: Some("Razer Naga Pro".into()),
            },
        },
    }
}

fn dpi_fixture() -> razinux_core::ipc::DpiObservation {
    use razinux_core::ipc::{DpiObservation, DpiStage, DpiStageBank};
    DpiObservation {
        firmware: [2, 1],
        mode: [0, 0],
        profile_one_polling_rate: None,
        #[cfg(feature = "naga-dpi-wired")]
        wired_dpi_ready: false,
        device_polling_rate: None,
        bank: DpiStageBank {
            class_id: 1,
            active_stage: 3,
            stages: [400, 800, 1600, 3200, 6400]
                .into_iter()
                .enumerate()
                .map(|(i, v)| DpiStage {
                    id: (i + 1) as u8,
                    x: v,
                    y: v,
                    z: 0,
                })
                .collect(),
            padding_bytes: 42,
        },
    }
}

#[test]
fn battery_read_is_explicit_and_preserves_a_raw_charging_code() {
    use razinux_core::ipc::NagaBatteryObservation;
    let monitor =
        Monitor::start(move |_| Ok(vec![wired_control()]), Duration::from_secs(60)).unwrap();
    let observed = NagaBatteryObservation {
        firmware: [2, 1],
        level_raw: 127,
        charging_raw: 255,
    };
    let (observed_target, targets) = std::sync::mpsc::channel();
    let running = Running::configured(Some(monitor), |server| {
        server.with_naga_battery_reader(move |target, _| {
            observed_target.send(target.handle).unwrap();
            Ok(observed)
        })
    });
    ready(&running);
    let mut client = running.client();
    let groups = client.load_inventory().unwrap().usb_connections().unwrap();
    assert!(matches!(
        targets.try_recv(),
        Err(std::sync::mpsc::TryRecvError::Empty)
    ));
    let connection = groups[0].handle;
    let job = client.start_naga_battery_read(connection).unwrap();
    assert_eq!(
        targets.recv_timeout(Duration::from_secs(2)).unwrap(),
        connection
    );
    let until = Instant::now() + Duration::from_secs(2);
    loop {
        if let Some(result) = client.poll_naga_battery_read(connection, job).unwrap() {
            assert_eq!(result, observed);
            assert_eq!(result.percent(), 49);
            break;
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn onboard_read_is_scoped_to_the_connection_and_owning_peer() {
    use razinux_core::{
        inventory::{HidAssociation, NAGA_PRO_RECEIVER_PID, NAGA_PRO_WIRED_PID},
        ipc::{NagaOnboardObservation, ProfileListObservation},
    };
    use std::io::ErrorKind;
    let wired = wired_control();
    let mut receiver = wired_control();
    receiver.product_id = NAGA_PRO_RECEIVER_PID;
    receiver.path = b"/dev/hidraw11".to_vec();
    let HidAssociation::Usb { parent, .. } = &mut receiver.association else {
        unreachable!("fixture USB association");
    };
    parent.product_id = NAGA_PRO_RECEIVER_PID;
    parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb6/6-3".to_vec();
    let monitor = Monitor::start(
        move |_| Ok(vec![wired.clone(), receiver.clone()]),
        Duration::from_secs(60),
    )
    .unwrap();
    let observed = NagaOnboardObservation {
        firmware: [2, 1],
        extended_firmware: Some([2, 1, 0, 0]),
        active_id: 1,
        count: 1,
        capacity: Some(5),
        profiles: ProfileListObservation {
            reported_total: 5,
            returned: vec![1],
        },
    };
    let fixture = observed.clone();
    let (observed_target, targets) = std::sync::mpsc::channel();
    let running = Running::configured(Some(monitor), |server| {
        let server = server.with_naga_onboard_reader(move |target, _| {
            observed_target.send(target.handle).unwrap();
            let mut value = fixture.clone();
            if target.parent.product_id == NAGA_PRO_RECEIVER_PID {
                value.capacity = None;
                value.extended_firmware = None;
            }
            Ok(value)
        });
        #[cfg(feature = "naga-onboard-profile-write-lab")]
        let server = server.with_onboard_applier(|_, _, _| panic!("Unexpected write"));
        server
    });
    ready(&running);
    let mut client = running.client();
    let groups = client.load_inventory().unwrap().usb_connections().unwrap();
    let handle = |pid| {
        groups
            .iter()
            .find(|group| group.parent.product_id == pid)
            .unwrap()
            .handle
    };
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    {
        let receiver = handle(NAGA_PRO_RECEIVER_PID);
        assert!(!client.onboard_apply_available(receiver).unwrap());
        assert_eq!(
            running
                .client()
                .start_onboard_apply(
                    receiver,
                    &razinux_core::ipc::OnboardApplyDraft {
                        baseline: 1,
                        target: 2
                    },
                )
                .unwrap_err()
                .kind(),
            ErrorKind::Unsupported,
        );
    }
    for (pid, capacity) in [(NAGA_PRO_WIRED_PID, Some(5)), (NAGA_PRO_RECEIVER_PID, None)] {
        let connection = handle(pid);
        let job = client.start_naga_onboard_read(connection).unwrap();
        assert_eq!(
            targets.recv_timeout(Duration::from_secs(2)).unwrap(),
            connection
        );
        assert_eq!(
            running
                .client()
                .poll_naga_onboard_read(connection, job)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData,
        );
        let until = Instant::now() + Duration::from_secs(2);
        loop {
            if let Some(result) = client.poll_naga_onboard_read(connection, job).unwrap() {
                assert_eq!(
                    result,
                    NagaOnboardObservation {
                        capacity,
                        extended_firmware: capacity.and(observed.extended_firmware),
                        ..observed.clone()
                    },
                );
                assert_eq!(result.profiles.ids(), &[1]);
                assert!(!result.profiles.is_complete());
                break;
            }
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(5));
        }
    }
}

#[test]
fn lighting_observation_is_explicit_and_stays_with_its_peer() {
    use razinux_core::ipc::NagaLightingObservation;

    let monitor = Monitor::start(|_| Ok(vec![wired_control()]), Duration::from_secs(60)).unwrap();
    let (observed, targets) = std::sync::mpsc::channel();
    let observation: NagaLightingObservation = serde_json::from_value(serde_json::json!({
        "samples": [{
            "region": {"id": 1, "update_rate": 25, "data_type": 3, "array_x": 2, "array_y": 2},
            "raw": 0
        }]
    }))
    .unwrap();
    let expected = observation.clone();
    let running = Running::configured(Some(monitor), |server| {
        server.with_naga_lighting_reader(move |target, _| {
            observed.send(target.handle).unwrap();
            Ok(observation.clone())
        })
    });
    ready(&running);
    let mut client = running.client();
    let handle = client.load_inventory().unwrap().usb_connections().unwrap()[0].handle;
    assert!(matches!(
        targets.try_recv(),
        Err(std::sync::mpsc::TryRecvError::Empty)
    ));
    let job = client.start_naga_lighting_read(handle).unwrap();
    assert_eq!(
        targets.recv_timeout(Duration::from_secs(2)).unwrap(),
        handle
    );
    assert!(
        running
            .client()
            .poll_naga_lighting_read(handle, job)
            .is_err()
    );
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        if let Some(data) = client.poll_naga_lighting_read(handle, job).unwrap() {
            assert_eq!(data, expected);
            break;
        }
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(2));
    }
}

#[cfg(feature = "naga-lighting-write-lab")]
#[test]
fn lighting_apply_keeps_physical_connections_closed_and_checks_provider_readback() {
    use razinux_core::{
        inventory::{NAGA_PRO_RECEIVER_PID, NAGA_PRO_WIRED_PID},
        ipc::BrightnessTarget,
    };

    for (pid, model) in [
        (NAGA_PRO_WIRED_PID, BrightnessTarget::NagaPro),
        (NAGA_PRO_RECEIVER_PID, BrightnessTarget::NagaProReceiver),
    ] {
        check_naga_lighting_apply(pid, model);
    }
}

#[cfg(feature = "naga-lighting-write-lab")]
fn naga_lighting_connections(pid: u16) -> Monitor {
    use razinux_core::inventory::{HidAssociation, UsbConnectionId};
    let mut physical = wired_control();
    physical.product_id = pid;
    let HidAssociation::Usb { parent, .. } = &mut physical.association else {
        unreachable!("fixture USB association");
    };
    parent.product_id = pid;
    let mut simulated = physical.clone();
    simulated.path = b"/dev/hidraw11".to_vec();
    let HidAssociation::Usb { handle, parent } = &mut simulated.association else {
        unreachable!("fixture USB association");
    };
    *handle = UsbConnectionId::new_v4();
    parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec();
    Monitor::start(
        move |_| Ok(vec![physical.clone(), simulated.clone()]),
        Duration::from_secs(60),
    )
    .unwrap()
}

#[cfg(feature = "naga-lighting-write-lab")]
fn check_naga_lighting_apply(pid: u16, model: razinux_core::ipc::BrightnessTarget) {
    use razinux_core::ipc::{
        BrightnessDraft, BrightnessSelection, LightingApplyDraft, LightingApplyOutcome,
        NagaLightingObservation,
    };
    use std::{io::ErrorKind, num::NonZeroU8};

    let monitor = naga_lighting_connections(pid);
    let (observed, targets) = std::sync::mpsc::channel();
    let baseline: NagaLightingObservation = serde_json::from_value(serde_json::json!({
        "samples": [{
            "region": {"id": 1, "update_rate": 25, "data_type": 3, "array_x": 2, "array_y": 2},
            "raw": 0
        }]
    }))
    .unwrap();
    let draft = LightingApplyDraft::Set {
        edit: BrightnessDraft {
            baseline: baseline.clone(),
            selection: BrightnessSelection::Zone(NonZeroU8::new(1).unwrap()),
            percent: 25,
        },
    };
    let running = Running::configured(Some(monitor), |server| {
        server.with_lighting_applier(move |target, _, _| {
            observed.send(target.handle).unwrap();
            LightingApplyOutcome::Verified {
                observation: baseline.clone(),
            }
        })
    });
    ready(&running);
    let mut client = running.client();
    let connections = client.load_inventory().unwrap().usb_connections().unwrap();
    let simulated = connections
        .iter()
        .find(|c| c.lighting_apply_lab_target() == Some(model))
        .unwrap()
        .handle;
    let physical = connections
        .iter()
        .find(|c| c.handle != simulated)
        .unwrap()
        .handle;
    assert!(!client.lighting_apply_enabled(physical).unwrap());
    assert_eq!(
        client
            .start_lighting_apply(physical, &draft)
            .unwrap_err()
            .kind(),
        ErrorKind::Unsupported
    );
    assert!(matches!(
        targets.try_recv(),
        Err(std::sync::mpsc::TryRecvError::Empty)
    ));

    let mut client = running.client();
    assert!(client.lighting_apply_enabled(simulated).unwrap());
    let job = client.start_lighting_apply(simulated, &draft).unwrap();
    assert_eq!(
        targets.recv_timeout(Duration::from_secs(2)).unwrap(),
        simulated
    );
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        if let Some(outcome) = client
            .poll_lighting_apply(simulated, job, &draft, model)
            .unwrap()
        {
            assert_eq!(
                outcome,
                LightingApplyOutcome::Unconfirmed {
                    message: "Invalid lighting Apply result from the provider".into()
                }
            );
            break;
        }
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(2));
    }
}

#[cfg(feature = "naga-wired-brightness-trial")]
#[test]
fn wired_brightness_trial_dispatches_only_the_measured_edit_and_restore() {
    use razinux_core::{
        inventory::{HidAssociation, UsbConnectionId},
        ipc::{
            BrightnessDraft, BrightnessSelection, BrightnessTarget, LightingApplyDraft,
            LightingApplyOutcome, NagaLightingObservation,
        },
    };
    use std::{io::ErrorKind, num::NonZeroU8};

    let mut device = wired_control();
    let HidAssociation::Usb { parent, .. } = &mut device.association else {
        unreachable!("fixture USB association");
    };
    parent.generation.sysfs_path = b"/sys/devices/pci0000:00/0000:00:14.0/usb6/6-2".to_vec();
    let mut simulated = device.clone();
    simulated.path = b"/dev/hidraw11".to_vec();
    let HidAssociation::Usb { handle, parent } = &mut simulated.association else {
        unreachable!("fixture USB association");
    };
    *handle = UsbConnectionId::new_v4();
    parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec();
    let monitor = Monitor::start(
        move |_| Ok(vec![device.clone(), simulated.clone()]),
        Duration::from_secs(60),
    )
    .unwrap();
    let baseline: NagaLightingObservation = serde_json::from_value(serde_json::json!({
        "samples": [
          {"region":{"id":1,"update_rate":25,"data_type":3,"array_x":2,"array_y":2},"raw":191},
          {"region":{"id":4,"update_rate":25,"data_type":3,"array_x":11,"array_y":11},"raw":191},
          {"region":{"id":5,"update_rate":25,"data_type":3,"array_x":11,"array_y":11},"raw":0}
        ]
    }))
    .unwrap();
    let mut applied = baseline.clone();
    applied.samples[0].raw = 127;
    let edit = BrightnessDraft {
        baseline: baseline.clone(),
        selection: BrightnessSelection::Zone(NonZeroU8::MIN),
        percent: 50,
    };
    let (observed, passed) = std::sync::mpsc::channel();
    let base = baseline.clone();
    let adjusted = applied.clone();
    let resident = Running::configured(Some(monitor), |server| {
        server.with_lighting_applier(move |_, draft, _| {
            observed.send(draft.clone()).unwrap();
            let observation = match draft {
                LightingApplyDraft::Set { .. } => adjusted.clone(),
                LightingApplyDraft::Restore { .. } => base.clone(),
            };
            LightingApplyOutcome::Verified { observation }
        })
    });
    ready(&resident);
    let mut client = resident.client();
    let connections = client.load_inventory().unwrap().usb_connections().unwrap();
    let handle = connections
        .iter()
        .find(|c| c.is_naga_wheel_lighting_trial_connection())
        .unwrap()
        .handle;
    let simulated = connections
        .iter()
        .find(|c| c.handle != handle)
        .unwrap()
        .handle;
    if !cfg!(feature = "naga-lighting-write-lab") {
        assert!(!client.lighting_apply_enabled(simulated).unwrap());
        assert_eq!(
            resident
                .client()
                .start_lighting_apply(simulated, &LightingApplyDraft::Set { edit: edit.clone() })
                .unwrap_err()
                .kind(),
            ErrorKind::Unsupported
        );
        assert!(!client.lighting_preview_enabled(simulated).unwrap());
    }
    assert!(client.lighting_apply_enabled(handle).unwrap());
    assert!(!client.lighting_preview_enabled(handle).unwrap());
    let mut spoofed = applied.clone();
    spoofed.samples[1].raw = 127;
    for rejected in [
        LightingApplyDraft::Set {
            edit: BrightnessDraft {
                selection: BrightnessSelection::AllZones,
                ..edit.clone()
            },
        },
        LightingApplyDraft::Set {
            edit: BrightnessDraft {
                percent: 101,
                ..edit.clone()
            },
        },
        LightingApplyDraft::Restore {
            edit: edit.clone(),
            applied: spoofed,
        },
    ] {
        assert_eq!(
            resident
                .client()
                .start_lighting_apply(handle, &rejected)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData
        );
    }
    assert!(passed.try_recv().is_err());
    for (draft, expected) in [
        (
            LightingApplyDraft::Set { edit: edit.clone() },
            applied.clone(),
        ),
        (LightingApplyDraft::Restore { edit, applied }, baseline),
    ] {
        let job = client.start_lighting_apply(handle, &draft).unwrap();
        assert_eq!(passed.recv_timeout(Duration::from_secs(2)).unwrap(), draft);
        let deadline = Instant::now() + Duration::from_secs(2);
        let outcome = loop {
            if let Some(result) = client
                .poll_lighting_apply(handle, job, &draft, BrightnessTarget::NagaProWheelTrial)
                .unwrap()
            {
                break result;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(5));
        };
        assert_eq!(
            outcome,
            LightingApplyOutcome::Verified {
                observation: expected
            }
        );
    }
}

#[cfg(feature = "naga-lighting-write-lab")]
#[test]
fn lighting_preview_dispatches_autonomous_effects_only_to_the_simulated_wired_mouse() {
    use razinux_core::{
        inventory::NAGA_PRO_WIRED_PID,
        ipc::{
            LightingPreviewBreathing, LightingPreviewEffect, LightingPreviewOutcome,
            LightingPreviewTidal, PreviewStep,
        },
        workspace::SavedTidalDirection,
    };

    let (observed, targets) = std::sync::mpsc::channel();
    let complete = LightingPreviewOutcome::Attempted {
        stream: PreviewStep::Completed {},
        reset: PreviewStep::Completed {},
        restored: PreviewStep::Completed {},
    };
    let outcome = complete.clone();
    let running = Running::configured(Some(naga_lighting_connections(NAGA_PRO_WIRED_PID)), |s| {
        s.with_lighting_previewer(move |target, effect, _| {
            observed.send((target.handle, effect)).unwrap();
            outcome.clone()
        })
    });
    ready(&running);
    let mut client = running.client();
    let connections = client.load_inventory().unwrap().usb_connections().unwrap();
    let simulated = connections
        .iter()
        .find(|c| c.is_naga_lighting_lab_connection())
        .unwrap()
        .handle;
    let physical = connections
        .iter()
        .find(|c| c.handle != simulated)
        .unwrap()
        .handle;
    assert!(!client.lighting_preview_enabled(physical).unwrap());
    assert!(client.lighting_preview_enabled(simulated).unwrap());
    let spectrum = LightingPreviewEffect::Spectrum {};
    assert_eq!(
        client
            .start_lighting_effect_preview(physical, spectrum)
            .unwrap_err()
            .kind(),
        ErrorKind::Unsupported
    );
    assert!(targets.try_recv().is_err());

    let mut client = running.client();
    for effect in [
        LightingPreviewEffect::Static {
            colour: [1, 25, 100],
        },
        LightingPreviewEffect::Breathing {
            colours: LightingPreviewBreathing::Dual {
                first: [1, 2, 3],
                second: [4, 5, 6],
            },
        },
        spectrum,
        LightingPreviewEffect::Tidal {
            colours: LightingPreviewTidal::Random {},
            direction: SavedTidalDirection::In,
        },
    ] {
        let job = client
            .start_lighting_effect_preview(simulated, effect)
            .unwrap();
        assert_eq!(
            targets.recv_timeout(Duration::from_secs(2)).unwrap(),
            (simulated, effect)
        );
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            if let Some(outcome) = client.poll_lighting_preview(simulated, job).unwrap() {
                assert_eq!(outcome, complete);
                break;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(2));
        }
    }
}

#[cfg(feature = "naga-lighting-write-lab")]
#[test]
fn lighting_preview_stop_requires_the_original_peer_and_returns_cleanup() {
    use razinux_core::{
        inventory::NAGA_PRO_WIRED_PID,
        ipc::{LightingPreviewEffect, LightingPreviewOutcome, PreviewStep},
    };

    let seen_stop = Arc::new(AtomicBool::new(false));
    let release = Arc::new(AtomicBool::new(false));
    let observed = seen_stop.clone();
    let released = release.clone();
    let running = Running::configured(Some(naga_lighting_connections(NAGA_PRO_WIRED_PID)), |s| {
        s.with_lighting_previewer(move |_, _, stop| {
            let until = Instant::now() + Duration::from_secs(5);
            while !released.load(Ordering::Acquire) {
                if stop.load(Ordering::Acquire) {
                    observed.store(true, Ordering::Release);
                }
                assert!(Instant::now() < until, "Fixture cleanup was never released");
                thread::sleep(Duration::from_millis(2));
            }
            assert!(stop.load(Ordering::Acquire));
            LightingPreviewOutcome::Attempted {
                stream: PreviewStep::Stopped {},
                reset: PreviewStep::Completed {},
                restored: PreviewStep::Completed {},
            }
        })
    });
    ready(&running);
    let mut client = running.client();
    let connection = client
        .load_inventory()
        .unwrap()
        .usb_connections()
        .unwrap()
        .into_iter()
        .find(|c| c.is_naga_lighting_lab_connection())
        .unwrap()
        .handle;
    let effect = LightingPreviewEffect::Spectrum {};
    let job = client
        .start_lighting_effect_preview(connection, effect)
        .unwrap();
    let mut other = running.client();
    assert!(other.stop_lighting_preview(connection, job).is_err());
    assert_eq!(client.poll_lighting_preview(connection, job).unwrap(), None);
    assert!(!seen_stop.load(Ordering::Acquire));

    assert_eq!(client.stop_lighting_preview(connection, job).unwrap(), None);
    let until = Instant::now() + Duration::from_secs(2);
    while !seen_stop.load(Ordering::Acquire) {
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(client.poll_lighting_preview(connection, job).unwrap(), None);
    release.store(true, Ordering::Release);
    let outcome = loop {
        if let Some(outcome) = client.poll_lighting_preview(connection, job).unwrap() {
            break outcome;
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(2));
    };
    assert_eq!(
        outcome,
        LightingPreviewOutcome::Attempted {
            stream: PreviewStep::Stopped {},
            reset: PreviewStep::Completed {},
            restored: PreviewStep::Completed {},
        }
    );
}

#[cfg(any(
    feature = "viper-button-write-lab",
    feature = "viper-lighting-write-lab",
    feature = "viper-dpi-write-lab"
))]
fn viper_connections() -> Monitor {
    use razinux_core::inventory::{HidAssociation, UsbConnectionId, VIPER_MINI_PID};

    let mut physical = wired_control();
    physical.product_id = VIPER_MINI_PID;
    physical.product = Some("Razer Viper Mini".into());
    let HidAssociation::Usb { parent, .. } = &mut physical.association else {
        unreachable!("fixture USB association");
    };
    parent.product_id = VIPER_MINI_PID;
    parent.product = physical.product.clone();
    let mut simulated = physical.clone();
    simulated.path = b"/dev/hidraw11".to_vec();
    let HidAssociation::Usb { handle, parent } = &mut simulated.association else {
        unreachable!("fixture USB association");
    };
    *handle = UsbConnectionId::new_v4();
    parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec();
    Monitor::start(
        move |_| Ok(vec![physical.clone(), simulated.clone()]),
        Duration::from_secs(60),
    )
    .unwrap()
}

#[cfg(feature = "viper-lighting-write-lab")]
#[test]
fn viper_lighting_apply_requires_a_simulated_viper_with_its_measured_region() {
    use razinux_core::ipc::{
        BrightnessDraft, BrightnessSelection, BrightnessTarget, LightingApplyDraft,
        LightingApplyOutcome, NagaLightingObservation,
    };
    use std::{io::ErrorKind, num::NonZeroU8};

    let monitor = viper_connections();
    let logo_observation = |raw| -> NagaLightingObservation {
        serde_json::from_value(serde_json::json!({
            "samples": [{
                "region": {"id": 4, "update_rate": 25, "data_type": 3, "array_x": 1, "array_y": 1},
                "raw": raw
            }]
        }))
        .unwrap()
    };
    let baseline = logo_observation(191);
    let applied = logo_observation(127);
    let edit = BrightnessDraft {
        baseline: baseline.clone(),
        selection: BrightnessSelection::Zone(NonZeroU8::new(4).unwrap()),
        percent: 50,
    };
    let set = LightingApplyDraft::Set { edit: edit.clone() };
    let restore = LightingApplyDraft::Restore {
        edit: edit.clone(),
        applied: applied.clone(),
    };
    let (observed, targets) = std::sync::mpsc::channel();
    let restored = baseline.clone();
    let updated = applied.clone();
    let running = Running::configured(Some(monitor), |server| {
        server.with_lighting_applier(move |target, draft, _| {
            observed.send(target.handle).unwrap();
            let observation = match draft {
                LightingApplyDraft::Set { .. } => updated.clone(),
                LightingApplyDraft::Restore { .. } => restored.clone(),
            };
            LightingApplyOutcome::Verified { observation }
        })
    });
    ready(&running);
    let mut client = running.client();
    let connections = client.load_inventory().unwrap().usb_connections().unwrap();
    let handle_at = |path: &[u8]| {
        connections
            .iter()
            .find(|c| c.endpoints.iter().any(|e| e.path == path))
            .unwrap()
            .handle
    };
    let physical = handle_at(b"/dev/hidraw10");
    let simulated = handle_at(b"/dev/hidraw11");
    assert!(!client.lighting_apply_enabled(physical).unwrap());
    assert!(client.lighting_apply_enabled(simulated).unwrap());
    assert!(!client.lighting_preview_enabled(simulated).unwrap());
    assert_eq!(
        client
            .start_lighting_apply(physical, &set)
            .unwrap_err()
            .kind(),
        ErrorKind::Unsupported
    );
    let mut client = running.client();
    let mut forged = edit;
    forged.baseline.samples[0].region.array_x = 2;
    assert_eq!(
        client
            .start_lighting_apply(simulated, &LightingApplyDraft::Set { edit: forged })
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    assert!(targets.try_recv().is_err());

    let mut client = running.client();
    for (draft, expected) in [(set, applied), (restore, baseline)] {
        let job = client.start_lighting_apply(simulated, &draft).unwrap();
        assert_eq!(
            targets.recv_timeout(Duration::from_secs(2)).unwrap(),
            simulated
        );
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            if let Some(outcome) = client
                .poll_lighting_apply(simulated, job, &draft, BrightnessTarget::ViperMini)
                .unwrap()
            {
                assert_eq!(
                    outcome,
                    LightingApplyOutcome::Verified {
                        observation: expected
                    }
                );
                break;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(2));
        }
    }
}

#[test]
fn dpi_reads_are_explicit_peer_owned_and_revalidate_the_connection_before_delivery() {
    let present = Arc::new(AtomicBool::new(true));
    let device_connected = present.clone();
    let endpoint = wired_control();
    let monitor = Monitor::start(
        move |_| {
            Ok(if device_connected.load(Ordering::Acquire) {
                vec![endpoint.clone()]
            } else {
                Vec::new()
            })
        },
        Duration::from_secs(60),
    )
    .unwrap();
    let release = Arc::new(AtomicBool::new(false));
    let gate = release.clone();
    let (observed, targets) = std::sync::mpsc::channel();
    let r = Running::configured(Some(monitor), |server| {
        server.with_dpi_reader(move |target, cancel| {
            observed.send(target.handle).unwrap();
            let until = Instant::now() + Duration::from_secs(3);
            while !gate.load(Ordering::Acquire)
                && !cancel.load(Ordering::Acquire)
                && Instant::now() < until
            {
                thread::sleep(Duration::from_millis(2));
            }
            Ok(dpi_fixture())
        })
    });
    ready(&r);
    let mut client = r.client();
    let group = client
        .load_inventory()
        .unwrap()
        .usb_connections()
        .unwrap()
        .remove(0);
    assert!(group.supports_naga_dpi_read());
    assert!(
        targets.try_recv().is_err(),
        "inventory triggered a device read"
    );
    let handle = group.handle;
    let job = client.start_dpi_read(handle).unwrap();
    assert_eq!(
        targets.recv_timeout(Duration::from_secs(2)).unwrap(),
        handle
    );
    assert!(r.client().poll_dpi_read(handle, job).is_err());
    assert_eq!(client.poll_dpi_read(handle, job).unwrap(), None);
    assert!(client.ping().is_ok());
    release.store(true, Ordering::Release);
    let until = Instant::now() + Duration::from_secs(2);
    loop {
        if let Some(data) = client.poll_dpi_read(handle, job).unwrap() {
            assert_eq!(data, dpi_fixture());
            break;
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(2));
    }

    release.store(false, Ordering::Release);
    let job = client.start_dpi_read(handle).unwrap();
    assert_eq!(
        targets.recv_timeout(Duration::from_secs(2)).unwrap(),
        handle
    );
    present.store(false, Ordering::Release);
    r.client().refresh_inventory().unwrap();
    let until = Instant::now() + Duration::from_secs(2);
    while !r.client().load_inventory().unwrap().endpoints.is_empty() {
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }
    release.store(true, Ordering::Release);
    loop {
        match client.poll_dpi_read(handle, job) {
            Ok(None) => {}
            Err(error) if error.kind() == std::io::ErrorKind::Unsupported => break,
            other => panic!("stale DPI result: {other:?}"),
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(2));
    }
    assert!(r.client().start_dpi_read(handle).is_err());
    assert!(targets.try_recv().is_err());
}

#[test]
fn typed_dpi_read_survives_unrelated_refresh_and_recovers_after_inventory_failure() {
    let target = wired_control();
    let unrelated = entries().pop().unwrap();
    let observations = AtomicUsize::new(0);
    let monitor = Monitor::start(
        move |_| match observations.fetch_add(1, Ordering::AcqRel) {
            0 => Ok(vec![target.clone()]),
            2 => Err("fixture discovery failed".into()),
            _ => Ok(vec![target.clone(), unrelated.clone()]),
        },
        Duration::from_secs(60),
    )
    .unwrap();
    let (retired, cancellation) = std::sync::mpsc::channel();
    let first_read = AtomicBool::new(true);
    let r = Running::configured(Some(monitor), |server| {
        server.with_dpi_reader(move |_, cancel| {
            if first_read.swap(false, Ordering::AcqRel) {
                let until = Instant::now() + Duration::from_secs(3);
                while !cancel.load(Ordering::Acquire) && Instant::now() < until {
                    thread::sleep(Duration::from_millis(2));
                }
                retired.send(cancel.load(Ordering::Acquire)).unwrap();
            }
            Ok(dpi_fixture())
        })
    });
    ready(&r);
    let mut observer = r.client();
    let mut refresh = |phase, revision| {
        observer.refresh_inventory().unwrap();
        let until = Instant::now() + Duration::from_secs(2);
        loop {
            let status = observer.status().unwrap().inventory;
            if (status.phase, status.revision) == (phase, revision) {
                assert_eq!(status.endpoints, 2);
                break;
            }
            assert!(Instant::now() < until, "unexpected inventory: {status:?}");
            thread::sleep(Duration::from_millis(2));
        }
    };
    let mut client = r.client();
    let handle = client.load_inventory().unwrap().usb_connections().unwrap()[0].handle;
    let job = client.start_dpi_read(handle).unwrap();
    refresh(InventoryPhase::Ready, 2);
    assert_eq!(client.poll_dpi_read(handle, job).unwrap(), None);
    refresh(InventoryPhase::Unavailable, 2);
    assert_eq!(
        client.poll_dpi_read(handle, job).unwrap_err().kind(),
        std::io::ErrorKind::Unsupported
    );
    assert!(cancellation.recv_timeout(Duration::from_secs(2)).unwrap());

    refresh(InventoryPhase::Ready, 3);
    let mut recovered = r.client();
    let job = recovered.start_dpi_read(handle).unwrap();
    let until = Instant::now() + Duration::from_secs(2);
    loop {
        if let Some(data) = recovered.poll_dpi_read(handle, job).unwrap() {
            assert_eq!(data, dpi_fixture());
            break;
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn polling_after_usb_replacement_cancels_the_old_read_before_it_finishes() {
    let generation = Arc::new(AtomicUsize::new(0));
    let observed_generation = generation.clone();
    let endpoint = wired_control();
    let monitor = Monitor::start(
        move |_| {
            let mut item = endpoint.clone();
            if let razinux_core::inventory::HidAssociation::Usb { parent, .. } =
                &mut item.association
            {
                parent.generation.inode += observed_generation.load(Ordering::Acquire) as u64;
            }
            Ok(vec![item])
        },
        Duration::from_secs(60),
    )
    .unwrap();
    let (observed, targets) = std::sync::mpsc::channel();
    let (signal, cancelled) = std::sync::mpsc::channel();
    let (release, gate) = std::sync::mpsc::channel();
    let gate = std::sync::Mutex::new(gate);
    let r = Running::configured(Some(monitor), |server| {
        server.with_dpi_reader(move |target, stop| {
            observed.send(target.handle).unwrap();
            let until = Instant::now() + Duration::from_secs(3);
            while !stop.load(Ordering::Acquire) && Instant::now() < until {
                thread::sleep(Duration::from_millis(2));
            }
            signal.send(stop.load(Ordering::Acquire)).unwrap();
            let _ = gate.lock().unwrap().recv_timeout(Duration::from_secs(3));
            Ok(dpi_fixture())
        })
    });
    ready(&r);
    let mut peer = r.raw();
    let old = r
        .client()
        .load_inventory()
        .unwrap()
        .usb_connections()
        .unwrap()[0]
        .handle;
    let ResponseBody::DpiReadStarted { job, .. } =
        rpc(&mut peer, 1, RequestBody::DpiReadStart { connection: old })
    else {
        panic!("Expected an active read");
    };
    assert_eq!(targets.recv_timeout(Duration::from_secs(2)).unwrap(), old);
    generation.store(1, Ordering::Release);
    r.client().refresh_inventory().unwrap();
    let until = Instant::now() + Duration::from_secs(2);
    let new = loop {
        let handle = r
            .client()
            .load_inventory()
            .unwrap()
            .usb_connections()
            .unwrap()[0]
            .handle;
        if handle != old {
            break handle;
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    };
    use razinux_core::ipc::ErrorCode;
    assert!(matches!(
        rpc(
            &mut peer,
            2,
            RequestBody::DpiReadPoll {
                connection: old,
                job
            }
        ),
        ResponseBody::Error {
            code: ErrorCode::Unavailable,
            ..
        }
    ));
    assert!(cancelled.recv_timeout(Duration::from_secs(2)).unwrap());
    assert!(matches!(
        rpc(&mut peer, 3, RequestBody::DpiReadStart { connection: new }),
        ResponseBody::Error {
            code: ErrorCode::Busy,
            ..
        }
    ));
    release.send(()).unwrap();
    let until = Instant::now() + Duration::from_secs(2);
    for id in 4.. {
        match rpc(&mut peer, id, RequestBody::DpiReadStart { connection: new }) {
            ResponseBody::DpiReadStarted { .. } => break,
            ResponseBody::Error {
                code: ErrorCode::Busy,
                ..
            } => {}
            other => panic!("Unexpected response: {other:?}"),
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(targets.recv_timeout(Duration::from_secs(2)).unwrap(), new);
    drop(peer);
    assert!(cancelled.recv_timeout(Duration::from_secs(2)).unwrap());
    release.send(()).unwrap();
}

#[test]
fn disconnecting_the_dpi_client_retires_its_provider() {
    let monitor = Monitor::start(|_| Ok(vec![wired_control()]), Duration::from_secs(60)).unwrap();
    let (done, cancelled) = std::sync::mpsc::channel();
    let r = Running::configured(Some(monitor), |server| {
        server.with_dpi_reader(move |_, cancel| {
            let until = Instant::now() + Duration::from_secs(3);
            while !cancel.load(Ordering::Acquire) && Instant::now() < until {
                thread::sleep(Duration::from_millis(2));
            }
            done.send(cancel.load(Ordering::Acquire)).unwrap();
            Err("fixture stopped".into())
        })
    });
    ready(&r);
    let mut c = r.client();
    let handle = c.load_inventory().unwrap().usb_connections().unwrap()[0].handle;
    c.start_dpi_read(handle).unwrap();
    drop(c);
    assert!(cancelled.recv_timeout(Duration::from_secs(2)).unwrap());
}

#[cfg(feature = "naga-dpi-write-lab")]
#[test]
fn dpi_apply_does_not_confirm_a_provider_reply_with_the_old_bank() {
    use razinux_core::{
        inventory::HidAssociation,
        ipc::{DpiApplyChange, DpiApplyDraft, DpiApplyOutcome},
    };
    let mut device = wired_control();
    let HidAssociation::Usb { parent, .. } = &mut device.association else {
        unreachable!("fixture USB association");
    };
    parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec();
    let monitor =
        Monitor::start(move |_| Ok(vec![device.clone()]), Duration::from_secs(60)).unwrap();
    let resident = Running::configured(Some(monitor), |server| {
        server.with_dpi_applier(|_, draft, _| DpiApplyOutcome::Verified {
            bank: draft.baseline.clone(),
        })
    });
    ready(&resident);
    let mut client = resident.client();
    let handle = client.load_inventory().unwrap().usb_connections().unwrap()[0].handle;
    let baseline = dpi_fixture().bank;
    let active = usize::from(baseline.active_stage - 1);
    let dpi = baseline.stages[active].x + 50;
    let draft = DpiApplyDraft {
        baseline,
        change: DpiApplyChange::ActiveStage { dpi },
    };
    let job = client.start_dpi_apply(handle, &draft).unwrap();
    let until = Instant::now() + Duration::from_secs(2);
    loop {
        if let Some(result) = client.poll_dpi_apply(handle, job, &draft).unwrap() {
            assert!(matches!(result, DpiApplyOutcome::Unconfirmed { .. }));
            break;
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }
}

#[cfg(feature = "naga-dpi-wired")]
#[test]
fn wired_dpi_refuses_unqualified_drafts_before_dispatch() {
    use razinux_core::{
        inventory::HidAssociation,
        ipc::{DpiApplyChange, DpiApplyDraft, DpiApplyOutcome},
    };
    let mut device = wired_control();
    let HidAssociation::Usb { parent, .. } = &mut device.association else {
        unreachable!("fixture USB association");
    };
    parent.generation.sysfs_path = b"/sys/devices/pci0000:00/0000:00:14.0/usb6/6-2".to_vec();
    let monitor =
        Monitor::start(move |_| Ok(vec![device.clone()]), Duration::from_secs(60)).unwrap();
    let (observed, edits) = std::sync::mpsc::channel();
    let resident = Running::configured(Some(monitor), |server| {
        server.with_dpi_applier(move |target, draft, _| {
            observed.send((target.handle, draft.clone())).unwrap();
            DpiApplyOutcome::BaselineChanged {}
        })
    });
    ready(&resident);
    let mut client = resident.client();
    let connection = client.load_inventory().unwrap().usb_connections().unwrap()[0].handle;
    assert_eq!(
        client.dpi_apply_scope(connection).unwrap(),
        Some(razinux_core::ipc::DpiApplyScope::NagaWiredActiveStage)
    );
    let baseline = dpi_fixture().bank;
    use std::io::ErrorKind;
    for (change, expected) in [
        (
            DpiApplyChange::ActiveStage { dpi: 1701 },
            ErrorKind::InvalidData,
        ),
        (
            DpiApplyChange::StageBank {
                active: 0,
                stages: vec![[1600, 1650]],
            },
            ErrorKind::Unsupported,
        ),
    ] {
        let draft = DpiApplyDraft {
            baseline: baseline.clone(),
            change,
        };
        let error = resident
            .client()
            .start_dpi_apply(connection, &draft)
            .unwrap_err();
        assert_eq!(error.kind(), expected);
    }
    let mut different_stage = baseline.clone();
    different_stage.active_stage = 0;
    let draft = DpiApplyDraft {
        baseline: different_stage,
        change: DpiApplyChange::ActiveStage { dpi: 1650 },
    };
    assert!(
        resident
            .client()
            .start_dpi_apply(connection, &draft)
            .is_err()
    );
    assert!(edits.try_recv().is_err());

    let draft = DpiApplyDraft {
        baseline,
        change: DpiApplyChange::ActiveStage { dpi: 1650 },
    };
    let _job = client.start_dpi_apply(connection, &draft).unwrap();
    assert_eq!(
        edits.recv_timeout(Duration::from_secs(2)).unwrap(),
        (connection, draft)
    );
}

#[cfg(feature = "naga-polling-write-lab")]
#[test]
fn polling_apply_rejects_physical_connections_and_verifies_the_requested_rate() {
    use razinux_core::{
        inventory::HidAssociation,
        ipc::{
            PollingApplyDraft, PollingApplyOutcome,
            PollingRate::{Hz125, Hz500, Hz1000},
        },
    };
    use std::io::ErrorKind;

    let physical = wired_control();
    let mut simulated = wired_control();
    simulated.path = b"/dev/hidraw11".to_vec();
    let HidAssociation::Usb { parent, .. } = &mut simulated.association else {
        unreachable!("fixture USB association");
    };
    parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec();
    let monitor = Monitor::start(
        move |_| Ok(vec![physical.clone(), simulated.clone()]),
        Duration::from_secs(60),
    )
    .unwrap();
    let (observed, targets) = std::sync::mpsc::channel();
    let running = Running::configured(Some(monitor), |server| {
        server.with_polling_applier(move |target, _, _| {
            observed.send(target.handle).unwrap();
            PollingApplyOutcome::Verified { rate: Hz500 }
        })
    });
    ready(&running);
    let mut client = running.client();
    let connections = client.load_inventory().unwrap().usb_connections().unwrap();
    let physical = connections
        .iter()
        .find(|c| c.endpoints[0].path == b"/dev/hidraw10")
        .unwrap()
        .handle;
    let simulated = connections
        .iter()
        .find(|c| c.endpoints[0].path == b"/dev/hidraw11")
        .unwrap()
        .handle;
    let draft = PollingApplyDraft {
        baseline: Hz500,
        target: Hz1000,
    };
    assert_eq!(client.polling_apply_rates(physical).unwrap(), None);
    assert_eq!(
        client.polling_apply_rates(simulated).unwrap(),
        Some([Hz125, Hz500, Hz1000])
    );
    assert_eq!(
        running
            .client()
            .start_polling_apply(physical, &draft)
            .unwrap_err()
            .kind(),
        ErrorKind::Unsupported
    );
    assert_eq!(
        running
            .client()
            .start_polling_apply(
                simulated,
                &PollingApplyDraft {
                    baseline: Hz500,
                    target: Hz500,
                }
            )
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    assert!(targets.try_recv().is_err());
    for (draft, expected) in [
        (draft, None),
        (
            PollingApplyDraft {
                baseline: Hz1000,
                target: Hz500,
            },
            Some(Hz500),
        ),
    ] {
        let job = client.start_polling_apply(simulated, &draft).unwrap();
        assert_eq!(
            targets.recv_timeout(Duration::from_secs(2)).unwrap(),
            simulated
        );
        assert_eq!(
            running
                .client()
                .poll_polling_apply(simulated, job, &draft)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData
        );
        let until = Instant::now() + Duration::from_secs(2);
        loop {
            if let Some(result) = client.poll_polling_apply(simulated, job, &draft).unwrap() {
                match expected {
                    Some(rate) => assert_eq!(result, PollingApplyOutcome::Verified { rate }),
                    None => assert!(matches!(result, PollingApplyOutcome::Unconfirmed { .. })),
                }
                break;
            }
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(5));
        }
    }
}

#[cfg(feature = "naga-power-write-lab")]
#[test]
fn power_apply_routes_only_lab_edits_and_rejects_an_unrelated_readback() {
    use razinux_core::{
        inventory::{HidAssociation, NAGA_PRO_RECEIVER_PID, UsbConnectionId},
        ipc::{PowerApplyDraft, PowerApplyOutcome, PowerSetting},
    };
    use std::io::ErrorKind;

    let physical = wired_control();
    // The guest replay enumerated this exact dummy controller and port. The
    // test resident uses a closure and never opens any of these paths.
    let mut simulated = wired_control();
    simulated.path = b"/dev/hidraw11".to_vec();
    let HidAssociation::Usb { parent, .. } = &mut simulated.association else {
        unreachable!("fixture USB association");
    };
    parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec();
    let monitor = Monitor::start(
        move |_| Ok(vec![physical.clone(), simulated.clone()]),
        Duration::from_secs(60),
    )
    .unwrap();
    let (observed, targets) = std::sync::mpsc::channel();
    let running = Running::configured(Some(monitor), |server| {
        server.with_power_applier(move |target, draft, _| {
            observed.send((target.handle, *draft)).unwrap();
            let value = match *draft {
                PowerApplyDraft::IdleTimeout { .. } => PowerSetting::IdleTimeout(120),
                PowerApplyDraft::CriticalThreshold { .. } => PowerSetting::CriticalThreshold(13),
            };
            PowerApplyOutcome::Verified { value }
        })
    });
    ready(&running);
    let mut client = running.client();
    let connections = client.load_inventory().unwrap().usb_connections().unwrap();
    let handle = |path: &[u8]| {
        connections
            .iter()
            .find(|c| c.endpoints[0].path == path)
            .unwrap()
            .handle
    };
    let physical = handle(b"/dev/hidraw10");
    let simulated = handle(b"/dev/hidraw11");
    let idle = PowerApplyDraft::IdleTimeout {
        baseline_seconds: 60,
        target_minutes: 2,
        restore: false,
    };
    let threshold = PowerApplyDraft::CriticalThreshold {
        baseline_raw: 13,
        target_percent: 10,
        restore: false,
    };
    assert!(!client.power_apply_available(physical).unwrap());
    assert!(client.power_apply_available(simulated).unwrap());
    assert_eq!(
        running
            .client()
            .start_power_apply(physical, &idle)
            .unwrap_err()
            .kind(),
        ErrorKind::Unsupported
    );
    let invalid = PowerApplyDraft::IdleTimeout {
        baseline_seconds: 60,
        target_minutes: 1,
        restore: false,
    };
    assert_eq!(
        running
            .client()
            .start_power_apply(simulated, &invalid)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    assert!(targets.try_recv().is_err());

    for draft in [idle, threshold] {
        let job = client.start_power_apply(simulated, &draft).unwrap();
        assert_eq!(
            targets.recv_timeout(Duration::from_secs(2)).unwrap(),
            (simulated, draft)
        );
        assert_eq!(
            running
                .client()
                .poll_power_apply(simulated, job, &draft)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData
        );
        let until = Instant::now() + Duration::from_secs(2);
        let outcome = loop {
            if let Some(result) = client.poll_power_apply(simulated, job, &draft).unwrap() {
                break result;
            }
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(5));
        };
        match draft {
            PowerApplyDraft::IdleTimeout { .. } => assert_eq!(
                outcome,
                PowerApplyOutcome::Verified {
                    value: PowerSetting::IdleTimeout(120)
                },
            ),
            PowerApplyDraft::CriticalThreshold { .. } => {
                assert!(matches!(outcome, PowerApplyOutcome::Unconfirmed { .. }));
            }
        }
    }

    // Receiver replay enumerated at the same dummy port in its own guest.
    let mut receiver = wired_control();
    receiver.product_id = NAGA_PRO_RECEIVER_PID;
    let HidAssociation::Usb { parent, handle } = &mut receiver.association else {
        unreachable!("fixture USB association");
    };
    parent.product_id = NAGA_PRO_RECEIVER_PID;
    parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec();
    *handle = UsbConnectionId::new_v4();
    let monitor =
        Monitor::start(move |_| Ok(vec![receiver.clone()]), Duration::from_secs(60)).unwrap();
    let running = Running::configured(Some(monitor), |server| {
        server.with_power_applier(|_, _, _| panic!("A receiver must never reach the provider"))
    });
    ready(&running);
    let mut client = running.client();
    let receiver = client.load_inventory().unwrap().usb_connections().unwrap()[0].handle;
    assert!(!client.power_apply_available(receiver).unwrap());
    assert_eq!(
        client
            .start_power_apply(receiver, &idle)
            .unwrap_err()
            .kind(),
        ErrorKind::Unsupported
    );
}

#[cfg(feature = "keyboard-onboard-key-write-lab")]
#[test]
fn keyboard_slot_jobs_bind_to_the_connection_and_owning_peer() {
    use razinux_core::{
        inventory::HidAssociation,
        ipc::keyboard_slot::{
            Action, KeyboardModel, Layer, MappingLayout, Outcome, ReadStrategy, ReportedSelection,
            Request, Selection, SlotSelection,
        },
    };

    let physical = wired_control();
    let mut simulated = wired_control();
    simulated.path = b"/dev/hidraw11".to_vec();
    let HidAssociation::Usb { parent, .. } = &mut simulated.association else {
        unreachable!("fixture USB association");
    };
    parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec();
    let monitor = Monitor::start(
        move |_| Ok(vec![physical.clone(), simulated.clone()]),
        Duration::from_secs(60),
    )
    .unwrap();
    let (observed, targets) = std::sync::mpsc::channel();
    let running = Running::configured(Some(monitor), |server| {
        server.with_keyboard_slot_lab(move |target, request, _| {
            observed.send((target.handle, request.clone())).unwrap();
            let (state, digest, assignments) = match &request.action {
                Action::ReadAnalog
                | Action::ApplyActuation { .. }
                | Action::ApplyRapidTrigger { .. }
                | Action::ReadSnapTap
                | Action::ApplySnapTap { .. } => {
                    panic!("Assignment test requested analog settings")
                }
                Action::Read => ("read", 1, "HwACAgAEAAAAHwECAgAGAAAA"),
                Action::Apply { usage: 7, .. } => ("applied", 2, "HwACAgAHAAAAHwECAgAGAAAA"),
                // The first row is another usage, so the Apply result must be unconfirmed.
                Action::Apply { .. } => ("applied", 3, "HwACAgAGAAAAHwECAgAGAAAA"),
            };
            serde_json::from_value(serde_json::json!({
                "state": state,
                "slot": { "slot": 3, "observed": vec![digest; 32], "assignments": assignments },
            }))
            .map_err(|error| error.to_string())
        })
    });
    ready(&running);
    let mut client = running.client();
    let connections = client.load_inventory().unwrap().usb_connections().unwrap();
    let handle = |path: &[u8]| {
        connections
            .iter()
            .find(|c| c.endpoints[0].path == path)
            .unwrap()
            .handle
    };
    let physical = handle(b"/dev/hidraw10");
    let simulated = handle(b"/dev/hidraw11");
    let selection = Selection {
        slot: 3.try_into().unwrap(),
        strategy: ReadStrategy::Batch,
        button_ids: vec![31],
        ignored_normal: vec![],
        ignored_hypershift: vec![],
    };
    let read = Request {
        selection: SlotSelection::Explicit(selection.clone()),
        action: Action::Read,
    };
    assert!(!client.keyboard_slot_available(physical).unwrap());
    assert!(client.keyboard_slot_available(simulated).unwrap());
    assert_eq!(
        running
            .client()
            .start_keyboard_slot(physical, &read)
            .unwrap_err()
            .kind(),
        ErrorKind::Unsupported,
    );
    assert!(targets.try_recv().is_err());
    let invalid = Request {
        selection: SlotSelection::Explicit(Selection {
            button_ids: vec![31, 31],
            ..selection.clone()
        }),
        action: Action::Read,
    };
    assert_eq!(
        running
            .client()
            .start_keyboard_slot(simulated, &invalid)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData,
    );
    assert!(targets.try_recv().is_err());

    let reported = SlotSelection::Reported(ReportedSelection {
        model: KeyboardModel::HuntsmanV3Pro,
        slot: selection.slot,
    });
    let invalid_apply = Request {
        selection: reported,
        action: Action::Apply {
            observed: [0; 32],
            edition: None,
            layout: Some(MappingLayout::default()),
            key_id: 31,
            layer: Layer::Normal,
            usage: 7,
        },
    };
    assert_eq!(
        running
            .client()
            .start_keyboard_slot(simulated, &invalid_apply)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData,
    );
    assert!(targets.try_recv().is_err());

    let mut finish = |request: &Request| {
        let job = client.start_keyboard_slot(simulated, request).unwrap();
        assert_eq!(
            targets.recv_timeout(Duration::from_secs(2)).unwrap(),
            (simulated, request.clone())
        );
        assert_eq!(
            running
                .client()
                .poll_keyboard_slot(simulated, job, request)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData,
        );
        assert_eq!(
            running
                .client()
                .poll_keyboard_slot(physical, job, request)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData,
        );
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            if let Some(result) = client.poll_keyboard_slot(simulated, job, request).unwrap() {
                break result;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(5));
        }
    };
    let Outcome::Read { slot } = finish(&read) else {
        panic!("expected slot readback")
    };
    assert_eq!(slot.rows().unwrap()[0].data[1], 4);
    let mut mapping = MappingLayout::default();
    mapping.input_ids.insert(31, "KEY_A".to_owned());
    let mut apply = Request {
        selection: SlotSelection::Explicit(selection),
        action: Action::Apply {
            observed: slot.observed,
            edition: None,
            layout: Some(mapping),
            key_id: 31,
            layer: Layer::Normal,
            usage: 7,
        },
    };
    let Outcome::Applied { slot } = finish(&apply) else {
        panic!("expected confirmed edit")
    };
    assert_eq!(slot.rows().unwrap()[0].data[1], 7);
    let Action::Apply {
        usage, observed, ..
    } = &mut apply.action
    else {
        unreachable!()
    };
    *observed = slot.observed;
    *usage = 4;
    assert!(matches!(finish(&apply), Outcome::Unconfirmed { .. }));
}

#[cfg(feature = "naga-side-button-wired-trial")]
#[test]
fn wired_side_button_trial_rejects_out_of_scope_requests_before_dispatch() {
    use razinux_core::{
        inventory::HidAssociation,
        ipc::{
            AssignmentLayer, NagaButton, SideButtonApplyDraft, SideButtonApplyOutcome,
            SideButtonApplyScope, SideButtonKey,
        },
    };
    let mut endpoint = wired_control();
    let HidAssociation::Usb { parent, .. } = &mut endpoint.association else {
        unreachable!("fixture USB association");
    };
    parent.generation.sysfs_path = b"/sys/devices/pci0000:00/0000:00:14.0/usb6/6-2".to_vec();
    let mut simulated = wired_control();
    simulated.path = b"/dev/hidraw11".to_vec();
    let HidAssociation::Usb { parent, .. } = &mut simulated.association else {
        unreachable!("fixture USB association");
    };
    parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec();
    let monitor = Monitor::start(
        move |_| Ok(vec![endpoint.clone(), simulated.clone()]),
        Duration::from_secs(60),
    )
    .unwrap();
    let (observed, targets) = std::sync::mpsc::channel();
    let running = Running::configured(Some(monitor), |server| {
        server.with_side_button_applier(move |target, draft, _| {
            observed.send((target.handle, *draft)).unwrap();
            SideButtonApplyOutcome::BaselineChanged {}
        })
    });
    ready(&running);
    let mut client = running.client();
    let inventory = client.load_inventory().unwrap();
    let connections = inventory.usb_connections().unwrap();
    let (physical, simulated): (Vec<_>, Vec<_>) = connections.into_iter().partition(|connection| {
        connection
            .parent
            .generation
            .sysfs_path
            .starts_with(b"/sys/devices/pci")
    });
    assert_eq!(physical.len(), 1);
    assert_eq!(simulated.len(), 1);
    let handle = physical[0].handle;
    assert_eq!(
        client.side_button_apply_scope(handle).unwrap(),
        SideButtonApplyScope::WiredTrial
    );
    let simulated_handle = simulated[0].handle;
    assert_eq!(
        client.side_button_apply_scope(simulated_handle).unwrap(),
        if cfg!(feature = "naga-side-button-write-lab") {
            SideButtonApplyScope::UsbLab
        } else {
            SideButtonApplyScope::ReadOnly
        }
    );
    let draft = SideButtonApplyDraft {
        button: NagaButton::Side5,
        layer: AssignmentLayer::Normal,
        baseline: SideButtonKey::Five.into(),
        target: SideButtonKey::A.into(),
    };
    #[cfg(not(feature = "naga-side-button-write-lab"))]
    assert_eq!(
        running
            .client()
            .start_side_button_apply(simulated_handle, &draft)
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::Unsupported,
    );
    for unsupported in [
        SideButtonApplyDraft {
            layer: AssignmentLayer::Hypershift,
            ..draft
        },
        SideButtonApplyDraft {
            target: razinux_core::ipc::SideButtonAssignment::RightClick,
            ..draft
        },
        SideButtonApplyDraft {
            button: NagaButton::TwelveSide5,
            ..draft
        },
    ] {
        assert_eq!(
            running
                .client()
                .start_side_button_apply(handle, &unsupported)
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::InvalidData
        );
    }
    assert!(targets.try_recv().is_err());
    let _job = client.start_side_button_apply(handle, &draft).unwrap();
    assert_eq!(
        targets.recv_timeout(Duration::from_secs(2)).unwrap(),
        (handle, draft)
    );
}

#[cfg(feature = "naga-side-button-write-lab")]
#[test]
fn side_button_apply_is_bound_to_the_dummy_connection_and_owning_peer() {
    use razinux_core::{
        inventory::HidAssociation,
        ipc::{
            AssignmentLayer, NagaButton, SideButtonApplyDraft, SideButtonApplyOutcome,
            SideButtonApplyScope, SideButtonAssignment, SideButtonKey,
        },
    };
    use std::io::ErrorKind;

    let button = NagaButton::TwelveSide12;
    let change = SideButtonApplyDraft {
        button,
        layer: AssignmentLayer::Hypershift,
        baseline: SideButtonKey::Equals.into(),
        target: SideButtonKey::Hyphen.into(),
    };
    let restore = SideButtonApplyDraft {
        button,
        layer: change.layer,
        baseline: change.target,
        target: change.baseline,
    };
    let base = SideButtonApplyDraft {
        layer: AssignmentLayer::Normal,
        target: SideButtonAssignment::HoldSecondLayer,
        ..change
    };

    let physical = wired_control();
    // The test provider sees the guest replay's USB path and never opens it.
    let mut simulated = wired_control();
    simulated.path = b"/dev/hidraw11".to_vec();
    let HidAssociation::Usb { parent, .. } = &mut simulated.association else {
        unreachable!("fixture USB association");
    };
    parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec();
    let monitor = Monitor::start(
        move |_| Ok(vec![physical.clone(), simulated.clone()]),
        Duration::from_secs(60),
    )
    .unwrap();
    let (observed, targets) = std::sync::mpsc::channel();
    let running = Running::configured(Some(monitor), |server| {
        server.with_side_button_applier(move |target, draft, _| {
            observed.send((target.handle, *draft)).unwrap();
            // Both the button and layer must match, even if the key matches.
            let reported_button = if *draft == base {
                NagaButton::TwelveSide11
            } else {
                button
            };
            let reported_layer = if *draft == restore {
                AssignmentLayer::Normal
            } else {
                draft.layer
            };
            SideButtonApplyOutcome::Verified {
                button: reported_button,
                layer: reported_layer,
                assignment: draft.target,
            }
        })
    });
    ready(&running);
    let mut client = running.client();
    let connections = client.load_inventory().unwrap().usb_connections().unwrap();
    let handle = |path: &[u8]| {
        connections
            .iter()
            .find(|c| c.endpoints[0].path == path)
            .unwrap()
            .handle
    };
    let physical = handle(b"/dev/hidraw10");
    let simulated = handle(b"/dev/hidraw11");
    assert_eq!(
        client.side_button_apply_scope(physical).unwrap(),
        SideButtonApplyScope::ReadOnly
    );
    assert_eq!(
        client.side_button_apply_scope(simulated).unwrap(),
        SideButtonApplyScope::UsbLab
    );
    assert_eq!(
        running
            .client()
            .start_side_button_apply(physical, &change)
            .unwrap_err()
            .kind(),
        ErrorKind::Unsupported,
    );
    assert!(targets.try_recv().is_err());

    for draft in [
        SideButtonApplyDraft {
            button: NagaButton::Primary,
            ..change
        },
        SideButtonApplyDraft {
            target: change.baseline,
            ..change
        },
        SideButtonApplyDraft {
            target: SideButtonAssignment::HoldSecondLayer,
            ..change
        },
    ] {
        assert_eq!(
            running
                .client()
                .start_side_button_apply(simulated, &draft)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData,
        );
        assert!(targets.try_recv().is_err());
    }

    for draft in [change, restore, base] {
        let job = client.start_side_button_apply(simulated, &draft).unwrap();
        assert_eq!(
            targets.recv_timeout(Duration::from_secs(2)).unwrap(),
            (simulated, draft)
        );
        assert_eq!(
            running
                .client()
                .poll_side_button_apply(simulated, job, &draft)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData,
        );
        let until = Instant::now() + Duration::from_secs(2);
        let outcome = loop {
            if let Some(result) = client
                .poll_side_button_apply(simulated, job, &draft)
                .unwrap()
            {
                break result;
            }
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(5));
        };
        if draft == change {
            assert_eq!(
                outcome,
                SideButtonApplyOutcome::Verified {
                    button,
                    layer: change.layer,
                    assignment: change.target
                }
            );
        } else {
            assert!(matches!(
                outcome,
                SideButtonApplyOutcome::Unconfirmed { .. }
            ));
        }
    }
}

#[test]
fn naga_connection_comparison_is_peer_owned_and_pins_both_usb_generations() {
    use razinux_core::{
        inventory::{HidAssociation, NAGA_PRO_RECEIVER_PID, NAGA_PRO_WIRED_PID},
        ipc::{ErrorCode, NagaConnectionObservation, NagaConnectionPair},
    };

    let selected_generation = Arc::new(AtomicUsize::new(0));
    let observed_generation = selected_generation.clone();
    let wired = wired_control();
    // Use the physical receiver's observed USB interface zero with synthetic
    // paths and generations. The provider does not open either path.
    let mut receiver = wired_control();
    receiver.path = b"/dev/hidraw7".to_vec();
    receiver.product_id = NAGA_PRO_RECEIVER_PID;
    let HidAssociation::Usb { parent, .. } = &mut receiver.association else {
        unreachable!("fixture USB association");
    };
    parent.product_id = NAGA_PRO_RECEIVER_PID;
    parent.generation.sysfs_path = b"/sys/devices/test/usb1/1-2".to_vec();
    let monitor = Monitor::start(
        move |_| {
            let change = observed_generation.load(Ordering::Acquire);
            let mut observed = vec![wired.clone(), receiver.clone()];
            for (index, endpoint) in observed.iter_mut().enumerate() {
                let HidAssociation::Usb { parent, .. } = &mut endpoint.association else {
                    unreachable!("fixture USB association");
                };
                parent.generation.inode += ((change >> index) & 1) as u64;
            }
            Ok(observed)
        },
        Duration::from_secs(60),
    )
    .unwrap();
    let running = Running::configured(Some(monitor), |server| {
        server.with_naga_connection_reader(|wired, receiver, _| {
            assert_eq!(wired.parent.product_id, NAGA_PRO_WIRED_PID);
            assert_eq!(receiver.parent.product_id, NAGA_PRO_RECEIVER_PID);
            Ok(NagaConnectionObservation::MatchingSerials)
        })
    });
    ready(&running);
    let load_pair = || {
        let view = running.client().load_inventory().unwrap();
        let connections = view.usb_connections().unwrap();
        let handle_for = |pid| {
            connections
                .iter()
                .find(|connection| connection.parent.product_id == pid)
                .unwrap()
                .handle
        };
        (
            NagaConnectionPair {
                wired: handle_for(NAGA_PRO_WIRED_PID),
                receiver: handle_for(NAGA_PRO_RECEIVER_PID),
            },
            view.status.revision,
        )
    };
    let (pair, _) = load_pair();
    let mut client = running.client();
    let wrong = NagaConnectionPair {
        wired: pair.receiver,
        ..pair
    };
    assert_eq!(
        running
            .client()
            .start_naga_connection_read(wrong)
            .unwrap_err()
            .kind(),
        ErrorKind::Unsupported
    );
    let job = client.start_naga_connection_read(pair).unwrap();
    assert_eq!(
        running
            .client()
            .poll_naga_connection_read(pair, job)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    let until = Instant::now() + Duration::from_secs(2);
    loop {
        if let Some(result) = client.poll_naga_connection_read(pair, job).unwrap() {
            assert_eq!(result, NagaConnectionObservation::MatchingSerials);
            break;
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }

    for replacement in [1, 3] {
        let (pair, revision) = load_pair();
        let mut peer = running.raw();
        let ResponseBody::NagaConnectionReadStarted { job, .. } =
            rpc(&mut peer, 1, RequestBody::NagaConnectionReadStart { pair })
        else {
            panic!("Expected an active comparison");
        };
        let wrong_wired = NagaConnectionPair {
            wired: pair.receiver,
            ..pair
        };
        assert!(matches!(
            rpc(
                &mut peer,
                2,
                RequestBody::NagaConnectionReadPoll {
                    pair: wrong_wired,
                    job
                }
            ),
            ResponseBody::Error {
                code: ErrorCode::InvalidRequest,
                ..
            }
        ));
        selected_generation.store(replacement, Ordering::Release);
        running.client().refresh_inventory().unwrap();
        let until = Instant::now() + Duration::from_secs(2);
        let next = loop {
            let (next, current_revision) = load_pair();
            if current_revision != revision {
                break next;
            }
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(5));
        };
        assert_eq!(next.wired != pair.wired, replacement == 1);
        assert_eq!(next.receiver != pair.receiver, replacement == 3);
        assert!(matches!(
            rpc(
                &mut peer,
                3,
                RequestBody::NagaConnectionReadPoll { pair, job }
            ),
            ResponseBody::Error {
                code: ErrorCode::Unavailable,
                ..
            }
        ));
    }
}

#[test]
fn naga_identity_is_peer_owned_and_expires_when_usb_generation_is_replaced() {
    use razinux_core::{
        inventory::{HidAssociation, NAGA_PRO_WIRED_PID},
        ipc::NagaIdentityKey,
    };

    let reconnected = Arc::new(AtomicBool::new(false));
    let observed_reconnect = reconnected.clone();
    let monitor = Monitor::start(
        move |_| {
            let mut endpoint = wired_control();
            let HidAssociation::Usb { parent, .. } = &mut endpoint.association else {
                unreachable!("fixture USB association");
            };
            parent.generation.inode += u64::from(observed_reconnect.load(Ordering::Acquire));
            Ok(vec![endpoint])
        },
        Duration::from_secs(60),
    )
    .unwrap();
    let key = NagaIdentityKey([0xa3; 32]);
    let running = Running::configured(Some(monitor), |server| {
        server.with_naga_identity_reader(move |selected, _| {
            assert_eq!(selected.parent.product_id, NAGA_PRO_WIRED_PID);
            Ok(key)
        })
    });
    ready(&running);
    let load_connection = || {
        let view = running.client().load_inventory().unwrap();
        let connections = view.usb_connections().unwrap();
        assert_eq!(connections.len(), 1);
        connections[0].handle
    };

    let connection = load_connection();
    let mut client = running.client();
    let job = client.start_naga_identity_read(connection).unwrap();
    assert_eq!(
        running
            .client()
            .poll_naga_identity_read(connection, job)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    let until = Instant::now() + Duration::from_secs(2);
    loop {
        if let Some(observed) = client.poll_naga_identity_read(connection, job).unwrap() {
            assert_eq!(observed, key);
            break;
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }

    let job = client.start_naga_identity_read(connection).unwrap();
    reconnected.store(true, Ordering::Release);
    running.client().refresh_inventory().unwrap();
    let until = Instant::now() + Duration::from_secs(2);
    while load_connection() == connection {
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        client
            .poll_naga_identity_read(connection, job)
            .unwrap_err()
            .kind(),
        ErrorKind::Unsupported
    );
}

#[cfg(feature = "viper-button-write-lab")]
#[test]
fn viper_button_apply_validates_admission_ownership_and_the_returned_layer() {
    use razinux_core::ipc::{
        ButtonAssignmentReport, ViperButtonApplyOutcome as Outcome, ViperButtonEdit as Edit,
    };

    let (observed, targets) = std::sync::mpsc::channel();
    let running = Running::configured(Some(viper_connections()), |server| {
        server.with_viper_button_applier(move |target, edit, _| {
            observed.send((target.handle, edit)).unwrap();
            let (reported_mode, selector) = match edit {
                Edit::Apply => (1, 3),
                Edit::Restore => (0, 5),
            };
            Outcome::Verified {
                report: ButtonAssignmentReport {
                    reported_mode,
                    function_id: 1,
                    data_size: 1,
                    data: [selector, 0, 0, 0, 0],
                },
            }
        })
    });
    ready(&running);
    let mut client = running.client();
    let connections = client.load_inventory().unwrap().usb_connections().unwrap();
    let handle_at = |path: &[u8]| {
        connections
            .iter()
            .find(|c| c.endpoints.iter().any(|e| e.path == path))
            .unwrap()
            .handle
    };
    let physical = handle_at(b"/dev/hidraw10");
    let simulated = handle_at(b"/dev/hidraw11");
    assert!(!client.viper_button_apply_available(physical).unwrap());
    assert!(client.viper_button_apply_available(simulated).unwrap());
    assert_eq!(
        running
            .client()
            .start_viper_button_apply(physical, Edit::Apply)
            .unwrap_err()
            .kind(),
        ErrorKind::Unsupported,
    );
    assert!(targets.try_recv().is_err());

    for edit in [Edit::Apply, Edit::Restore] {
        let job = client.start_viper_button_apply(simulated, edit).unwrap();
        assert_eq!(
            targets.recv_timeout(Duration::from_secs(2)).unwrap(),
            (simulated, edit)
        );
        assert_eq!(
            running
                .client()
                .poll_viper_button_apply(simulated, job, edit)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData,
        );
        let until = Instant::now() + Duration::from_secs(2);
        let outcome = loop {
            if let Some(outcome) = client
                .poll_viper_button_apply(simulated, job, edit)
                .unwrap()
            {
                break outcome;
            }
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(5));
        };
        match edit {
            Edit::Apply => {
                assert!(matches!(outcome, Outcome::Verified { report } if edit.verifies(&report)))
            }
            Edit::Restore => assert!(matches!(outcome, Outcome::Unconfirmed { .. })),
        }
    }
}

#[cfg(feature = "viper-dpi-write-lab")]
#[test]
fn viper_stage_apply_checks_transport_and_verifies_every_row() {
    use razinux_core::ipc::{DpiApplyChange, DpiApplyDraft, DpiApplyOutcome};
    use std::io::ErrorKind;

    let mut baseline = dpi_fixture().bank;
    baseline.active_stage = 4;
    for row in &mut baseline.stages {
        row.z = row.x;
    }
    let mut confirmed = baseline.clone();
    confirmed.stages[2].x = 1700;
    confirmed.stages[2].y = 1700;
    for row in &mut confirmed.stages {
        row.z = 0;
    }
    let mut wrong_rank = confirmed.clone();
    wrong_rank.active_stage = 2;
    let draft = DpiApplyDraft {
        baseline,
        change: DpiApplyChange::ViperStageBank {
            levels: [400, 800, 1700, 3200, 6400],
        },
    };
    let (sent, received) = std::sync::mpsc::channel();
    let asked = draft.clone();
    let corrected = confirmed.clone();
    let resident = Running::configured(Some(viper_connections()), |server| {
        let mut replies = [wrong_rank, corrected].into_iter();
        let answers = std::sync::Mutex::new(move || replies.next().unwrap());
        server.with_dpi_applier(move |target, draft, _| {
            assert!(target.is_viper_dpi_lab_connection());
            assert_eq!(draft, &asked);
            sent.send(target.handle).unwrap();
            DpiApplyOutcome::Verified {
                bank: answers.lock().unwrap()(),
            }
        })
    });
    ready(&resident);
    let mut client = resident.client();
    let connections = client.load_inventory().unwrap().usb_connections().unwrap();
    let handle_at = |path: &[u8]| {
        connections
            .iter()
            .find(|c| c.endpoints.iter().any(|e| e.path == path))
            .unwrap()
            .handle
    };
    let physical = handle_at(b"/dev/hidraw10");
    let simulated = handle_at(b"/dev/hidraw11");
    assert_eq!(client.dpi_apply_scope(physical).unwrap(), None);
    assert_eq!(
        client.dpi_apply_scope(simulated).unwrap(),
        Some(razinux_core::ipc::DpiApplyScope::ViperUsbLab)
    );
    assert_eq!(
        client.start_dpi_apply(physical, &draft).unwrap_err().kind(),
        ErrorKind::Unsupported
    );
    assert!(received.try_recv().is_err());
    let mut client = resident.client();
    for expect_verified in [false, true] {
        let job = client.start_dpi_apply(simulated, &draft).unwrap();
        assert_eq!(
            received.recv_timeout(Duration::from_secs(2)).unwrap(),
            simulated
        );
        let until = Instant::now() + Duration::from_secs(2);
        loop {
            if let Some(result) = client.poll_dpi_apply(simulated, job, &draft).unwrap() {
                if expect_verified {
                    assert_eq!(
                        result,
                        DpiApplyOutcome::Verified {
                            bank: confirmed.clone()
                        }
                    );
                } else {
                    assert!(matches!(result, DpiApplyOutcome::Unconfirmed { .. }));
                }
                break;
            }
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(5));
        }
    }
}

#[cfg(feature = "naga-wired-wheel-lighting-trial")]
#[test]
fn wheel_lighting_trial_dispatches_only_for_qualified_physical_connections() {
    use razinux_core::{
        inventory::HidAssociation,
        ipc::wheel_lighting_trial::{Outcome, Request},
    };
    use std::io::ErrorKind;

    let invalid_apply: Request = serde_json::from_value(serde_json::json!({
        "kind": "apply",
        "effect": {"static": [36, 104, 172]},
        "baseline": {"brightness": {"samples": []}, "effects": []}
    }))
    .unwrap();

    for physical in [false, true] {
        let mut device = wired_control();
        let HidAssociation::Usb { parent, .. } = &mut device.association else {
            unreachable!("fixture USB association");
        };
        parent.generation.sysfs_path = if physical {
            b"/sys/devices/pci0000:00/0000:00:14.0/usb6/6-2".to_vec()
        } else {
            b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec()
        };
        let monitor =
            Monitor::start(move |_| Ok(vec![device.clone()]), Duration::from_secs(60)).unwrap();
        let (seen, requests) = std::sync::mpsc::channel();
        let resident = Running::configured(Some(monitor), |server| {
            server.with_wheel_lighting_trial(move |_, request, _| {
                seen.send(request.clone()).unwrap();
                Outcome::BeforeWrite {
                    message: "Inert fixture".into(),
                }
            })
        });
        ready(&resident);
        let mut client = resident.client();
        let connection = client.load_inventory().unwrap().usb_connections().unwrap()[0].handle;
        assert_eq!(
            resident
                .client()
                .start_wheel_lighting_trial(connection, invalid_apply.clone())
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData
        );
        let read = Request::Read {};
        if physical {
            let job = client
                .start_wheel_lighting_trial(connection, read.clone())
                .unwrap();
            assert_eq!(requests.recv_timeout(Duration::from_secs(2)).unwrap(), read);
            let until = Instant::now() + Duration::from_secs(2);
            let outcome = loop {
                if let Some(result) = client
                    .poll_wheel_lighting_trial(connection, job, &read)
                    .unwrap()
                {
                    break result;
                }
                assert!(Instant::now() < until);
                thread::sleep(Duration::from_millis(5));
            };
            assert_eq!(
                outcome,
                Outcome::BeforeWrite {
                    message: "Inert fixture".into()
                }
            );
        } else {
            assert_eq!(
                client
                    .start_wheel_lighting_trial(connection, read)
                    .unwrap_err()
                    .kind(),
                ErrorKind::Unsupported
            );
        }
        assert!(requests.try_recv().is_err());
    }
}
