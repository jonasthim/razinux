use razinux_core::{
    ProfileId,
    inventory::{InventoryPhase, InventoryStatus},
    ipc::*,
};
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
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
#[test]
fn cancellation_after_header_closes_the_read_before_any_entry_request() {
    let root = std::env::temp_dir().join(format!("rz-inventory-cancel-{}", ProfileId::new_v4()));
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    fs::DirBuilder::new()
        .mode(0o700)
        .create(root.join("razinux"))
        .unwrap();
    let path = root.join("razinux/session.sock");
    let listener = UnixListener::bind(&path).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    let peer = thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        s.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let r = read_message::<Request>(&mut s).unwrap().unwrap();
        assert!(matches!(r.body, RequestBody::InventoryBeginRead {}));
        flag.store(true, Ordering::Release);
        write_message(
            &mut s,
            &Response {
                version: VERSION,
                request_id: r.request_id,
                body: ResponseBody::InventoryReadStarted {
                    transfer: ProfileId::new_v4(),
                    status: InventoryStatus {
                        phase: InventoryPhase::Ready,
                        revision: 1,
                        endpoints: 1,
                        observed_ago_ms: Some(0),
                        refreshing: false,
                        error: None,
                    },
                },
            },
        )
        .unwrap();
        read_message::<Request>(&mut s).unwrap().is_none()
    });
    let mut client = Client::connect(&root).unwrap();
    assert_eq!(
        client
            .load_inventory_cancellable(&cancel)
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::ConnectionAborted
    );
    assert!(client.ping().is_err());
    drop(client);
    assert!(peer.join().unwrap());
    fs::remove_dir_all(root).unwrap();
}
