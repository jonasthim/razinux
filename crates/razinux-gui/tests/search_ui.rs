use eframe::egui::{self, Event, Id, Key, Modifiers, RawInput};
use razinux_core::mock::{HEADSET_ID, KEYBOARD_ID, MOUSE_ID};
use razinux_gui::{
    app::DesktopApp,
    search::Command,
    ui::{state::*, theme},
};
fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers,
    }
}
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
fn fixture() -> (egui::Context, DesktopApp) {
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    let mut app = DesktopApp::demo();
    app.open_search();
    app.search_query = "light".into();
    (ctx, app)
}
#[test]
fn palette_renders_actual_results_and_keyboard_navigation_opens_the_selected_section() {
    let (ctx, mut app) = fixture();
    let labels = warm(&ctx, &mut app);
    for wanted in [
        "DeathAdder V3 Pro · Lighting",
        "BlackWidow V4 75% · Lighting",
        "Kraken V3 · Lighting",
        "Turn all lighting off",
        "Match lighting across devices",
    ] {
        assert!(labels.iter().any(|v| v == wanted), "missing {wanted}");
    }
    assert_eq!(
        app.search_pages.selection.command,
        Some(Command::Go(Route::Device(
            MOUSE_ID,
            DeviceSection::Lighting
        )))
    );
    frame(&ctx, &mut app, vec![key(Key::ArrowDown, Modifiers::NONE)]);
    assert_eq!(
        app.search_pages.selection.command,
        Some(Command::Go(Route::Device(
            KEYBOARD_ID,
            DeviceSection::Lighting
        )))
    );
    frame(&ctx, &mut app, vec![key(Key::Enter, Modifiers::NONE)]);
    assert!(!app.search_open);
    assert_eq!(
        app.route,
        Route::Device(KEYBOARD_ID, DeviceSection::Lighting)
    );
}
#[test]
fn palette_opens_the_saved_buttons_of_an_inactive_unassigned_naga() {
    use razinux_core::{synapse4::Synapse4File, workspace::ImportConflict};

    let (ctx, mut app) = fixture();
    let file = Synapse4File::from_bytes(include_bytes!(
        "../../razinux/tests/fixtures/naga-brightness.synapse4"
    ))
    .unwrap();
    let bundle = file.draft_unbound_naga_wired_profile(0, false).unwrap();
    let &device = bundle.profile.imported_mice.keys().next().unwrap();
    assert!(bundle.profile.imported_mice[&device].target.is_none());
    let expected = format!("Edit saved settings · {}", bundle.profile.name);
    let profile = app
        .workspace
        .import_profile(bundle, ImportConflict::KeepBoth)
        .unwrap();
    let before = app.workspace.clone();
    assert_ne!(before.active_profile, Some(profile));
    app.search_query = "edit saved settings naga".into();

    let labels = warm(&ctx, &mut app);
    assert!(labels.contains(&expected), "missing {expected}");
    let route = Route::SavedMouseButtons(profile, device);
    let command = Command::Go(route);
    assert_eq!(app.search_pages.selection.command, Some(command));
    frame(&ctx, &mut app, vec![key(Key::Enter, Modifiers::NONE)]);
    assert!(!app.search_open);
    assert_eq!(app.route, route);
    assert_eq!(app.workspace, before);

    app.navigate(Route::Page(RailPage::Gear));
    let saved = app.workspace.profiles.last_mut().unwrap();
    saved.mouse_keys.clear();
    saved.mouse_buttons.clear();
    assert!(app.execute_search(command).is_err());
    assert_eq!(app.route, Route::Page(RailPage::Gear));
}

#[test]
fn an_explicitly_focused_result_opens_its_own_stable_command() {
    let (ctx, mut app) = fixture();
    warm(&ctx, &mut app);
    let command = Command::Go(Route::Device(HEADSET_ID, DeviceSection::Lighting));
    ctx.memory_mut(|m| m.request_focus(Id::unique(("search-result", command))));
    frame(&ctx, &mut app, vec![key(Key::Enter, Modifiers::NONE)]);
    assert_eq!(
        app.route,
        Route::Device(HEADSET_ID, DeviceSection::Lighting)
    );
    assert!(!app.search_open);
}
#[test]
fn no_match_keeps_the_query_and_escape_closes_without_changing_the_route() {
    let (ctx, mut app) = fixture();
    app.search_query = "definitely no matching result".into();
    let route = app.route;
    assert!(warm(&ctx, &mut app).iter().any(|v| v == "No results found"));
    frame(&ctx, &mut app, vec![key(Key::Enter, Modifiers::NONE)]);
    assert!(app.search_open);
    frame(&ctx, &mut app, vec![key(Key::Escape, Modifiers::NONE)]);
    assert!(!app.search_open);
    assert_eq!(app.route, route);
}
#[test]
fn ctrl_k_does_not_open_a_second_modal_over_capture_export() {
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    let mut app = DesktopApp::demo();
    app.begin_capture(HEADSET_ID, 0).unwrap();
    app.stop_capture_and_export(0);
    warm(&ctx, &mut app);
    frame(&ctx, &mut app, vec![key(Key::K, Modifiers::CTRL)]);
    assert!(!app.search_open);
    assert!(app.capture_pages.dialog.is_some());
    assert!(!ctx.read_response(Id::unique("search")).unwrap().enabled());
}

#[test]
fn a_pointer_click_opens_the_clicked_row_without_applying_a_lighting_action() {
    let (ctx, mut app) = fixture();
    warm(&ctx, &mut app);
    let command = Command::Go(Route::Device(HEADSET_ID, DeviceSection::Lighting));
    let pos = ctx
        .read_response(Id::unique(("search-result", command)))
        .unwrap()
        .rect
        .center();
    for pressed in [true, false] {
        frame(
            &ctx,
            &mut app,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
    assert_eq!(
        app.route,
        Route::Device(HEADSET_ID, DeviceSection::Lighting)
    );
    assert!(!app.search_open);
    assert!(
        app.drafts
            .values()
            .all(|d| d.dock(true) == DockState::Hidden)
    );
}
#[test]
fn query_stays_focused_after_arrows_and_typing_reconciles_the_selection() {
    let (ctx, mut app) = fixture();
    warm(&ctx, &mut app);
    frame(&ctx, &mut app, vec![key(Key::ArrowDown, Modifiers::NONE)]);
    assert_eq!(
        ctx.memory(|m| m.focused()),
        Some(Id::unique("search-query"))
    );
    frame(&ctx, &mut app, vec![Event::Text(" kraken".into())]);
    assert_eq!(app.search_query, "light kraken");
    assert_eq!(
        app.search_pages.selection.command,
        Some(Command::Go(Route::Device(
            HEADSET_ID,
            DeviceSection::Lighting
        )))
    );
    frame(&ctx, &mut app, vec![key(Key::Enter, Modifiers::NONE)]);
    assert_eq!(
        app.route,
        Route::Device(HEADSET_ID, DeviceSection::Lighting)
    );
}
#[test]
fn large_result_lists_scroll_to_the_keyboard_selection_using_absolute_ids() {
    let (ctx, mut app) = fixture();
    let template = app.workspace.profiles[0].clone();
    app.workspace.profiles = (0..1000)
        .map(|i| {
            let mut p = template.clone();
            p.id = razinux_core::ProfileId::from_u128(1000 + i);
            p.name = format!("Result {i:04}");
            p
        })
        .collect();
    app.search_query = "Profile Result".into();
    warm(&ctx, &mut app);
    frame(
        &ctx,
        &mut app,
        (0..50)
            .map(|_| key(Key::ArrowDown, Modifiers::NONE))
            .collect(),
    );
    let target = Command::Profile(app.workspace.profiles[50].id);
    assert_eq!(app.search_pages.selection.command, Some(target));
    warm(&ctx, &mut app);
    assert!(
        ctx.read_response(Id::unique(("search-result", target)))
            .is_some()
    );
    assert!(
        ctx.read_response(Id::unique((
            "search-result",
            Command::Profile(app.workspace.profiles[0].id)
        )))
        .is_none()
    );
    frame(&ctx, &mut app, vec![key(Key::Enter, Modifiers::NONE)]);
    assert_eq!(app.route, Route::Page(RailPage::Profiles));
    assert_eq!(
        app.profile_pages.focus_profile,
        Some(app.workspace.profiles[50].id)
    );
}

#[test]
fn palette_rows_follow_the_reference_geometry() {
    let (ctx, mut app) = fixture();
    warm(&ctx, &mut app);
    let row = ctx
        .read_response(Id::unique((
            "search-result",
            Command::Go(Route::Device(MOUSE_ID, DeviceSection::Lighting)),
        )))
        .unwrap()
        .rect;
    assert!((row.top() - 197.).abs() < 1., "first result: {row:?}");
    assert!((row.left() - 349.).abs() < 2., "first result: {row:?}");
}
