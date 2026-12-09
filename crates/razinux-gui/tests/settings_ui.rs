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
fn activate(ctx: &egui::Context, app: &mut DesktopApp, key: &str) {
    warm(ctx, app);
    ctx.memory_mut(|m| m.request_focus(Id::unique("settings").with(key)));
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
fn fixture() -> (egui::Context, DesktopApp) {
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Page(RailPage::Settings));
    (ctx, app)
}
#[test]
fn settings_exposes_preferences_and_sample_diagnostics_without_claiming_a_running_service() {
    let (ctx, mut app) = fixture();
    let labels = warm(&ctx, &mut app);
    for expected in [
        "General",
        "Map a new device",
        "Installed · sample",
        "Device runtime pending",
        "Input access",
        "Saved preference only",
        "Violet",
    ] {
        assert!(
            labels.iter().any(|v| v == expected),
            "missing {expected}: {labels:?}"
        );
    }
    assert!(
        labels
            .iter()
            .any(|v| v.contains("not made, endorsed or supported by Razer"))
    );
    assert!(!labels.iter().any(|v| v == "Running"));
    for key in ["startup", "tray", "restart"] {
        assert!(
            !ctx.read_response(Id::unique("settings").with(key))
                .expect(key)
                .enabled()
        );
    }
}
#[test]
fn app_switching_intent_is_saved_and_failed_storage_leaves_the_previous_value() {
    let (ctx, mut app) = fixture();
    assert!(app.workspace.app_switching);
    activate(&ctx, &mut app, "switching");
    assert!(!app.workspace.app_switching);
    app.workspace_store_failed("Fixture storage failure".into());
    activate(&ctx, &mut app, "switching");
    assert!(!app.workspace.app_switching);
    assert!(app.workspace_error().is_some());
}
#[test]
fn settings_starts_the_selected_capture_and_opens_retained_capture_export() {
    let (ctx, mut app) = fixture();
    warm(&ctx, &mut app);
    assert_eq!(app.settings_pages.capture_device, Some(HEADSET_ID));
    activate(&ctx, &mut app, "start-capture");
    assert!(app.capture.active());
    assert_eq!(app.route, Route::Capture(HEADSET_ID));
    let now = app.started.elapsed().as_millis() as u64;
    app.poll_capture_tools(now);
    app.capture.stop(app.backend.as_mut()).unwrap();
    app.navigate(Route::Page(RailPage::Settings));
    assert!(warm(&ctx, &mut app).iter().any(|v| v.contains("unsaved")));
    activate(&ctx, &mut app, "export-capture");
    assert_eq!(app.route, Route::Capture(HEADSET_ID));
    assert!(app.capture_pages.dialog.is_some());
}
#[test]
fn settings_fix_opens_the_existing_setup_workflow() {
    let (ctx, mut app) = fixture();
    activate(&ctx, &mut app, "fix");
    assert_eq!(app.route, Route::Setup);
}
#[test]
fn an_assistive_accent_choice_updates_the_actual_settings_preference() {
    use egui::accesskit::{Action, ActionRequest, TreeId};
    fn target(
        ctx: &egui::Context,
        app: &mut DesktopApp,
        events: Vec<Event>,
        text: &str,
    ) -> Option<egui::accesskit::NodeId> {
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
        let target = out
            .platform_output
            .accesskit_update
            .as_ref()
            .and_then(|tree| {
                tree.nodes
                    .iter()
                    .find(|(_, n)| {
                        n.supports_action(Action::Click)
                            && (n.label() == Some(text) || n.value() == Some(text))
                    })
                    .map(|(id, _)| *id)
            });
        out.textures_delta.clear();
        target
    }
    fn click(id: egui::accesskit::NodeId) -> Event {
        Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node: id,
            data: None,
        })
    }
    let (ctx, mut app) = fixture();
    let violet = target(&ctx, &mut app, vec![], "Violet")
        .or_else(|| target(&ctx, &mut app, vec![], "Violet"))
        .expect("accessible accent dropdown");
    let cyan = target(&ctx, &mut app, vec![click(violet)], "Cyan")
        .or_else(|| target(&ctx, &mut app, vec![], "Cyan"))
        .expect("accessible Cyan choice");
    target(&ctx, &mut app, vec![click(cyan)], "Violet");
    assert_eq!(app.preferences.accent(), theme::Accent::Cyan);
    assert_eq!(
        ctx.global_style().visuals.hyperlink_color,
        theme::ACCENT_CYAN
    );
}
