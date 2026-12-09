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
