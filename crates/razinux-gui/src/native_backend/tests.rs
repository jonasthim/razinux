use super::*;
use razinux_core::{ProfileId, ipc::*};
use razinux_service::{
    session::state::StateDirectory,
    wire::{read_message, write_message},
};
use std::{
    fs,
    os::unix::{
        fs::{DirBuilderExt, PermissionsExt},
        net::UnixListener,
    },
};
#[test]
fn dropping_during_a_held_status_reply_never_starts_an_inventory_read() {
    let root = std::env::temp_dir().join(format!("rz-native-close-{}", ProfileId::new_v4()));
    for p in [&root, &root.join("run"), &root.join("run/razinux")] {
        fs::DirBuilder::new().mode(0o700).create(p).unwrap();
    }
    let identity = StateDirectory::prepare(&root.join("state"))
        .unwrap()
        .identity()
        .unwrap();
    let socket = root.join("run/razinux/session.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    fs::set_permissions(socket, fs::Permissions::from_mode(0o600)).unwrap();
    let (entered, started) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    let peer = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let request = read_message::<Request>(&mut stream).unwrap().unwrap();
        assert!(matches!(request.body, RequestBody::Status));
        entered.send(()).unwrap();
        wait.recv_timeout(Duration::from_secs(3)).unwrap();
        write_message(
            &mut stream,
            &Response {
                version: VERSION,
                request_id: request.request_id,
                body: ResponseBody::Status(SessionStatus {
                    instance: ProfileId::new_v4(),
                    uptime_ms: 0,
                    active_connections: 1,
                    workspace_ready: true,
                    workspace_directory: Some(identity),
                    device_control_ready: false,
                    inventory: InventoryStatus::disabled(),
                }),
            },
        )
        .unwrap();
        read_message::<Request>(&mut stream).unwrap().is_none()
    });
    let backend = NativeBackend::connect(ServiceConfig {
        runtime: root.join("run"),
        state: root.join("state"),
        executable: root.join("unused-helper"),
        devices: false,
    })
    .unwrap();
    started.recv_timeout(Duration::from_secs(3)).unwrap();
    let cancelled = backend.cancel.clone();
    let dropping = thread::spawn(move || drop(backend));
    let until = Instant::now() + Duration::from_secs(3);
    while !cancelled.load(Ordering::Acquire) {
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(1));
    }
    release.send(()).unwrap();
    let no_more_requests = peer.join().unwrap();
    dropping.join().unwrap();
    fs::remove_dir_all(root).unwrap();
    assert!(
        no_more_requests,
        "an inventory request followed cancellation during status verification"
    );
}
