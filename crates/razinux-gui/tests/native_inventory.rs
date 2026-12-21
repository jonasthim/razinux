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
        Self::with_server(provider, |server| server)
    }

    fn with_server(
        provider: impl FnMut(&std::sync::atomic::AtomicBool) -> Result<Vec<HidEndpoint>, String>
        + Send
        + 'static,
        configure: impl FnOnce(Server) -> Server,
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
        let server = configure(server);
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
    let catalogue = backend.catalogue();
    assert!(!catalogue.demonstration);
    assert_eq!(&catalogue, razinux_core::catalogue::Catalogue::native());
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
    let startup = Instant::now();
    loop {
        backend.poll();
        let phase = backend.inventory().unwrap().status.phase;
        if phase == InventoryPhase::Unavailable {
            assert!(startup.elapsed() >= Duration::from_secs(4));
            break;
        }
        assert_eq!(phase, InventoryPhase::Pending);
        assert!(startup.elapsed() < Duration::from_secs(7));
        thread::sleep(Duration::from_millis(5));
    }
    let started = Instant::now();
    drop(backend);
    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(
        !marker.exists(),
        "inventory client launched a second service owner"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn device_page_displays_observed_firmware_battery_and_onboard_profiles() {
    check_device_profile_read(NAGA_PRO_WIRED_PID, Some(5), "1 of 5 used");
}

#[test]
fn receiver_device_page_displays_reported_onboard_profiles_without_capacity() {
    check_device_profile_read(NAGA_PRO_RECEIVER_PID, None, "1 used");
}

fn check_device_profile_read(product_id: u16, capacity: Option<u8>, usage: &str) {
    use eframe::egui;
    use razinux_core::ipc::{
        NagaBatteryObservation, NagaOnboardObservation, ProfileListObservation,
    };
    use razinux_gui::ui::{state::Route, theme};

    let entry = naga_control(product_id, 2);
    let fixture = Fixture::with_server(
        move |_| Ok(vec![entry.clone()]),
        move |server| {
            server
                .with_naga_battery_reader(|_, _| {
                    Ok(NagaBatteryObservation {
                        firmware: [2, 1],
                        level_raw: 255,
                        charging_raw: 0,
                    })
                })
                .with_naga_onboard_reader(move |_, _| {
                    Ok(NagaOnboardObservation {
                        firmware: [2, 1],
                        extended_firmware: (product_id == NAGA_PRO_WIRED_PID)
                            .then_some([2, 1, 0, 0]),
                        active_id: 1,
                        count: 1,
                        capacity,
                        profiles: ProfileListObservation {
                            reported_total: 5,
                            returned: vec![1],
                        },
                    })
                })
        },
    );
    let config = fixture.config();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |v| v.status.phase == InventoryPhase::Ready);
    let handle = backend.inventory().unwrap().usb_connections().unwrap()[0].handle;
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config);
    app.navigate(Route::NativeDevice(handle));
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    let render = |app: &mut DesktopApp| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
        output
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let wait = |app: &mut DesktopApp, predicate: &dyn Fn(&[String]) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let labels = render(app);
            if predicate(&labels) {
                return labels;
            }
            assert!(Instant::now() < deadline, "{labels:?}");
            thread::sleep(Duration::from_millis(5));
        }
    };
    let labels = wait(&mut app, &|labels| {
        labels.iter().any(|label| label.contains("100 %"))
    });
    assert!(labels.iter().any(|label| label == "2.1"), "{labels:?}");
    assert!(
        !labels.iter().any(|label| label == "Active profile ID"),
        "{labels:?}"
    );

    let labels = wait(&mut app, &|labels| {
        labels.iter().any(|label| label == "Reported profile IDs")
    });
    assert!(labels.iter().any(|label| label == usage), "{labels:?}");
    let firmware = if product_id == NAGA_PRO_WIRED_PID {
        "2.1.0.0"
    } else {
        "2.1"
    };
    assert!(
        labels
            .windows(2)
            .any(|fields| fields == ["Firmware", firmware]),
        "{labels:?}"
    );
    assert!(
        labels
            .windows(2)
            .any(|fields| fields == ["Active profile ID", "1"]),
        "{labels:?}"
    );
    assert!(
        labels
            .windows(2)
            .any(|fields| fields == ["Reported profile IDs", "1"]),
        "{labels:?}"
    );

    app.navigate(Route::NativePerformance(handle));
    app.navigate(Route::NativeDevice(handle));
    let labels = render(&mut app);
    assert!(
        labels.iter().any(|label| label == "Active profile ID"),
        "{labels:?}"
    );
}

fn naga_control(product_id: u16, port: u8) -> HidEndpoint {
    HidEndpoint {
        association: HidAssociation::Usb {
            handle: UsbConnectionId::new_v4(),
            parent: UsbParent {
                generation: UsbGeneration {
                    sysfs_path: format!("/sys/devices/testing/{port}").into_bytes(),
                    device: 1,
                    inode: u64::from(port),
                    changed: 1,
                    changed_ns: 0,
                },
                vendor_id: 0x1532,
                product_id,
                product: Some("Razer Naga Pro".into()),
            },
        },
        path: format!("/dev/fixture-{port}").into_bytes(),
        vendor_id: 0x1532,
        product_id,
        interface: 0,
        transport: HidTransport::Usb,
        product: None,
    }
}

struct GearTestUi(eframe::egui::Context);

impl GearTestUi {
    fn new() -> Self {
        let context = eframe::egui::Context::default();
        DesktopApp::configure(&context);
        context.enable_accesskit();
        Self(context)
    }

    fn frame(
        &self,
        app: &mut DesktopApp,
        events: Vec<eframe::egui::Event>,
    ) -> Vec<(
        eframe::egui::accesskit::NodeId,
        eframe::egui::accesskit::Node,
    )> {
        use eframe::egui::{self, Pos2};
        use razinux_gui::ui::theme;
        let mut output = self.0.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                events,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
        output.platform_output.accesskit_update.unwrap().nodes
    }

    fn click(&self, app: &mut DesktopApp, label: &str) {
        use eframe::egui::{
            Event,
            accesskit::{Action, ActionRequest, TreeId},
        };
        let deadline = Instant::now() + Duration::from_secs(5);
        let target_node = loop {
            let nodes = self.frame(app, vec![]);
            if let Some((id, _)) = nodes
                .iter()
                .find(|(_, node)| node.label() == Some(label) && !node.is_disabled())
            {
                break *id;
            }
            assert!(Instant::now() < deadline, "Missing enabled control {label}");
            thread::sleep(Duration::from_millis(5));
        };
        self.frame(
            app,
            vec![Event::AccessKitActionRequest(ActionRequest {
                action: Action::Click,
                data: None,
                target_node,
                target_tree: TreeId::ROOT,
            })],
        );
    }

    fn has_label(&self, app: &mut DesktopApp, label: &str) -> bool {
        self.frame(app, vec![])
            .iter()
            .any(|(_, node)| node.label() == Some(label) || node.value() == Some(label))
    }
}

#[test]
fn gear_edits_the_active_mouse_profile_without_leaving_buttons_or_lighting() {
    use eframe::egui;
    use razinux_core::workspace::{
        MouseBindingInput, MouseButtonAction, MouseButtonLayer, ProfileBundle,
    };
    use razinux_gui::ui::state::Route;

    let fixture = Fixture::new(|_| Ok(vec![naga_control(NAGA_PRO_WIRED_PID, 1)]));
    let mut backend = NativeBackend::connect(fixture.config()).unwrap();
    wait(&mut backend, |view| {
        view.status.phase == InventoryPhase::Ready
    });
    let handle = backend.inventory().unwrap().usb_connections().unwrap()[0].handle;
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(fixture.config());
    let mut naga = ProfileBundle::naga_default_profile("Game".into()).profile;
    let device = *naga.imported_mice.keys().next().unwrap();
    naga.imported_mice.get_mut(&device).unwrap().quick_effect = None;
    let viper = ProfileBundle::viper_mini_default_profile("Other mouse".into()).profile;
    app.workspace.profiles = vec![naga, viper];
    app.workspace.fallback_profile = Some(app.workspace.profiles[0].id);
    let ui = GearTestUi::new();

    let buttons = Route::NativeButtons(handle);
    app.navigate(buttons);
    app.workspace.active_profile = Some(app.workspace.profiles[1].id);
    assert!(!ui.has_label(&mut app, "Edit saved settings"));
    app.workspace.active_profile = Some(app.workspace.profiles[0].id);
    let mut expected = app.workspace.clone();
    ui.click(&mut app, "Edit saved settings");
    assert_eq!(app.route, buttons);
    assert!(ui.frame(&mut app, vec![]).iter().any(|(_, node)| {
        node.role() == egui::Role::ComboBox
            && node
                .label()
                .is_some_and(|label| label.starts_with("Assignment for "))
            && !node.is_disabled()
    }));
    ui.click(&mut app, "Assignment for Secondary click");
    ui.click(&mut app, "Middle click");
    assert_eq!(app.workspace, expected);
    ui.click(&mut app, "Save to profile");
    assert!(
        app.notices
            .items
            .iter()
            .any(|notice| notice.title == "Assignments saved to profile"),
        "Save result: {:?}",
        app.notices
            .items
            .iter()
            .map(|notice| (&notice.title, &notice.message))
            .collect::<Vec<_>>(),
    );
    let assignment = expected.profiles[0]
        .mouse_buttons
        .get_mut(&device)
        .unwrap()
        .iter_mut()
        .find(|row| {
            row.input == MouseBindingInput::SecondaryClick && row.layer == MouseButtonLayer::Base
        })
        .unwrap();
    assignment.action = MouseButtonAction::MiddleClick;
    assert_eq!(app.workspace, expected);
    assert_eq!(app.route, buttons);
    ui.click(&mut app, "Device assignments");
    assert!(ui.has_label(&mut app, "Refresh assignments"));

    let lighting = Route::NativeLighting(handle);
    app.navigate(lighting);
    ui.click(&mut app, "Edit saved settings");
    ui.click(&mut app, "Enable brightness");
    assert_eq!(app.workspace, expected);
    assert!(ui.has_label(&mut app, "Save to profile"));
    ui.click(&mut app, "Discard");
    assert!(!ui.has_label(&mut app, "Save to profile"));
    ui.click(&mut app, "Enable brightness");
    ui.click(&mut app, "Save to profile");
    assert_eq!(app.route, lighting);
    let brightness = expected.profiles[0]
        .imported_mice
        .get_mut(&device)
        .unwrap()
        .brightness
        .as_mut()
        .unwrap();
    brightness.enabled = !brightness.enabled;
    assert_eq!(app.workspace, expected);

    app.workspace.active_profile = Some(app.workspace.profiles[1].id);
    assert!(ui.has_label(&mut app, "Refresh brightness"));
    assert!(!ui.has_label(&mut app, "Save to profile"));
}

#[cfg(feature = "naga-lighting-write-lab")]
#[test]
fn gear_previews_saved_lighting_and_confirms_restoration_after_discard() {
    use razinux_core::{
        ipc::{
            LightingPreviewBreathing, LightingPreviewEffect, LightingPreviewOutcome,
            LightingPreviewTidal, NagaLightingObservation, PreviewStep,
        },
        workspace::{ProfileBundle, SavedTidalDirection},
    };
    use razinux_gui::ui::state::Route;
    use std::sync::atomic::AtomicBool;

    let physical = naga_control(NAGA_PRO_WIRED_PID, 1);
    let mut simulated = naga_control(NAGA_PRO_WIRED_PID, 2);
    let HidAssociation::Usb { parent, .. } = &mut simulated.association else {
        unreachable!()
    };
    parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec();
    let release = Arc::new(AtomicUsize::new(0));
    let released = release.clone();
    let qualify = Arc::new(AtomicBool::new(false));
    let qualified = qualify.clone();
    let stop_seen = Arc::new(AtomicBool::new(false));
    let observed_stop = stop_seen.clone();
    let (observed, previews) = std::sync::mpsc::channel();
    let fixture = Fixture::with_server(
        move |_| Ok(vec![physical.clone(), simulated.clone()]),
        |server| {
            let requests = AtomicUsize::new(0);
            server
                .with_naga_lighting_reader(move |_, _| {
                    let end = Instant::now() + Duration::from_secs(8);
                    while !qualified.load(Ordering::Acquire) {
                        assert!(Instant::now() < end, "Preview fixture did not qualify");
                        thread::sleep(Duration::from_millis(5));
                    }
                    Ok(NagaLightingObservation { samples: vec![] })
                })
                .with_lighting_previewer(move |target, effect, stop| {
                    assert!(target.is_naga_lighting_lab_connection());
                    let request = requests.fetch_add(1, Ordering::AcqRel) + 1;
                    observed.send(effect).unwrap();
                    let end = Instant::now() + Duration::from_secs(8);
                    while released.load(Ordering::Acquire) < request {
                        if stop.load(Ordering::Acquire) {
                            observed_stop.store(true, Ordering::Release);
                        }
                        assert!(Instant::now() < end, "Preview fixture did not release");
                        thread::sleep(Duration::from_millis(5));
                    }
                    LightingPreviewOutcome::Attempted {
                        stream: if stop.load(Ordering::Acquire) {
                            PreviewStep::Stopped {}
                        } else {
                            PreviewStep::Completed {}
                        },
                        reset: PreviewStep::Completed {},
                        restored: PreviewStep::Completed {},
                    }
                })
        },
    );
    let mut backend = NativeBackend::connect(fixture.config()).unwrap();
    wait(&mut backend, |view| {
        view.status.phase == InventoryPhase::Ready
    });
    let groups = backend.inventory().unwrap().usb_connections().unwrap();
    let simulated = groups
        .iter()
        .find(|c| c.is_naga_lighting_lab_connection())
        .unwrap()
        .handle;
    let physical = groups
        .iter()
        .find(|c| c.handle != simulated)
        .unwrap()
        .handle;
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(fixture.config());
    let profile = ProfileBundle::naga_default_profile("Game".into()).profile;
    app.workspace.active_profile = Some(profile.id);
    app.workspace.fallback_profile = Some(profile.id);
    app.workspace.profiles.push(profile);
    let before = app.workspace.clone();
    let ui = GearTestUi::new();

    let wait_for_label = |app: &mut DesktopApp, label| {
        let end = Instant::now() + Duration::from_secs(5);
        while !ui.has_label(app, label) {
            assert!(Instant::now() < end, "Missing label {label}");
            thread::sleep(Duration::from_millis(5));
        }
    };
    let next_preview = |app: &mut DesktopApp| {
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            ui.frame(app, vec![]);
            if let Ok(effect) = previews.try_recv() {
                return effect;
            }
            assert!(Instant::now() < end, "No preview reached the resident");
            thread::sleep(Duration::from_millis(5));
        }
    };

    app.navigate(Route::NativeLighting(simulated));
    ui.click(&mut app, "Edit saved settings");
    wait_for_label(&mut app, "Checking device preview…");
    assert!(previews.try_recv().is_err());
    ui.click(&mut app, "Breathing");
    assert!(previews.try_recv().is_err());
    qualify.store(true, Ordering::Release);
    assert_eq!(
        next_preview(&mut app),
        LightingPreviewEffect::Breathing {
            colours: LightingPreviewBreathing::Single {
                colour: [0, 255, 0]
            },
        },
    );
    ui.click(&mut app, "Spectrum");
    ui.click(&mut app, "Tidal");
    ui.click(&mut app, "Random colours");
    release.store(1, Ordering::Release);
    assert_eq!(
        next_preview(&mut app),
        LightingPreviewEffect::Tidal {
            colours: LightingPreviewTidal::Random {},
            direction: SavedTidalDirection::Out,
        },
    );
    ui.click(&mut app, "Static");
    ui.click(&mut app, "Discard");
    wait_for_label(&mut app, "Stopping lighting preview…");
    let until = Instant::now() + Duration::from_secs(5);
    while !stop_seen.load(Ordering::Acquire) {
        assert!(
            Instant::now() < until,
            "Discard did not signal the preview worker"
        );
        ui.frame(&mut app, vec![]);
        thread::sleep(Duration::from_millis(5));
    }
    release.store(2, Ordering::Release);
    wait_for_label(&mut app, "Preview stopped · Original settings restored");
    assert!(previews.try_recv().is_err());
    assert_eq!(app.route, Route::NativeLighting(simulated));
    assert_eq!(app.workspace, before);

    app.navigate(Route::NativeLighting(physical));
    ui.click(&mut app, "Edit saved settings");
    ui.click(&mut app, "Breathing");
    assert!(ui.has_label(&mut app, "SAVED SETTINGS · PREVIEW UNAVAILABLE"));
    assert!(previews.try_recv().is_err());
    assert_eq!(app.workspace, before);
}

#[test]
fn gear_collapses_the_idle_receiver_and_opens_it_as_a_mouse_when_linked() {
    use eframe::egui;
    use razinux_core::ipc::{
        AssignmentLayer, ButtonAssignmentReport, ButtonAssignmentSample, EffectReport,
        LightingRegion, NagaButtonObservation, NagaEffectsObservation, NagaLightingObservation,
        NagaReceiverObservation, NagaReceiverRead, RegionEffects,
    };
    use razinux_gui::ui::{screens::home::HomeAction, state::Route, theme};

    // Both observed Naga USB identities expose interface 0. Only their control
    // interfaces are needed in this software fixture. No HID calls are made.
    let connections = vec![
        naga_control(NAGA_PRO_RECEIVER_PID, 1),
        naga_control(NAGA_PRO_WIRED_PID, 2),
    ];
    let link = Arc::new(std::sync::atomic::AtomicU8::new(2));
    let sampled = link.clone();
    let effects_link = link.clone();
    let receiver_link = link.clone();
    let firmware_reads = Arc::new(AtomicUsize::new(0));
    let firmware_count = firmware_reads.clone();
    let brightness_reads = Arc::new(AtomicUsize::new(0));
    let read_count = brightness_reads.clone();
    let effect_reads = Arc::new(AtomicUsize::new(0));
    let effect_count = effect_reads.clone();
    let fixture = Fixture::with_server(
        move |_| Ok(connections.clone()),
        |server| {
            server
                .with_naga_receiver_link_reader(move |target, read, _| {
                    assert_eq!(target.parent.product_id, NAGA_PRO_RECEIVER_PID);
                    let link = sampled.load(Ordering::Acquire);
                    let firmware = (read == NagaReceiverRead::Firmware).then(|| {
                        assert_eq!(link, 0);
                        firmware_count.fetch_add(1, Ordering::Release);
                        [2, 1, 0, 0]
                    });
                    Ok(NagaReceiverObservation { link, firmware })
                })
                .with_naga_lighting_reader(move |target, _| {
                    if target.parent.product_id == NAGA_PRO_RECEIVER_PID {
                        assert_eq!(receiver_link.load(Ordering::Acquire), 1);
                        read_count.fetch_add(1, Ordering::Release);
                    }
                    Ok(NagaLightingObservation { samples: vec![] })
                })
                .with_naga_effects_reader(move |target, _| {
                    assert!(matches!(
                        target.parent.product_id,
                        NAGA_PRO_WIRED_PID | NAGA_PRO_RECEIVER_PID
                    ));
                    if target.parent.product_id == NAGA_PRO_RECEIVER_PID {
                        assert_eq!(effects_link.load(Ordering::Acquire), 1);
                        effect_count.fetch_add(1, Ordering::Release);
                    }
                    let returned = EffectReport {
                        returned_profile: 0,
                        effect_id: 3,
                        flags: 0,
                        rate: 0,
                        colour_count: 0,
                        trailing_bytes: vec![0; 6],
                    };
                    Ok(NagaEffectsObservation {
                        samples: vec![RegionEffects {
                            region: LightingRegion {
                                id: 5_u8.try_into().unwrap(),
                                update_rate: 25,
                                data_type: 3,
                                array_x: 11,
                                array_y: 11,
                            },
                            available_ids: vec![0, 1, 2, 3, 5, 8],
                            selector_zero: returned.clone(),
                            selector_one: returned,
                        }],
                    })
                })
                .with_naga_button_reader(|target, _| {
                    let buttons =
                        NagaButtonObservation::buttons_for_context(target.parent.product_id, 3)
                            .unwrap();
                    let samples = AssignmentLayer::READBACK_ORDER
                        .into_iter()
                        .flat_map(|requested_layer| {
                            buttons
                                .iter()
                                .copied()
                                .map(move |button| ButtonAssignmentSample {
                                    button,
                                    requested_layer,
                                    report: ButtonAssignmentReport {
                                        reported_mode: 1,
                                        function_id: 1,
                                        data_size: 1,
                                        data: [1, 0, 0, 0, 0],
                                    },
                                })
                        })
                        .collect();
                    Ok(NagaButtonObservation {
                        bank_verified: Vec::new(),
                        wheel_banks: None,
                        profile_button_rows: None,
                        sideplate_status: 3,
                        samples,
                    })
                })
        },
    );
    let config = fixture.config();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |v| v.status.phase == InventoryPhase::Ready);
    let connections = backend.inventory().unwrap().usb_connections().unwrap();
    let handle = |pid| {
        connections
            .iter()
            .find(|connection| connection.parent.product_id == pid)
            .unwrap()
            .handle
    };
    let receiver = handle(NAGA_PRO_RECEIVER_PID);
    let wired = handle(NAGA_PRO_WIRED_PID);
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config);
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    let render = |app: &mut DesktopApp, events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                events,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
        output
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let wait_for_label = |app: &mut DesktopApp, expected| {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let labels = render(app, vec![]);
            if labels.iter().any(|label| label == expected) {
                break labels;
            }
            assert!(Instant::now() < deadline, "{expected}: {labels:?}");
            thread::sleep(Duration::from_millis(5));
        }
    };
    let labels = wait_for_label(&mut app, "USB receivers");
    assert!(
        !labels
            .iter()
            .any(|label| label == "Razer Naga Pro wireless dongle")
    );
    assert_eq!(
        labels.iter().filter(|label| *label == "Configure").count(),
        1
    );
    let point = ctx
        .read_response(egui::Id::unique("native-usb-receivers"))
        .unwrap()
        .rect
        .center();
    for pressed in [true, false] {
        render(
            &mut app,
            vec![
                egui::Event::PointerMoved(point),
                egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
    let labels = wait_for_label(&mut app, "Mouse link unknown");
    assert!(!labels.iter().any(|label| label == "Read firmware"));
    assert!(
        labels
            .iter()
            .any(|label| label == "Razer Naga Pro wireless dongle")
    );
    assert_eq!(
        labels.iter().filter(|label| *label == "Configure").count(),
        1
    );

    link.store(0, Ordering::Release);
    app.home_action(HomeAction::Rescan);
    let labels = wait_for_label(&mut app, "No active mouse link");
    assert!(labels.iter().any(|label| label == "Recognised only"));
    assert!(labels.iter().any(|label| label == "Partly mapped"));
    assert!(!labels.iter().any(|label| label == "Read firmware"));
    let firmware = wait_for_label(&mut app, "2.1.0.0");
    assert!(firmware.iter().any(|label| label == "Dongle firmware"));
    assert_eq!(firmware_reads.load(Ordering::Acquire), 1);
    assert_eq!(
        labels.iter().filter(|label| *label == "Configure").count(),
        1
    );
    assert_eq!(
        labels
            .iter()
            .filter(|label| *label == "Refresh performance")
            .count(),
        0
    );

    assert_eq!(brightness_reads.load(Ordering::Acquire), 0);
    assert_eq!(effect_reads.load(Ordering::Acquire), 0);
    link.store(1, Ordering::Release);
    app.home_action(HomeAction::Rescan);
    let labels = wait_for_label(&mut app, "Mouse linked");
    assert_eq!(
        labels
            .iter()
            .filter(|label| *label == "Partly mapped")
            .count(),
        2
    );
    assert!(!labels.iter().any(|label| label == "2.1.0.0"));
    assert!(!labels.iter().any(|label| label == "USB receivers"));
    assert_eq!(
        labels.iter().filter(|label| *label == "Configure").count(),
        2
    );

    app.home_action(HomeAction::OpenPerformance(receiver));
    let labels = wait_for_label(&mut app, "Lighting");
    assert!(labels.iter().any(|label| label == "Buttons"));
    app.navigate(Route::NativeLighting(receiver));
    wait_for_label(&mut app, "No lighting zones reported");
    assert_eq!(brightness_reads.load(Ordering::Acquire), 1);
    wait_for_label(&mut app, "Spectrum · Profile 0");
    assert_eq!(effect_reads.load(Ordering::Acquire), 1);
    app.navigate(Route::NativeButtons(receiver));
    wait_for_label(&mut app, "Side button 1");

    app.navigate(Route::NativeLighting(wired));
    let labels = wait_for_label(&mut app, "Spectrum · Profile 0");
    assert!(labels.iter().any(|label| label == "Selector 0"));
    assert!(labels.iter().any(|label| label == "Selector 1"));
    assert!(labels.iter().any(|label| label == "Backlight"));
    assert_eq!(effect_reads.load(Ordering::Acquire), 1);
    app.navigate(Route::NativeLighting(receiver));
    let labels = wait_for_label(&mut app, "Spectrum · Profile 0");
    assert!(labels.iter().any(|label| label == "Backlight"));
    assert_eq!(effect_reads.load(Ordering::Acquire), 1);
}

#[test]
fn native_performance_reads_automatically_and_drops_results_after_disconnect() {
    use eframe::egui;
    use razinux_core::ipc::{
        DpiObservation, DpiStage, DpiStageBank, NagaPowerObservation, NagaSensorObservation,
        PollingRate,
    };
    use razinux_gui::ui::theme;

    // Model/interface layout observed on the cabled Naga. Paths, directionally
    // different axes and raw active field are controlled by this software fixture.
    let parent = UsbParent {
        generation: UsbGeneration {
            sysfs_path: b"/sys/devices/testing/6-2".to_vec(),
            device: 1,
            inode: 9,
            changed: 1,
            changed_ns: 0,
        },
        vendor_id: 0x1532,
        product_id: 0x008f,
        product: Some("Fixture Naga".into()),
    };
    let endpoint = HidEndpoint {
        association: HidAssociation::Usb {
            handle: DeviceId::new_v4(),
            parent,
        },
        path: b"/dev/fixture-naga".to_vec(),
        vendor_id: 0x1532,
        product_id: 0x008f,
        transport: HidTransport::Usb,
        interface: 0,
        product: None,
    };
    let calls = Arc::new(AtomicUsize::new(0));
    let sampled = calls.clone();
    let power_reads = Arc::new(AtomicUsize::new(0));
    let sampled_power = power_reads.clone();
    let sensor_reads = Arc::new(AtomicUsize::new(0));
    let sampled_sensor = sensor_reads.clone();
    let disconnected = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let presence = disconnected.clone();
    let fixture = Fixture::with_server(
        move |_| {
            if presence.load(Ordering::Acquire) {
                Ok(vec![])
            } else {
                Ok(vec![endpoint.clone()])
            }
        },
        |server| {
            server
                .with_dpi_reader(move |target, _| {
                    assert_eq!(target.parent.product_id, 0x008f);
                    let count = sampled.fetch_add(1, Ordering::AcqRel);
                    Ok(DpiObservation {
                        firmware: [2, 1],
                        mode: [0, 0],
                        profile_one_polling_rate: Some(PollingRate::Hz500),
                        #[cfg(feature = "naga-dpi-wired")]
                        wired_dpi_ready: false,
                        device_polling_rate: None,
                        bank: DpiStageBank {
                            class_id: 1,
                            active_stage: 1,
                            padding_bytes: 0,
                            stages: vec![DpiStage {
                                id: if count == 0 { 5 } else { 1 },
                                x: 700,
                                y: 450,
                                z: 0,
                            }],
                        },
                    })
                })
                .with_naga_sensor_reader(move |target, _| {
                    assert_eq!(target.parent.product_id, NAGA_PRO_WIRED_PID);
                    sampled_sensor.fetch_add(1, Ordering::AcqRel);
                    Ok(NagaSensorObservation {
                        sensor_id: 4,
                        state_raw: 0,
                        parameters: [0; 8],
                    })
                })
                .with_naga_power_reader(move |target, _| {
                    assert_eq!(target.parent.product_id, NAGA_PRO_WIRED_PID);
                    sampled_power.fetch_add(1, Ordering::AcqRel);
                    Ok(NagaPowerObservation {
                        idle_timeout_seconds: 60,
                        critical_threshold_raw: 13,
                    })
                })
        },
    );
    let config = fixture.config();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |v| v.status.phase == InventoryPhase::Ready);
    let handle = backend.inventory().unwrap().usb_connections().unwrap()[0].handle;
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config);
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    let mut render = |events: Vec<egui::Event>| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                events,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
        output
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let click = |render: &mut dyn FnMut(Vec<egui::Event>) -> Vec<String>, id: egui::Id| {
        let deadline = Instant::now() + Duration::from_secs(5);
        let point = loop {
            render(vec![]);
            if let Some(response) = ctx.read_response(id).filter(|response| response.enabled()) {
                break response.rect.center();
            }
            assert!(Instant::now() < deadline, "Missing enabled {id:?}");
            thread::sleep(Duration::from_millis(5));
        };
        for pressed in [true, false] {
            render(vec![
                egui::Event::PointerMoved(point),
                egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]);
        }
    };
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let labels = render(vec![]);
        if labels
            .iter()
            .any(|label| label == "1 reported stage · 500 Hz · Profile 1")
        {
            assert!(labels.iter().any(|label| label == "Partly mapped"));
            assert!(labels.iter().any(|label| label == "Active settings"));
            assert!(!labels.iter().any(|label| label == "ID 5"));
            assert!(!labels.iter().any(|label| label.contains("Apply to device")));
            break;
        }
        assert!(Instant::now() < deadline, "{labels:?}");
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(calls.load(Ordering::Acquire), 1);
    click(&mut render, egui::Id::unique(("native-configure", handle)));
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let labels = render(vec![]);
        if labels.iter().any(|label| label == "Reads back from device") {
            assert!(labels.iter().any(|label| label == "ID 5"));
            break;
        }
        assert!(Instant::now() < deadline, "{labels:?}");
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(calls.load(Ordering::Acquire), 1);
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let labels = render(vec![]);
        if labels
            .iter()
            .any(|label| label == "Sleep after · 60 s (on battery)")
        {
            assert!(
                labels
                    .iter()
                    .any(|label| label == "Low-battery warning · 5 %")
            );
            assert!(!labels.iter().any(|label| label == "Apply to device"));
            break;
        }
        assert!(Instant::now() < deadline, "{labels:?}");
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(power_reads.load(Ordering::Acquire), 1);
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let labels = render(vec![]);
        if labels
            .iter()
            .any(|label| label == "Sensor ID 4 · Raw state 0")
        {
            assert!(
                labels
                    .iter()
                    .any(|label| label == "Parameters · 00 00 00 00 00 00 00 00")
            );
            assert!(
                labels
                    .iter()
                    .any(|label| label == "Sleep after · 60 s (on battery)")
            );
            break;
        }
        assert!(Instant::now() < deadline, "{labels:?}");
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(sensor_reads.load(Ordering::Acquire), 1);
    click(&mut render, egui::Id::unique(("performance-read", handle)));
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let labels = render(vec![]);
        if labels.iter().any(|label| label == "700 × 450") {
            assert!(labels.iter().any(|label| label == "Stage 1 · active"));
            assert!(labels.iter().any(|label| label == "500 Hz · Profile 1"));
            assert!(!labels.iter().any(|label| label.contains("Apply to device")));
            break;
        }
        assert!(Instant::now() < deadline, "{labels:?}");
        thread::sleep(Duration::from_millis(5));
    }

    disconnected.store(true, Ordering::Release);
    let mut client = razinux_service::session::Client::connect(&fixture.config().runtime).unwrap();
    client.refresh_inventory().unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let labels = render(vec![]);
        if labels
            .iter()
            .any(|label| label == "Selected mouse is not connected")
        {
            assert!(!labels.iter().any(|label| label == "700 × 450"));
            assert!(!labels.iter().any(|label| label.starts_with("Sensor ID")));
            assert!(!labels.iter().any(|label| label == "500 Hz · Profile 1"));
            assert!(
                !labels
                    .iter()
                    .any(|label| label.starts_with("Sleep after ·"))
            );
            break;
        }
        assert!(Instant::now() < deadline, "{labels:?}");
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(calls.load(Ordering::Acquire), 2);
}

#[cfg(feature = "naga-power-write-lab")]
#[test]
fn desktop_power_drafts_require_apply_and_fresh_reads_after_a_stale_baseline() {
    use eframe::egui::{
        self,
        accesskit::{Action, ActionData, ActionRequest, NodeId, TreeId},
    };
    use razinux_core::ipc::{
        NagaPowerObservation, PowerApplyDraft, PowerApplyOutcome, PowerSetting,
    };
    use razinux_gui::ui::{screens::home::HomeAction, state::Route, theme};
    use std::sync::Mutex;

    // Replay the measured dummy USB parent and control interface. The server
    // callbacks stand in for the worker and never access any host interfaces.
    let entry = HidEndpoint {
        association: HidAssociation::Usb {
            handle: UsbConnectionId::new_v4(),
            parent: UsbParent {
                generation: UsbGeneration {
                    sysfs_path: b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec(),
                    device: 1,
                    inode: 9,
                    changed: 1,
                    changed_ns: 0,
                },
                vendor_id: 0x1532,
                product_id: NAGA_PRO_WIRED_PID,
                product: Some("Razer Naga Pro".into()),
            },
        },
        path: b"/dev/hidraw0".to_vec(),
        vendor_id: 0x1532,
        product_id: NAGA_PRO_WIRED_PID,
        interface: 0,
        transport: HidTransport::Usb,
        product: None,
    };
    let observed = Arc::new(Mutex::new(NagaPowerObservation {
        idle_timeout_seconds: 60,
        critical_threshold_raw: 13,
    }));
    let (applied, edits) = std::sync::mpsc::channel();
    let fixture = Fixture::with_server(
        move |_| Ok(vec![entry.clone()]),
        |server| {
            let readback = observed.clone();
            let device = observed.clone();
            server
                .with_naga_power_reader(move |_, _| Ok(*readback.lock().unwrap()))
                .with_power_applier(move |_, draft, _| {
                    let mut state = device.lock().unwrap();
                    let value = draft.plan().unwrap().target();
                    let outcome = match (*draft, value) {
                        (
                            PowerApplyDraft::IdleTimeout {
                                baseline_seconds, ..
                            },
                            PowerSetting::IdleTimeout(seconds),
                        ) if state.idle_timeout_seconds == baseline_seconds => {
                            state.idle_timeout_seconds = seconds;
                            PowerApplyOutcome::Verified { value }
                        }
                        (
                            PowerApplyDraft::CriticalThreshold { baseline_raw, .. },
                            PowerSetting::CriticalThreshold(raw),
                        ) if state.critical_threshold_raw == baseline_raw => {
                            state.critical_threshold_raw = raw;
                            PowerApplyOutcome::Verified { value }
                        }
                        _ => PowerApplyOutcome::BaselineChanged {},
                    };
                    applied.send(*draft).unwrap();
                    outcome
                })
        },
    );
    let config = fixture.config();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |view| {
        view.status.phase == InventoryPhase::Ready
    });
    let id = backend.inventory().unwrap().usb_connections().unwrap()[0].handle;
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config);
    app.navigate(Route::NativePerformance(id));
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    let frame = |app: &mut DesktopApp, events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                events,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
        output.platform_output.accesskit_update.unwrap().nodes
    };
    let node = |nodes: &[(NodeId, egui::accesskit::Node)], role, label| {
        nodes
            .iter()
            .find(|(_, node)| node.role() == role && node.label() == Some(label))
            .map(|(id, _)| *id)
    };
    let wait_nodes = |app: &mut DesktopApp, role, label| {
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            let nodes = frame(app, vec![]);
            if node(&nodes, role, label).is_some() {
                break nodes;
            }
            assert!(Instant::now() < until, "missing {label}");
            thread::sleep(Duration::from_millis(5));
        }
    };
    let action = |id, action, data| {
        egui::Event::AccessKitActionRequest(ActionRequest {
            action,
            data,
            target_node: id,
            target_tree: TreeId::ROOT,
        })
    };
    let click = |app: &mut DesktopApp, label| {
        let nodes = wait_nodes(app, egui::Role::Button, label);
        frame(
            app,
            vec![action(
                node(&nodes, egui::Role::Button, label).unwrap(),
                Action::Click,
                None,
            )],
        )
    };
    let set = |app: &mut DesktopApp, label, value| {
        let nodes = wait_nodes(app, egui::Role::Slider, label);
        frame(
            app,
            vec![action(
                node(&nodes, egui::Role::Slider, label).unwrap(),
                Action::SetValue,
                Some(ActionData::NumericValue(value)),
            )],
        )
    };
    let value = |nodes: &[(NodeId, egui::accesskit::Node)], label| {
        let id = node(nodes, egui::Role::Slider, label).unwrap();
        nodes
            .iter()
            .find(|(candidate, _)| *candidate == id)
            .unwrap()
            .1
            .numeric_value()
    };
    let sleep = "Sleep after";
    let warning = "Low-battery warning";
    let before = frame(&mut app, vec![]);
    assert!(node(&before, egui::Role::Slider, sleep).is_none());
    app.home_action(HomeAction::ReadPower(id));
    let ready = wait_nodes(&mut app, egui::Role::Slider, sleep);
    assert_eq!(value(&ready, sleep), Some(1.));
    assert_eq!(value(&ready, warning), Some(5.));

    set(&mut app, sleep, 2.);
    wait_nodes(&mut app, egui::Role::Button, "Apply to device");
    assert!(edits.try_recv().is_err());
    click(&mut app, "Discard");
    let ready = frame(&mut app, vec![]);
    assert!(node(&ready, egui::Role::Button, "Apply to device").is_none());
    assert_eq!(value(&ready, sleep), Some(1.));

    set(&mut app, warning, 10.);
    assert!(edits.try_recv().is_err());
    click(&mut app, "Apply to device");
    assert_eq!(
        edits.recv_timeout(Duration::from_secs(2)).unwrap(),
        PowerApplyDraft::CriticalThreshold {
            baseline_raw: 13,
            target_percent: 10,
            restore: false
        },
    );
    let until = Instant::now() + Duration::from_secs(5);
    while node(
        &frame(&mut app, vec![]),
        egui::Role::Button,
        "Apply to device",
    )
    .is_some()
    {
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(value(&frame(&mut app, vec![]), warning), Some(10.));
    assert_eq!(observed.lock().unwrap().critical_threshold_raw, 26);

    set(&mut app, sleep, 2.);
    observed.lock().unwrap().idle_timeout_seconds = 180;
    click(&mut app, "Apply to device");
    assert_eq!(
        edits.recv_timeout(Duration::from_secs(2)).unwrap(),
        PowerApplyDraft::IdleTimeout {
            baseline_seconds: 60,
            target_minutes: 2,
            restore: false
        },
    );
    let until = Instant::now() + Duration::from_secs(5);
    while node(&frame(&mut app, vec![]), egui::Role::Slider, sleep).is_some() {
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }
    app.home_action(HomeAction::ReadPower(id));
    assert_eq!(
        value(&wait_nodes(&mut app, egui::Role::Slider, sleep), sleep),
        Some(3.)
    );
    assert!(edits.try_recv().is_err());
}

#[test]
fn buttons_refresh_after_a_sideplate_change_and_preserve_an_unchanged_read() {
    use eframe::egui;
    use razinux_core::ipc::{
        AssignmentLayer, ButtonAssignmentReport, ButtonAssignmentSample, ButtonBankRow, NagaButton,
        NagaButtonObservation, NagaWheelBanks,
    };
    use razinux_gui::ui::{state::Route, theme};
    use std::{
        cell::{Cell, RefCell},
        sync::atomic::{AtomicBool, AtomicU8},
    };

    // Replay the measured wired control interface and the two observed layouts.
    // These callbacks produce only IPC observations.
    let entry = HidEndpoint {
        association: HidAssociation::Usb {
            handle: UsbConnectionId::new_v4(),
            parent: UsbParent {
                generation: UsbGeneration {
                    sysfs_path: b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec(),
                    device: 1,
                    inode: 9,
                    changed: 1,
                    changed_ns: 0,
                },
                vendor_id: 0x1532,
                product_id: NAGA_PRO_WIRED_PID,
                product: Some("Razer Naga Pro".into()),
            },
        },
        path: b"/dev/hidraw0".to_vec(),
        vendor_id: 0x1532,
        product_id: NAGA_PRO_WIRED_PID,
        interface: 0,
        transport: HidTransport::Usb,
        product: None,
    };
    let plate = Arc::new(AtomicU8::new(3));
    let full_reads = Arc::new(AtomicUsize::new(0));
    let hold_probe = Arc::new(AtomicBool::new(false));
    let (observed, probes) = std::sync::mpsc::channel();
    let fixture = Fixture::with_server(
        move |_| Ok(vec![entry.clone()]),
        |server| {
            let state = plate.clone();
            let button_state = plate.clone();
            let reads = full_reads.clone();
            let hold = hold_probe.clone();
            server
                .with_naga_sideplate_reader(move |_, cancel| {
                    let status = state.load(Ordering::Acquire);
                    observed.send(status).unwrap();
                    let deadline = Instant::now() + Duration::from_secs(3);
                    while hold.load(Ordering::Acquire) && !cancel.load(Ordering::Acquire) {
                        if Instant::now() >= deadline {
                            return Err("The test did not release the sideplate observation".into());
                        }
                        thread::sleep(Duration::from_millis(5));
                    }
                    Ok(status)
                })
                .with_naga_button_reader(move |target, _| {
                    reads.fetch_add(1, Ordering::Release);
                    let status = button_state.load(Ordering::Acquire);
                    let buttons = NagaButtonObservation::buttons_for_context(
                        target.parent.product_id,
                        status,
                    )
                    .unwrap();
                    let samples = AssignmentLayer::READBACK_ORDER
                        .into_iter()
                        .flat_map(|requested_layer| {
                            buttons
                                .iter()
                                .copied()
                                .map(move |button| ButtonAssignmentSample {
                                    button,
                                    requested_layer,
                                    report: ButtonAssignmentReport {
                                        reported_mode: 1,
                                        function_id: 1,
                                        data_size: 1,
                                        data: [1, 0, 0, 0, 0],
                                    },
                                })
                        })
                        .collect();
                    Ok(NagaButtonObservation {
                        bank_verified: if status == 4 {
                            vec![NagaButton::Primary]
                        } else {
                            Vec::new()
                        },
                        wheel_banks: if status == 4 {
                            let rows = [
                                (52, 14, 3, [9, 0, 20, 0, 0]),
                                (53, 14, 3, [10, 0, 20, 0, 0]),
                                (9, 1, 1, [9, 0, 0, 0, 0]),
                                (10, 1, 1, [10, 0, 0, 0, 0]),
                            ]
                            .map(
                                |(selector, function_id, data_size, data)| ButtonBankRow {
                                    selector,
                                    function_id,
                                    data_size,
                                    data,
                                },
                            );
                            let mut alternate = rows.clone();
                            // Vary one stored interval to prove both tabs use the selected bank.
                            alternate[0].data[2] = 60;
                            NagaWheelBanks::from_banks(&[rows.to_vec(), alternate.to_vec()])
                        } else {
                            None
                        },
                        profile_button_rows: (status == 4).then(|| {
                            let base = ButtonBankRow {
                                selector: ButtonBankRow::PROFILE_BUTTON_SELECTOR,
                                function_id: 7,
                                data_size: 1,
                                data: [4, 0, 0, 0, 0],
                            };
                            let alternate = ButtonBankRow {
                                data: [5, 0, 0, 0, 0],
                                ..base.clone()
                            };
                            [base, alternate]
                        }),
                        sideplate_status: status,
                        samples,
                    })
                })
        },
    );
    let config = fixture.config();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |view| {
        view.status.phase == InventoryPhase::Ready
    });
    let id = backend.inventory().unwrap().usb_connections().unwrap()[0].handle;
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config);
    app.navigate(Route::NativeButtons(id));
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    let focused = Cell::new(true);
    let events = RefCell::new(Vec::new());
    let render = |app: &mut DesktopApp| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                focused: focused.get(),
                events: events.take(),
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
        output
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let wait = |app: &mut DesktopApp, predicate: &mut dyn FnMut(&[String]) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            let labels = render(app);
            if predicate(&labels) {
                return;
            }
            assert!(Instant::now() < deadline, "{labels:?}");
            thread::sleep(Duration::from_millis(20));
        }
    };
    let buttons_id = egui::Id::unique(("native-buttons", id));
    let marker_by_selector = |selector| {
        let marker = buttons_id.with("stage").with(("button", selector));
        ctx.read_response(marker)
            .map(|response| response.rect.center())
    };
    let marker = |button: NagaButton| marker_by_selector(button.selector());
    wait(&mut app, &mut |labels| {
        labels.iter().any(|label| label == "Sideplate") && labels.iter().any(|label| label == "17")
    });
    let first = marker(NagaButton::TwelveSide1).unwrap();
    let third = marker(NagaButton::TwelveSide3).unwrap();
    let twelfth = marker(NagaButton::TwelveSide12).unwrap();
    assert!(marker_by_selector(52).is_none());
    assert!(marker_by_selector(ButtonBankRow::PROFILE_BUTTON_SELECTOR).is_none());
    assert!(first.x < third.x && third.y < twelfth.y);
    assert!((third.x - twelfth.x).abs() < 1.);
    wait(&mut app, &mut |labels| {
        probes.try_recv().ok() == Some(3) && labels.iter().any(|label| label == "17")
    });
    assert_eq!(full_reads.load(Ordering::Acquire), 1);

    hold_probe.store(true, Ordering::Release);
    plate.store(4, Ordering::Release);
    wait(&mut app, &mut |_| probes.try_recv().ok() == Some(4));
    focused.set(false);
    render(&mut app);
    hold_probe.store(false, Ordering::Release);
    wait(&mut app, &mut |labels| {
        labels.iter().any(|label| label == "No reading yet")
    });
    assert_eq!(full_reads.load(Ordering::Acquire), 1);

    plate.store(3, Ordering::Release);
    focused.set(true);
    wait(&mut app, &mut |labels| {
        full_reads.load(Ordering::Acquire) == 2 && labels.iter().any(|label| label == "17")
    });
    assert_eq!(probes.try_recv().unwrap(), 3);

    plate.store(4, Ordering::Release);
    wait(&mut app, &mut |labels| {
        full_reads.load(Ordering::Acquire) == 3
            && labels.iter().any(|label| label == "11")
            && labels.iter().any(|label| label == "Left click")
            && labels.iter().any(|label| label == "Left click · Mode 1")
            && !labels.iter().any(|label| label == "17")
    });
    assert_eq!(probes.try_recv().unwrap(), 4);
    render(&mut app);
    assert!(marker(NagaButton::TwelveSide12).is_none());
    let left = marker(NagaButton::Side6).unwrap();
    let right = marker(NagaButton::Side1).unwrap();
    let lower = marker(NagaButton::Side4).unwrap();
    assert!(left.x < right.x && left.y < lower.y);
    assert!((left.y - right.y).abs() < 1.);
    for (selector, _) in ButtonBankRow::WHEEL_INPUTS {
        assert!(marker_by_selector(selector).is_some());
    }
    assert!(marker_by_selector(ButtonBankRow::PROFILE_BUTTON_SELECTOR).is_some());
    let table_pos = egui::Pos2::new(1150., 480.);
    events.replace(vec![egui::Event::PointerMoved(table_pos)]);
    render(&mut app);
    events.replace(vec![egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0., -720.),
        source: egui::MouseWheelSource::Wheel,
        phase: egui::TouchPhase::Move,
        modifiers: egui::Modifiers::NONE,
    }]);
    render(&mut app);
    wait(&mut app, &mut |labels| {
        labels.iter().any(|label| label == "Wheel tilt left")
            && labels
                .iter()
                .any(|label| label == "Scroll up (20 ms repeat)")
            && labels.iter().any(|label| label == "Profile switch")
            && labels
                .iter()
                .any(|label| label == "Cycle profiles forwards")
    });
    let second = ctx
        .read_response(buttons_id.with("layer").with(1_usize))
        .unwrap();
    let pos = second.rect.center();
    events.replace(vec![egui::Event::PointerMoved(pos)]);
    render(&mut app);
    for pressed in [true, false] {
        events.replace(vec![egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }]);
        render(&mut app);
    }
    wait(&mut app, &mut |labels| {
        labels
            .iter()
            .any(|label| label == "Scroll up (60 ms repeat)")
            && labels
                .iter()
                .any(|label| label == "Cycle profiles backwards")
            && !labels
                .iter()
                .any(|label| label == "Scroll up (20 ms repeat)")
    });
    assert_eq!(full_reads.load(Ordering::Acquire), 3);
    app.navigate(Route::NativePerformance(id));
    app.navigate(Route::NativeButtons(id));
    wait(&mut app, &mut |labels| {
        labels.iter().any(|label| label == "11") && full_reads.load(Ordering::Acquire) == 3
    });
}

#[cfg(feature = "keyboard-onboard-key-write-lab")]
#[test]
fn desktop_keyboard_slot_selects_the_reported_layout_and_restores_the_edit() {
    exercise_keyboard_slot(false);
}

#[cfg(feature = "keyboard-onboard-key-write-lab")]
#[test]
fn desktop_keyboard_slot_uses_the_bundled_map_and_catalogue() {
    exercise_keyboard_slot(true);
}

#[cfg(feature = "keyboard-onboard-key-write-lab")]
fn exercise_keyboard_slot(bundled: bool) {
    use base64::{Engine as _, engine::general_purpose::STANDARD_NO_PAD};
    use eframe::egui::{
        self, Event, Pos2,
        accesskit::{Action, ActionRequest, Node, TreeId},
    };
    use razinux_core::ipc::keyboard_slot::{
        Action as SlotAction, KeyboardEdition, KeyboardModel, Layer, Outcome, SlotSelection,
    };
    use razinux_gui::ui::{screens::home::HomeAction, state::Route, theme};
    use serde_json::{Value, json};
    use std::sync::atomic::AtomicU8;

    let entry = HidEndpoint {
        association: HidAssociation::Usb {
            handle: UsbConnectionId::new_v4(),
            parent: UsbParent {
                generation: UsbGeneration {
                    sysfs_path: b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec(),
                    device: 1,
                    inode: 9,
                    changed: 1,
                    changed_ns: 0,
                },
                vendor_id: 0x1532,
                product_id: NAGA_PRO_WIRED_PID,
                product: Some("Razer Naga Pro".into()),
            },
        },
        path: b"/dev/hidraw0".to_vec(),
        vendor_id: 0x1532,
        product_id: NAGA_PRO_WIRED_PID,
        interface: 0,
        transport: HidTransport::Usb,
        product: None,
    };
    let pins: Vec<Value> = serde_json::from_str(include_str!(
        "../../razinux-protocol/tests/fixtures/keyboard-slot-mappings.json"
    ))
    .unwrap();
    let captured = pins.into_iter().find(|row| row["product"] == 678).unwrap();
    let examples = captured["examples"]
        .as_array()
        .unwrap()
        .iter()
        .map(|example| {
            (
                serde_json::from_value::<u8>(example["id"].clone()).unwrap(),
                serde_json::from_value::<[u8; 7]>(example["raw"].clone()).unwrap(),
            )
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    let mapping = &captured["layout"];
    let usage = Arc::new(AtomicU8::new(4));
    let (applied, edits) = std::sync::mpsc::channel();
    let fixture = Fixture::with_server(
        move |_| Ok(vec![entry.clone()]),
        |server| {
            let usage = usage.clone();
            let reads = AtomicUsize::new(0);
            let stock = KeyboardEdition {
                keyboard_layout: 1,
                edition: 9,
                firmware_id: 42,
            };
            server.with_keyboard_slot_lab(move |_, request, _| {
                let SlotSelection::Reported(selection) = &request.selection else {
                    panic!("desktop must let the service select the layout");
                };
                assert_eq!(selection.model, KeyboardModel::HuntsmanV3Pro);
                assert_eq!(selection.slot.get(), 3);
                let mut edition = stock;
                let state = match &request.action {
                    SlotAction::ReadAnalog
                    | SlotAction::ApplyActuation { .. }
                    | SlotAction::ApplyRapidTrigger { .. }
                    | SlotAction::ReadSnapTap
                    | SlotAction::ApplySnapTap { .. } => {
                        panic!("Assignment editor requested analog settings")
                    }
                    SlotAction::Read => {
                        if reads.fetch_add(1, Ordering::AcqRel) == 0 {
                            edition.keyboard_layout = 7;
                        }
                        "read"
                    }
                    SlotAction::Apply {
                        observed,
                        edition,
                        key_id,
                        layer,
                        usage: target,
                        layout,
                    } => {
                        assert_eq!(layout.is_none(), bundled);
                        assert_eq!((*key_id, *layer), (31, Layer::Normal));
                        assert_eq!(*edition, Some(stock));
                        assert_eq!(*observed, [usage.load(Ordering::Acquire); 32]);
                        usage.store(*target, Ordering::Release);
                        applied.send(*target).unwrap();
                        "applied"
                    }
                };
                let current = usage.load(Ordering::Acquire);
                let plan = selection
                    .model
                    .slot_read(edition.keyboard_layout, selection.slot)
                    .unwrap();
                let mut bytes = Vec::new();
                for (mode, ignored) in [plan.ignored_normal, plan.ignored_hypershift]
                    .into_iter()
                    .enumerate()
                {
                    for &selector in plan.button_ids.iter().filter(|id| !ignored.contains(id)) {
                        bytes.extend([selector, mode as u8]);
                        let raw = if mode == 0 {
                            examples.get(&selector).copied()
                        } else {
                            None
                        };
                        let tap = match (selector, mode) {
                            (31, 0) => current,
                            (31, 1) | (48, _) => 6,
                            (33, _) => 7,
                            _ => 4,
                        };
                        bytes.extend(raw.unwrap_or([2, 2, 0, tap, 0, 0, 0]));
                    }
                }
                Ok(serde_json::from_value::<Outcome>(json!({
                    "state": state,
                    "slot": {
                        "slot": 3,
                        "edition": edition,
                        "observed": vec![current;32],
                        "assignments": STANDARD_NO_PAD.encode(bytes)
                    },
                }))
                .unwrap())
            })
        },
    );
    let config = fixture.config();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |view| {
        view.status.phase == InventoryPhase::Ready
    });
    let id = backend.inventory().unwrap().usb_connections().unwrap()[0].handle;
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config);
    if bundled {
        app.configure_keyboard_slot_catalogue(KeyboardModel::HuntsmanV3Pro)
            .unwrap();
    } else {
        let authored = DesktopApp::demo()
            .backend
            .devices()
            .into_iter()
            .find(|device| device.kind == razinux_core::device::DeviceKind::Keyboard)
            .unwrap();
        let geometry =
            [(31, 4, "KeyA"), (33, 7, "KeyD"), (48, 6, "KeyC")].map(|(selector, usage, code)| {
                let mut key = authored
                    .limits
                    .keys
                    .iter()
                    .find(|key| key.code == code)
                    .unwrap()
                    .clone();
                key.code = mapping["input_ids"][selector.to_string()]
                    .as_str()
                    .unwrap()
                    .into();
                json!({ "selector": selector, "usage": usage, "definition": key })
            });
        let layout_path = fixture.root.join("keyboard-slot-layout.json");
        fs::write(
            &layout_path,
            serde_json::to_vec(&json!({
                "model": "Keyboard slot lab",
                "selection": { "slot": 3, "model": "huntsman_v3_pro" },
                "layouts": [{ "keyboard_layout": 1, "mapping": mapping, "geometry": geometry }],
            }))
            .unwrap(),
        )
        .unwrap();

        app.configure_keyboard_slot_acceptance(&layout_path)
            .unwrap();
    }
    app.home_action(HomeAction::OpenPerformance(id));
    assert_eq!(app.route, Route::NativeKeyboardKeys(id));

    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    let frame = |app: &mut DesktopApp, events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                events,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
        output.platform_output.accesskit_update.unwrap().nodes
    };
    let wait = |app: &mut DesktopApp, description: &str, predicate: &dyn Fn(&Node) -> bool| {
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            let nodes = frame(app, vec![]);
            if let Some((_, node)) = nodes.iter().find(|(_, node)| predicate(node))
                && let Some(bounds) = node.bounds()
            {
                break Pos2::new(
                    ((bounds.x0 + bounds.x1) / 2.) as f32,
                    ((bounds.y0 + bounds.y1) / 2.) as f32,
                );
            }
            assert!(
                Instant::now() < until,
                "missing {description}: {:?}",
                nodes
                    .iter()
                    .filter(|(_, node)| node.role() == egui::Role::ComboBox
                        || node.supports_action(Action::Click))
                    .map(|(_, node)| (node.role(), node.label(), node.value()))
                    .collect::<Vec<_>>()
            );
            thread::sleep(Duration::from_millis(5));
        }
    };
    let click = |app: &mut DesktopApp, pos| {
        frame(app, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                vec![Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
        }
    };
    let button = |app: &mut DesktopApp, name| {
        let pos = wait(app, name, &|node| {
            node.label() == Some(name) && node.supports_action(Action::Click)
        });
        click(app, pos);
    };
    let tapped = |app: &mut DesktopApp, current| {
        wait(app, current, &|node| {
            node.role() == egui::Role::ComboBox
                && node.label() == Some("When tapped")
                && node.value() == Some(current)
                && !node.is_disabled()
        })
    };
    let choose = |app: &mut DesktopApp, old, target| {
        let pos = tapped(app, old);
        click(app, pos);
        if bundled {
            let activate = |target_node| {
                Event::AccessKitActionRequest(ActionRequest {
                    action: Action::Click,
                    data: None,
                    target_node,
                    target_tree: TreeId::ROOT,
                })
            };
            let until = Instant::now() + Duration::from_secs(5);
            loop {
                let nodes = frame(app, vec![]);
                if let Some((id, _)) = nodes.iter().find(|(_, node)| {
                    node.supports_action(Action::Click)
                        && node.label().or(node.value()) == Some(target)
                        && node.role() != egui::Role::ComboBox
                        && node
                            .bounds()
                            .is_some_and(|bounds| bounds.y0 > f64::from(pos.y - 120.))
                }) {
                    frame(app, vec![activate(*id)]);
                    return;
                }
                assert!(Instant::now() < until, "missing dropdown option {target}");
                thread::sleep(Duration::from_millis(5));
            }
        }
        let option = wait(app, target, &|node| {
            node.supports_action(Action::Click)
                && node.label().or(node.value()) == Some(target)
                && node.role() != egui::Role::ComboBox
                && node
                    .bounds()
                    .is_some_and(|bounds| bounds.y0 > f64::from(pos.y - 120.))
        });
        click(app, option);
    };

    if bundled {
        wait(&mut app, "Nordic key Å", &|node| {
            node.label() == Some("Å") && node.supports_action(Action::Click)
        });
        button(&mut app, "All gear");
        frame(&mut app, vec![]);
        app.home_action(HomeAction::OpenPerformance(id));
    } else {
        wait(&mut app, "missing custom Nordic key map", &|node| {
            node.label()
                .or(node.value())
                .is_some_and(|text| text.contains("No key map is available for reported layout 7"))
        });
        assert!(!frame(&mut app, vec![]).iter().any(|(_, node)| {
            (node.label() == Some("When tapped") || node.label() == Some("Apply to device"))
                && !node.is_disabled()
        }));
    }
    assert!(edits.try_recv().is_err());
    if !bundled {
        button(&mut app, "Refresh assignments");
    }
    if bundled {
        button(&mut app, "F12");
        let labels = frame(&mut app, vec![]);
        assert!(
            labels
                .iter()
                .any(|(_, node)| node.label().or(node.value()) == Some("Not mapped yet"))
        );
        assert!(
            !labels
                .iter()
                .any(|(_, node)| { node.label() == Some("When tapped") && !node.is_disabled() })
        );
        button(&mut app, "A");
    }
    tapped(&mut app, "A");
    button(&mut app, "Fn layer");
    tapped(&mut app, "C");
    button(&mut app, "Base layer");
    tapped(&mut app, "A");
    assert!(edits.try_recv().is_err());
    assert!(
        frame(&mut app, vec![])
            .iter()
            .any(|(_, node)| node.role() == egui::Role::ComboBox
                && node.label() == Some("When held")
                && node.is_disabled())
    );
    choose(&mut app, "A", "D");
    assert!(edits.try_recv().is_err());
    button(&mut app, "Discard");
    tapped(&mut app, "A");
    assert!(edits.try_recv().is_err());

    choose(&mut app, "A", "D");
    button(&mut app, "Apply to device");
    assert_eq!(edits.recv_timeout(Duration::from_secs(2)).unwrap(), 7);
    choose(&mut app, "D", "A");
    assert!(edits.try_recv().is_err());
    button(&mut app, "Apply to device");
    assert_eq!(edits.recv_timeout(Duration::from_secs(2)).unwrap(), 4);
    tapped(&mut app, "A");
    assert_eq!(usage.load(Ordering::Acquire), 4);
}

#[cfg(feature = "naga-side-button-write-lab")]
#[test]
fn desktop_side_button_draft_only_writes_after_apply_and_can_restore() {
    use razinux_core::ipc::{AssignmentLayer, SideButtonAssignment};
    exercise_side_button_edit(
        AssignmentLayer::Normal,
        SideButtonAssignment::HoldSecondLayer,
        "Hold for second layer",
        ButtonProfileExercise::None,
    );
}

#[cfg(feature = "naga-side-button-write-lab")]
#[test]
fn desktop_side_button_edits_the_second_layer_without_touching_base() {
    use razinux_core::ipc::{AssignmentLayer, SideButtonAssignment};
    exercise_side_button_edit(
        AssignmentLayer::Hypershift,
        SideButtonAssignment::MiddleClick,
        "Middle click",
        ButtonProfileExercise::None,
    );
}

#[cfg(feature = "naga-side-button-write-lab")]
#[test]
fn desktop_side_button_can_assign_a_click_or_disable_the_button_and_restore_it() {
    use razinux_core::ipc::{AssignmentLayer, SideButtonAssignment};
    exercise_side_button_edit(
        AssignmentLayer::Hypershift,
        SideButtonAssignment::Disabled,
        "Disabled",
        ButtonProfileExercise::None,
    );
    exercise_side_button_edit(
        AssignmentLayer::Normal,
        SideButtonAssignment::RightClick,
        "Right click",
        ButtonProfileExercise::None,
    );
}

#[cfg(feature = "naga-side-button-write-lab")]
#[test]
fn desktop_side_button_chord_editor_applies_and_restores_the_selected_layer() {
    use razinux_core::ipc::{AssignmentLayer, SideButtonAssignment, SideButtonKey};
    exercise_side_button_edit(
        AssignmentLayer::Hypershift,
        SideButtonAssignment::keyboard(SideButtonKey::B, 33),
        "Left Control + Right Shift + B",
        ButtonProfileExercise::None,
    );
}

#[cfg(feature = "naga-side-button-write-lab")]
#[test]
fn desktop_side_button_stages_the_plain_key_from_the_bound_profile() {
    use razinux_core::ipc::{AssignmentLayer, SideButtonAssignment, SideButtonKey};
    exercise_side_button_edit(
        AssignmentLayer::Hypershift,
        SideButtonAssignment::Key(SideButtonKey::Seven),
        "Key 7",
        ButtonProfileExercise::Stage,
    );
}

#[cfg(feature = "naga-side-button-editor")]
#[allow(
    dead_code,
    reason = "The lab and wired runs select different cases of the shared harness."
)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum ButtonProfileExercise {
    None,
    Stage,
    Save,
    Conflict,
    Refused,
    TrialSave,
    TrialDiscard,
    TrialStale,
    WiredTrial,
}

#[cfg(feature = "naga-side-button-wired-trial")]
#[test]
fn desktop_wired_side_button_trial_applies_and_restores_from_buttons() {
    use razinux_core::ipc::{AssignmentLayer, SideButtonKey};
    exercise_side_button_edit_with_readback(
        AssignmentLayer::Normal,
        SideButtonKey::A.into(),
        "Key A",
        ButtonProfileExercise::WiredTrial,
        true,
    );
}

#[cfg(feature = "naga-side-button-write-lab")]
#[test]
fn desktop_side_button_can_save_or_undo_a_verified_trial() {
    use razinux_core::ipc::{AssignmentLayer, SideButtonAssignment, SideButtonKey};
    for action in [
        ButtonProfileExercise::TrialSave,
        ButtonProfileExercise::TrialDiscard,
        ButtonProfileExercise::TrialStale,
    ] {
        exercise_side_button_edit(
            AssignmentLayer::Hypershift,
            SideButtonAssignment::Key(SideButtonKey::A),
            "Key A",
            action,
        );
    }
}

#[cfg(feature = "naga-side-button-write-lab")]
#[test]
fn desktop_side_button_saves_before_apply_and_handles_independent_failures() {
    use razinux_core::ipc::{AssignmentLayer, SideButtonAssignment, SideButtonKey};
    for action in [
        ButtonProfileExercise::Save,
        ButtonProfileExercise::Conflict,
        ButtonProfileExercise::Refused,
    ] {
        exercise_side_button_edit(
            AssignmentLayer::Hypershift,
            SideButtonAssignment::Key(SideButtonKey::A),
            "Key A",
            action,
        );
    }
}

#[cfg(feature = "naga-side-button-write-lab")]
#[test]
fn desktop_side_button_with_shared_modes_requires_verified_bank_readback() {
    use razinux_core::ipc::{AssignmentLayer, SideButtonKey};
    exercise_side_button_edit_with_readback(
        AssignmentLayer::Normal,
        SideButtonKey::Seven.into(),
        "Key 7",
        ButtonProfileExercise::None,
        true,
    );
}

#[cfg(feature = "naga-side-button-write-lab")]
#[test]
fn desktop_side_button_repeat_applies_and_restores_with_shared_mode() {
    use razinux_core::ipc::{AssignmentLayer, SideButtonAssignment, SideButtonClick};
    exercise_side_button_edit_with_readback(
        AssignmentLayer::Hypershift,
        SideButtonAssignment::RepeatClick {
            click: SideButtonClick::Right,
            per_second: std::num::NonZeroU8::new(9).unwrap(),
        },
        "Right click · 9/s",
        ButtonProfileExercise::None,
        true,
    );
}

#[cfg(feature = "naga-side-button-write-lab")]
fn exercise_side_button_edit(
    layer: razinux_core::ipc::AssignmentLayer,
    target: razinux_core::ipc::SideButtonAssignment,
    target_label: &str,
    profile_action: ButtonProfileExercise,
) {
    exercise_side_button_edit_with_readback(layer, target, target_label, profile_action, false);
}

#[cfg(feature = "naga-side-button-editor")]
fn exercise_side_button_edit_with_readback(
    layer: razinux_core::ipc::AssignmentLayer,
    target: razinux_core::ipc::SideButtonAssignment,
    target_label: &str,
    profile_action: ButtonProfileExercise,
    shared_banks: bool,
) {
    use eframe::egui::{
        self, Event, Pos2,
        accesskit::{Action, ActionData, ActionRequest, Node, TreeId},
    };
    use razinux_core::{
        device::{DeviceId, NagaIdentityKey},
        ipc::{
            AssignmentLayer, ButtonAssignmentReport, ButtonAssignmentSample, NagaButton,
            NagaButtonObservation, SideButtonApplyDraft, SideButtonApplyOutcome,
            SideButtonAssignment, SideButtonKey,
        },
        settings::Sensitivity,
        workspace::{
            ImportedMouseProfile, MouseBindingInput, MouseButtonLayer, MouseKeyBinding,
            MouseKeyModifier, MouseSideplate, SavedProfile, Workspace,
        },
    };
    use razinux_gui::{
        ui::{screens::home::HomeAction, state::Route, theme},
        workspace_io::Worker,
    };
    use razinux_service::session::Client;
    use std::{
        collections::BTreeMap,
        sync::{Mutex, atomic::AtomicBool},
    };

    // Mock the inventory boundary. The fixture provider never opens the node.
    let wired_trial = profile_action == ButtonProfileExercise::WiredTrial;
    let sysfs_path = if wired_trial {
        b"/sys/devices/pci0000:00/0000:00:14.0/usb6/6-2".to_vec()
    } else {
        b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec()
    };
    let entry = HidEndpoint {
        association: HidAssociation::Usb {
            handle: UsbConnectionId::new_v4(),
            parent: UsbParent {
                generation: UsbGeneration {
                    sysfs_path,
                    device: 1,
                    inode: 9,
                    changed: 1,
                    changed_ns: 0,
                },
                vendor_id: 0x1532,
                product_id: NAGA_PRO_WIRED_PID,
                product: Some("Razer Naga Pro".into()),
            },
        },
        path: b"/dev/hidraw0".to_vec(),
        vendor_id: 0x1532,
        product_id: NAGA_PRO_WIRED_PID,
        interface: 0,
        transport: HidTransport::Usb,
        product: None,
    };
    let (sideplate, baseline, baseline_label, button, assignment_label) = if wired_trial {
        (
            4,
            SideButtonKey::Five.into(),
            "Key 5",
            NagaButton::Side5,
            "Assignment for Side button 5",
        )
    } else if shared_banks {
        (
            4,
            SideButtonKey::Six.into(),
            "Key 6",
            NagaButton::Side6,
            "Assignment for Side button 6",
        )
    } else {
        (
            3,
            SideButtonAssignment::LeftClick,
            "Left click",
            NagaButton::TwelveSide1,
            "Assignment for Side button 1",
        )
    };
    let edit = SideButtonApplyDraft {
        button,
        layer,
        baseline,
        target,
    };
    let restore = SideButtonApplyDraft {
        button,
        layer,
        baseline: target,
        target: baseline,
    };
    let assignment = Arc::new(Mutex::new(baseline));
    let identity = NagaIdentityKey([4; 32]);
    let alias = Arc::new(AtomicBool::new(false));
    let (applied, edits) = std::sync::mpsc::channel();
    let fixture = Fixture::with_server(
        move |_| Ok(vec![entry.clone()]),
        |server| {
            let reports_alias = alias.clone();
            let readback = assignment.clone();
            let device = assignment.clone();
            let sideplate_probe = assignment.clone();
            server
                .with_naga_identity_reader(move |_, _| Ok(identity))
                .with_naga_button_reader(move |_, _| {
                    let assignment = *readback.lock().unwrap();
                    let aliases = reports_alias.load(Ordering::Acquire);
                    let buttons =
                        NagaButtonObservation::buttons_for_context(NAGA_PRO_WIRED_PID, sideplate)
                            .unwrap();
                    let samples = AssignmentLayer::READBACK_ORDER
                        .into_iter()
                        .flat_map(|requested_layer| {
                            buttons.iter().copied().map(move |observed_button| {
                                let (function_id, data_size, data) = if observed_button
                                    == NagaButton::Primary
                                {
                                    (1, 1, [1, 0, 0, 0, 0])
                                } else {
                                    let observed =
                                        if observed_button == button && requested_layer == layer {
                                            assignment
                                        } else {
                                            SideButtonAssignment::Key(SideButtonKey::Six)
                                        };
                                    match observed {
                                        SideButtonAssignment::Key(key) => {
                                            (2, 2, [0, key as u8, 0, 0, 0])
                                        }
                                        SideButtonAssignment::Chord { key, modifiers } => {
                                            (2, 2, [modifiers.get(), key as u8, 0, 0, 0])
                                        }
                                        SideButtonAssignment::HoldSecondLayer => {
                                            (12, 1, [1, 0, 0, 0, 0])
                                        }
                                        SideButtonAssignment::LeftClick => (1, 1, [1, 0, 0, 0, 0]),
                                        SideButtonAssignment::RightClick => (1, 1, [2, 0, 0, 0, 0]),
                                        SideButtonAssignment::MiddleClick => {
                                            (1, 1, [3, 0, 0, 0, 0])
                                        }
                                        SideButtonAssignment::RepeatClick { click, per_second } => {
                                            let [high, low] =
                                                (1000 / u16::from(per_second.get())).to_be_bytes();
                                            (14, 3, [click as u8, high, low, 0, 0])
                                        }
                                        SideButtonAssignment::Disabled => (0, 0, [0; 5]),
                                    }
                                };
                                ButtonAssignmentSample {
                                    button: observed_button,
                                    requested_layer,
                                    report: ButtonAssignmentReport {
                                        reported_mode: if aliases || shared_banks {
                                            AssignmentLayer::Hypershift.selector()
                                        } else {
                                            requested_layer.selector()
                                        },
                                        function_id,
                                        data_size,
                                        data,
                                    },
                                }
                            })
                        })
                        .collect();
                    Ok(NagaButtonObservation {
                        bank_verified: if wired_trial && !aliases {
                            NagaButton::SIX_KEY_SIDE.to_vec()
                        } else if shared_banks && !aliases {
                            vec![NagaButton::Side6]
                        } else {
                            Vec::new()
                        },
                        wheel_banks: None,
                        profile_button_rows: None,
                        sideplate_status: sideplate,
                        samples,
                    })
                })
                .with_naga_sideplate_reader(move |_, _| {
                    if wired_trial && *sideplate_probe.lock().unwrap() != baseline {
                        Err("The trial input collector holds the device lock".into())
                    } else {
                        Ok(sideplate)
                    }
                })
                .with_side_button_applier(move |_, draft, _| {
                    assert_eq!(draft.button, button);
                    assert_eq!(draft.layer, layer);
                    applied.send(*draft).unwrap();
                    if profile_action == ButtonProfileExercise::Refused {
                        return SideButtonApplyOutcome::BaselineChanged {};
                    }
                    *device.lock().unwrap() = draft.target;
                    SideButtonApplyOutcome::Verified {
                        button: draft.button,
                        layer: draft.layer,
                        assignment: draft.target,
                    }
                })
        },
    );
    let config = fixture.config();
    let workspace = (profile_action != ButtonProfileExercise::None).then(|| {
        let profile_id = DeviceId::new_v4();
        let entry = DeviceId::new_v4();
        let other_entry = DeviceId::new_v4();
        let mouse = ImportedMouseProfile {
            model: "Razer Naga Pro".into(),
            source_product_id: None,
            sensitivity: Some(Sensitivity {
                stages: vec![[800, 800]],
                active: 0,
                separate_xy: false,
            }),
            polling_hz: Some(1000),
            application_profile: None,
            brightness: None,
            smart_dimming: None,
            quick_effect: None,
            performance: None,
            scroll_wheel: None,
            naga_v2_wheel: None,
            sensor: None,
            target: Some(identity),
        };
        let binding = |plate, position, layer, key: SideButtonKey, modifiers| MouseKeyBinding {
            input: MouseBindingInput::Side { plate, position },
            layer,
            hid_usage: key as u8,
            modifiers,
        };
        let twelve = MouseSideplate::TwelveButtons;
        let second = MouseButtonLayer::Second;
        Workspace {
            profiles: vec![SavedProfile {
                id: profile_id,
                name: "Imported buttons".into(),
                description: String::new(),
                devices: BTreeMap::new(),
                device_names: BTreeMap::new(),
                imported_keyboards: Default::default(),
                imported_headsets: Default::default(),
                imported_mats: Default::default(),
                imported_mice: BTreeMap::from([
                    (entry, mouse.clone()),
                    (
                        other_entry,
                        ImportedMouseProfile {
                            brightness: None,
                            smart_dimming: None,
                            performance: None,
                            scroll_wheel: None,
                            naga_v2_wheel: None,
                            sensor: None,
                            target: Some(NagaIdentityKey([5; 32])),
                            ..mouse
                        },
                    ),
                ]),
                mouse_macros: BTreeMap::new(),
                mouse_keys: BTreeMap::from([
                    (
                        entry,
                        vec![
                            binding(twelve, 1, second, SideButtonKey::Seven, vec![]),
                            binding(
                                twelve,
                                1,
                                MouseButtonLayer::Base,
                                SideButtonKey::Nine,
                                vec![],
                            ),
                            binding(
                                MouseSideplate::SixButtons,
                                1,
                                second,
                                SideButtonKey::Eight,
                                vec![],
                            ),
                            binding(
                                twelve,
                                2,
                                second,
                                SideButtonKey::A,
                                vec![MouseKeyModifier::RightShift],
                            ),
                        ],
                    ),
                    (
                        other_entry,
                        vec![binding(twelve, 1, second, SideButtonKey::Zero, vec![])],
                    ),
                ]),
                mouse_buttons: BTreeMap::new(),
                mouse_layer_triggers: BTreeMap::new(),
            }],
            active_profile: Some(profile_id),
            fallback_profile: Some(profile_id),
            ..Workspace::default()
        }
    });
    let generation = workspace.as_ref().map(|workspace| {
        Client::connect(&config.runtime)
            .unwrap()
            .save_workspace(None, workspace)
            .unwrap()
    });
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |view| {
        view.status.phase == InventoryPhase::Ready
    });
    let id = backend.inventory().unwrap().usb_connections().unwrap()[0].handle;
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config.clone());
    if workspace.is_some() {
        app.attach_workspace_store(Box::new(
            Worker::open(config.clone(), Workspace::default()).unwrap(),
        ));
    }
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    let frame = |app: &mut DesktopApp, events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                events,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
        output.platform_output.accesskit_update.unwrap().nodes
    };
    let wait_node = |app: &mut DesktopApp, context: &str, predicate: &dyn Fn(&Node) -> bool| {
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            let nodes = frame(app, vec![]);
            if let Some((id, _)) = nodes.iter().find(|(_, node)| predicate(node)) {
                break *id;
            }
            assert!(
                Instant::now() < until,
                "missing {context}: {:?}",
                nodes
                    .iter()
                    .filter(|(_, node)| node.role() == egui::Role::ComboBox
                        || node.supports_action(Action::Click))
                    .map(|(_, node)| (node.role(), node.label(), node.value()))
                    .collect::<Vec<_>>(),
            );
            thread::sleep(Duration::from_millis(5));
        }
    };
    let click = |app: &mut DesktopApp, id| {
        frame(
            app,
            vec![Event::AccessKitActionRequest(ActionRequest {
                action: Action::Click,
                data: None,
                target_node: id,
                target_tree: TreeId::ROOT,
            })],
        );
    };
    let button = |app: &mut DesktopApp, label| {
        wait_node(app, label, &|node| {
            node.role() == egui::Role::Button && node.label() == Some(label)
        })
    };
    let wait_notice = |app: &mut DesktopApp, title: &str| {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !app.notices.items.iter().any(|notice| notice.title == title) {
            frame(app, vec![]);
            assert!(Instant::now() < deadline, "missing notice {title}");
            thread::sleep(Duration::from_millis(5));
        }
    };
    let centre = |app: &mut DesktopApp, id| {
        let nodes = frame(app, vec![]);
        let bounds = nodes
            .iter()
            .find(|(candidate, _)| *candidate == id)
            .and_then(|(_, node)| node.bounds())
            .expect("pointer target bounds");
        Pos2::new(
            ((bounds.x0 + bounds.x1) / 2.) as f32,
            ((bounds.y0 + bounds.y1) / 2.) as f32,
        )
    };
    let pointer_click = |app: &mut DesktopApp, id| {
        let pos = centre(app, id);
        frame(app, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                vec![Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
        }
    };
    let choose = |app: &mut DesktopApp, old, new| {
        let combo = wait_node(app, old, &|node| {
            node.role() == egui::Role::ComboBox
                && node.label() == Some(assignment_label)
                && node.value() == Some(old)
                && !node.is_disabled()
        });
        if shared_banks {
            pointer_click(app, combo);
            let options = frame(app, vec![]);
            assert!(
                !options
                    .iter()
                    .any(|(_, node)| matches!(node.label(), Some("Keyboard key…" | "Disabled")))
            );
            if wired_trial {
                assert!(!options.iter().any(|(_, node)| matches!(
                    node.label(),
                    Some("Turbo…" | "Hold for second layer")
                )));
            }
        } else {
            pointer_click(app, combo);
        }
        let selecting_chord =
            new == target_label && matches!(target, SideButtonAssignment::Chord { .. });
        let selecting_repeat =
            new == target_label && matches!(target, SideButtonAssignment::RepeatClick { .. });
        let selecting_saved = profile_action == ButtonProfileExercise::Stage && new == target_label;
        let selecting_profile_edit = new == target_label
            && !matches!(
                profile_action,
                ButtonProfileExercise::None
                    | ButtonProfileExercise::Stage
                    | ButtonProfileExercise::WiredTrial
            );
        let choice = if selecting_repeat {
            "Turbo…"
        } else if selecting_chord || selecting_saved || selecting_profile_edit {
            "Keyboard key…"
        } else {
            new
        };
        let option = wait_node(app, choice, &|node| {
            node.role() != egui::Role::ComboBox
                && node.label().or(node.value()) == Some(choice)
                && node.supports_action(Action::Click)
        });
        if shared_banks && !selecting_repeat {
            click(app, option);
            frame(
                app,
                vec![Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
        } else {
            pointer_click(app, option);
        }
        if selecting_repeat {
            let rate = wait_node(app, "Clicks per second", &|node| {
                node.role() == egui::Role::Slider && node.label() == Some("Clicks per second")
            });
            frame(
                app,
                vec![Event::AccessKitActionRequest(ActionRequest {
                    action: Action::SetValue,
                    data: Some(ActionData::NumericValue(9.0)),
                    target_node: rate,
                    target_tree: TreeId::ROOT,
                })],
            );
            assert!(edits.try_recv().is_err());
            let accept = button(app, "Done");
            click(app, accept);
        } else if selecting_profile_edit {
            let accept = button(app, "Choose key");
            click(app, accept);
        } else if selecting_saved {
            let saved = button(app, "Use saved key 7");
            click(app, saved);
            assert!(edits.try_recv().is_err());
            let accept = button(app, "Choose key");
            click(app, accept);
        } else if selecting_chord {
            let key_code = wait_node(app, "Key code", &|node| {
                node.role() == egui::Role::ComboBox && node.label() == Some("Key code")
            });
            pointer_click(app, key_code);
            let key = wait_node(app, "Key B", &|node| {
                node.label() == Some("Key B") && node.supports_action(Action::Click)
            });
            pointer_click(app, key);
            for name in ["Left Control", "Right Shift"] {
                let modifier = wait_node(app, name, &|node| {
                    node.label() == Some(name) && node.supports_action(Action::Click)
                });
                pointer_click(app, modifier);
            }
            let accept = button(app, "Choose key");
            click(app, accept);
        }
    };
    let choose_layer = |app: &mut DesktopApp, label| {
        let tab = wait_node(app, label, &|node| {
            node.role() == egui::Role::RadioButton
                && node.label() == Some(label)
                && !node.is_disabled()
        });
        pointer_click(app, tab);
    };
    if let Some(workspace) = &workspace {
        wait_node(&mut app, "loaded button profile", &|node| {
            node.label() == Some("Active profile") && node.value() == Some("Imported buttons")
        });
        assert_eq!(&app.workspace, workspace);
    }
    app.navigate(Route::NativeButtons(id));
    let before = frame(&mut app, vec![]);
    assert!(
        !before
            .iter()
            .any(|(_, node)| node.role() == egui::Role::ComboBox
                && node.label() == Some(assignment_label))
    );
    app.home_action(HomeAction::ReadAssignments(id));
    wait_node(&mut app, "Side button 1", &|node| {
        node.label().or(node.value()) == Some("Side button 1")
    });
    if shared_banks {
        let pos = Pos2::new(1150., 480.);
        frame(&mut app, vec![Event::PointerMoved(pos)]);
        frame(
            &mut app,
            vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0., -400.),
                source: egui::MouseWheelSource::Wheel,
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        for _ in 0..15 {
            frame(&mut app, vec![]);
        }
    }
    if layer == AssignmentLayer::Hypershift {
        choose_layer(&mut app, "Second layer");
    }
    let nodes = frame(&mut app, vec![]);
    assert_eq!(
        nodes
            .iter()
            .filter(|(_, node)| node.role() == egui::Role::ComboBox
                && node
                    .label()
                    .is_some_and(|label| label.starts_with("Assignment for Side button")))
            .count(),
        if wired_trial {
            6
        } else if shared_banks {
            1
        } else {
            12
        },
    );

    choose(&mut app, baseline_label, target_label);
    let discard = button(&mut app, "Discard");
    let nodes = frame(&mut app, vec![]);
    if !shared_banks {
        assert!(
            nodes
                .iter()
                .any(|(_, node)| node.role() == egui::Role::ComboBox
                    && node.label() == Some("Assignment for Side button 2")
                    && node.is_disabled())
        );
    }
    assert!(nodes.iter().any(|(_, node)| {
        node.role() == egui::Role::RadioButton
            && node.label() == Some("Base layer")
            && node.is_disabled()
    }));
    assert!(edits.try_recv().is_err());
    click(&mut app, discard);
    let nodes = frame(&mut app, vec![]);
    assert!(
        !nodes
            .iter()
            .any(|(_, node)| node.label() == Some("Apply to device"))
    );

    choose(&mut app, baseline_label, target_label);
    let save = matches!(
        profile_action,
        ButtonProfileExercise::Save
            | ButtonProfileExercise::Conflict
            | ButtonProfileExercise::Refused
    );
    let label = if save {
        "Save to profile"
    } else {
        "Apply to device"
    };
    let apply = button(&mut app, label);
    assert!(edits.try_recv().is_err());
    if profile_action == ButtonProfileExercise::Conflict {
        let mut newer = workspace.clone().unwrap();
        newer.profiles[0].description = "Independent edit".into();
        let mut client = Client::connect(&config.runtime).unwrap();
        let newer_generation = client.save_workspace(generation, &newer).unwrap();
        click(&mut app, apply);
        wait_notice(&mut app, "Could not save workspace");
        let snapshot = client.load_workspace().unwrap().unwrap();
        assert_eq!(snapshot.generation, newer_generation);
        assert_eq!(snapshot.workspace, newer);
        assert!(edits.try_recv().is_err());
        assert_eq!(*assignment.lock().unwrap(), baseline);
        return;
    }
    click(&mut app, apply);
    if save {
        wait_notice(&mut app, "Assignment saved to profile");
    }
    assert_eq!(edits.recv_timeout(Duration::from_secs(2)).unwrap(), edit);
    let verify_saved_workspace = |app: &DesktopApp, with_edited_key: bool| {
        if let Some((mut workspace, mut generation)) = workspace.clone().zip(generation) {
            if with_edited_key {
                let profile = &mut workspace.profiles[0];
                let entry = profile.bound_naga_entry(identity).unwrap();
                profile.mouse_keys.get_mut(&entry).unwrap()[0].hid_usage = SideButtonKey::A as u8;
                generation += 1;
            }
            let saved = Client::connect(&config.runtime)
                .unwrap()
                .load_workspace()
                .unwrap()
                .unwrap();
            assert_eq!(app.workspace, workspace);
            assert_eq!(saved.workspace, workspace);
            assert_eq!(saved.generation, generation);
        }
    };
    verify_saved_workspace(&app, save);
    if wired_trial {
        wait_notice(&mut app, "Assignment applied");
        button(&mut app, "Discard");
        // Cross the normal background probe interval while the collector is busy.
        let until = Instant::now() + Duration::from_millis(5300);
        while Instant::now() < until {
            frame(&mut app, vec![]);
            thread::sleep(Duration::from_millis(20));
        }
        let discard = button(&mut app, "Discard");
        let nodes = frame(&mut app, vec![]);
        assert!(
            !nodes
                .iter()
                .any(|(_, node)| node.label() == Some("Save to profile"))
        );
        click(&mut app, discard);
        assert_eq!(edits.recv_timeout(Duration::from_secs(2)).unwrap(), restore);
        wait_notice(&mut app, "Previous assignment restored");
        verify_saved_workspace(&app, false);
        assert_eq!(*assignment.lock().unwrap(), baseline);
        assert!(edits.try_recv().is_err());
        return;
    }
    if profile_action == ButtonProfileExercise::Refused {
        wait_notice(&mut app, "Stored assignment changed");
        assert!(app.notices.items.iter().any(|notice| {
            notice
                .message
                .contains("The assignment is saved in the profile.")
        }));
        assert_eq!(*assignment.lock().unwrap(), baseline);
        return;
    }

    let trial = matches!(
        profile_action,
        ButtonProfileExercise::TrialSave
            | ButtonProfileExercise::TrialDiscard
            | ButtonProfileExercise::TrialStale
    );
    if trial {
        let save_key = wait_node(&mut app, "applied key ready to save", &|node| {
            node.label() == Some("Save to profile") && !node.is_disabled()
        });
        let nodes = frame(&mut app, vec![]);
        assert!(nodes.iter().any(|(_, node)| {
            node.label().or(node.value()) == Some("Applied, not saved to Imported buttons")
        }));
        assert!(
            !nodes
                .iter()
                .any(|(_, node)| node.label() == Some("Apply to device"))
        );
        verify_saved_workspace(&app, false);
        match profile_action {
            ButtonProfileExercise::TrialSave => {
                click(&mut app, save_key);
                wait_notice(&mut app, "Assignment saved to profile");
                verify_saved_workspace(&app, true);
                assert!(edits.try_recv().is_err());
            }
            ButtonProfileExercise::TrialDiscard => {
                let discard = button(&mut app, "Discard");
                click(&mut app, discard);
                assert_eq!(edits.recv_timeout(Duration::from_secs(2)).unwrap(), restore);
                wait_notice(&mut app, "Previous assignment restored");
                verify_saved_workspace(&app, false);
                assert_eq!(*assignment.lock().unwrap(), baseline);
                assert!(edits.try_recv().is_err());
                return;
            }
            ButtonProfileExercise::TrialStale => {
                *assignment.lock().unwrap() = SideButtonAssignment::Key(SideButtonKey::B);
                app.home_action(HomeAction::ReadAssignments(id));
                wait_node(&mut app, "externally changed assignment", &|node| {
                    node.label() == Some(assignment_label)
                        && node.value() == Some("Key B")
                        && !node.is_disabled()
                });
                let nodes = frame(&mut app, vec![]);
                assert!(
                    !nodes
                        .iter()
                        .any(|(_, node)| node.label() == Some("Save to profile"))
                );
                verify_saved_workspace(&app, false);
                assert!(edits.try_recv().is_err());
                return;
            }
            _ => unreachable!("trial exercises only"),
        }
    }

    let (active_tab, other_tab) = match layer {
        AssignmentLayer::Normal => ("Base layer", "Second layer"),
        AssignmentLayer::Hypershift => ("Second layer", "Base layer"),
    };
    choose_layer(&mut app, other_tab);
    wait_node(&mut app, "unchanged other-layer key", &|node| {
        node.role() == egui::Role::ComboBox
            && node.label() == Some(assignment_label)
            && node.value() == Some("Key 6")
    });
    choose_layer(&mut app, active_tab);
    let apply = if matches!(target, SideButtonAssignment::RepeatClick { .. }) {
        let discard = button(&mut app, "Discard");
        assert!(
            frame(&mut app, vec![])
                .iter()
                .any(|(_, node)| { node.label().or(node.value()) == Some("Assignment verified") })
        );
        discard
    } else {
        choose(&mut app, target_label, baseline_label);
        button(&mut app, "Apply to device")
    };
    assert!(edits.try_recv().is_err());
    click(&mut app, apply);
    assert_eq!(edits.recv_timeout(Duration::from_secs(2)).unwrap(), restore,);
    wait_node(&mut app, "restored assignment", &|node| {
        node.role() == egui::Role::ComboBox
            && node.label() == Some(assignment_label)
            && node.value() == Some(baseline_label)
            && !node.is_disabled()
    });
    verify_saved_workspace(
        &app,
        save || profile_action == ButtonProfileExercise::TrialSave,
    );
    assert_eq!(*assignment.lock().unwrap(), baseline);

    alias.store(true, Ordering::Release);
    app.navigate(Route::NativePerformance(id));
    app.navigate(Route::NativeButtons(id));
    app.home_action(HomeAction::ReadAssignments(id));
    wait_node(&mut app, "aliased report", &|node| {
        node.label().or(node.value()) == Some("Key 6 · Mode 1")
    });
    let aliased = frame(&mut app, vec![]);
    assert!(!aliased.iter().any(|(_, node)| {
        node.role() == egui::Role::ComboBox
            && node
                .label()
                .is_some_and(|label| label.starts_with("Assignment for"))
    }));
    assert!(edits.try_recv().is_err());
}

#[test]
fn gear_groups_only_a_mutually_unique_naga_pair_and_keeps_both_interfaces() {
    use eframe::egui;
    use razinux_core::ipc::NagaConnectionObservation;
    use razinux_gui::ui::{screens::home::HomeAction, state::Route, theme};

    let connections = vec![
        naga_control(NAGA_PRO_RECEIVER_PID, 1),
        naga_control(NAGA_PRO_WIRED_PID, 2),
        naga_control(NAGA_PRO_WIRED_PID, 3),
    ];
    let ambiguity = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let ambiguous = ambiguity.clone();
    let comparisons = Arc::new(AtomicUsize::new(0));
    let observed = comparisons.clone();
    let fixture = Fixture::with_server(
        move |_| Ok(connections.clone()),
        |server| {
            server
                .with_naga_receiver_link_reader(|_, _, _| {
                    Ok(razinux_core::ipc::NagaReceiverObservation {
                        link: 1,
                        firmware: None,
                    })
                })
                .with_naga_connection_reader(move |wired, receiver, _| {
                    assert_eq!(receiver.parent.product_id, NAGA_PRO_RECEIVER_PID);
                    observed.fetch_add(1, Ordering::Release);
                    if wired.parent.generation.inode == 2 || ambiguous.load(Ordering::Acquire) {
                        Ok(NagaConnectionObservation::MatchingSerials)
                    } else {
                        Ok(NagaConnectionObservation::DifferentSerials)
                    }
                })
        },
    );
    let config = fixture.config();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |v| v.status.phase == InventoryPhase::Ready);
    let primary = backend
        .inventory()
        .unwrap()
        .usb_connections()
        .unwrap()
        .into_iter()
        .find(|connection| connection.parent.generation.inode == 2)
        .unwrap()
        .handle;
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config);
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    let render = |app: &mut DesktopApp, events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                events,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
        output
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let wait_for = |app: &mut DesktopApp, predicate: &dyn Fn(&[String]) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let labels = render(app, vec![]);
            if predicate(&labels) {
                break;
            }
            assert!(Instant::now() < deadline, "{labels:?}");
            thread::sleep(Duration::from_millis(5));
        }
    };
    let click = |app: &mut DesktopApp, widget| {
        render(app, vec![]);
        render(app, vec![]);
        let point = ctx.read_response(widget).unwrap().rect.center();
        for pressed in [true, false] {
            render(
                app,
                vec![
                    egui::Event::PointerMoved(point),
                    egui::Event::PointerButton {
                        pos: point,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
    };
    wait_for(&mut app, &|labels| {
        comparisons.load(Ordering::Acquire) >= 2
            && labels.iter().filter(|label| *label == "Configure").count() == 2
            && !labels.iter().any(|label| label == "Mouse linked")
    });
    click(&mut app, egui::Id::unique(("native-usb-details", primary)));
    wait_for(&mut app, &|labels| {
        labels
            .iter()
            .any(|label| label.contains("1532:0090 · Wireless dongle"))
            && labels.iter().any(|label| label.contains("/dev/fixture-1"))
    });
    click(&mut app, egui::Id::unique(("native-configure", primary)));
    wait_for(&mut app, &|labels| {
        labels.iter().any(|label| label == "Refresh performance")
    });
    assert_eq!(app.route, Route::NativePerformance(primary));

    ambiguity.store(true, Ordering::Release);
    app.home_action(HomeAction::Back);
    app.home_action(HomeAction::Rescan);
    wait_for(&mut app, &|labels| {
        comparisons.load(Ordering::Acquire) >= 4
            && labels.iter().any(|label| label == "Mouse linked")
            && labels.iter().filter(|label| *label == "Configure").count() == 3
    });
}

#[cfg(feature = "naga-onboard-profile-write-lab")]
#[test]
fn desktop_onboard_selection_requires_apply_and_reads_back_the_selected_slot() {
    use eframe::egui::{self, Event, Pos2, accesskit::Node};
    use razinux_core::ipc::{
        NagaOnboardObservation, OnboardApplyDraft, OnboardApplyOutcome, ProfileListObservation,
    };
    use razinux_gui::ui::{screens::home::HomeAction, state::Route, theme};
    use std::sync::atomic::AtomicU8;

    let entry = HidEndpoint {
        association: HidAssociation::Usb {
            handle: UsbConnectionId::new_v4(),
            parent: UsbParent {
                generation: UsbGeneration {
                    sysfs_path: b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec(),
                    device: 1,
                    inode: 9,
                    changed: 1,
                    changed_ns: 0,
                },
                vendor_id: 0x1532,
                product_id: NAGA_PRO_WIRED_PID,
                product: Some("Razer Naga Pro".into()),
            },
        },
        path: b"/dev/hidraw0".to_vec(),
        vendor_id: 0x1532,
        product_id: NAGA_PRO_WIRED_PID,
        interface: 0,
        transport: HidTransport::Usb,
        product: Some("Razer Naga Pro".into()),
    };
    let active = Arc::new(AtomicU8::new(1));
    let (applied, writes) = std::sync::mpsc::channel();
    let (release_first, finish_first) = std::sync::mpsc::channel();
    let finish_first = std::sync::Mutex::new(finish_first);
    let fixture = Fixture::with_server(
        move |_| Ok(vec![entry.clone()]),
        |server| {
            let read = active.clone();
            server
                .with_naga_onboard_reader(move |_, _| {
                    Ok(NagaOnboardObservation {
                        firmware: [2, 1],
                        extended_firmware: None,
                        active_id: read.load(Ordering::Acquire),
                        count: 2,
                        capacity: Some(5),
                        profiles: ProfileListObservation {
                            reported_total: 5,
                            returned: vec![1, 2],
                        },
                    })
                })
                .with_onboard_applier(move |_, draft, _| {
                    assert_eq!(active.swap(draft.target, Ordering::AcqRel), draft.baseline);
                    applied.send(*draft).unwrap();
                    if draft.target == 2 {
                        finish_first
                            .lock()
                            .unwrap()
                            .recv_timeout(Duration::from_secs(5))
                            .unwrap();
                    }
                    OnboardApplyOutcome::Verified {
                        active_id: draft.target,
                    }
                })
        },
    );
    let config = fixture.config();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |view| {
        view.status.phase == InventoryPhase::Ready
    });
    let id = backend.inventory().unwrap().usb_connections().unwrap()[0].handle;
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config);
    app.navigate(Route::NativeDevice(id));

    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    let frame = |app: &mut DesktopApp, events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                events,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
        output.platform_output.accesskit_update.unwrap().nodes
    };
    let click = |app: &mut DesktopApp, label: &str, predicate: &dyn Fn(&Node) -> bool| {
        let until = Instant::now() + Duration::from_secs(5);
        let bounds = loop {
            let nodes = frame(app, vec![]);
            if let Some(bounds) = nodes
                .iter()
                .find(|(_, node)| predicate(node))
                .and_then(|(_, node)| node.bounds())
            {
                break bounds;
            }
            assert!(Instant::now() < until, "Missing control {label}");
            thread::sleep(Duration::from_millis(10));
        };
        let pos = Pos2::new(
            ((bounds.x0 + bounds.x1) / 2.) as f32,
            ((bounds.y0 + bounds.y1) / 2.) as f32,
        );
        frame(app, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                vec![Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
        }
    };
    let choose = |app: &mut DesktopApp, current, target| {
        click(app, current, &|node| {
            node.role() == egui::Role::ComboBox
                && node.value() == Some(current)
                && !node.is_disabled()
        });
        click(app, target, &|node| {
            node.role() != egui::Role::ComboBox && node.label().or(node.value()) == Some(target)
        });
    };
    let button = |app: &mut DesktopApp, label| {
        click(app, label, &|node| {
            node.role() == egui::Role::Button && node.label() == Some(label) && !node.is_disabled()
        })
    };

    assert!(
        frame(&mut app, vec![])
            .iter()
            .all(|(_, node)| node.label() != Some("On-board profile"))
    );
    app.home_action(HomeAction::ReadOnboard(id));
    choose(&mut app, "Profile 1", "Profile 2");
    assert!(writes.try_recv().is_err());
    button(&mut app, "Discard");
    assert!(writes.try_recv().is_err());
    choose(&mut app, "Profile 1", "Profile 2");
    button(&mut app, "Apply to device");
    assert_eq!(
        writes.recv_timeout(Duration::from_secs(5)).unwrap(),
        OnboardApplyDraft {
            baseline: 1,
            target: 2
        }
    );
    assert!(frame(&mut app, vec![]).iter().any(|(_, node)| {
        node.role() == egui::Role::ComboBox
            && node.value() == Some("Profile 2")
            && node.is_disabled()
    }));
    release_first.send(()).unwrap();
    choose(&mut app, "Profile 2", "Profile 1");
    assert!(writes.try_recv().is_err());
    button(&mut app, "Apply to device");
    assert_eq!(
        writes.recv_timeout(Duration::from_secs(5)).unwrap(),
        OnboardApplyDraft {
            baseline: 2,
            target: 1
        }
    );
}

#[test]
fn desktop_saves_naga_lift_off_without_a_connected_mouse() {
    use eframe::egui::{
        self,
        accesskit::{Action, ActionRequest, Node, NodeId, Toggled, TreeId},
    };
    use razinux_core::{
        settings::{LiftOff, Sensor},
        workspace::{ImportConflict, ProfileBundle},
    };
    use razinux_gui::{
        ui::{state::Route, theme},
        workspace_io::Worker,
    };
    use razinux_service::session::Client;

    let fixture = Fixture::new(|_| Ok(Vec::new()));
    let config = fixture.config();
    let mut baseline = Workspace::default();
    let bundle = ProfileBundle::naga_default_profile("Lift-off test".into());
    let device = *bundle.profile.imported_mice.first_key_value().unwrap().0;
    let profile = baseline
        .import_profile(bundle, ImportConflict::KeepBoth)
        .unwrap();
    let viper = ProfileBundle::viper_mini_default_profile("Viper control".into());
    let viper_device = *viper.profile.imported_mice.first_key_value().unwrap().0;
    let viper_profile = baseline
        .import_profile(viper, ImportConflict::KeepBoth)
        .unwrap();

    let mut client = Client::connect(&config.runtime).unwrap();
    let generation = client.save_workspace(None, &baseline).unwrap();
    let make_app = || {
        let mut app = DesktopApp::native(Box::new(NativeBackend::connect(config.clone()).unwrap()));
        app.attach_workspace_store(Box::new(
            Worker::open(config.clone(), Workspace::default()).unwrap(),
        ));
        app
    };
    let mut app = make_app();
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    let frame = |app: &mut DesktopApp, events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                events,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
        output.platform_output.accesskit_update.unwrap().nodes
    };
    fn labelled<'a>(nodes: &'a [(NodeId, Node)], name: &str) -> Option<&'a (NodeId, Node)> {
        nodes.iter().find(|(_, node)| node.label() == Some(name))
    }
    let click = |app: &mut DesktopApp, name: &str| {
        let nodes = frame(app, Vec::new());
        let (target_node, control) =
            labelled(&nodes, name).unwrap_or_else(|| panic!("Missing {name}"));
        assert!(!control.is_disabled(), "{name} is disabled");
        frame(
            app,
            vec![egui::Event::AccessKitActionRequest(ActionRequest {
                action: Action::Click,
                data: None,
                target_node: *target_node,
                target_tree: TreeId::ROOT,
            })],
        );
    };
    let settle = |app: &mut DesktopApp| {
        let until = Instant::now() + Duration::from_secs(5);
        while app.workspace_busy() {
            frame(app, Vec::new());
            assert!(Instant::now() < until, "Workspace operation timed out");
            thread::sleep(Duration::from_millis(5));
        }
    };
    settle(&mut app);
    app.navigate(Route::SavedMousePerformance(viper_profile, viper_device));
    assert!(labelled(&frame(&mut app, Vec::new()), "Asymmetric cut-off").is_none());
    app.navigate(Route::SavedMousePerformance(profile, device));
    let nodes = frame(&mut app, Vec::new());
    assert!(
        labelled(&nodes, "Asymmetric cut-off")
            .unwrap()
            .1
            .is_disabled()
    );

    click(&mut app, "High");
    click(&mut app, "Asymmetric cut-off");
    let nodes = frame(&mut app, Vec::new());
    assert!(labelled(&nodes, "Apply to device").unwrap().1.is_disabled());
    assert_eq!(
        client.load_workspace().unwrap().unwrap().generation,
        generation
    );
    click(&mut app, "Discard");
    assert!(
        labelled(&frame(&mut app, Vec::new()), "Asymmetric cut-off")
            .unwrap()
            .1
            .is_disabled()
    );

    click(&mut app, "Medium");
    click(&mut app, "Asymmetric cut-off");
    click(&mut app, "Save to profile");
    settle(&mut app);
    let snapshot = client.load_workspace().unwrap().unwrap();
    let saved = Sensor {
        lift_off: LiftOff::Medium,
        asymmetric_cutoff: true,
    };
    let mut expected = baseline;
    let saved_mouse = expected
        .profiles
        .iter_mut()
        .find(|entry| entry.id == profile)
        .unwrap();
    saved_mouse.imported_mice.get_mut(&device).unwrap().sensor = Some(saved);
    assert!(snapshot.generation > generation);
    assert_eq!(snapshot.workspace, expected);

    let mut reopened = make_app();
    settle(&mut reopened);
    reopened.navigate(Route::SavedMousePerformance(profile, device));
    let nodes = frame(&mut reopened, Vec::new());
    assert_eq!(
        labelled(&nodes, "Medium").unwrap().1.toggled(),
        Some(Toggled::True)
    );
    assert_eq!(
        labelled(&nodes, "Asymmetric cut-off").unwrap().1.toggled(),
        Some(Toggled::True)
    );
}

#[cfg(all(feature = "naga-dpi-write-lab", feature = "naga-polling-write-lab"))]
#[test]
fn desktop_saved_performance_applies_each_draft_after_explicit_confirmation() {
    use eframe::egui::{
        self,
        accesskit::{Action, ActionRequest, NodeId, TreeId},
    };
    use razinux_core::{
        ipc::{
            DpiApplyChange, DpiApplyDraft, DpiApplyOutcome, DpiObservation, DpiStage, DpiStageBank,
            NagaIdentityKey, PollingApplyDraft, PollingApplyOutcome, PollingRate,
        },
        settings::Sensitivity,
        workspace::{ImportedMouseProfile, SavedProfile},
    };
    use razinux_gui::{
        ui::{screens::home::HomeAction, state::Route, theme},
        workspace_io::Worker,
    };
    use razinux_service::session::Client;
    use std::{collections::BTreeMap, sync::Mutex};

    // Replay the observed wired interface and dummy USB parent. The providers
    // are software callbacks and never open a host device.
    let mut primary = naga_control(NAGA_PRO_WIRED_PID, 1);
    let HidAssociation::Usb { parent, .. } = &mut primary.association else {
        unreachable!("wired fixture");
    };
    parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec();
    let mut other = naga_control(NAGA_PRO_WIRED_PID, 2);
    let HidAssociation::Usb { parent, .. } = &mut other.association else {
        unreachable!("wired fixture");
    };
    parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb1/1-2".to_vec();
    let candidates = vec![primary, other];

    let identity = NagaIdentityKey([4; 32]);
    let levels = [400, 800, 1600, 3200, 6400];
    let bank = DpiStageBank {
        class_id: 1,
        active_stage: 3,
        stages: levels
            .into_iter()
            .zip(1..)
            .map(|(dpi, id)| DpiStage {
                id,
                x: dpi,
                y: dpi,
                z: 0,
            })
            .collect(),
        padding_bytes: 42,
    };
    let observation = Arc::new(Mutex::new(DpiObservation {
        firmware: [2, 1],
        mode: [0, 0],
        bank: bank.clone(),
        profile_one_polling_rate: Some(PollingRate::Hz500),
        #[cfg(feature = "naga-dpi-wired")]
        wired_dpi_ready: false,
        device_polling_rate: None,
    }));
    let (send_dpi, dpi) = std::sync::mpsc::channel();
    let (send_polling, polling) = std::sync::mpsc::channel();
    let fixture = Fixture::with_server(
        move |_| Ok(candidates.clone()),
        |server| {
            let readback = observation.clone();
            let sensitivity_device = observation.clone();
            let polling_device = observation.clone();
            server
                .with_naga_identity_reader(move |selected, _| {
                    Ok(if selected.parent.generation.inode == 1 {
                        identity
                    } else {
                        NagaIdentityKey([5; 32])
                    })
                })
                .with_dpi_reader(move |_, _| Ok(readback.lock().unwrap().clone()))
                .with_dpi_applier(move |selected, draft, _| {
                    assert_eq!(selected.parent.generation.inode, 1);
                    let mut state = sensitivity_device.lock().unwrap();
                    assert_eq!(state.bank, draft.baseline);
                    let DpiApplyChange::StageBank { active, stages } = &draft.change else {
                        panic!("expected an imported DPI bank");
                    };
                    state.bank.active_stage = (*active + 1) as u8;
                    state.bank.stages = stages
                        .iter()
                        .zip(1..)
                        .map(|(&[x, y], id)| DpiStage { id, x, y, z: 0 })
                        .collect();
                    send_dpi.send(draft.clone()).unwrap();
                    DpiApplyOutcome::Verified {
                        bank: state.bank.clone(),
                    }
                })
                .with_polling_applier(move |selected, draft, _| {
                    assert_eq!(selected.parent.generation.inode, 1);
                    let mut state = polling_device.lock().unwrap();
                    assert_eq!(state.profile_one_polling_rate, Some(draft.baseline));
                    state.profile_one_polling_rate = Some(draft.target);
                    send_polling.send(*draft).unwrap();
                    PollingApplyOutcome::Verified { rate: draft.target }
                })
        },
    );
    let config = fixture.config();
    let profile = DeviceId::new_v4();
    let workspace = Workspace {
        profiles: vec![SavedProfile {
            id: profile,
            name: "Imported performance".into(),
            description: String::new(),
            devices: BTreeMap::new(),
            device_names: BTreeMap::new(),
            imported_keyboards: Default::default(),
            imported_headsets: Default::default(),
            imported_mats: Default::default(),
            imported_mice: BTreeMap::from([(
                DeviceId::new_v4(),
                ImportedMouseProfile {
                    model: "Razer Naga Pro".into(),
                    source_product_id: None,
                    sensitivity: Some(Sensitivity {
                        stages: vec![[400, 450], [1700, 1750], [3100, 3150]],
                        active: 1,
                        separate_xy: true,
                    }),
                    polling_hz: Some(1000),
                    application_profile: None,
                    brightness: None,
                    smart_dimming: None,
                    quick_effect: None,
                    performance: None,
                    scroll_wheel: None,
                    naga_v2_wheel: None,
                    sensor: None,
                    target: Some(identity),
                },
            )]),
            mouse_macros: BTreeMap::new(),
            mouse_keys: BTreeMap::new(),
            mouse_buttons: BTreeMap::new(),
            mouse_layer_triggers: BTreeMap::new(),
        }],
        active_profile: Some(profile),
        fallback_profile: Some(profile),
        ..Workspace::default()
    };
    let mut client = Client::connect(&config.runtime).unwrap();
    let generation = client.save_workspace(None, &workspace).unwrap();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |view| {
        view.status.phase == InventoryPhase::Ready
    });
    let connections = backend.inventory().unwrap().usb_connections().unwrap();
    let handle = |inode| {
        connections
            .iter()
            .find(|it| it.parent.generation.inode == inode)
            .unwrap()
            .handle
    };
    let (primary, other) = (handle(1), handle(2));
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config.clone());
    app.attach_workspace_store(Box::new(
        Worker::open(config, Workspace::default()).unwrap(),
    ));
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    let painted_labels = std::cell::RefCell::new(Vec::new());
    let frame = |app: &mut DesktopApp, events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                events,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
        *painted_labels.borrow_mut() = output
            .shapes
            .iter()
            .filter_map(|shape| {
                if let egui::Shape::Text(text) = &shape.shape {
                    Some(text.galley.text().to_owned())
                } else {
                    None
                }
            })
            .collect();
        output.platform_output.accesskit_update.unwrap().nodes
    };
    let node = |nodes: &[(NodeId, egui::accesskit::Node)], label| {
        nodes
            .iter()
            .find(|(_, node)| node.label() == Some(label))
            .map(|(id, _)| *id)
    };
    let wait_nodes = |app: &mut DesktopApp, label| {
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            let nodes = frame(app, vec![]);
            if node(&nodes, label).is_some() {
                break nodes;
            }
            assert!(
                Instant::now() < until,
                "missing {label}; observed {:?}",
                nodes
                    .iter()
                    .filter_map(|(_, node)| node.label())
                    .collect::<Vec<_>>(),
            );
            thread::sleep(Duration::from_millis(5));
        }
    };
    let click = |app: &mut DesktopApp, label| {
        let nodes = wait_nodes(app, label);
        frame(
            app,
            vec![egui::Event::AccessKitActionRequest(ActionRequest {
                action: Action::Click,
                data: None,
                target_node: node(&nodes, label).unwrap(),
                target_tree: TreeId::ROOT,
            })],
        );
    };
    let stage_dpi = "Stage saved DPI";
    let stage_rate = "Stage saved rate";
    let apply = "Apply to device";
    let assert_unwritten = || {
        assert!(dpi.try_recv().is_err());
        assert!(polling.try_recv().is_err());
    };

    let until = Instant::now() + Duration::from_secs(5);
    while app.workspace_busy() {
        frame(&mut app, vec![]);
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(app.workspace, workspace, "{:?}", app.workspace_error());
    app.navigate(Route::NativePerformance(other));
    app.home_action(HomeAction::ReadSensitivity(other));
    let wrong = wait_nodes(&mut app, "Stage 3 sensitivity");
    assert!(node(&wrong, stage_dpi).is_none());
    assert!(node(&wrong, stage_rate).is_none());
    assert_unwritten();

    app.navigate(Route::NativePerformance(primary));
    app.home_action(HomeAction::ReadSensitivity(primary));
    wait_nodes(&mut app, stage_dpi);
    click(&mut app, stage_dpi);
    wait_nodes(&mut app, apply);
    assert!(
        painted_labels
            .borrow()
            .iter()
            .any(|label| label == "Saved DPI draft")
    );
    assert!(
        painted_labels
            .borrow()
            .iter()
            .any(|label| label == "1700 × 1750")
    );
    assert_unwritten();
    click(&mut app, "Discard");
    wait_nodes(&mut app, stage_dpi);
    assert_unwritten();

    click(&mut app, stage_dpi);
    click(&mut app, apply);
    assert_eq!(
        dpi.recv_timeout(Duration::from_secs(2)).unwrap(),
        DpiApplyDraft {
            baseline: bank,
            change: DpiApplyChange::StageBank {
                active: 1,
                stages: vec![[400, 450], [1700, 1750], [3100, 3150]],
            }
        }
    );
    wait_nodes(&mut app, stage_rate);
    assert_eq!(observation.lock().unwrap().bank.stages[1].y, 1750);
    assert_unwritten();

    click(&mut app, stage_rate);
    wait_nodes(&mut app, apply);
    assert_unwritten();
    click(&mut app, apply);
    assert_eq!(
        polling.recv_timeout(Duration::from_secs(2)).unwrap(),
        PollingApplyDraft {
            baseline: PollingRate::Hz500,
            target: PollingRate::Hz1000,
        }
    );
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let nodes = frame(&mut app, vec![]);
        if node(&nodes, apply).is_none() {
            assert!(node(&nodes, stage_rate).is_none());
            assert!(nodes.iter().any(|(_, node)| {
                node.label() == Some("1000")
                    && node.toggled() == Some(egui::accesskit::Toggled::True)
            }));
            break;
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        observation.lock().unwrap().profile_one_polling_rate,
        Some(PollingRate::Hz1000)
    );
    assert_unwritten();

    let saved = client.load_workspace().unwrap().unwrap();
    assert_eq!(saved.generation, generation);
    assert_eq!(saved.workspace, workspace);
}

#[cfg(any(
    feature = "viper-button-read-lab",
    feature = "viper-dpi-write-lab",
    feature = "viper-polling-write-lab"
))]
fn viper_lab_endpoint(port: u8, simulated: bool) -> HidEndpoint {
    let mut endpoint = naga_control(VIPER_MINI_PID, port);
    let HidAssociation::Usb { parent, .. } = &mut endpoint.association else {
        unreachable!("wired fixture");
    };
    parent.product = Some("Razer Viper Mini".into());
    if simulated {
        parent.generation.sysfs_path = b"/sys/devices/platform/dummy_hcd.0/usb1/1-1".to_vec();
    }
    endpoint
}

#[cfg(feature = "viper-button-read-lab")]
fn viper_assignment_fixture() -> razinux_core::ipc::ViperButtonObservation {
    use razinux_core::ipc::{
        AssignmentLayer, ButtonAssignmentReport, ViperButtonObservation, ViperButtonSample,
    };
    use std::num::NonZeroU8;

    let samples: Vec<_> =
        include_str!("../../razinux-protocol/tests/fixtures/viper-mini-assignment-read-replay.hex")
            .lines()
            .skip(3)
            .take(24)
            .map(|pair| {
                let (request, response) = pair.split_once(' ').unwrap();
                let byte = |frame: &str, index| {
                    u8::from_str_radix(&frame[2 * index..2 * index + 2], 16).unwrap()
                };
                let data = std::array::from_fn(|index| byte(response, 13 + index));
                ViperButtonSample {
                    selector: byte(request, 9),
                    requested_layer: AssignmentLayer::READBACK_ORDER
                        [usize::from(byte(request, 10))],
                    report: ButtonAssignmentReport {
                        reported_mode: byte(response, 10),
                        function_id: byte(response, 11),
                        data_size: byte(response, 12),
                        data,
                    },
                }
            })
            .collect();
    ViperButtonObservation {
        active_profile: NonZeroU8::new(7).unwrap(),
        samples,
    }
}

#[cfg(feature = "viper-button-read-lab")]
#[test]
fn desktop_viper_button_read_displays_requested_and_reported_modes_separately() {
    use eframe::egui;
    use razinux_gui::ui::{state::Route, theme};
    use razinux_service::session::Client;

    let entries = vec![viper_lab_endpoint(1, true), viper_lab_endpoint(2, false)];
    let expected = viper_assignment_fixture();
    assert!(expected.is_valid());

    let reads = Arc::new(AtomicUsize::new(0));
    let calls = reads.clone();
    let fixture = Fixture::with_server(
        move |_| Ok(entries.clone()),
        |server| {
            server.with_viper_button_reader(move |target, _| {
                assert!(target.supports_viper_button_lab_read());
                let mut observed = expected.clone();
                if calls.fetch_add(1, Ordering::AcqRel) == 1 {
                    observed.samples.pop();
                }
                Ok(observed)
            })
        },
    );
    let config = fixture.config();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |view| {
        view.status.phase == InventoryPhase::Ready
    });
    let groups = backend.inventory().unwrap().usb_connections().unwrap();
    let simulated = groups
        .iter()
        .find(|c| c.supports_viper_button_lab_read())
        .unwrap()
        .handle;
    let physical = groups
        .iter()
        .find(|c| c.handle != simulated)
        .unwrap()
        .handle;
    let mut client = Client::connect(&config.runtime).unwrap();
    assert_eq!(
        client.start_viper_button_read(physical).unwrap_err().kind(),
        std::io::ErrorKind::Unsupported,
    );
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config);
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    let render = |app: &mut DesktopApp, events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                events,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
        output
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let wait = |app: &mut DesktopApp, expected: &str| {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let labels = render(app, vec![]);
            if labels.iter().any(|label| label.contains(expected)) {
                break labels;
            }
            assert!(Instant::now() < deadline, "{expected}: {labels:?}");
            thread::sleep(Duration::from_millis(5));
        }
    };
    let click = |app: &mut DesktopApp, id| {
        let pos = ctx.read_response(id).unwrap().rect.center();
        render(app, vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            render(
                app,
                vec![egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                }],
            );
        }
    };
    app.navigate(Route::NativePerformance(physical));
    let labels = wait(&mut app, "Refresh sensitivity stages");
    assert!(!labels.iter().any(|label| label == "Buttons"));
    assert_eq!(reads.load(Ordering::Acquire), 0);

    app.navigate(Route::NativeButtons(simulated));
    let id = egui::Id::unique(("native-buttons", simulated));
    let base = wait(&mut app, "Requested mode 0");
    assert!(base.iter().any(|label| label == "Back · Mode 0"));
    assert!(!base.iter().any(|label| label == "Forward · Mode 1"));
    click(&mut app, id.with("layer").with(1_usize));
    let alternate = wait(&mut app, "Some replies reported a different mode.");
    assert!(alternate.iter().any(|label| label == "Back · Mode 0"));
    assert!(alternate.iter().any(|label| label == "Forward · Mode 1"));
    assert!(
        alternate
            .iter()
            .any(|label| label.contains("Profile 7 · Requested mode 1"))
    );
    assert!(!alternate.iter().any(|label| label == "Apply to device"));
    assert_eq!(reads.load(Ordering::Acquire), 1);

    click(&mut app, id.with("read"));
    let invalid = wait(&mut app, "Incomplete or invalid observation");
    assert!(!invalid.iter().any(|label| label.contains("Requested mode")));
    app.navigate(Route::NativePerformance(simulated));
    app.navigate(Route::NativeButtons(simulated));
    wait(&mut app, "Incomplete or invalid observation");
    assert_eq!(reads.load(Ordering::Acquire), 2);
    click(&mut app, id.with("read"));
    wait(&mut app, "Requested mode 0");
    assert_eq!(reads.load(Ordering::Acquire), 3);
}

#[cfg(feature = "viper-button-write-lab")]
#[test]
fn desktop_viper_button_edit_waits_for_apply_and_revalidates_the_second_layer() {
    use eframe::egui::{
        self,
        accesskit::{Action, Node, NodeId},
    };
    use razinux_core::ipc::{
        AssignmentLayer, ButtonAssignmentReport, ViperButtonApplyOutcome as Outcome,
        ViperButtonEdit as Edit,
    };
    use razinux_gui::ui::{state::Route, theme};
    use std::num::NonZeroU8;

    let report = |mode, value| ButtonAssignmentReport {
        reported_mode: mode,
        function_id: 1,
        data_size: 1,
        data: [value, 0, 0, 0, 0],
    };
    let mut baseline = viper_assignment_fixture();
    baseline.active_profile = NonZeroU8::new(1).unwrap();
    for sample in &mut baseline.samples {
        sample.report = match sample.requested_layer {
            AssignmentLayer::Normal => report(0, 4),
            AssignmentLayer::Hypershift => report(1, 5),
        };
    }
    assert_eq!(Edit::from_observation(&baseline), Some(Edit::Apply));
    let entry = viper_lab_endpoint(1, true);
    let read_count = Arc::new(AtomicUsize::new(0));
    let reads = read_count.clone();
    let (applied, edits) = std::sync::mpsc::channel();
    let fixture = Fixture::with_server(
        move |_| Ok(vec![entry.clone()]),
        |server| {
            server
                .with_viper_button_reader(move |_, _| {
                    let mut sample = baseline.clone();
                    if reads.fetch_add(1, Ordering::AcqRel) == 1 {
                        let alternate = sample
                            .samples
                            .iter_mut()
                            .find(|row| {
                                row.selector == 5
                                    && row.requested_layer == AssignmentLayer::Hypershift
                            })
                            .unwrap();
                        alternate.report = report(0, 4);
                    }
                    Ok(sample)
                })
                .with_viper_button_applier({
                    let attempts = AtomicUsize::new(0);
                    move |_, operation, _| {
                        applied.send(operation).unwrap();
                        match (attempts.fetch_add(1, Ordering::AcqRel), operation) {
                            (0, Edit::Apply) => Outcome::Verified {
                                report: report(1, 3),
                            },
                            (1, Edit::Restore) => Outcome::Verified {
                                report: report(1, 5),
                            },
                            (_, _) => Outcome::Unconfirmed {
                                message: "UnexpectedAssignmentReply".into(),
                            },
                        }
                    }
                })
        },
    );
    let config = fixture.config();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |view| {
        view.status.phase == InventoryPhase::Ready
    });
    let id = backend.inventory().unwrap().usb_connections().unwrap()[0].handle;
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config);
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    let frame = |app: &mut DesktopApp, events| {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                events,
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
        output.platform_output.accesskit_update.unwrap().nodes
    };
    let find = |nodes: &[(NodeId, Node)], predicate: &dyn Fn(&Node) -> bool| {
        nodes
            .iter()
            .find(|(_, node)| predicate(node))
            .map(|(id, _)| *id)
    };
    let wait_node = |app: &mut DesktopApp, name: &str, predicate: &dyn Fn(&Node) -> bool| {
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            let nodes = frame(app, vec![]);
            if let Some(id) = find(&nodes, predicate) {
                break id;
            }
            assert!(Instant::now() < until, "{name}");
            thread::sleep(Duration::from_millis(5));
        }
    };
    let click = |app: &mut DesktopApp, node| {
        let nodes = frame(app, vec![]);
        let bounds = nodes
            .iter()
            .find(|(candidate, _)| *candidate == node)
            .and_then(|(_, node)| node.bounds())
            .expect("pointer target bounds");
        let pos = egui::Pos2::new(
            ((bounds.x0 + bounds.x1) / 2.) as f32,
            ((bounds.y0 + bounds.y1) / 2.) as f32,
        );
        frame(app, vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                app,
                vec![egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                }],
            );
        }
    };
    let press = |app: &mut DesktopApp, role, name| {
        let id = wait_node(app, name, &|node| {
            node.role() == role && node.label() == Some(name) && !node.is_disabled()
        });
        click(app, id);
    };
    let edit_label = format!("Assignment for Button {}", Edit::BUTTON);
    let is_editor = |node: &Node| {
        node.role() == egui::Role::ComboBox && node.label() == Some(edit_label.as_str())
    };
    let choose = |app: &mut DesktopApp, current, target| {
        let combo = wait_node(app, current, &|node| {
            is_editor(node) && node.value() == Some(current)
        });
        click(app, combo);
        let option = wait_node(app, target, &|node| {
            node.label() == Some(target) && node.supports_action(Action::Click)
        });
        click(app, option);
    };
    let notice = |app: &mut DesktopApp, title| {
        wait_node(app, title, &|node| {
            node.label().or(node.value()) == Some(title)
        });
    };
    app.navigate(Route::NativeButtons(id));
    assert!(find(&frame(&mut app, vec![]), &is_editor).is_none());
    wait_node(&mut app, "Normal layer readback", &|node| {
        node.label()
            .or(node.value())
            .is_some_and(|label| label.starts_with("Profile 1 · Requested mode 0"))
    });
    assert!(find(&frame(&mut app, vec![]), &is_editor).is_none());
    press(&mut app, egui::Role::RadioButton, "Second layer");
    choose(&mut app, "Forward", "Middle click");
    assert!(edits.try_recv().is_err());
    press(&mut app, egui::Role::Button, "Discard");
    assert!(edits.try_recv().is_err());
    choose(&mut app, "Forward", "Middle click");
    press(&mut app, egui::Role::Button, "Apply to device");
    assert_eq!(
        edits.recv_timeout(Duration::from_secs(3)).unwrap(),
        Edit::Apply
    );
    notice(&mut app, "Button assignment applied");

    choose(&mut app, "Middle click", "Forward");
    assert!(edits.try_recv().is_err());
    press(&mut app, egui::Role::Button, "Apply to device");
    assert_eq!(
        edits.recv_timeout(Duration::from_secs(3)).unwrap(),
        Edit::Restore
    );
    wait_node(&mut app, "Restored Forward", &|node| {
        is_editor(node) && node.value() == Some("Forward") && !node.is_disabled()
    });
    assert_eq!(read_count.load(Ordering::Acquire), 1);

    choose(&mut app, "Forward", "Middle click");
    press(&mut app, egui::Role::Button, "Apply to device");
    assert_eq!(
        edits.recv_timeout(Duration::from_secs(3)).unwrap(),
        Edit::Apply
    );
    notice(&mut app, "Button assignment change unconfirmed");
    assert!(find(&frame(&mut app, vec![]), &is_editor).is_none());
    press(&mut app, egui::Role::Button, "Refresh assignments");
    wait_node(&mut app, "Aliased layer", &|node| {
        node.label()
            .or(node.value())
            .is_some_and(|label| label.contains("Some replies reported a different mode."))
    });
    assert!(find(&frame(&mut app, vec![]), &is_editor).is_none());
    assert!(edits.try_recv().is_err());
}

#[cfg(feature = "viper-dpi-write-lab")]
#[test]
fn desktop_viper_stage_edit_waits_for_apply() {
    use eframe::egui::{
        Event,
        accesskit::{Action, ActionRequest, TreeId},
    };
    use razinux_core::ipc::{
        DpiApplyChange, DpiApplyOutcome, DpiObservation, DpiStage, DpiStageBank, PollingRate,
    };
    use razinux_gui::ui::{screens::home::HomeAction, state::Route};

    let candidates = [viper_lab_endpoint(1, true), viper_lab_endpoint(2, false)];
    let levels = [400, 800, 1600, 3200, 6400];
    let bank = DpiStageBank {
        class_id: 1,
        active_stage: 4,
        stages: levels
            .into_iter()
            .zip(1..)
            .map(|(dpi, id)| DpiStage {
                id,
                x: dpi,
                y: dpi,
                z: dpi,
            })
            .collect(),
        padding_bytes: 42,
    };
    let baseline = bank.clone();
    let (sent, received) = std::sync::mpsc::channel();
    let fixture = Fixture::with_server(
        move |_| Ok(candidates.to_vec()),
        |server| {
            server
                .with_dpi_reader(move |_, _| {
                    Ok(DpiObservation {
                        firmware: [1, 3],
                        mode: [0, 0],
                        bank: baseline.clone(),
                        profile_one_polling_rate: None,
                        #[cfg(feature = "naga-dpi-wired")]
                        wired_dpi_ready: false,
                        device_polling_rate: Some(PollingRate::Hz500),
                    })
                })
                .with_dpi_applier(move |target, draft, _| {
                    assert!(target.is_viper_dpi_lab_connection());
                    let DpiApplyChange::ViperStageBank { levels } = draft.change else {
                        panic!("expected a Viper Mini bank");
                    };
                    sent.send(draft.clone()).unwrap();
                    let mut bank = draft.baseline.clone();
                    for (row, dpi) in bank.stages.iter_mut().zip(levels) {
                        row.x = dpi;
                        row.y = dpi;
                        row.z = 0;
                    }
                    DpiApplyOutcome::Verified { bank }
                })
        },
    );
    let config = fixture.config();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |v| v.status.phase == InventoryPhase::Ready);
    let connections = backend.inventory().unwrap().usb_connections().unwrap();
    let handle = |simulated| {
        connections
            .iter()
            .find(|c| c.is_viper_dpi_lab_connection() == simulated)
            .unwrap()
            .handle
    };
    let physical = handle(false);
    let simulated = handle(true);
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config);
    let ui = GearTestUi::new();
    let slider = "Stage 4 sensitivity";
    let apply = "Apply to device";
    let read = |app: &mut DesktopApp, handle| {
        app.navigate(Route::NativePerformance(handle));
        app.home_action(HomeAction::ReadSensitivity(handle));
        let until = Instant::now() + Duration::from_secs(5);
        while !ui.has_label(app, "Reads back from device") {
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(5));
        }
    };
    read(&mut app, physical);
    assert!(!ui.has_label(&mut app, slider));
    assert!(!ui.has_label(&mut app, apply));
    assert!(received.try_recv().is_err());

    read(&mut app, simulated);
    let step = |app: &mut DesktopApp| {
        let nodes = ui.frame(app, vec![]);
        let (target_node, control) = nodes
            .iter()
            .find(|(_, node)| node.label() == Some(slider))
            .unwrap();
        assert!(!control.is_disabled());
        ui.frame(
            app,
            vec![Event::AccessKitActionRequest(ActionRequest {
                action: Action::Increment,
                data: None,
                target_node: *target_node,
                target_tree: TreeId::ROOT,
            })],
        );
    };
    step(&mut app);
    assert!(ui.has_label(&mut app, apply));
    assert!(received.try_recv().is_err());
    ui.click(&mut app, "Discard");
    assert!(!ui.has_label(&mut app, apply));
    assert!(received.try_recv().is_err());
    step(&mut app);
    ui.click(&mut app, apply);
    let draft = received.recv_timeout(Duration::from_secs(2)).unwrap();
    assert_eq!(draft.baseline, bank);
    assert_eq!(
        draft.change,
        DpiApplyChange::ViperStageBank {
            levels: [400, 800, 1600, 3300, 6400]
        }
    );
    let until = Instant::now() + Duration::from_secs(5);
    while ui.has_label(&mut app, apply) {
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }
    assert!(received.try_recv().is_err());
}

#[cfg(feature = "viper-polling-write-lab")]
#[test]
fn desktop_viper_polling_edits_the_device_wide_rate_after_apply() {
    use razinux_core::ipc::{
        DpiObservation, DpiStage, DpiStageBank, PollingApplyDraft, PollingApplyOutcome,
        PollingRate::{Hz500, Hz1000},
    };
    use razinux_gui::ui::{screens::home::HomeAction, state::Route};

    let candidates = [viper_lab_endpoint(1, true), viper_lab_endpoint(2, false)];
    let (sent, received) = std::sync::mpsc::channel();
    let fixture = Fixture::with_server(
        move |_| Ok(candidates.to_vec()),
        |server| {
            server
                .with_dpi_reader(move |_, _| {
                    Ok(DpiObservation {
                        firmware: [1, 3],
                        mode: [0, 0],
                        bank: DpiStageBank {
                            class_id: 1,
                            active_stage: 4,
                            stages: [400, 800, 1600, 3200, 6400]
                                .into_iter()
                                .zip(1..)
                                .map(|(dpi, id)| DpiStage {
                                    id,
                                    x: dpi,
                                    y: dpi,
                                    z: dpi,
                                })
                                .collect(),
                            padding_bytes: 42,
                        },
                        profile_one_polling_rate: None,
                        #[cfg(feature = "naga-dpi-wired")]
                        wired_dpi_ready: false,
                        device_polling_rate: Some(Hz500),
                    })
                })
                .with_polling_applier(move |target, draft, _| {
                    assert!(target.is_mouse_polling_lab_connection());
                    sent.send(*draft).unwrap();
                    PollingApplyOutcome::Verified { rate: draft.target }
                })
        },
    );
    let config = fixture.config();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |v| v.status.phase == InventoryPhase::Ready);
    let connections = backend.inventory().unwrap().usb_connections().unwrap();
    let handle = |simulated| {
        connections
            .iter()
            .find(|c| c.is_mouse_polling_lab_connection() == simulated)
            .unwrap()
            .handle
    };
    let physical = handle(false);
    let simulated = handle(true);
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config);
    let ui = GearTestUi::new();
    let read = |app: &mut DesktopApp, handle| {
        app.navigate(Route::NativePerformance(handle));
        app.home_action(HomeAction::ReadSensitivity(handle));
        let until = Instant::now() + Duration::from_secs(5);
        while !ui.has_label(app, "500 Hz") {
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(5));
        }
    };
    read(&mut app, physical);
    assert!(!ui.has_label(&mut app, "1000"));
    assert!(received.try_recv().is_err());

    read(&mut app, simulated);
    ui.click(&mut app, "1000");
    assert!(ui.has_label(&mut app, "Apply to device"));
    assert!(received.try_recv().is_err());
    ui.click(&mut app, "Discard");
    assert!(!ui.has_label(&mut app, "Apply to device"));
    assert!(received.try_recv().is_err());
    ui.click(&mut app, "1000");
    ui.click(&mut app, "Apply to device");
    assert_eq!(
        received.recv_timeout(Duration::from_secs(2)).unwrap(),
        PollingApplyDraft {
            baseline: Hz500,
            target: Hz1000,
        }
    );
    let until = Instant::now() + Duration::from_secs(5);
    while !ui.has_label(&mut app, "1000 Hz") {
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(5));
    }
    assert!(!ui.has_label(&mut app, "1000 Hz · Profile 1"));
    assert!(received.try_recv().is_err());
}

#[cfg(feature = "naga-wired-wheel-lighting-trial")]
fn wheel_lighting_snapshot(
    wheel: razinux_core::ipc::wheel_lighting_trial::WheelTrialEffect,
) -> razinux_core::ipc::wheel_lighting_trial::WiredEffectSnapshot {
    use razinux_core::ipc::wheel_lighting_trial::{WheelTrialEffect, WiredEffectSnapshot};
    use serde_json::json;
    let zones = [(1, 2, 191), (4, 11, 191), (5, 11, 0)];
    let region = |id, size| json!({"id": id, "update_rate": 25, "data_type": 3, "array_x": size, "array_y": size});
    let brightness: Vec<_> = zones
        .iter()
        .map(|&(id, size, raw)| json!({"region": region(id, size), "raw": raw}))
        .collect();
    let effects: Vec<_> = zones
        .iter()
        .map(|&(id, size, _)| {
            let colour = if id == 1 {
                wheel
            } else {
                WheelTrialEffect::Off
            }
            .colour();
            let [r, g, b] = colour.unwrap_or_default();
            let effect = if id == 5 {
                3
            } else {
                u8::from(colour.is_some())
            };
            let report = json!({
                "returned_profile": 0, "effect_id": effect, "flags": 0, "rate": 0,
                "colour_count": u8::from(colour.is_some()), "trailing_bytes": [r, g, b, 0, 0, 0]
            });
            json!({"region": region(id, size), "available_ids": [0, 1, 2, 3, 5, 8],
               "selector_zero": report, "selector_one": report})
        })
        .collect();
    serde_json::from_value::<WiredEffectSnapshot>(
        json!({"brightness": {"samples": brightness}, "effects": effects}),
    )
    .unwrap()
}

#[cfg(feature = "naga-wired-brightness-trial")]
#[test]
fn desktop_wired_brightness_trial_stages_applies_and_recovers_after_reopen() {
    use eframe::egui::{
        Event,
        accesskit::{Action, ActionData, ActionRequest, Role, TreeId},
    };
    use razinux_core::ipc::{
        LightingApplyDraft, LightingApplyOutcome, NagaLightingObservation,
        wheel_lighting_trial::{Outcome, Request, WheelTrialEffect},
    };
    use razinux_gui::ui::state::Route;
    use std::sync::{Arc, Mutex};

    let snapshot = wheel_lighting_snapshot(WheelTrialEffect::Static([0x24, 0x68, 0xac]));
    let baseline: NagaLightingObservation =
        serde_json::from_value(serde_json::to_value(&snapshot).unwrap()["brightness"].clone())
            .unwrap();
    let device_state = Arc::new(Mutex::new(baseline.clone()));
    let mut device = naga_control(NAGA_PRO_WIRED_PID, 1);
    let HidAssociation::Usb { parent, .. } = &mut device.association else {
        unreachable!()
    };
    parent.generation.sysfs_path = b"/sys/devices/pci0000:00/0000:00:14.0/usb6/6-2".to_vec();
    let (sent, received) = std::sync::mpsc::channel();
    let original = baseline.clone();
    let fixture = Fixture::with_server(
        move |_| Ok(vec![device.clone()]),
        |server| {
            let get = device_state.clone();
            server
                .with_naga_lighting_reader(move |_, _| Ok(get.lock().unwrap().clone()))
                .with_wheel_lighting_trial(move |_, request, _| {
                    assert_eq!(*request, Request::Read {});
                    Outcome::Observed {
                        snapshot: snapshot.clone(),
                    }
                })
                .with_lighting_applier(move |_, draft, _| {
                    let mut current = device_state.lock().unwrap();
                    match draft {
                        LightingApplyDraft::Set { edit } => {
                            assert_eq!(&edit.baseline, &original);
                            assert_eq!(edit.percent, 50);
                            current.samples[0].raw = 127;
                        }
                        LightingApplyDraft::Restore { edit, applied } => {
                            assert_eq!(&edit.baseline, &original);
                            assert_eq!(&*current, applied);
                            *current = original.clone();
                        }
                    }
                    sent.send(draft.clone()).unwrap();
                    LightingApplyOutcome::Verified {
                        observation: current.clone(),
                    }
                })
        },
    );
    let config = fixture.config();
    let open = || {
        let mut backend = NativeBackend::connect(config.clone()).unwrap();
        wait(&mut backend, |view| {
            view.status.phase == InventoryPhase::Ready
        });
        let handle = backend.inventory().unwrap().usb_connections().unwrap()[0].handle;
        let mut app = DesktopApp::native(Box::new(backend));
        app.configure_native_service(config.clone());
        app.navigate(Route::NativeLighting(handle));
        app
    };
    let wait_for = |ui: &GearTestUi, app: &mut DesktopApp, label| {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !ui.has_label(app, label) {
            assert!(
                Instant::now() < deadline,
                "Missing control or result {label}"
            );
            thread::sleep(Duration::from_millis(5));
        }
    };
    let mut app = open();
    let ui = GearTestUi::new();
    wait_for(&ui, &mut app, "Static");
    let deadline = Instant::now() + Duration::from_secs(5);
    let slider = loop {
        if let Some((id, _)) = ui.frame(&mut app, vec![]).into_iter().find(|(_, node)| {
            node.role() == Role::Slider && node.label() == Some("Brightness") && !node.is_disabled()
        }) {
            break id;
        }
        assert!(
            Instant::now() < deadline,
            "Brightness slider never became available"
        );
        thread::sleep(Duration::from_millis(5));
    };
    ui.frame(
        &mut app,
        vec![Event::AccessKitActionRequest(ActionRequest {
            action: Action::SetValue,
            data: Some(ActionData::NumericValue(50.)),
            target_node: slider,
            target_tree: TreeId::ROOT,
        })],
    );
    wait_for(&ui, &mut app, "Apply to device");
    assert!(received.try_recv().is_err());
    ui.click(&mut app, "Apply to device");
    assert!(matches!(
        received.recv_timeout(Duration::from_secs(2)).unwrap(),
        LightingApplyDraft::Set { .. }
    ));
    wait_for(&ui, &mut app, "Restore brightness");
    drop(app);

    let mut app = open();
    let ui = GearTestUi::new();
    wait_for(&ui, &mut app, "Restore brightness");
    assert!(received.try_recv().is_err());
    ui.click(&mut app, "Restore brightness");
    assert!(matches!(
        received.recv_timeout(Duration::from_secs(2)).unwrap(),
        LightingApplyDraft::Restore { .. }
    ));
    wait_for(&ui, &mut app, "Brightness restored");
    assert!(received.try_recv().is_err());
}

#[cfg(feature = "naga-wired-wheel-lighting-trial")]
#[test]
fn desktop_wheel_trial_applies_and_restores_only_through_the_device_dock() {
    use razinux_core::ipc::wheel_lighting_trial::{Outcome, Request, WheelTrialEffect};
    use razinux_gui::ui::state::Route;
    use std::sync::Mutex;

    let mut device = naga_control(NAGA_PRO_WIRED_PID, 1);
    let HidAssociation::Usb { parent, .. } = &mut device.association else {
        unreachable!()
    };
    parent.generation.sysfs_path = b"/sys/devices/pci0000:00/0000:00:14.0/usb6/6-2".to_vec();

    let (sent, received) = std::sync::mpsc::channel();
    let fixture = Fixture::with_server(
        move |_| Ok(vec![device.clone()]),
        |server| {
            let firmware = Mutex::new(WheelTrialEffect::Off);
            server.with_wheel_lighting_trial(move |_, request, _| {
                let mut effect = firmware.lock().unwrap();
                match request {
                    Request::Read {} => Outcome::Observed {
                        snapshot: wheel_lighting_snapshot(*effect),
                    },
                    Request::Apply {
                        baseline,
                        effect: target,
                    } => {
                        assert_eq!(*baseline, wheel_lighting_snapshot(*effect));
                        *effect = *target;
                        sent.send(*effect).unwrap();
                        Outcome::Verified {
                            snapshot: wheel_lighting_snapshot(*effect),
                        }
                    }
                }
            })
        },
    );
    let config = fixture.config();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |view| {
        view.status.phase == InventoryPhase::Ready
    });
    let connection = backend.inventory().unwrap().usb_connections().unwrap()[0].handle;
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config);
    let workspace = app.workspace.clone();
    app.navigate(Route::NativeLighting(connection));
    let ui = GearTestUi::new();
    let wait_for = |app: &mut DesktopApp, label| {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !ui.has_label(app, label) {
            assert!(
                Instant::now() < deadline,
                "Missing control or result {label}"
            );
            thread::sleep(Duration::from_millis(5));
        }
    };

    wait_for(&mut app, "Static");
    wait_for(&mut app, "Partly mapped");
    ui.click(&mut app, "Static");
    assert!(received.try_recv().is_err());
    for (label, effect) in [
        ("#FF5C8A", WheelTrialEffect::Static([0xff, 0x5c, 0x8a])),
        ("#5CE1E6", WheelTrialEffect::Static([0x5c, 0xe1, 0xe6])),
        ("Off", WheelTrialEffect::Off),
    ] {
        ui.click(&mut app, label);
        assert!(
            received.try_recv().is_err(),
            "Selecting an effect dispatched a write"
        );
        ui.click(&mut app, "Apply to device");
        assert_eq!(
            received.recv_timeout(Duration::from_secs(3)).unwrap(),
            effect
        );
        wait_for(&mut app, "Device readback confirmed the wheel effect.");
    }
    assert!(received.try_recv().is_err());
    assert_eq!(app.workspace, workspace);
}

#[test]
fn gear_reads_each_eligible_attached_mouse_once_without_a_click() {
    use razinux_core::ipc::{DpiObservation, DpiStage, DpiStageBank, PollingRate};
    use razinux_gui::ui::screens::home::HomeAction;
    use std::sync::Mutex;

    let naga = naga_control(NAGA_PRO_WIRED_PID, 1);
    // The Viper Mini was observed with USB interface 0 in the retained Linux inventory.
    let mut viper = naga_control(VIPER_MINI_PID, 2);
    if let HidAssociation::Usb { parent, .. } = &mut viper.association {
        parent.product = Some("Razer Viper Mini".into());
    }
    let captures = Arc::new(Mutex::new(Vec::new()));
    let recorded = captures.clone();
    let fixture = Fixture::with_server(
        move |_| Ok(vec![naga.clone(), viper.clone()]),
        |server| {
            server.with_dpi_reader(move |target, _| {
                let product = target.parent.product_id;
                recorded.lock().unwrap().push(product);
                let level = if product == NAGA_PRO_WIRED_PID {
                    700
                } else {
                    1200
                };
                Ok(DpiObservation {
                    firmware: if product == NAGA_PRO_WIRED_PID {
                        [2, 1]
                    } else {
                        [1, 3]
                    },
                    mode: [0, 0],
                    profile_one_polling_rate: (product == NAGA_PRO_WIRED_PID)
                        .then_some(PollingRate::Hz500),
                    device_polling_rate: (product == VIPER_MINI_PID).then_some(PollingRate::Hz1000),
                    #[cfg(feature = "naga-dpi-wired")]
                    wired_dpi_ready: false,
                    bank: DpiStageBank {
                        class_id: 1,
                        active_stage: 1,
                        padding_bytes: 0,
                        stages: vec![DpiStage {
                            id: 1,
                            x: level,
                            y: level,
                            z: if product == NAGA_PRO_WIRED_PID {
                                0
                            } else {
                                level
                            },
                        }],
                    },
                })
            })
        },
    );
    let config = fixture.config();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |view| {
        view.status.phase == InventoryPhase::Ready
    });
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config);
    let ui = GearTestUi::new();
    let wait_for = |app: &mut DesktopApp, count| {
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            let nodes = ui.frame(app, vec![]);
            let found = |text| {
                nodes
                    .iter()
                    .any(|(_, node)| node.label() == Some(text) || node.value() == Some(text))
            };
            if captures.lock().unwrap().len() >= count
                && found("700 DPI · Stage 1 · 500 Hz · Profile 1")
                && found("1200 DPI · Stage 1 · 1000 Hz")
            {
                assert!(!found("Read performance") && !found("Read sensitivity stages"));
                break;
            }
            assert!(
                Instant::now() < until,
                "Gear did not load both readouts: {:?}, {:?}",
                captures.lock().unwrap(),
                nodes
                    .iter()
                    .filter_map(|(_, node)| node.label().or(node.value()))
                    .collect::<Vec<_>>()
            );
            thread::sleep(Duration::from_millis(5));
        }
    };
    wait_for(&mut app, 2);
    for _ in 0..10 {
        ui.frame(&mut app, vec![]);
    }
    assert_eq!(
        *captures.lock().unwrap(),
        vec![NAGA_PRO_WIRED_PID, VIPER_MINI_PID]
    );
    app.home_action(HomeAction::Rescan);
    wait_for(&mut app, 4);
    assert_eq!(
        *captures.lock().unwrap(),
        vec![
            NAGA_PRO_WIRED_PID,
            VIPER_MINI_PID,
            NAGA_PRO_WIRED_PID,
            VIPER_MINI_PID
        ]
    );
}

#[test]
fn discovery_reads_all_supported_mouse_sections_before_opening_any_view() {
    use razinux_core::ipc::{
        AssignmentLayer, ButtonAssignmentReport, ButtonAssignmentSample, DpiObservation, DpiStage,
        DpiStageBank, EffectReport, LightingRegion, NagaBatteryObservation, NagaButtonObservation,
        NagaEffectsObservation, NagaLightingObservation, NagaOnboardObservation,
        NagaPowerObservation, NagaSensorObservation, PollingRate, ProfileListObservation,
        RegionEffects,
    };
    use razinux_gui::ui::state::Route;
    use std::sync::Mutex;

    let entry = naga_control(NAGA_PRO_WIRED_PID, 1);
    let calls = Arc::new(Mutex::new(Vec::new()));
    let record = |name| {
        let calls = calls.clone();
        move || calls.lock().unwrap().push(name)
    };
    let dpi = record("performance");
    let buttons = record("buttons");
    let lighting = record("lighting");
    let effects = record("effects");
    let power = record("power");
    let sensor = record("sensor");
    let onboard = record("onboard");
    let battery = record("battery");
    let fixture = Fixture::with_server(
        move |_| Ok(vec![entry.clone()]),
        move |server| {
            server
                .with_dpi_reader(move |_, _| {
                    dpi();
                    Ok(DpiObservation {
                        firmware: [2, 1],
                        mode: [0, 0],
                        profile_one_polling_rate: Some(PollingRate::Hz500),
                        device_polling_rate: None,
                        #[cfg(feature = "naga-dpi-wired")]
                        wired_dpi_ready: false,
                        bank: DpiStageBank {
                            class_id: 1,
                            active_stage: 1,
                            padding_bytes: 0,
                            stages: vec![DpiStage {
                                id: 1,
                                x: 700,
                                y: 700,
                                z: 0,
                            }],
                        },
                    })
                })
                .with_naga_button_reader(move |target, _| {
                    buttons();
                    let ids =
                        NagaButtonObservation::buttons_for_context(target.parent.product_id, 3)
                            .unwrap();
                    Ok(NagaButtonObservation {
                        bank_verified: Vec::new(),
                        wheel_banks: None,
                        profile_button_rows: None,
                        sideplate_status: 3,
                        samples: AssignmentLayer::READBACK_ORDER
                            .into_iter()
                            .flat_map(|requested_layer| {
                                ids.iter()
                                    .copied()
                                    .map(move |button| ButtonAssignmentSample {
                                        button,
                                        requested_layer,
                                        report: ButtonAssignmentReport {
                                            reported_mode: 1,
                                            function_id: 1,
                                            data_size: 1,
                                            data: [1, 0, 0, 0, 0],
                                        },
                                    })
                            })
                            .collect(),
                    })
                })
                .with_naga_lighting_reader(move |_, _| {
                    lighting();
                    Ok(NagaLightingObservation { samples: vec![] })
                })
                .with_naga_effects_reader(move |_, _| {
                    effects();
                    let returned = EffectReport {
                        returned_profile: 0,
                        effect_id: 3,
                        flags: 0,
                        rate: 0,
                        colour_count: 0,
                        trailing_bytes: vec![0; 6],
                    };
                    Ok(NagaEffectsObservation {
                        samples: vec![RegionEffects {
                            region: LightingRegion {
                                id: 5_u8.try_into().unwrap(),
                                update_rate: 25,
                                data_type: 3,
                                array_x: 11,
                                array_y: 11,
                            },
                            available_ids: vec![0, 1, 2, 3, 5, 8],
                            selector_zero: returned.clone(),
                            selector_one: returned,
                        }],
                    })
                })
                .with_naga_power_reader(move |_, _| {
                    power();
                    Ok(NagaPowerObservation {
                        idle_timeout_seconds: 60,
                        critical_threshold_raw: 13,
                    })
                })
                .with_naga_sensor_reader(move |_, _| {
                    sensor();
                    Ok(NagaSensorObservation {
                        sensor_id: 4,
                        state_raw: 0,
                        parameters: [0; 8],
                    })
                })
                .with_naga_battery_reader(move |_, _| {
                    battery();
                    Ok(NagaBatteryObservation {
                        firmware: [2, 1],
                        level_raw: 255,
                        charging_raw: 0,
                    })
                })
                .with_naga_onboard_reader(move |_, _| {
                    onboard();
                    Ok(NagaOnboardObservation {
                        firmware: [2, 1],
                        extended_firmware: Some([2, 1, 0, 0]),
                        active_id: 1,
                        count: 1,
                        capacity: Some(5),
                        profiles: ProfileListObservation {
                            reported_total: 5,
                            returned: vec![1],
                        },
                    })
                })
        },
    );
    let config = fixture.config();
    let mut backend = NativeBackend::connect(config.clone()).unwrap();
    wait(&mut backend, |view| {
        view.status.phase == InventoryPhase::Ready
    });
    let id = backend.inventory().unwrap().usb_connections().unwrap()[0].handle;
    let mut app = DesktopApp::native(Box::new(backend));
    app.configure_native_service(config);
    let ui = GearTestUi::new();
    let until = Instant::now() + Duration::from_secs(8);
    while calls.lock().unwrap().len() < 8 {
        ui.frame(&mut app, vec![]);
        assert!(
            Instant::now() < until,
            "Discovery read only {:?}",
            calls.lock().unwrap()
        );
        thread::sleep(Duration::from_millis(5));
    }
    // Let the final reader's reply reach the cache before navigating.
    for _ in 0..30 {
        ui.frame(&mut app, vec![]);
        thread::sleep(Duration::from_millis(5));
    }
    let mut expected = vec![
        "performance",
        "buttons",
        "lighting",
        "effects",
        "power",
        "sensor",
        "onboard",
        "battery",
    ];
    expected.sort_unstable();
    let mut observed = calls.lock().unwrap().clone();
    observed.sort_unstable();
    assert_eq!(observed, expected);
    for (route, label) in [
        (Route::NativeButtons(id), "Side button 1"),
        (Route::NativeLighting(id), "Spectrum · Profile 0"),
        (Route::NativeDevice(id), "1 of 5 used"),
    ] {
        app.navigate(route);
        assert!(ui.has_label(&mut app, label), "Cached view missing {label}");
        for _ in 0..5 {
            ui.frame(&mut app, vec![]);
        }
    }
    assert_eq!(
        calls.lock().unwrap().len(),
        8,
        "Navigation issued duplicate native reads"
    );
}
