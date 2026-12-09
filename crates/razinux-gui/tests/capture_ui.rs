use eframe::egui::{self, Event, Id, Key, Modifiers, RawInput};
use razinux_core::mock::HEADSET_ID;
use razinux_gui::{
    app::DesktopApp,
    ui::{state::*, theme},
};
fn frame(ctx: &egui::Context, app: &mut DesktopApp, events: Vec<Event>) -> Vec<String> {
    let mut out = ctx.run_ui(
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
    let labels = out
        .platform_output
        .accesskit_update
        .as_ref()
        .map(|t| {
            t.nodes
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
fn enter() -> Event {
    Event::Key {
        key: Key::Enter,
        physical_key: Some(Key::Enter),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}
fn activate(ctx: &egui::Context, app: &mut DesktopApp, name: &str) {
    warm(ctx, app);
    ctx.memory_mut(|m| m.request_focus(Id::unique("capture").with(name)));
    frame(ctx, app, vec![enter()]);
}
fn fixture() -> (egui::Context, DesktopApp) {
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    let mut app = DesktopApp::demo();
    app.started = std::time::Instant::now() - std::time::Duration::from_secs(42);
    app.begin_capture(HEADSET_ID, 0).unwrap();
    (ctx, app)
}
#[test]
fn capture_screen_labels_demonstration_data_and_marks_the_observed_reports() {
    let (ctx, mut app) = fixture();
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|v| v == "How to capture"));
    assert!(labels.iter().any(|v| v.contains("authored samples")));
    assert!(labels.iter().any(|v| v == "Live reports"));
    app.capture_pages.next_change = "Volume wheel up".into();
    activate(&ctx, &mut app, "mark");
    assert_eq!(app.capture.snapshot().unwrap().marks.len(), 1);
    assert_eq!(
        app.capture.snapshot().unwrap().marks[0]
            .report_indices
            .len(),
        10
    );
    assert!(app.capture.active());
}
#[test]
fn stop_and_save_opens_an_explicit_file_dialog_with_cancel_as_default() {
    let (ctx, mut app) = fixture();
    activate(&ctx, &mut app, "stop");
    assert!(!app.capture.active());
    assert!(app.capture.has_unsaved());
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|v| v == "Capture file"));
    assert_eq!(
        ctx.memory(|m| m.focused()),
        Some(Id::unique("capture-dialog-cancel"))
    );
    frame(&ctx, &mut app, vec![enter()]);
    assert!(app.capture_pages.dialog.is_none());
    assert!(app.capture.has_unsaved());
}
#[test]
fn cancel_stops_the_sample_session_and_returns_to_settings_without_saving() {
    let (ctx, mut app) = fixture();
    activate(&ctx, &mut app, "cancel");
    assert!(!app.capture.active());
    assert!(app.capture.document().is_none());
    assert_eq!(app.route, Route::Page(RailPage::Settings));
}

#[test]
fn discarding_a_completed_capture_requires_its_explicit_confirmation() {
    let (ctx, mut app) = fixture();
    activate(&ctx, &mut app, "stop");
    warm(&ctx, &mut app);
    frame(&ctx, &mut app, vec![enter()]);
    assert!(app.capture_pages.dialog.is_none());
    activate(&ctx, &mut app, "secondary");
    warm(&ctx, &mut app);
    assert_eq!(
        ctx.memory(|m| m.focused()),
        Some(Id::unique("capture-dialog-cancel"))
    );
    frame(&ctx, &mut app, vec![enter()]);
    assert!(app.capture.document().is_some());
    activate(&ctx, &mut app, "secondary");
    warm(&ctx, &mut app);
    ctx.memory_mut(|m| m.request_focus(Id::unique("capture-dialog-confirm")));
    frame(&ctx, &mut app, vec![enter()]);
    assert!(app.capture.document().is_none());
    assert!(!app.capture.has_unsaved());
}
#[test]
fn virtual_report_rows_use_the_declared_pitch_and_stable_absolute_indices() {
    let (ctx, mut app) = fixture();
    warm(&ctx, &mut app);
    let first = ctx
        .read_response(Id::unique("capture").with(("report", 0usize)))
        .expect("first visible report");
    let second = ctx
        .read_response(Id::unique("capture").with(("report", 1usize)))
        .expect("second visible report");
    assert!((second.rect.top() - first.rect.top() - theme::capture::LOG_ROW).abs() < f32::EPSILON);
}
#[test]
fn a_previously_exported_capture_does_not_change_the_device_selected_for_a_new_capture() {
    use razinux_core::mock::MOUSE_ID;
    let (ctx, mut app) = fixture();
    warm(&ctx, &mut app);
    app.capture.stop(app.backend.as_mut()).unwrap();
    let previous = app.capture.document().unwrap().clone();
    app.capture.ack_export(app.capture.completed_id().unwrap());
    app.navigate(Route::Capture(MOUSE_ID));
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|v| v == "Start capture"));
    assert!(labels.iter().any(|v| v.contains("DeathAdder V3 Pro")));
    assert!(labels.iter().any(|v| v == "No reports yet"));
    activate(&ctx, &mut app, "stop");
    assert_eq!(app.capture.snapshot().unwrap().device, MOUSE_ID);
    activate(&ctx, &mut app, "cancel");
    assert_eq!(app.capture.document(), Some(&previous));
}
