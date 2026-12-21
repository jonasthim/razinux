use eframe::egui::{self, RawInput};
use razinux_core::{backend::*, device::*, inventory::*, settings::*};
use razinux_gui::{app::DesktopApp, ui::theme};
struct Fixed(InventoryView);
impl DeviceBackend for Fixed {
    fn inventory(&self) -> Option<&InventoryView> {
        Some(&self.0)
    }
    fn devices(&self) -> Vec<Device> {
        vec![]
    }
    fn read(&self, _: DeviceId) -> Result<DeviceSettings, BackendError> {
        Err(BackendError::NotFound)
    }
    fn apply(&mut self, _: DeviceId, _: &DeviceSettings) -> Result<ApplyReport, BackendError> {
        Err(BackendError::NotFound)
    }
    fn preview_lighting(&mut self, _: DeviceId, _: &LightingSettings) -> Result<(), BackendError> {
        Err(BackendError::PreviewUnavailable)
    }
    fn restore_lighting(&mut self, _: DeviceId) -> Result<(), BackendError> {
        Err(BackendError::PreviewUnavailable)
    }
}
fn labels(view: InventoryView) -> Vec<String> {
    let mut app = DesktopApp::native(Box::new(Fixed(view)));
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    let mut labels = vec![];
    for _ in 0..3 {
        let mut out = ctx.run_ui(
            RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        if let Some(tree) = out.platform_output.accesskit_update.as_ref() {
            labels = tree
                .nodes
                .iter()
                .filter_map(|(_, n)| n.value().or(n.label()))
                .map(str::to_owned)
                .collect();
        }
        out.textures_delta.clear();
    }
    labels
}
fn view(phase: InventoryPhase, observed: bool) -> InventoryView {
    InventoryView {
        status: InventoryStatus {
            phase,
            revision: u64::from(observed),
            endpoints: 0,
            observed_ago_ms: observed.then_some(100),
            refreshing: false,
            error: (phase == InventoryPhase::Unavailable)
                .then(|| "fixture discovery failure".into()),
        },
        endpoints: vec![],
    }
}
#[test]
fn native_pending_failure_disabled_and_empty_states_cannot_become_demo_or_healthy_devices() {
    for (phase, observed, expected) in [
        (
            InventoryPhase::Pending,
            false,
            "Waiting for device inventory",
        ),
        (
            InventoryPhase::Disabled,
            false,
            "Device discovery is disabled",
        ),
        (InventoryPhase::Unavailable, false, "Inventory unavailable"),
        (InventoryPhase::Ready, true, "No Razer interfaces found"),
    ] {
        let labels = labels(view(phase, observed));
        assert!(labels.iter().any(|s| s == expected), "{labels:?}");
        for forbidden in [
            "Demo",
            "Scan complete",
            "No supported devices found",
            "All connected capabilities mapped",
            "DeathAdder V3 Pro",
            "Configure",
        ] {
            assert!(
                !labels.iter().any(|s| s == forbidden),
                "{forbidden}: {labels:?}"
            );
        }
    }
}
#[test]
fn reported_interface_is_accessible_escaped_and_has_no_fabricated_configure_action() {
    let mut view = view(InventoryPhase::Ready, true);
    view.endpoints.push(HidEndpoint {
        association: razinux_core::inventory::HidAssociation::Unresolved,
        path: b"/dev/fixture\n\xff".to_vec(),
        vendor_id: 0x1532,
        product_id: 0xffff,
        interface: -1,
        transport: HidTransport::Unknown,
        product: Some("fixture\nname".into()),
    });
    view.status.endpoints = 1;
    let labels = labels(view);
    for expected in [
        "0 USB connections · 1 HID interface reported · 1 unresolved",
        "fixture\\nname",
        "1532:ffff · Unknown · interface -1",
        "/dev/fixture\\n\\xff",
        "Recognised only",
    ] {
        assert!(
            labels.iter().any(|s| s == expected),
            "{expected}: {labels:?}"
        );
    }
    for forbidden in [
        "Configure",
        "Demo",
        "Full",
        "1000 Hz",
        "All connected capabilities mapped",
    ] {
        assert!(
            !labels.iter().any(|s| s == forbidden),
            "{forbidden}: {labels:?}"
        );
    }
}
#[test]
fn failed_observation_labels_retained_data_as_cached() {
    let mut v = view(InventoryPhase::Unavailable, true);
    v.endpoints.push(HidEndpoint {
        association: razinux_core::inventory::HidAssociation::Unresolved,
        path: b"/dev/fixture".to_vec(),
        vendor_id: 0x1532,
        product_id: 0xffff,
        interface: 1,
        transport: HidTransport::Unknown,
        product: None,
    });
    v.status.endpoints = 1;
    let labels = labels(v);
    for expected in [
        "Inventory unavailable",
        "Last successful observation (cached)",
        "fixture discovery failure",
    ] {
        assert!(labels.iter().any(|s| s == expected), "{labels:?}");
    }
    assert!(!labels.iter().any(|s| s == "No Razer interfaces found"));
}

fn usb_endpoints(
    handle: u128,
    product_id: u16,
    name: &str,
    interfaces: &[i32],
) -> Vec<HidEndpoint> {
    let parent = UsbParent {
        generation: UsbGeneration {
            sysfs_path: format!("/sys/devices/fixture/usb/{handle}").into_bytes(),
            device: 1,
            inode: handle as u64,
            changed: 1,
            changed_ns: 0,
        },
        vendor_id: 0x1532,
        product_id,
        product: Some(name.into()),
    };
    interfaces
        .iter()
        .map(|interface| HidEndpoint {
            path: format!("/dev/fixture-{handle}-{interface}").into_bytes(),
            vendor_id: 0x1532,
            product_id,
            interface: *interface,
            transport: HidTransport::Usb,
            product: Some(format!("Razer {name}")),
            association: HidAssociation::Usb {
                handle: UsbConnectionId::from_u128(handle),
                parent: parent.clone(),
            },
        })
        .collect()
}
fn two_usb_devices() -> InventoryView {
    let mut observation = view(InventoryPhase::Ready, true);
    // Counts/interface membership reflect the recorded two-mouse sysfs observation;
    // temporary paths and generation stamps are synthetic, never device IO.
    observation.endpoints = usb_endpoints(1, 0x0090, "Razer Naga Pro", &[0, 1, 2, 4, 3]);
    observation
        .endpoints
        .extend(usb_endpoints(2, 0x008a, "Razer Viper Mini", &[0, 1, 2]));
    observation.status.endpoints = 8;
    observation
}
#[test]
fn observed_usb_parents_render_a_mouse_and_receiver_disclosure() {
    let labels = labels(two_usb_devices());
    for expected in [
        "2 USB connections · 8 HID interfaces reported",
        "USB receivers",
        "Razer Viper Mini",
        "1532:008a · USB · 3 HID interfaces",
        "Partly mapped",
    ] {
        assert!(
            labels.iter().any(|s| s == expected),
            "{expected}: {labels:?}"
        );
    }
    for absent in [
        "Razer Razer Naga Pro",
        "Razer Naga Pro wireless dongle",
        "1532:0090 · Wireless dongle · 5 HID interfaces",
        "Razer Razer Viper Mini",
        "Recognised only",
        "Apply to device",
        "1600 DPI",
    ] {
        assert!(!labels.iter().any(|s| s == absent), "{absent}: {labels:?}");
    }
    assert_eq!(labels.iter().filter(|s| *s == "Partly mapped").count(), 1);
    assert_eq!(labels.iter().filter(|s| *s == "Configure").count(), 1);
    assert_eq!(
        labels
            .iter()
            .filter(|s| *s == "Refresh sensitivity stages")
            .count(),
        0
    );
    assert_eq!(
        labels
            .iter()
            .filter(|s| *s == "Refresh performance")
            .count(),
        0
    );
    assert_eq!(
        labels.iter().filter(|s| *s == "Razer Viper Mini").count(),
        1
    );
}
#[test]
fn gear_distinguishes_the_observed_naga_cable_and_receiver() {
    let mut observation = two_usb_devices();
    observation.endpoints = usb_endpoints(1, 0x0090, "Razer Naga Pro", &[0, 1, 2, 4, 3]);
    observation
        .endpoints
        .extend(usb_endpoints(2, 0x008f, "Razer Naga Pro", &[0, 1, 2, 3]));
    observation.status.endpoints = 9;

    let labels = labels(observation);
    for expected in [
        "2 USB connections · 9 HID interfaces reported",
        "USB receivers",
        "Razer Naga Pro",
        "1532:008f · USB · 4 HID interfaces",
    ] {
        assert!(labels.iter().any(|label| label == expected), "{expected}");
    }
    assert_eq!(labels.iter().filter(|s| *s == "Configure").count(), 1);
}
#[test]
fn matching_product_names_do_not_merge_separate_usb_connections_or_unresolved_interfaces() {
    let mut observation = view(InventoryPhase::Ready, true);
    observation.endpoints = usb_endpoints(1, 0x008a, "same\nname", &[0]);
    observation
        .endpoints
        .extend(usb_endpoints(2, 0x008a, "same\nname", &[0]));
    let mut unresolved = observation.endpoints[0].clone();
    unresolved.path = b"/dev/unresolved".to_vec();
    unresolved.association = HidAssociation::Unresolved;
    observation.endpoints.push(unresolved);
    observation.status.endpoints = 3;
    let labels = labels(observation);
    for expected in [
        "2 USB connections · 3 HID interfaces reported · 1 unresolved",
        "same\\nname",
        "/dev/unresolved",
    ] {
        assert!(
            labels.iter().any(|s| s == expected),
            "{expected}: {labels:?}"
        );
    }
    assert_eq!(labels.iter().filter(|s| *s == "same\\nname").count(), 2);
    assert_eq!(labels.iter().filter(|s| *s == "Partly mapped").count(), 2);
    assert_eq!(labels.iter().filter(|s| *s == "Recognised only").count(), 1);
}
#[test]
fn cached_usb_connections_keep_the_last_observation_label_after_failure() {
    let mut observation = two_usb_devices();
    observation.status.phase = InventoryPhase::Unavailable;
    observation.status.error = Some("fixture service loss".into());
    let labels = labels(observation);
    for expected in [
        "Inventory unavailable",
        "Last successful observation (cached)",
        "USB receivers",
        "Razer Viper Mini",
        "fixture service loss",
    ] {
        assert!(
            labels.iter().any(|s| s == expected),
            "{expected}: {labels:?}"
        );
    }
}

fn frame(ctx: &egui::Context, app: &mut DesktopApp, events: Vec<egui::Event>) -> egui::FullOutput {
    let mut output = ctx.run_ui(
        RawInput {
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
}
fn painted_labels(output: &egui::FullOutput) -> Vec<&str> {
    output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(text) => Some(text.galley.text()),
            _ => None,
        })
        .collect()
}
fn click(ctx: &egui::Context, app: &mut DesktopApp, id: egui::Id) {
    let point = ctx
        .read_response(id)
        .expect("visible control")
        .rect
        .center();
    for pressed in [true, false] {
        frame(
            ctx,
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
}

#[test]
fn a_usb_card_discloses_raw_member_interfaces_without_opening_a_configuration_route() {
    let mut app = DesktopApp::native(Box::new(Fixed(two_usb_devices())));
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![]);
    }
    let closed = frame(&ctx, &mut app, vec![]);
    assert!(!painted_labels(&closed).contains(&"/dev/fixture-1-0"));
    click(&ctx, &mut app, egui::Id::unique("native-usb-receivers"));
    let receivers = frame(&ctx, &mut app, vec![]);
    let labels = painted_labels(&receivers);
    assert!(labels.contains(&"Razer Naga Pro wireless dongle"));
    assert!(labels.contains(&"Mouse link unknown"));
    let details = egui::Id::unique(("native-usb-details", UsbConnectionId::from_u128(1)));
    click(&ctx, &mut app, details);
    let opened = frame(&ctx, &mut app, vec![]);
    let labels = painted_labels(&opened);
    for expected in [
        "Razer Razer Naga Pro",
        "/dev/fixture-1-0",
        "/dev/fixture-1-1",
        "/dev/fixture-1-2",
        "/dev/fixture-1-4",
        "/dev/fixture-1-3",
    ] {
        assert!(labels.contains(&expected), "{expected}: {labels:?}");
    }
    assert!(
        !labels.contains(&"/dev/fixture-2-0"),
        "Other USB card must remain closed"
    );
    assert_eq!(
        app.route,
        razinux_gui::ui::state::Route::Page(razinux_gui::ui::state::RailPage::Gear)
    );
    assert!(app.backend.devices().is_empty());

    ctx.read_response(details).unwrap().request_focus();
    for pressed in [true, false] {
        frame(
            &ctx,
            &mut app,
            vec![egui::Event::Key {
                key: egui::Key::Space,
                physical_key: Some(egui::Key::Space),
                pressed,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
    }
    let closed = frame(&ctx, &mut app, vec![]);
    assert!(
        !painted_labels(&closed).contains(&"/dev/fixture-1-0"),
        "Focused details must close with the keyboard"
    );
}

#[test]
fn both_usb_cards_and_existing_home_actions_fit_the_default_viewport() {
    let mut app = DesktopApp::native(Box::new(Fixed(two_usb_devices())));
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![]);
    }
    let disclosure = egui::Id::unique("native-usb-receivers");
    click(&ctx, &mut app, disclosure);
    frame(&ctx, &mut app, vec![]);
    let viewport = egui::Rect::from_min_size(egui::Pos2::ZERO, theme::WINDOW_SIZE.into());
    let footer = ctx
        .read_response(egui::Id::unique("native-manage-profiles"))
        .unwrap()
        .rect;
    for handle in [1, 2] {
        let details = ctx
            .read_response(egui::Id::unique((
                "native-usb-details",
                UsbConnectionId::from_u128(handle),
            )))
            .unwrap()
            .rect;
        assert!(viewport.contains_rect(details), "{details:?}");
        assert!(
            details.bottom() < footer.top(),
            "Details must stay above the existing footer: {details:?}"
        );
    }
    for id in ["home-rescan", "home-permissions", "native-manage-profiles"] {
        assert!(viewport.contains_rect(ctx.read_response(egui::Id::unique(id)).unwrap().rect));
    }
    let minimum = egui::Rect::from_min_size(egui::Pos2::ZERO, theme::WINDOW_MIN_SIZE.into());
    for _ in 0..3 {
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(minimum),
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
    }
    for id in ["home-rescan", "home-permissions", "native-manage-profiles"] {
        assert!(minimum.contains_rect(ctx.read_response(egui::Id::unique(id)).unwrap().rect));
    }
}

#[test]
fn gear_groups_observed_audio_with_hid_and_opens_stock_settings_for_the_selected_usb_parent() {
    use eframe::egui::{Event, Id, Key, Modifiers};
    use razinux_core::{
        ProfileId,
        audio_inventory::{PlaybackObservation, PlaybackSink, UsbPlaybackParent},
        workspace::SavedHeadsetModel,
    };
    use razinux_gui::{
        ui::{
            screens::profiles::{Dialog, ProfileSource},
            state::{RailPage, Route},
        },
        workspace_connection::ServiceConfig,
    };
    use razinux_service::session::Server;
    use std::{
        os::unix::fs::DirBuilderExt,
        path::PathBuf,
        sync::{Arc, Mutex},
        thread,
        time::{Duration, Instant},
    };
    struct Private(PathBuf);
    impl Private {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("rz-audio-gear-{}", ProfileId::new_v4()));
            std::fs::DirBuilder::new()
                .mode(0o700)
                .create(&path)
                .unwrap();
            Self(path)
        }
    }
    impl Drop for Private {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn parent(handle: u128, product: u16, name: &str) -> UsbParent {
        let HidAssociation::Usb { parent, .. } = usb_endpoints(handle, product, name, &[0])
            .pop()
            .unwrap()
            .association
        else {
            unreachable!()
        };
        parent
    }
    fn sink(serial: u64, parent: UsbParent, stereo: bool) -> PlaybackSink {
        PlaybackSink {
            serial,
            node_name: format!("fixture-audio-{serial}"),
            stereo,
            usb: Some(UsbPlaybackParent {
                alsa_card: parent.generation.inode as u32,
                pipewire_device_serial: parent.generation.inode + 100,
                parent,
            }),
        }
    }
    let first = parent(1, 0x0532, "Fixture wired speaker");
    let second = parent(2, 0x0532, "Fixture second speaker");
    let variant = parent(3, 0x05a3, "Fixture other variant");
    let unknown = parent(4, 0xffff, "Fixture unknown audio");
    let mut foreign = parent(5, 0x0532, "Other vendor audio");
    foreign.vendor_id = 0x046d;
    let observed = Arc::new(Mutex::new(PlaybackObservation {
        graph_cookie: 8,
        sinks: vec![
            sink(101, first.clone(), true),
            sink(105, first.clone(), false),
            sink(102, second.clone(), true),
            sink(103, variant, true),
            sink(104, unknown, false),
            sink(106, foreign, true),
        ],
    }));
    let read = Arc::clone(&observed);
    let runtime = Private::new();
    let state = Private::new();
    let server = Server::bind_state(&runtime.0, &state.0)
        .unwrap()
        .with_audio_playback_reader(move || Ok(read.lock().unwrap().clone()));
    let shutdown = server.shutdown_handle();
    let worker = thread::spawn(move || server.run());
    let mut view = view(InventoryPhase::Ready, true);
    view.endpoints = usb_endpoints(1, 0x0532, "Fixture wired speaker", &[0]);
    view.status.endpoints = 1;
    let mut app = DesktopApp::native(Box::new(Fixed(view)));
    app.configure_native_service(ServiceConfig {
        runtime: runtime.0.clone(),
        state: state.0.clone(),
        executable: PathBuf::from("/unused/razinux"),
        devices: false,
    });
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    let frame = |app: &mut DesktopApp, focus: Option<Id>| -> Vec<String> {
        if let Some(id) = focus {
            ctx.memory_mut(|memory| memory.request_focus(id));
        }
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    theme::WINDOW_SIZE.into(),
                )),
                events: focus
                    .map(|_| Event::Key {
                        key: Key::Enter,
                        physical_key: Some(Key::Enter),
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    })
                    .into_iter()
                    .collect(),
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        let labels = output
            .platform_output
            .accesskit_update
            .as_ref()
            .map(|tree| {
                tree.nodes
                    .iter()
                    .filter_map(|(_, node)| node.value().or(node.label()))
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        output.textures_delta.clear();
        labels
    };
    let wait = |app: &mut DesktopApp, target: &str| {
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            let labels = frame(app, None);
            if labels.iter().any(|label| label.contains(target)) {
                break labels;
            }
            assert!(Instant::now() < deadline, "missing {target}: {labels:?}");
            thread::sleep(Duration::from_millis(30));
        }
    };
    let labels = wait(&mut app, "4 audio playback devices");
    assert!(
        labels
            .iter()
            .any(|label| label.contains("4 USB connections"))
    );
    assert!(
        labels
            .iter()
            .any(|label| label == "USB audio · 2 playback sinks · 1 stereo")
    );
    assert_eq!(
        labels
            .iter()
            .filter(|label| label.as_str() == "Configure audio")
            .count(),
        3
    );
    assert!(
        !labels
            .iter()
            .any(|label| label.contains("Other vendor audio"))
    );
    frame(
        &mut app,
        Some(Id::unique(("native-configure-audio", &second.generation))),
    );
    assert_eq!(app.route, Route::Page(RailPage::Profiles));
    let Some(Dialog::New { name, source, .. }) = &mut app.profile_pages.dialog else {
        panic!("expected a new audio profile form");
    };
    assert_eq!(
        *source,
        ProfileSource::AudioDefaults(SavedHeadsetModel::LeviathanV2)
    );
    *name = "Gear speaker".into();
    for _ in 0..3 {
        frame(&mut app, None);
    }
    frame(&mut app, Some(Id::unique("profile-confirm")));
    let (profile, device) = match app.route {
        Route::SavedHeadsetAudio(profile, device) => (profile, device),
        route => panic!("unexpected route {route:?}"),
    };
    assert_eq!(app.workspace.profiles.len(), 1);
    for _ in 0..3 {
        frame(&mut app, None);
    }
    frame(
        &mut app,
        Some(
            Id::unique(("saved-headset-audio", profile, device))
                .with("audio-page-selector")
                .with(2usize),
        ),
    );
    wait(&mut app, "fixture-audio-102");
    observed
        .lock()
        .unwrap()
        .sinks
        .retain(|sink| sink.serial != 102);
    wait(&mut app, "Waiting for the selected USB speaker");
    app.navigate(Route::Page(RailPage::Gear));
    wait(&mut app, "3 audio playback devices");
    frame(
        &mut app,
        Some(Id::unique(("native-configure-audio", &first.generation))),
    );
    assert_eq!(app.route, Route::SavedHeadsetAudio(profile, device));
    assert_eq!(app.workspace.profiles.len(), 1);
    wait(&mut app, "fixture-audio-101");
    drop(app);
    shutdown.stop().unwrap();
    worker.join().unwrap().unwrap();
}

#[test]
fn a_recognised_mouse_mat_opens_the_saved_lighting_preset_from_gear() {
    use razinux_core::workspace::SavedMatModel;
    use razinux_gui::ui::{
        screens::{
            home::HomeAction,
            profiles::{Dialog, ProfileSource},
        },
        state::{RailPage, Route},
    };
    let mut observation = view(InventoryPhase::Ready, true);
    // Routing-only catalogue association on the existing synthetic USB fixture.
    // Interface membership is immaterial to the saved-profile selection.
    observation.endpoints = usb_endpoints(1, 0x0c05, "Razer Strider Chroma", &[0]);
    observation.status.endpoints = 1;
    let mut app = DesktopApp::native(Box::new(Fixed(observation)));
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![]);
    }
    let output = frame(&ctx, &mut app, vec![]);
    let labels = painted_labels(&output);
    assert!(labels.contains(&"Recognised only"));
    assert!(labels.contains(&"Edit saved settings"));
    let handle = UsbConnectionId::from_u128(1);
    let button = egui::Id::unique(("native-saved-profile", handle));
    assert!(ctx.read_response(button).is_some());
    // The pinned inventory fixture intentionally has no live resident. Exercise
    // the same routed action without granting any native device access.
    app.home_action(HomeAction::ConfigureSavedMat(handle));
    assert_eq!(app.route, Route::Page(RailPage::Profiles));
    assert!(matches!(
        app.profile_pages.dialog,
        Some(Dialog::New {
            source: ProfileSource::MatDefaults(SavedMatModel::StriderChroma),
            ..
        })
    ));
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![]);
    }
    click(&ctx, &mut app, egui::Id::unique("profile-confirm"));
    let profile = app.workspace.profiles.last().unwrap();
    let (&device, mat) = profile.imported_mats.first_key_value().unwrap();
    assert_eq!(mat.model, SavedMatModel::StriderChroma);
    assert!(profile.devices.is_empty());
    let route = Route::SavedMatLighting(profile.id, device);
    assert_eq!(app.route, route);
    app.navigate(Route::Page(RailPage::Gear));
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![]);
    }
    app.home_action(HomeAction::ConfigureSavedMat(handle));
    assert_eq!(app.route, route);
    assert_eq!(app.workspace.profiles.len(), 1);
    assert!(app.profile_application.is_none());
}
