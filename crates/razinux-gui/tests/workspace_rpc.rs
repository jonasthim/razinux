use razinux_core::workspace::Workspace;
use razinux_gui::{
    workspace_connection::ServiceConfig,
    workspace_io::{Persistence, StoreEvent, Worker},
};
use razinux_service::session::{Client, Server, Shutdown};
use std::{
    fs,
    os::unix::fs::DirBuilderExt,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};
struct Fixture {
    root: PathBuf,
    stop: Shutdown,
    thread: Option<thread::JoinHandle<std::io::Result<()>>>,
}
impl Fixture {
    fn new() -> Self {
        let root =
            std::env::temp_dir().join(format!("rz-gui-rpc-{}", razinux_core::ProfileId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let server = Server::bind_state(&root, &root.join("state")).unwrap();
        let stop = server.shutdown_handle();
        let thread = Some(thread::spawn(move || server.run()));
        Self { root, stop, thread }
    }
    fn config(&self) -> ServiceConfig {
        ServiceConfig {
            runtime: self.root.clone(),
            state: self.root.join("state"),
            executable: "/nonexistent/not-used-when-connected".into(),
            devices: false,
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = self.stop.stop();
        if let Some(t) = self.thread.take() {
            t.join().unwrap().unwrap();
        }
        fs::remove_dir_all(&self.root).unwrap();
    }
}
fn event(w: &mut Worker) -> StoreEvent {
    let start = Instant::now();
    loop {
        if let Some(e) = w.poll() {
            return e;
        }
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "RPC worker did not answer"
        );
        thread::sleep(Duration::from_millis(1));
    }
}
fn loaded(w: &mut Worker) -> u64 {
    match event(w) {
        StoreEvent::Loaded(Ok(s)) => s.generation,
        other => panic!("{other:?}"),
    }
}
#[test]
fn background_storage_uses_ipc_and_retains_saved_data_after_the_worker_closes() {
    let f = Fixture::new();
    let mut w = Worker::open(f.config(), Workspace::default()).unwrap();
    assert!(w.commit(1, Workspace::default()).is_err());
    assert_eq!(loaded(&mut w), 1);
    assert!(w.retry_initial_load().is_err());
    let next = Workspace {
        app_switching: true,
        ..Default::default()
    };
    w.commit(1, next.clone()).unwrap();
    assert!(w.commit(1, Workspace::default()).is_err());
    let events = w.finish();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, StoreEvent::Committed(Ok(2))))
    );
    let saved = Client::connect(&f.root)
        .unwrap()
        .load_workspace()
        .unwrap()
        .unwrap();
    assert_eq!(saved.workspace, next);
    assert_eq!(saved.generation, 2);
}
#[test]
fn a_service_for_a_different_state_directory_is_rejected_without_seeding_it() {
    let f = Fixture::new();
    let mut config = f.config();
    config.state = f.root.join("other-state");
    let mut w = Worker::open(config, Workspace::default()).unwrap();
    assert!(matches!(event(&mut w), StoreEvent::Loaded(Err(_))));
    assert_eq!(
        Client::connect(&f.root).unwrap().load_workspace().unwrap(),
        None
    );
    assert!(!f.root.join("other-state/workspace.sqlite3").exists());
    w.finish();
}
#[test]
fn concurrent_workers_load_the_existing_winner_and_stale_commits_never_clobber_it() {
    let f = Fixture::new();
    let mut a = Worker::open(f.config(), Workspace::default()).unwrap();
    let mut b = Worker::open(f.config(), Workspace::default()).unwrap();
    assert_eq!(loaded(&mut a), 1);
    assert_eq!(loaded(&mut b), 1);
    let next = Workspace {
        app_switching: true,
        ..Default::default()
    };
    a.commit(1, next.clone()).unwrap();
    assert!(
        a.finish()
            .iter()
            .any(|e| matches!(e, StoreEvent::Committed(Ok(2))))
    );
    b.commit(1, Workspace::default()).unwrap();
    assert!(
        b.finish()
            .iter()
            .any(|e| matches!(e, StoreEvent::Committed(Err(_))))
    );
    assert_eq!(
        Client::connect(&f.root)
            .unwrap()
            .load_workspace()
            .unwrap()
            .unwrap()
            .workspace,
        next
    );
}

#[test]
fn helper_startup_failure_is_bounded_and_preserves_existing_data() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new();
    let runtime = f.root.join("isolated-runtime");
    fs::DirBuilder::new().mode(0o700).create(&runtime).unwrap();
    let state = f.root.join("failed-state");
    fs::DirBuilder::new().mode(0o700).create(&state).unwrap();
    let data = state.join("workspace.sqlite3");
    fs::write(&data, b"existing data").unwrap();
    fs::set_permissions(&data, fs::Permissions::from_mode(0o600)).unwrap();
    let helper = f.root.join("failing-helper");
    fs::write(
        &helper,
        format!(
            "#!/bin/sh\nprintf '%s' '{}' >&2\nexit 17\n",
            "x".repeat(12000)
        ),
    )
    .unwrap();
    fs::set_permissions(&helper, fs::Permissions::from_mode(0o700)).unwrap();
    let mut w = Worker::open(
        ServiceConfig {
            runtime,
            state,
            executable: helper,
            devices: false,
        },
        Workspace::default(),
    )
    .unwrap();
    let error = match event(&mut w) {
        StoreEvent::Loaded(Err(e)) => e,
        other => panic!("{other:?}"),
    };
    assert!(error.len() <= 4200, "{}", error.len());
    assert!(error.starts_with('x'));
    w.finish();
    assert_eq!(fs::read(data).unwrap(), b"existing data");
}
#[test]
fn a_lost_commit_ack_is_reported_without_replaying_the_write() {
    use razinux_core::ipc::*;
    use razinux_service::wire::{read_message, write_message};
    use std::{
        os::unix::net::{UnixListener, UnixStream},
        sync::{
            Arc,
            atomic::{AtomicBool, AtomicUsize, Ordering},
        },
    };
    let f = Fixture::new();
    Client::connect(&f.root)
        .unwrap()
        .save_workspace(None, &Workspace::default())
        .unwrap();
    let proxy = f.root.join("proxy");
    fs::DirBuilder::new().mode(0o700).create(&proxy).unwrap();
    fs::DirBuilder::new()
        .mode(0o700)
        .create(proxy.join("razinux"))
        .unwrap();
    let socket = proxy.join("razinux/session.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&socket, fs::Permissions::from_mode(0o600)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let commits = Arc::new(AtomicUsize::new(0));
    let done = stop.clone();
    let count = commits.clone();
    let real = f.root.join("razinux/session.sock");
    let proxy_thread = thread::spawn(move || {
        while !done.load(Ordering::Acquire) {
            let (mut front, _) = match listener.accept() {
                Ok(s) => s,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                    continue;
                }
                Err(e) => panic!("{e}"),
            };
            front
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut back = UnixStream::connect(&real).unwrap();
            back.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            while let Ok(Some(request)) = read_message::<Request>(&mut front) {
                write_message(&mut back, &request).unwrap();
                let response: Response = read_message(&mut back).unwrap().unwrap();
                if matches!(request.body, RequestBody::WorkspaceCommit { .. }) {
                    count.fetch_add(1, Ordering::AcqRel);
                    break;
                }
                if write_message(&mut front, &response).is_err() {
                    break;
                }
            }
        }
    });
    let mut config = f.config();
    config.runtime = proxy;
    let mut w = Worker::open(config, Workspace::default()).unwrap();
    assert_eq!(loaded(&mut w), 1);
    let next = Workspace {
        app_switching: true,
        ..Default::default()
    };
    w.commit(1, next.clone()).unwrap();
    let result = w.finish();
    stop.store(true, Ordering::Release);
    proxy_thread.join().unwrap();
    assert!(
        result.iter().any(
            |e| matches!(e,StoreEvent::Committed(Err(error))if error.contains("not confirmed"))
        )
    );
    assert_eq!(commits.load(Ordering::Acquire), 1);
    let saved = Client::connect(&f.root)
        .unwrap()
        .load_workspace()
        .unwrap()
        .unwrap();
    assert_eq!(saved.generation, 2);
    assert_eq!(saved.workspace, next);
}

#[test]
fn rescan_retries_an_initial_old_resident_failure_after_explicit_service_replacement() {
    use razinux_core::ipc::{ErrorCode, Request, RequestBody, Response, ResponseBody, VERSION};
    use razinux_gui::{
        app::DesktopApp, native_backend::NativeBackend, ui::screens::home::HomeAction,
    };
    use razinux_service::wire::{read_message, write_message};
    use std::os::unix::{fs::PermissionsExt, net::UnixListener};

    let root = std::env::temp_dir().join(format!(
        "rz-gui-old-resident-{}",
        razinux_core::ProfileId::new_v4()
    ));
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    fs::DirBuilder::new()
        .mode(0o700)
        .create(root.join("razinux"))
        .unwrap();
    let socket = root.join("razinux/session.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    fs::set_permissions(&socket, fs::Permissions::from_mode(0o600)).unwrap();
    listener.set_nonblocking(true).unwrap();
    // Reproduce only the incompatible response envelope. No old protocol adapter,
    // user service, package installation or hardware is involved.
    let old_peer = thread::spawn(move || {
        let until = Instant::now() + Duration::from_secs(5);
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    assert!(Instant::now() < until, "old resident was not contacted");
                    thread::sleep(Duration::from_millis(1));
                }
                Err(e) => panic!("{e}"),
            }
        };
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        stream
            .set_write_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let request: Request = read_message(&mut stream).unwrap().unwrap();
        assert_eq!(request.body, RequestBody::Status);
        write_message(
            &mut stream,
            &Response {
                version: VERSION - 1,
                request_id: request.request_id,
                body: ResponseBody::Error {
                    code: ErrorCode::UnsupportedVersion,
                    message: "Unsupported session version".into(),
                },
            },
        )
        .unwrap();
    });
    let config = ServiceConfig {
        runtime: root.clone(),
        state: root.join("state"),
        executable: root.join("must-not-launch-over-an-existing-resident"),
        devices: false,
    };
    let mut app = DesktopApp::native(Box::new(NativeBackend::unavailable(
        "Private inventory is deliberately unavailable".into(),
    )));
    app.attach_workspace_store(Box::new(
        Worker::open(config.clone(), Workspace::default()).unwrap(),
    ));
    let until = Instant::now() + Duration::from_secs(5);
    while app.workspace_error().is_none() {
        app.poll_workspace();
        assert!(
            Instant::now() < until,
            "old resident failure was not reported"
        );
        thread::sleep(Duration::from_millis(1));
    }
    assert!(
        app.workspace_error()
            .unwrap()
            .contains("Session response version or request identity does not match")
    );
    old_peer.join().unwrap();
    fs::remove_file(socket).unwrap();
    assert!(!root.join("state/workspace.sqlite3").exists());

    // Explicit owner replacement, exactly as after stopping the matching old
    // binary. Retry must read current durable intent instead of reseeding it.
    let server = Server::bind_state(&root, &root.join("state")).unwrap();
    let stop = server.shutdown_handle();
    let current_peer = thread::spawn(move || server.run());
    let expected = Workspace {
        app_switching: true,
        ..Default::default()
    };
    assert_eq!(
        Client::connect(&root)
            .unwrap()
            .save_workspace(None, &expected)
            .unwrap(),
        1
    );
    app.macro_editor
        .new_macro(&app.workspace, 0, false)
        .unwrap();
    let unsaved = app.macro_editor.draft.as_ref().unwrap().edited.clone();
    app.home_action(HomeAction::Rescan);
    assert!(
        !app.workspace_busy(),
        "Rescan must preserve an unsaved draft"
    );
    assert_eq!(app.macro_editor.draft.as_ref().unwrap().edited, unsaved);
    assert!(app.workspace_error().is_some());
    app.macro_editor.draft = None;
    app.macro_editor.selected = None;
    app.home_action(HomeAction::Rescan);
    let until = Instant::now() + Duration::from_millis(1500);
    while app.workspace != expected && Instant::now() < until {
        app.poll_workspace();
        thread::sleep(Duration::from_millis(1));
    }
    let recovered = app.workspace == expected && app.workspace_error().is_none();
    app.finish_workspace();
    drop(app);
    let durable = Client::connect(&root)
        .unwrap()
        .load_workspace()
        .unwrap()
        .unwrap();
    assert_eq!(durable.workspace, expected);
    assert_eq!(durable.generation, 1);
    stop.stop().unwrap();
    current_peer.join().unwrap().unwrap();
    fs::remove_dir_all(root).unwrap();
    assert!(
        recovered,
        "Rescan did not recover the initially failed workspace"
    );
}
