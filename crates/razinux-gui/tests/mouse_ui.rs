use eframe::egui::{self, Event, Id, Key, Modifiers, RawInput};
use razinux_core::{
    mock::{MOUSE_ID, MockBackend},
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
fn activate(ctx: &egui::Context, app: &mut DesktopApp, id: Id) {
    for _ in 0..3 {
        frame(ctx, app, vec![]);
    }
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
fn every_mouse_page_exposes_its_body_as_accessible_text() {
    for (section, expected) in [
        (DeviceSection::Overview, "Stage 3 of 5"),
        (DeviceSection::Performance, "Sensitivity stages"),
        (DeviceSection::Buttons, "ASSIGNMENT"),
        (DeviceSection::Lighting, "Brightness"),
        (DeviceSection::Device, "What Razinux can control"),
    ] {
        let ctx = context();
        let mut app = DesktopApp::demo();
        app.navigate(Route::Device(MOUSE_ID, section));
        let mut labels = vec![];
        for _ in 0..3 {
            labels.extend(frame(&ctx, &mut app, vec![]));
        }
        assert!(
            labels.iter().any(|s| s == expected),
            "{section:?}: missing {expected}; {labels:?}"
        );
    }
}
#[test]
fn overview_card_navigation_and_stage_selection_are_keyboard_operable() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Overview));
    activate(
        &ctx,
        &mut app,
        Id::unique(("mouse-open", MOUSE_ID, "Performance")),
    );
    assert_eq!(
        app.route,
        Route::Device(MOUSE_ID, DeviceSection::Performance)
    );
    activate(
        &ctx,
        &mut app,
        Id::unique(("mouse-stage", MOUSE_ID, 0usize)),
    );
    let DeviceSettings::Mouse(s) = &app.drafts[&MOUSE_ID].edited else {
        panic!()
    };
    assert_eq!(s.sensitivity.active, 0);
    let DeviceSettings::Mouse(s) = app.backend.read(MOUSE_ID).unwrap() else {
        panic!()
    };
    assert_eq!(s.sensitivity.active, 2);
}
#[test]
fn selecting_an_effect_previews_without_saving_or_applying_other_edits() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Lighting));
    let profile = app.workspace.profiles[0].clone();
    activate(
        &ctx,
        &mut app,
        Id::unique(("lighting-effect", MOUSE_ID, "Breathing")),
    );
    assert!(
        app.backend
            .read(MOUSE_ID)
            .unwrap()
            .lighting()
            .zones
            .iter()
            .all(|z| z.effect == Effect::Breathing)
    );
    assert_eq!(app.workspace.profiles[0], profile);
}
#[test]
fn disconnected_page_requires_explicit_saved_settings_editing() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    let mut b = MockBackend::new();
    b.set_connected(MOUSE_ID, false).unwrap();
    app.backend = Box::new(b);
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Performance));
    let mut labels = vec![];
    for _ in 0..3 {
        labels.extend(frame(&ctx, &mut app, vec![]));
    }
    assert!(
        labels
            .iter()
            .any(|s| s == "DeathAdder V3 Pro is not connected")
    );
    assert!(!labels.iter().any(|s| s == "Sensitivity stages"));
    activate(&ctx, &mut app, Id::unique(("edit-saved", MOUSE_ID)));
    let mut labels = vec![];
    for _ in 0..3 {
        labels.extend(frame(&ctx, &mut app, vec![]));
    }
    assert!(labels.iter().any(|s| s == "Sensitivity stages"));
    assert!(
        labels
            .iter()
            .any(|s| s == "Editing saved settings · device not connected")
    );
}

#[test]
fn zone_and_button_layer_selectors_change_only_the_selected_target() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Lighting));
    let zone = Id::unique(("zone-lighting", MOUSE_ID))
        .with("zone")
        .with(0usize);
    activate(&ctx, &mut app, zone);
    assert_eq!(app.mouse_pages[&MOUSE_ID].zone.as_deref(), Some("logo"));
    activate(
        &ctx,
        &mut app,
        Id::unique(("lighting-effect", MOUSE_ID, "Breathing")),
    );
    let settings = app.backend.read(MOUSE_ID).unwrap();
    assert_eq!(settings.lighting().zones[0].effect, Effect::Breathing);
    assert_eq!(settings.lighting().zones[1].effect, Effect::Static);
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Buttons));
    activate(
        &ctx,
        &mut app,
        Id::unique(("mouse-buttons", MOUSE_ID))
            .with("layer")
            .with(1usize),
    );
    assert_eq!(app.mouse_pages[&MOUSE_ID].layer, 1);
}
#[test]
fn invalid_hex_text_is_visible_and_never_sent_as_a_preview() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Lighting));
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![]);
    }
    let original = app.backend.read(MOUSE_ID).unwrap();
    ctx.memory_mut(|m| m.request_focus(Id::unique(("zone-lighting", MOUSE_ID)).with("hex-input")));
    frame(
        &ctx,
        &mut app,
        vec![
            Event::Key {
                key: Key::A,
                physical_key: Some(Key::A),
                pressed: true,
                repeat: false,
                modifiers: Modifiers {
                    command: true,
                    ..Modifiers::CTRL
                },
            },
            Event::Text("ZZZZZZ".into()),
        ],
    );
    assert_eq!(app.mouse_pages[&MOUSE_ID].hex, "ZZZZZZ");
    let mut labels = vec![];
    for _ in 0..3 {
        labels.extend(frame(&ctx, &mut app, vec![]));
    }
    assert!(
        labels.iter().any(|s| s == "Six hex digits needed"),
        "{labels:?}"
    );
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), original);
    assert!(!app.drafts[&MOUSE_ID].has_preview());
}

struct Unmapped(MockBackend);
impl razinux_core::backend::DeviceBackend for Unmapped {
    fn devices(&self) -> Vec<razinux_core::device::Device> {
        use razinux_core::device::*;
        let mut devices = self.0.devices();
        for d in &mut devices {
            if d.id == MOUSE_ID {
                for c in [
                    Capability::Buttons,
                    Capability::Lighting,
                    Capability::Sensitivity,
                ] {
                    d.capabilities.insert(c, CapLevel::NotYet);
                }
            }
        }
        devices
    }
    fn read(
        &self,
        id: razinux_core::device::DeviceId,
    ) -> Result<DeviceSettings, razinux_core::backend::BackendError> {
        self.0.read(id)
    }
    fn apply(
        &mut self,
        _: razinux_core::device::DeviceId,
        _: &DeviceSettings,
    ) -> Result<razinux_core::backend::ApplyReport, razinux_core::backend::BackendError> {
        panic!("Unmapped UI must not apply settings")
    }
    fn preview_lighting(
        &mut self,
        _: razinux_core::device::DeviceId,
        _: &LightingSettings,
    ) -> Result<(), razinux_core::backend::BackendError> {
        panic!("Unmapped UI must not preview")
    }
    fn restore_lighting(
        &mut self,
        _: razinux_core::device::DeviceId,
    ) -> Result<(), razinux_core::backend::BackendError> {
        Ok(())
    }
}
#[test]
fn unmapped_capabilities_show_help_instead_of_functioning_controls() {
    for (section, forbidden) in [
        (DeviceSection::Buttons, "Assignment"),
        (DeviceSection::Lighting, "Brightness"),
        (DeviceSection::Performance, "Stage 1"),
    ] {
        let ctx = context();
        let mut app = DesktopApp::demo();
        app.backend = Box::new(Unmapped(MockBackend::new()));
        app.navigate(Route::Device(MOUSE_ID, section));
        let mut labels = vec![];
        for _ in 0..3 {
            labels.extend(frame(&ctx, &mut app, vec![]));
        }
        assert!(labels.iter().any(|s| s == "Not mapped yet"));
        assert!(!labels.iter().any(|s| s == forbidden));
    }
}

#[test]
fn key_assignment_dialog_keeps_invalid_input_local_and_chooses_a_valid_key_as_a_draft() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Buttons));
    let original = app.drafts[&MOUSE_ID].edited.clone();
    let choose_button = Id::unique(("button-key-dialog", MOUSE_ID)).with("choose");
    app.mouse_pages.entry(MOUSE_ID).or_default().key_edit = Some((0, 5, String::new()));
    activate(&ctx, &mut app, choose_button);
    assert!(app.mouse_pages[&MOUSE_ID].key_edit.is_some());
    assert_eq!(app.drafts[&MOUSE_ID].edited, original);
    app.mouse_pages
        .get_mut(&MOUSE_ID)
        .unwrap()
        .key_edit
        .as_mut()
        .unwrap()
        .2 = "KEY_A".into();
    activate(&ctx, &mut app, choose_button);
    assert!(app.mouse_pages[&MOUSE_ID].key_edit.is_none());
    let DeviceSettings::Mouse(s) = &app.drafts[&MOUSE_ID].edited else {
        panic!()
    };
    assert_eq!(s.buttons[0][5], Assignment::Key("KEY_A".into()));
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), original);
}
#[test]
fn offline_dock_saves_profile_intent_and_reports_that_device_application_failed() {
    use razinux_gui::ui::screens::mouse_edit::MouseEdit;
    let ctx = context();
    let mut app = DesktopApp::demo();
    let mut b = MockBackend::new();
    b.set_connected(MOUSE_ID, false).unwrap();
    app.backend = Box::new(b);
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Performance));
    activate(&ctx, &mut app, Id::unique(("edit-saved", MOUSE_ID)));
    app.mouse_edit(MOUSE_ID, MouseEdit::Polling(500)).unwrap();
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));
    let saved = &app
        .workspace
        .profiles
        .iter()
        .find(|p| Some(p.id) == app.workspace.active_profile)
        .unwrap()
        .devices[&MOUSE_ID];
    let DeviceSettings::Mouse(s) = saved else {
        panic!()
    };
    assert_eq!(s.polling_hz, 500);
    assert!(
        app.notices
            .items
            .iter()
            .any(|n| n.kind == NoticeKind::Failure && n.message == "Device not connected")
    );
}

#[test]
fn stage_icon_controls_expose_names_and_the_advertised_limit_as_disabled() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Performance));
    let mut found = false;
    let mut add_disabled = false;
    for _ in 0..3 {
        let mut out = ctx.run_ui(input(vec![]), |ui| app.show(ui));
        if let Some(tree) = out.platform_output.accesskit_update.as_ref() {
            for (_, node) in &tree.nodes {
                if node.label() == Some("Remove stage 1") {
                    found = true;
                }
                if node.label() == Some("Add stage") {
                    add_disabled = node.is_disabled();
                }
            }
        }
        out.textures_delta.clear();
    }
    assert!(found, "Remove icons need descriptive accessible names");
    assert!(add_disabled, "Maximum stages must be exposed as disabled");
}

#[test]
fn separate_axis_values_fit_inside_a_stage_at_the_advertised_maximum() {
    let ctx = context();
    let id = Id::unique("max-axis-stage");
    let width = (theme::WINDOW_SIZE[0]
        - theme::RAIL
        - theme::SIDE_PANE
        - 2. * theme::metrics::PAGE_PAD_X
        - 2. * theme::metrics::CARD_PADDING
        - 4. * theme::mouse::STAGE_GAP)
        / 5.;
    let stage = egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(width, theme::metrics::SENSITIVITY_STAGE_HEIGHT),
    );
    let mut out = ctx.run_ui(input(vec![]), |ui| {
        razinux_gui::ui::widgets::sensitivity_stage(ui, id, stage, 0, "32000 × 32000", true);
    });
    out.textures_delta.clear();
    let value = ctx.read_response(id.with("value")).unwrap().rect;
    assert!(
        value.right() <= stage.right() - theme::mouse::STAGE_PADDING,
        "value {value:?} spills out of stage {stage:?}"
    );
}
