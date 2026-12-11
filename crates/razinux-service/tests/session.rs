use razinux_core::{
    ProfileId,
    ipc::{Request, RequestBody, Response, ResponseBody, VERSION},
    workspace::Workspace,
};
use razinux_service::{
    session::{Client, MAX_CLIENTS, Server, Shutdown},
    wire::{read_message, write_message},
};
use std::{
    fs,
    io::{ErrorKind, Write},
    os::unix::{fs::DirBuilderExt, net::UnixStream},
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};
struct Running {
    root: PathBuf,
    stop: Shutdown,
    thread: Option<thread::JoinHandle<std::io::Result<()>>>,
}
impl Running {
    fn new() -> Self {
        Self::start(false)
    }

    fn start(workspace: bool) -> Self {
        let root =
            std::env::temp_dir().join(format!("rz-rpc-{}", razinux_core::ProfileId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let server = if workspace {
            Server::bind_state(&root, &root.join("state")).unwrap()
        } else {
            Server::bind(&root).unwrap()
        };
        let stop = server.shutdown_handle();
        let thread = Some(thread::spawn(move || server.run()));
        Self { root, stop, thread }
    }
    fn raw(&self) -> UnixStream {
        let s = UnixStream::connect(self.root.join("razinux/session.sock")).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        s.set_write_timeout(Some(Duration::from_secs(3))).unwrap();
        s
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.stop.stop();
        if let Some(t) = self.thread.take() {
            t.join().unwrap().unwrap();
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}
#[test]
fn real_peer_checked_client_reuses_a_connection_and_stops_the_owned_server() {
    let r = Running::new();
    let mut client = Client::connect(&r.root).unwrap();
    let instance = client.ping().unwrap();
    assert!(!instance.is_nil());
    let status = client.status().unwrap();
    assert_eq!(status.instance, instance);
    assert!(!status.workspace_ready);
    assert!(!status.device_control_ready);
    assert_eq!(client.ping().unwrap(), instance);
    client.shutdown().unwrap();
}
#[test]
fn a_version_mismatch_is_explicit_and_never_dispatches_shutdown() {
    let r = Running::new();
    let mut raw = r.raw();
    write_message(
        &mut raw,
        &Request {
            version: VERSION + 1,
            request_id: 27,
            body: RequestBody::Shutdown,
        },
    )
    .unwrap();
    let response: Response = read_message(&mut raw).unwrap().unwrap();
    assert_eq!(response.version, VERSION);
    assert_eq!(response.request_id, 27);
    assert!(matches!(response.body, ResponseBody::Error { .. }));
    let mut client = Client::connect(&r.root).unwrap();
    client.ping().unwrap();
}
#[test]
fn malformed_or_oversized_peers_do_not_stop_the_service() {
    let r = Running::new();
    for bytes in [
        u32::MAX.to_le_bytes().to_vec(),
        [3u32.to_le_bytes().as_slice(), b"bad"].concat(),
        vec![1, 0],
    ] {
        let mut raw = r.raw();
        raw.write_all(&bytes).unwrap();
        drop(raw);
        let mut client = Client::connect(&r.root).unwrap();
        client.ping().unwrap();
    }
}
#[test]
fn connection_capacity_is_bounded_and_released_after_disconnect() {
    let r = Running::new();
    let clients = (0..MAX_CLIENTS).map(|_| r.raw()).collect::<Vec<_>>();
    let until = Instant::now() + Duration::from_secs(1);
    while r.stop.active_connections() != MAX_CLIENTS && Instant::now() < until {
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(r.stop.active_connections(), MAX_CLIENTS);
    assert!(Client::connect(&r.root).and_then(|mut c| c.ping()).is_err());
    drop(clients);
    let until = Instant::now() + Duration::from_secs(3);
    while r.stop.active_connections() > 0 && Instant::now() < until {
        thread::sleep(Duration::from_millis(5));
    }
    let mut client = Client::connect(&r.root).unwrap();
    client.ping().unwrap();
}
#[test]
fn trickled_partial_frame_cannot_extend_the_absolute_frame_deadline() {
    let r = Running::new();
    let mut raw = r.raw();
    raw.write_all(&100u32.to_le_bytes()).unwrap();
    let start = Instant::now();
    let trickle = thread::spawn(move || {
        for _ in 0..14 {
            if raw.write_all(&[1]).is_err() {
                break;
            }
            thread::sleep(Duration::from_millis(250));
        }
        read_message::<Response>(&mut raw)
    });
    let result = trickle.join().unwrap();
    assert!(result.is_err() || result.unwrap().is_none());
    assert!(start.elapsed() < Duration::from_secs(4));
    let mut c = Client::connect(&r.root).unwrap();
    c.ping().unwrap();
}

#[test]
fn a_service_without_storage_rejects_workspace_requests_without_inventing_data() {
    let r = Running::new();
    let error = Client::connect(&r.root)
        .unwrap()
        .load_workspace()
        .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
    assert!(
        !Client::connect(&r.root)
            .unwrap()
            .status()
            .unwrap()
            .workspace_ready
    );
    assert!(!r.root.join("workspace.sqlite3").exists());
}

#[test]
fn guarded_shutdown_requires_an_idle_peer_and_preserves_the_saved_workspace() {
    let mut running = Running::start(true);
    let mut editor = Client::connect(&running.root).unwrap();
    let workspace = Workspace {
        app_switching: true,
        ..Workspace::default()
    };
    let generation = editor.save_workspace(None, &workspace).unwrap();
    let status = editor.status().unwrap();
    let identity = status.workspace_directory.unwrap();

    let mut maintenance = Client::connect(&running.root).unwrap();
    assert_eq!(
        maintenance
            .shutdown_idle(status.instance, identity.clone())
            .unwrap_err()
            .kind(),
        ErrorKind::WouldBlock
    );
    assert_eq!(editor.ping().unwrap(), status.instance);
    assert_eq!(
        editor
            .shutdown_idle(status.instance, identity.clone())
            .unwrap_err()
            .kind(),
        ErrorKind::WouldBlock
    );

    let mut maintenance = Client::connect(&running.root).unwrap();
    assert_eq!(
        maintenance
            .shutdown_idle(ProfileId::new_v4(), identity.clone())
            .unwrap_err()
            .kind(),
        ErrorKind::AlreadyExists
    );

    let mut maintenance = Client::connect(&running.root).unwrap();
    let mut wrong_workspace = identity.clone();
    wrong_workspace.inode ^= 1;
    assert_eq!(
        maintenance
            .shutdown_idle(status.instance, wrong_workspace)
            .unwrap_err()
            .kind(),
        ErrorKind::AlreadyExists
    );

    let deadline = Instant::now() + Duration::from_secs(2);
    while running.stop.active_connections() > 0 && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(running.stop.active_connections(), 0);
    let mut maintenance = Client::connect(&running.root).unwrap();
    maintenance
        .shutdown_idle(status.instance, identity)
        .unwrap();
    let first = running.thread.take().unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while !first.is_finished() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    assert!(first.is_finished());
    first.join().unwrap().unwrap();

    let server = Server::bind_state(&running.root, &running.root.join("state")).unwrap();
    running.stop = server.shutdown_handle();
    running.thread = Some(thread::spawn(move || server.run()));
    let mut reopened = Client::connect(&running.root).unwrap();
    assert_ne!(reopened.ping().unwrap(), status.instance);
    let restored = reopened.load_workspace().unwrap().unwrap();
    assert_eq!(restored.generation, generation);
    assert_eq!(restored.workspace, workspace);
}
