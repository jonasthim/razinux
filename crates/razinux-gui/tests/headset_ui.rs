use eframe::egui::{self, Event, Id, Key, Modifiers, RawInput};
use razinux_core::{
    backend::*,
    device::*,
    mock::{HEADSET_ID, MockBackend},
    settings::*,
};
use razinux_gui::{
    app::DesktopApp,
    ui::{state::*, theme},
};
fn input(events: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            theme::WINDOW_SIZE.into(),
        )),
        events,
        ..Default::default()
    }
}
fn context() -> egui::Context {
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    ctx
}
fn frame(ctx: &egui::Context, app: &mut DesktopApp, events: Vec<Event>) -> Vec<String> {
    let mut out = ctx.run_ui(input(events), |ui| app.show(ui));
    let labels = out
        .platform_output
        .accesskit_update
        .as_ref()
        .map(|tree| {
            tree.nodes
                .iter()
                .filter_map(|(_, n)| n.value().or(n.label()))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    out.textures_delta.clear();
    labels
}
fn warm(ctx: &egui::Context, app: &mut DesktopApp) -> Vec<String> {
    let mut labels = vec![];
    for _ in 0..3 {
        labels.extend(frame(ctx, app, vec![]));
    }
    labels
}
fn activate(ctx: &egui::Context, app: &mut DesktopApp, id: Id) {
    warm(ctx, app);
    ctx.memory_mut(|m| m.request_focus(id));
    frame(
        ctx,
        app,
        vec![Event::Key {
            key: Key::Enter,
            physical_key: Some(Key::Enter),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
}
#[test]
fn headset_pages_expose_their_body_and_do_not_invent_an_audio_editor() {
    for (section, expected) in [
        (DeviceSection::Overview, "Equalizer, haptics, sidetone"),
        (DeviceSection::Lighting, "Brightness"),
        (DeviceSection::Audio, "Sample capture, not decoded"),
        (DeviceSection::Device, "Information"),
    ] {
        let ctx = context();
        let mut app = DesktopApp::demo();
        app.navigate(Route::Device(HEADSET_ID, section));
        let labels = warm(&ctx, &mut app);
        assert!(
            labels.iter().any(|v| v == expected),
            "{section:?}: missing {expected}; {labels:?}"
        );
        if section == DeviceSection::Audio {
            assert!(!labels.iter().any(|v| v == "Seen in captures, not decoded"));
            assert_eq!(app.drafts[&HEADSET_ID].dock(true), DockState::Hidden);
        }
        if section == DeviceSection::Device {
            assert!(
                !labels
                    .iter()
                    .any(|v| v == "Surface calibration" || v == "Pair with a dongle")
            );
        }
    }
}
#[test]
fn selected_headset_zone_previews_without_saving_and_navigation_restores_it() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    let original = app.backend.read(HEADSET_ID).unwrap();
    let profile = app.workspace.profiles[0].clone();
    app.navigate(Route::Device(HEADSET_ID, DeviceSection::Overview));
    activate(
        &ctx,
        &mut app,
        Id::unique(("headset-open", HEADSET_ID, "Lighting")),
    );
    assert_eq!(
        app.route,
        Route::Device(HEADSET_ID, DeviceSection::Lighting)
    );
    activate(
        &ctx,
        &mut app,
        Id::unique(("zone-lighting", HEADSET_ID))
            .with("zone")
            .with(0usize),
    );
    activate(
        &ctx,
        &mut app,
        Id::unique(("lighting-effect", HEADSET_ID, "Breathing")),
    );
    let observed = app.backend.read(HEADSET_ID).unwrap();
    assert_eq!(observed.lighting().zones[0].effect, Effect::Breathing);
    assert_eq!(observed.lighting().zones[1], original.lighting().zones[1]);
    assert_eq!(app.workspace.profiles[0], profile);
    app.navigate(Route::Device(HEADSET_ID, DeviceSection::Audio));
    assert_eq!(app.backend.read(HEADSET_ID).unwrap(), original);
    app.navigate(Route::Device(HEADSET_ID, DeviceSection::Lighting));
    activate(
        &ctx,
        &mut app,
        Id::unique(("lighting-effect", HEADSET_ID, "Spectrum")),
    );
    activate(&ctx, &mut app, Id::unique(("dock", "Discard")));
    assert_eq!(app.backend.read(HEADSET_ID).unwrap(), original);
    assert_eq!(app.drafts[&HEADSET_ID].edited, original);
    assert_eq!(app.workspace.profiles[0], profile);
}
#[test]
fn capture_and_catalogue_links_are_real_navigation_without_audio_writes() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(HEADSET_ID, DeviceSection::Audio));
    activate(
        &ctx,
        &mut app,
        Id::unique(("not-mapped", HEADSET_ID)).with("capture"),
    );
    assert_eq!(app.route, Route::Capture(HEADSET_ID));
    app.navigate(Route::Device(HEADSET_ID, DeviceSection::Audio));
    activate(
        &ctx,
        &mut app,
        Id::unique(("not-mapped", HEADSET_ID)).with("catalogue"),
    );
    assert_eq!(app.route, Route::Page(RailPage::Devices));
}
struct Custom(MockBackend);
impl DeviceBackend for Custom {
    fn devices(&self) -> Vec<Device> {
        let mut d = self.0.devices();
        let device = d.iter_mut().find(|d| d.id == HEADSET_ID).unwrap();
        device.model = "Unfamiliar headset".into();
        let gap = device.gaps.get_mut(&Capability::Audio).unwrap();
        gap.features = vec![MissingFeature {
            label: "Custom control".into(),
            state: GapState::NotYet,
        }];
        gap.summary = "Custom controls".into();
        d
    }
    fn read(&self, id: DeviceId) -> Result<DeviceSettings, BackendError> {
        self.0.read(id)
    }
    fn apply(&mut self, _: DeviceId, _: &DeviceSettings) -> Result<ApplyReport, BackendError> {
        panic!("Audio help must never apply")
    }
    fn preview_lighting(&mut self, _: DeviceId, _: &LightingSettings) -> Result<(), BackendError> {
        panic!("Audio help must never preview")
    }
    fn restore_lighting(&mut self, _: DeviceId) -> Result<(), BackendError> {
        Ok(())
    }
}
#[test]
fn unknown_headset_uses_backend_gap_metadata_instead_of_a_model_lookup() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.backend = Box::new(Custom(MockBackend::new()));
    app.navigate(Route::Device(HEADSET_ID, DeviceSection::Audio));
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|v| v == "Custom control"));
    assert!(!labels.iter().any(|v| v == "Equalizer"));
}
#[test]
fn offline_headset_settings_can_be_saved_without_a_fake_application() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    let mut b = MockBackend::new();
    b.set_connected(HEADSET_ID, false).unwrap();
    app.backend = Box::new(b);
    app.navigate(Route::Device(HEADSET_ID, DeviceSection::Lighting));
    activate(&ctx, &mut app, Id::unique(("edit-saved", HEADSET_ID)));
    activate(
        &ctx,
        &mut app,
        Id::unique(("lighting-effect", HEADSET_ID, "Breathing")),
    );
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));
    assert!(
        app.workspace.profiles[0].devices[&HEADSET_ID]
            .lighting()
            .zones
            .iter()
            .all(|z| z.effect == Effect::Breathing)
    );
    assert!(
        app.notices
            .items
            .iter()
            .any(|n| n.kind == NoticeKind::Failure && n.message == "Device not connected")
    );
}
