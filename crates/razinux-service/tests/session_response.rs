use razinux_core::{ProfileId, ipc::*};
use razinux_service::{
    session::Client,
    wire::{read_message, write_message},
};
use std::{
    fs,
    os::unix::{
        fs::{DirBuilderExt, PermissionsExt},
        net::UnixListener,
    },
    thread,
    time::Duration,
};
#[test]
fn invalid_response_identity_version_or_kind_closes_the_connection_before_reuse() {
    for problem in 0..4 {
        let root = std::env::temp_dir().join(format!("rz-response-{}", ProfileId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        fs::DirBuilder::new()
            .mode(0o700)
            .create(root.join("razinux"))
            .unwrap();
        let path = root.join("razinux/session.sock");
        let listener = UnixListener::bind(&path).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
        let server = thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            s.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            let request: Request = read_message(&mut s).unwrap().unwrap();
            let reply = Response {
                version: if problem == 0 { VERSION + 1 } else { VERSION },
                request_id: request.request_id + u64::from(problem == 1),
                body: if problem == 2 {
                    ResponseBody::ShutdownAccepted
                } else {
                    ResponseBody::Pong {
                        instance: if problem == 3 {
                            ProfileId::nil()
                        } else {
                            ProfileId::new_v4()
                        },
                    }
                },
            };
            write_message(&mut s, &reply).unwrap();
            read_message::<Request>(&mut s).unwrap().is_none()
        });
        let mut client = Client::connect(&root).unwrap();
        assert!(client.ping().is_err());
        assert!(client.ping().is_err());
        drop(client);
        assert!(
            server.join().unwrap(),
            "invalid channel was reused for case {problem}"
        );
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn a_client_frame_timeout_remains_an_io_failure_and_invalidates_the_channel() {
    let root = std::env::temp_dir().join(format!("rz-client-timeout-{}", ProfileId::new_v4()));
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    fs::DirBuilder::new()
        .mode(0o700)
        .create(root.join("razinux"))
        .unwrap();
    let path = root.join("razinux/session.sock");
    let listener = UnixListener::bind(&path).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    let server = thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let _: Request = read_message(&mut s).unwrap().unwrap();
        thread::sleep(Duration::from_millis(2300));
        read_message::<Request>(&mut s).unwrap().is_none()
    });
    let mut client = Client::connect(&root).unwrap();
    let error = client.ping().unwrap_err();
    assert!(
        matches!(
            error.kind(),
            std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
        ),
        "{error:?}"
    );
    assert_eq!(
        client.ping().unwrap_err().kind(),
        std::io::ErrorKind::NotConnected
    );
    drop(client);
    assert!(server.join().unwrap());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn invalid_workspace_read_declarations_are_rejected_before_receiving_chunks() {
    for problem in 0..4 {
        let root =
            std::env::temp_dir().join(format!("rz-read-declaration-{}", ProfileId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        fs::DirBuilder::new()
            .mode(0o700)
            .create(root.join("razinux"))
            .unwrap();
        let path = root.join("razinux/session.sock");
        let listener = UnixListener::bind(&path).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
        let server = thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let request: Request = read_message(&mut s).unwrap().unwrap();
            let body = ResponseBody::WorkspaceReadStarted {
                transfer: if problem == 0 {
                    ProfileId::nil()
                } else {
                    ProfileId::new_v4()
                },
                generation: if problem == 1 { 0 } else { 1 },
                length: if problem == 2 {
                    0
                } else if problem == 3 {
                    u32::MAX
                } else {
                    1
                },
            };
            write_message(
                &mut s,
                &Response {
                    version: VERSION,
                    request_id: request.request_id,
                    body,
                },
            )
            .unwrap();
            read_message::<Request>(&mut s).unwrap().is_none()
        });
        let mut client = Client::connect(&root).unwrap();
        assert!(client.load_workspace().is_err());
        drop(client);
        assert!(server.join().unwrap());
        fs::remove_dir_all(root).unwrap();
    }
}
#[test]
fn invalid_inventory_headers_and_first_entries_close_before_any_further_request() {
    use razinux_core::inventory::{HidEndpoint, HidTransport, InventoryPhase, InventoryStatus};
    for problem in 0..4 {
        let root =
            std::env::temp_dir().join(format!("rz-inventory-response-{}", ProfileId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        fs::DirBuilder::new()
            .mode(0o700)
            .create(root.join("razinux"))
            .unwrap();
        let path = root.join("razinux/session.sock");
        let listener = UnixListener::bind(&path).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let request = read_message::<Request>(&mut stream).unwrap().unwrap();
            let transfer = if problem == 1 {
                ProfileId::nil()
            } else {
                ProfileId::new_v4()
            };
            write_message(
                &mut stream,
                &Response {
                    version: VERSION,
                    request_id: request.request_id,
                    body: ResponseBody::InventoryReadStarted {
                        transfer,
                        status: InventoryStatus {
                            phase: InventoryPhase::Ready,
                            revision: if problem == 0 { 0 } else { 1 },
                            endpoints: 1024,
                            observed_ago_ms: Some(0),
                            refreshing: false,
                            error: None,
                        },
                    },
                },
            )
            .unwrap();
            if problem >= 2 {
                let request = read_message::<Request>(&mut stream).unwrap().unwrap();
                let entry = HidEndpoint {
                    association: razinux_core::inventory::HidAssociation::Unresolved,
                    path: b"/dev/fixture".to_vec(),
                    vendor_id: if problem == 2 { 0x046d } else { 0x1532 },
                    product_id: 0xffff,
                    interface: -1,
                    transport: HidTransport::Unknown,
                    product: None,
                };
                write_message(
                    &mut stream,
                    &Response {
                        version: VERSION,
                        request_id: request.request_id,
                        body: ResponseBody::InventoryEntry {
                            transfer: if problem == 3 {
                                ProfileId::new_v4()
                            } else {
                                transfer
                            },
                            offset: 0,
                            entry,
                        },
                    },
                )
                .unwrap();
            }
            read_message::<Request>(&mut stream).unwrap().is_none()
        });
        let mut client = Client::connect(&root).unwrap();
        assert!(client.load_inventory().is_err());
        assert!(client.ping().is_err());
        drop(client);
        assert!(
            server.join().unwrap(),
            "invalid inventory channel reused for {problem}"
        );
        fs::remove_dir_all(root).unwrap();
    }
}
