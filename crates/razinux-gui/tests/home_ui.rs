use eframe::egui::{self, Event, Id, Key, Modifiers, RawInput};
use razinux_core::{
    backend::DeviceBackend,
    mock::{MOUSE_ID, MockBackend},
};
use razinux_gui::{
    app::DesktopApp,
    ui::{screens::home::*, state::*, theme},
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
fn enter() -> Event {
    Event::Key {
        key: Key::Enter,
        physical_key: Some(Key::Enter),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}
fn context() -> egui::Context {
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    ctx
}
fn warm(ctx: &egui::Context, app: &mut DesktopApp, id: Id) {
    for _ in 0..3 {
        let mut out = ctx.run_ui(input(vec![]), |ui| app.show(ui));
        out.textures_delta.clear();
    }
    ctx.memory_mut(|m| m.request_focus(id));
}
// Catches a Configure control that looks functional but never dispatches navigation.
#[test]
fn configure_is_keyboard_reachable_and_opens_that_devices_overview() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    warm(&ctx, &mut app, Id::unique(("home-configure", MOUSE_ID)));
    let mut out = ctx.run_ui(input(vec![enter()]), |ui| app.show(ui));
    out.textures_delta.clear();
    assert_eq!(app.route, Route::Device(MOUSE_ID, DeviceSection::Overview));
    assert!(app.drafts.contains_key(&MOUSE_ID));
}
// Catches an empty-state link that cannot reach the actual permission-repair workflow.
#[test]
fn empty_inventory_opens_setup_and_rechecks_through_the_backend() {
    let mut backend = MockBackend::new();
    for device in backend.devices() {
        backend.set_connected(device.id, false).unwrap();
    }
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.backend = Box::new(backend);
    warm(&ctx, &mut app, Id::unique("home-permissions"));
    let mut out = ctx.run_ui(input(vec![enter()]), |ui| app.show(ui));
    out.textures_delta.clear();
    assert_eq!(app.route, Route::Setup);
    assert!(
        app.home
            .setup
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap()
            .demonstration
    );
}
// Catches drawing device text only to the painter, hiding the actual inventory from assistive tools.
#[test]
fn list_exposes_device_names_support_and_actual_settings_as_accessible_text() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.home.view = HomeView::List;
    let mut labels = Vec::new();
    for _ in 0..3 {
        let mut out = ctx.run_ui(input(vec![]), |ui| app.show(ui));
        if let Some(tree) = out.platform_output.accesskit_update.as_ref() {
            labels.extend(
                tree.nodes
                    .iter()
                    .filter_map(|(_, n)| n.value().or(n.label()))
                    .map(str::to_owned),
            );
        }
        out.textures_delta.clear();
    }
    for name in [
        "DeathAdder V3 Pro",
        "BlackWidow V4 75%",
        "Kraken V3",
        "Partly mapped",
    ] {
        assert!(
            labels.iter().any(|label| label == name),
            "missing {name}; actual labels: {labels:?}"
        );
    }
    assert!(
        labels
            .iter()
            .any(|label| label.starts_with("1600 DPI · 1000 Hz"))
    );
}
// Copy is a clipboard operation, never an installer/hardware execution.
#[test]
fn setup_copies_the_actual_read_only_installer_check_command() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Setup);
    warm(&ctx, &mut app, Id::unique(("setup-copy", 0usize)));
    let mut out = ctx.run_ui(input(vec![enter()]), |ui| app.show(ui));
    assert!(out.platform_output.commands.iter().any(|command|matches!(command,egui::OutputCommand::CopyText(text) if text=="razinux-setup check-access")));
    out.textures_delta.clear();
}
