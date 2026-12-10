use razinux_core::{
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
    assert_eq!(VERSION, 9);
    let r = Running::new(None);
    let mut stream = r.raw();
    write_message(
        &mut stream,
        &Request {
            version: 8,
            request_id: 1,
            body: RequestBody::InventoryBeginRead {},
        },
    )
    .unwrap();
    let response: Response = read_message(&mut stream).unwrap().unwrap();
    assert_eq!(response.version, 9);
    assert!(matches!(
        response.body,
        ResponseBody::Error {
            code: razinux_core::ipc::ErrorCode::UnsupportedVersion,
            ..
        }
    ));
}
