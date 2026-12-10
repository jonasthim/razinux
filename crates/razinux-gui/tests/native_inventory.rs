//! Private software providers only: no HID enumeration or control IO.
use razinux_core::{backend::*, device::*, inventory::*, workspace::Workspace};
use razinux_gui::{
    app::DesktopApp, native_backend::NativeBackend, workspace_connection::ServiceConfig,
};
use razinux_service::{inventory::Monitor, session::Server};
use std::{
    fs,
    os::unix::fs::DirBuilderExt,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
struct Fixture {
    root: std::path::PathBuf,
    stop: razinux_service::session::Shutdown,
    thread: Option<thread::JoinHandle<std::io::Result<()>>>,
}
impl Fixture {
    fn new(
        provider: impl FnMut(&std::sync::atomic::AtomicBool) -> Result<Vec<HidEndpoint>, String>
        + Send
        + 'static,
    ) -> Self {
        let root = std::env::temp_dir().join(format!("rz-native-ui-{}", DeviceId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        fs::DirBuilder::new()
            .mode(0o700)
            .create(root.join("run"))
            .unwrap();
        let server = Server::bind_state(&root.join("run"), &root.join("state"))
            .unwrap()
            .with_inventory(Monitor::start(provider, Duration::from_secs(60)).unwrap());
        let stop = server.shutdown_handle();
        let thread = Some(thread::spawn(move || server.run()));
        Self { root, stop, thread }
    }
    fn config(&self) -> ServiceConfig {
        ServiceConfig {
            runtime: self.root.join("run"),
            state: self.root.join("state"),
            executable: self.root.join("never-launch"),
            devices: false,
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.stop.stop().unwrap();
        if let Some(thread) = self.thread.take() {
            thread.join().unwrap().unwrap();
        }
        fs::remove_dir_all(&self.root).unwrap();
    }
}
fn endpoint() -> HidEndpoint {
    HidEndpoint {
        association: razinux_core::inventory::HidAssociation::Unresolved,
        path: b"/dev/fixture-hidraw".to_vec(),
        vendor_id: 0x1532,
        product_id: 0xffff,
        interface: 1,
        transport: HidTransport::Unknown,
        product: Some("untrusted\nname".into()),
    }
}
fn wait(backend: &mut NativeBackend, predicate: impl Fn(&InventoryView) -> bool) {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        backend.poll();
        if predicate(backend.inventory().unwrap()) {
            return;
        }
        assert!(Instant::now() < until, "{:?}", backend.inventory());
        thread::sleep(Duration::from_millis(5));
    }
}
#[test]
fn actual_background_ipc_exposes_interfaces_without_inventing_physical_devices_or_settings() {
    let fixture = Fixture::new(|_| Ok(vec![endpoint()]));
    let mut backend = NativeBackend::connect(fixture.config()).unwrap();
    wait(&mut backend, |v| v.status.phase == InventoryPhase::Ready);
    assert_eq!(backend.inventory().unwrap().endpoints, vec![endpoint()]);
    assert!(backend.devices().is_empty());
    assert!(backend.catalogue().models.is_empty());
    assert!(!backend.catalogue().demonstration);
    assert_eq!(
        backend.read(DeviceId::new_v4()),
        Err(BackendError::NotFound)
    );
    assert!(!backend.capture_available(DeviceId::new_v4()));
    let setup = backend.setup_checks().unwrap();
    assert!(!setup.demonstration);
    assert!(
        setup
            .checks
            .iter()
            .any(|c| c.kind == SetupKind::SessionService && c.state == CheckState::Done)
    );
    assert!(
        !setup
            .checks
            .iter()
            .any(|c| c.kind == SetupKind::UsbPolicy && c.state == CheckState::Done)
    );
    let app = DesktopApp::native(Box::new(backend));
    assert_eq!(app.workspace, Workspace::default());
    assert!(app.drafts.is_empty());
}
#[test]
fn queued_refresh_failure_retains_the_observation_and_empty_success_is_distinct() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let fixture = Fixture::new(move |_| match count.fetch_add(1, Ordering::AcqRel) {
        0 => Ok(vec![endpoint()]),
        1 => Err("fixture discovery failed".into()),
        _ => Ok(vec![]),
    });
    let mut backend = NativeBackend::connect(fixture.config()).unwrap();
    wait(&mut backend, |v| v.status.phase == InventoryPhase::Ready);
    assert_eq!(backend.rescan().unwrap(), RescanOutcome::Queued);
    wait(&mut backend, |v| {
        v.status.phase == InventoryPhase::Unavailable
    });
    assert_eq!(backend.inventory().unwrap().endpoints, vec![endpoint()]);
    assert_eq!(backend.inventory().unwrap().status.revision, 1);
    assert_eq!(backend.rescan().unwrap(), RescanOutcome::Queued);
    wait(&mut backend, |v| v.status.revision == 2);
    assert_eq!(
        backend.inventory().unwrap().status.phase,
        InventoryPhase::Ready
    );
    assert!(backend.inventory().unwrap().endpoints.is_empty());
}
#[test]
fn unavailable_configuration_stays_native_and_never_seeds_demo_intent() {
    let backend = NativeBackend::unavailable("fixture missing runtime".into());
    assert_eq!(
        backend.inventory().unwrap().status.phase,
        InventoryPhase::Unavailable
    );
    assert!(backend.devices().is_empty());
    let mut app = DesktopApp::native(Box::new(backend));
    assert_eq!(app.workspace, Workspace::default());
    app.home_action(razinux_gui::ui::screens::home::HomeAction::Rescan);
    assert!(app.backend.devices().is_empty());
    assert!(DesktopApp::demo().backend.catalogue().demonstration);
}

#[test]
fn service_loss_retains_previous_observation_without_replaying_refresh() {
    let mut fixture = Fixture::new(|_| Ok(vec![endpoint()]));
    let mut backend = NativeBackend::connect(fixture.config()).unwrap();
    wait(&mut backend, |v| v.status.phase == InventoryPhase::Ready);
    fixture.stop.stop().unwrap();
    fixture.thread.take().unwrap().join().unwrap().unwrap();
    wait(&mut backend, |v| {
        v.status.phase == InventoryPhase::Unavailable
    });
    let view = backend.inventory().unwrap();
    assert_eq!(view.endpoints, vec![endpoint()]);
    assert_eq!(view.status.revision, 1);
    assert!(view.status.observed_ago_ms.is_some());
    assert!(view.status.error.is_some());
    assert!(
        backend
            .setup_checks()
            .unwrap()
            .checks
            .iter()
            .any(|c| c.kind == SetupKind::SessionService && c.state == CheckState::Needed)
    );
}
#[test]
fn a_replacement_service_without_a_successful_scan_keeps_the_desktop_cache() {
    let mut fixture = Fixture::new(|_| Ok(vec![endpoint()]));
    let mut backend = NativeBackend::connect(fixture.config()).unwrap();
    wait(&mut backend, |v| v.status.phase == InventoryPhase::Ready);
    fixture.stop.stop().unwrap();
    fixture.thread.take().unwrap().join().unwrap().unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let server = Server::bind_state(&fixture.root.join("run"), &fixture.root.join("state"))
        .unwrap()
        .with_inventory(
            Monitor::start(
                move |_| {
                    if count.fetch_add(1, Ordering::AcqRel) == 0 {
                        Err("new source first capture failed".into())
                    } else {
                        Ok(vec![])
                    }
                },
                Duration::from_secs(60),
            )
            .unwrap(),
        );
    fixture.stop = server.shutdown_handle();
    fixture.thread = Some(thread::spawn(move || server.run()));
    wait(&mut backend, |v| {
        v.status.phase == InventoryPhase::Unavailable
            && v.status
                .error
                .as_ref()
                .is_some_and(|s| s.contains("new source"))
    });
    assert_eq!(backend.inventory().unwrap().endpoints, vec![endpoint()]);
    assert!(
        backend
            .inventory()
            .unwrap()
            .status
            .observed_ago_ms
            .is_some()
    );
    assert_eq!(backend.rescan().unwrap(), RescanOutcome::Queued);
    wait(&mut backend, |v| {
        v.status.phase == InventoryPhase::Ready && v.endpoints.is_empty()
    });
}
#[test]
fn inventory_capacity_failure_does_not_clear_verified_service_connectivity() {
    use razinux_core::ipc::*;
    use razinux_service::wire::{read_message, write_message};
    use std::os::unix::net::UnixStream;
    let fixture = Fixture::new(|_| Ok(vec![endpoint()]));
    let mut backend = NativeBackend::connect(fixture.config()).unwrap();
    wait(&mut backend, |v| v.status.phase == InventoryPhase::Ready);
    let mut peers = vec![];
    for _ in 0..2 {
        let mut peer = UnixStream::connect(fixture.root.join("run/razinux/session.sock")).unwrap();
        peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        write_message(
            &mut peer,
            &Request {
                version: VERSION,
                request_id: 1,
                body: RequestBody::InventoryBeginRead {},
            },
        )
        .unwrap();
        assert!(matches!(
            read_message::<Response>(&mut peer).unwrap().unwrap().body,
            ResponseBody::InventoryReadStarted { .. }
        ));
        peers.push(peer);
    }
    backend.rescan().unwrap();
    wait(&mut backend, |v| {
        v.status.phase == InventoryPhase::Unavailable
    });
    assert!(
        backend
            .setup_checks()
            .unwrap()
            .checks
            .iter()
            .any(|c| c.kind == SetupKind::SessionService && c.state == CheckState::Done)
    );
    assert_eq!(backend.inventory().unwrap().endpoints, vec![endpoint()]);
    drop(peers);
}
#[test]
fn a_waiting_inventory_client_does_not_launch_a_competing_helper_and_stops_promptly() {
    use std::os::unix::fs::PermissionsExt;
    let root = std::env::temp_dir().join(format!("rz-native-no-launch-{}", DeviceId::new_v4()));
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    fs::DirBuilder::new()
        .mode(0o700)
        .create(root.join("run"))
        .unwrap();
    let marker = root.join("launched");
    let helper = root.join("probe-helper");
    fs::write(
        &helper,
        format!(
            "#!/bin/sh\nprintf '%s' probe > '{}'\nexit 17\n",
            marker.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&helper, fs::Permissions::from_mode(0o700)).unwrap();
    let mut backend = NativeBackend::connect(ServiceConfig {
        runtime: root.join("run"),
        state: root.join("state"),
        executable: helper,
        devices: false,
    })
    .unwrap();
    wait(&mut backend, |v| {
        v.status.phase == InventoryPhase::Unavailable
    });
    let started = Instant::now();
    drop(backend);
    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(
        !marker.exists(),
        "inventory client launched a second service owner"
    );
    fs::remove_dir_all(root).unwrap();
}
