use eframe::egui::{self, Event, Id, Key, Modifiers, RawInput};
use razinux_core::catalogue::TypeFilter;
use razinux_gui::{
    app::DesktopApp,
    native_backend::NativeBackend,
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
#[test]
fn catalogue_filters_show_actual_sample_support_without_inventing_extra_models() {
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Page(RailPage::Devices));
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|s| s.contains("Demonstration catalogue")));
    assert!(labels.iter().any(|s| s == "DeathAdder V3 Pro"));
    assert!(labels.iter().any(|s| s == "Kraken V3"));
    assert!(!labels.iter().any(|s| s == "Viper V2 Pro"));
    app.catalogue_pages.kind = TypeFilter::Keyboards;
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|s| s == "BlackWidow V4 75%"));
    assert!(!labels.iter().any(|s| s == "Kraken V3"));
    app.catalogue_pages.query = "nothing matches".into();
    assert!(
        warm(&ctx, &mut app)
            .iter()
            .any(|s| s == "No models match your filters.")
    );
    app.catalogue_pages.query.clear();
    warm(&ctx, &mut app);
    ctx.memory_mut(|m| m.request_focus(Id::unique("catalogue").with("help")));
    frame(
        &ctx,
        &mut app,
        vec![Event::Key {
            key: Key::Enter,
            physical_key: Some(Key::Enter),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert_eq!(app.route, Route::Page(RailPage::Settings));
}
#[test]
fn catalogue_type_segments_are_keyboard_accessible() {
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    let mut app = DesktopApp::demo();
    app.navigate(Route::Page(RailPage::Devices));
    warm(&ctx, &mut app);
    ctx.memory_mut(|m| m.request_focus(Id::unique("catalogue").with("filter").with(3usize)));
    frame(
        &ctx,
        &mut app,
        vec![Event::Key {
            key: Key::Enter,
            physical_key: Some(Key::Enter),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert_eq!(app.catalogue_pages.kind, TypeFilter::Headsets);
}

#[test]
fn native_catalogue_displays_tested_and_unmapped_models_without_a_resident() {
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    let backend = NativeBackend::unavailable("No resident in this test".into());
    let mut app = DesktopApp::native(Box::new(backend));
    app.navigate(Route::Page(RailPage::Devices));
    app.catalogue_pages.query = "naga pro".into();
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|label| label == "RAZER NAGA PRO"));
    assert!(labels.iter().any(|label| label == "Partly mapped"));
    assert!(!labels.iter().any(|label| label == "Fully mapped"));

    app.catalogue_pages.kind = TypeFilter::Keyboards;
    app.catalogue_pages.query = "BlackWidow V4".into();
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|label| label.contains("BlackWidow V4")));
    assert!(labels.iter().any(|label| label == "Recognised only"));
    assert!(!labels.iter().any(|label| label == "Partly mapped"));
    assert!(!labels.iter().any(|label| label == "Configure"));
}
