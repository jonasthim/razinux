use eframe::egui::{self, Event, Id, Key, Modifiers, RawInput};
use razinux_core::{mock::KEYBOARD_ID, settings::*};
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
fn warm(ctx: &egui::Context, app: &mut DesktopApp) {
    for _ in 0..3 {
        frame(ctx, app, vec![]);
    }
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
fn settings(app: &DesktopApp) -> &KeyboardSettings {
    let DeviceSettings::Keyboard(s) = &app.drafts[&KEYBOARD_ID].edited else {
        panic!()
    };
    s
}
#[test]
fn all_four_keyboard_pages_expose_their_body_and_actual_model_data() {
    for (section, expected) in [
        (DeviceSection::Overview, "3 layers"),
        (DeviceSection::Lighting, "Layers"),
        (DeviceSection::Keys, "Remapped keys"),
        (DeviceSection::Device, "Layout"),
    ] {
        let ctx = context();
        let mut app = DesktopApp::demo();
        app.navigate(Route::Device(KEYBOARD_ID, section));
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
fn overview_navigation_and_game_mode_are_keyboard_operable_without_a_device_apply() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(KEYBOARD_ID, DeviceSection::Overview));
    activate(&ctx, &mut app, Id::unique(("keyboard-game", KEYBOARD_ID)));
    assert!(settings(&app).game_mode);
    let DeviceSettings::Keyboard(observed) = app.backend.read(KEYBOARD_ID).unwrap() else {
        panic!()
    };
    assert!(!observed.game_mode);
    activate(
        &ctx,
        &mut app,
        Id::unique(("keyboard-open", KEYBOARD_ID, "Lighting")),
    );
    assert_eq!(
        app.route,
        Route::Device(KEYBOARD_ID, DeviceSection::Lighting)
    );
}
#[test]
fn key_selection_type_change_and_reset_edit_the_selected_key_only() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(KEYBOARD_ID, DeviceSection::Keys));
    activate(
        &ctx,
        &mut app,
        Id::unique(("keyboard-keys", KEYBOARD_ID)).with("KeyW"),
    );
    activate(
        &ctx,
        &mut app,
        Id::unique(("key-type", KEYBOARD_ID)).with(4usize),
    );
    assert!(
        settings(&app).keymap[0]
            .iter()
            .any(|r| r.key == "KeyW" && r.on_tap == Assignment::Disabled)
    );
    activate(
        &ctx,
        &mut app,
        Id::unique(("reset-key", KEYBOARD_ID, "KeyW")),
    );
    assert!(!settings(&app).keymap[0].iter().any(|r| r.key == "KeyW"));
    assert_eq!(settings(&app).keymap[0].len(), 3);
}
#[test]
fn layer_key_activation_and_add_preview_without_saving_the_profile() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(KEYBOARD_ID, DeviceSection::Lighting));
    let profile = app.workspace.profiles[0].clone();
    let layer = settings(&app)
        .lighting
        .layers
        .iter()
        .find(|l| l.enabled)
        .unwrap()
        .id;
    activate(
        &ctx,
        &mut app,
        Id::unique(("lighting-keys", KEYBOARD_ID)).with("KeyW"),
    );
    assert!(
        !settings(&app)
            .lighting
            .layers
            .iter()
            .find(|l| l.id == layer)
            .unwrap()
            .keys
            .contains("KeyW")
    );
    activate(
        &ctx,
        &mut app,
        Id::unique(("keyboard-add-layer", KEYBOARD_ID)),
    );
    assert_eq!(settings(&app).lighting.layers.len(), 4);
    assert_eq!(
        app.backend
            .read(KEYBOARD_ID)
            .unwrap()
            .lighting()
            .layers
            .len(),
        4
    );
    assert_eq!(app.workspace.profiles[0], profile);
}
#[test]
fn pointer_drag_removes_all_crossed_keys_once_including_intermediate_keys() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(KEYBOARD_ID, DeviceSection::Lighting));
    warm(&ctx, &mut app);
    let root = Id::unique(("lighting-keys", KEYBOARD_ID));
    let start = ctx.read_response(root.with("KeyW")).unwrap().rect.center();
    let end = ctx.read_response(root.with("KeyT")).unwrap().rect.center();
    frame(
        &ctx,
        &mut app,
        vec![
            Event::PointerMoved(start),
            Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    frame(&ctx, &mut app, vec![Event::PointerMoved(end)]);
    frame(
        &ctx,
        &mut app,
        vec![Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    let layer = settings(&app)
        .lighting
        .layers
        .iter()
        .find(|l| l.enabled)
        .unwrap();
    for key in ["KeyW", "KeyE", "KeyR", "KeyT"] {
        assert!(!layer.keys.contains(key), "{key} not removed");
    }
    assert!(layer.keys.contains("KeyA"));
}
#[test]
fn an_empty_layer_stack_can_add_a_new_layer_without_losing_draft_ownership() {
    use razinux_gui::ui::screens::keyboard_edit::LayerEdit;
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(KEYBOARD_ID, DeviceSection::Lighting));
    let ids: Vec<_> = settings(&app)
        .lighting
        .layers
        .iter()
        .map(|l| l.id)
        .collect();
    for id in ids {
        app.layer_edit(KEYBOARD_ID, LayerEdit::Remove(id)).unwrap();
    }
    let mut labels = vec![];
    for _ in 0..3 {
        labels.extend(frame(&ctx, &mut app, vec![]));
    }
    assert!(labels.iter().any(|s| s == "No lighting layers"));
    activate(
        &ctx,
        &mut app,
        Id::unique(("keyboard-add-layer", KEYBOARD_ID)),
    );
    assert_eq!(settings(&app).lighting.layers.len(), 1);
    assert!(app.drafts[&KEYBOARD_ID].has_preview());
}

#[test]
fn fn_layer_edits_do_not_replace_base_assignments() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(KEYBOARD_ID, DeviceSection::Keys));
    let before = settings(&app).keymap[0].clone();
    activate(
        &ctx,
        &mut app,
        Id::unique(("key-layer", KEYBOARD_ID)).with(1usize),
    );
    activate(
        &ctx,
        &mut app,
        Id::unique(("key-type", KEYBOARD_ID)).with(4usize),
    );
    assert_eq!(settings(&app).keymap[0], before);
    assert_eq!(settings(&app).keymap[1].len(), 1);
    assert_eq!(settings(&app).keymap[1][0].key, "CapsLock");
}
#[test]
fn layers_can_be_reordered_duplicated_and_deleted_from_the_keyboard() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(KEYBOARD_ID, DeviceSection::Lighting));
    let layer = settings(&app).lighting.layers[1].id;
    let row = Id::unique(("layer-row", KEYBOARD_ID, layer));
    activate(&ctx, &mut app, row);
    ctx.memory_mut(|m| m.request_focus(row));
    frame(
        &ctx,
        &mut app,
        vec![Event::Key {
            key: Key::ArrowUp,
            physical_key: Some(Key::ArrowUp),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::ALT,
        }],
    );
    assert_eq!(settings(&app).lighting.layers[0].id, layer);
    ctx.memory_mut(|m| m.request_focus(row));
    frame(
        &ctx,
        &mut app,
        vec![Event::Key {
            key: Key::D,
            physical_key: Some(Key::D),
            pressed: true,
            repeat: false,
            modifiers: Modifiers {
                command: true,
                ..Modifiers::CTRL
            },
        }],
    );
    assert_eq!(settings(&app).lighting.layers.len(), 4);
    let copy = settings(&app).lighting.layers.last().unwrap().id;
    assert_ne!(copy, layer);
    warm(&ctx, &mut app);
    ctx.memory_mut(|m| m.request_focus(Id::unique(("layer-row", KEYBOARD_ID, copy))));
    frame(
        &ctx,
        &mut app,
        vec![Event::Key {
            key: Key::Delete,
            physical_key: Some(Key::Delete),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert_eq!(settings(&app).lighting.layers.len(), 3);
}
#[test]
fn dragging_a_layer_changes_its_stack_order() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(KEYBOARD_ID, DeviceSection::Lighting));
    warm(&ctx, &mut app);
    let first = settings(&app).lighting.layers[0].id;
    let last = settings(&app).lighting.layers[2].id;
    let start = ctx
        .read_response(Id::unique(("layer-row", KEYBOARD_ID, first)))
        .unwrap()
        .rect
        .center();
    let end = ctx
        .read_response(Id::unique(("layer-row", KEYBOARD_ID, last)))
        .unwrap()
        .rect
        .center();
    frame(
        &ctx,
        &mut app,
        vec![
            Event::PointerMoved(start),
            Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    frame(&ctx, &mut app, vec![Event::PointerMoved(end)]);
    frame(
        &ctx,
        &mut app,
        vec![Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert_eq!(settings(&app).lighting.layers.last().unwrap().id, first);
}
#[test]
fn opening_search_cannot_activate_a_background_keyboard_key() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(KEYBOARD_ID, DeviceSection::Lighting));
    warm(&ctx, &mut app);
    let before = app.drafts[&KEYBOARD_ID].edited.clone();
    ctx.memory_mut(|m| m.request_focus(Id::unique(("lighting-keys", KEYBOARD_ID)).with("KeyW")));
    frame(
        &ctx,
        &mut app,
        vec![
            Event::Key {
                key: Key::K,
                physical_key: Some(Key::K),
                pressed: true,
                repeat: false,
                modifiers: Modifiers {
                    command: true,
                    ..Modifiers::CTRL
                },
            },
            Event::Key {
                key: Key::Enter,
                physical_key: Some(Key::Enter),
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    assert!(app.search_open);
    assert_eq!(app.drafts[&KEYBOARD_ID].edited, before);
}
use razinux_core::{backend::*, device::*};
struct Unmapped(razinux_core::mock::MockBackend);
impl DeviceBackend for Unmapped {
    fn devices(&self) -> Vec<Device> {
        let mut devices = self.0.devices();
        for d in &mut devices {
            if d.id == KEYBOARD_ID {
                for c in [Capability::Lighting, Capability::Keys, Capability::FnLayer] {
                    d.capabilities.insert(c, CapLevel::NotYet);
                }
            }
        }
        devices
    }
    fn read(&self, id: DeviceId) -> Result<DeviceSettings, BackendError> {
        self.0.read(id)
    }
    fn apply(&mut self, _: DeviceId, _: &DeviceSettings) -> Result<ApplyReport, BackendError> {
        panic!("Unmapped UI must not apply")
    }
    fn preview_lighting(&mut self, _: DeviceId, _: &LightingSettings) -> Result<(), BackendError> {
        panic!("Unmapped UI must not preview")
    }
    fn restore_lighting(&mut self, _: DeviceId) -> Result<(), BackendError> {
        Ok(())
    }
}
#[test]
fn unmapped_pages_expose_help_without_overlaying_editor_instructions() {
    for (section, forbidden) in [
        (
            DeviceSection::Lighting,
            "Stack effects in layers. Click or drag across keys to choose where a layer applies.",
        ),
        (
            DeviceSection::Keys,
            "Select a key to change what it does. A dot marks remapped keys.",
        ),
    ] {
        let ctx = context();
        let mut app = DesktopApp::demo();
        app.backend = Box::new(Unmapped(razinux_core::mock::MockBackend::new()));
        app.navigate(Route::Device(KEYBOARD_ID, section));
        let mut labels = vec![];
        for _ in 0..3 {
            labels.extend(frame(&ctx, &mut app, vec![]));
        }
        assert!(labels.iter().any(|v| v == "Not mapped yet"));
        assert!(!labels.iter().any(|v| v == forbidden));
    }
}

#[test]
fn offline_keyboard_editing_and_dock_save_store_intent_without_claiming_an_apply() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    let mut backend = razinux_core::mock::MockBackend::new();
    backend.set_connected(KEYBOARD_ID, false).unwrap();
    app.backend = Box::new(backend);
    app.navigate(Route::Device(KEYBOARD_ID, DeviceSection::Keys));
    activate(&ctx, &mut app, Id::unique(("edit-saved", KEYBOARD_ID)));
    activate(
        &ctx,
        &mut app,
        Id::unique(("keyboard-keys", KEYBOARD_ID)).with("KeyW"),
    );
    activate(
        &ctx,
        &mut app,
        Id::unique(("key-type", KEYBOARD_ID)).with(4usize),
    );
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));
    let DeviceSettings::Keyboard(saved) = &app.workspace.profiles[0].devices[&KEYBOARD_ID] else {
        panic!()
    };
    assert!(
        saved.keymap[0]
            .iter()
            .any(|r| r.key == "KeyW" && r.on_tap == Assignment::Disabled)
    );
    assert!(
        app.notices
            .items
            .iter()
            .any(|n| n.kind == NoticeKind::Failure && n.message == "Device not connected")
    );
}
#[test]
fn invalid_layer_hex_text_does_not_change_the_draft_or_preview() {
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(KEYBOARD_ID, DeviceSection::Lighting));
    let layer = settings(&app).lighting.layers[0].id;
    activate(
        &ctx,
        &mut app,
        Id::unique(("layer-row", KEYBOARD_ID, layer)),
    );
    let before = app.drafts[&KEYBOARD_ID].edited.clone();
    warm(&ctx, &mut app);
    ctx.memory_mut(|m| m.request_focus(Id::unique(("layer-form", KEYBOARD_ID)).with("hex")));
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
    assert_eq!(app.keyboard_pages[&KEYBOARD_ID].hex, "ZZZZZZ");
    assert_eq!(app.drafts[&KEYBOARD_ID].edited, before);
    assert_eq!(app.backend.read(KEYBOARD_ID).unwrap(), before);
    assert!(!app.drafts[&KEYBOARD_ID].has_preview());
}

#[test]
fn all_key_layer_reports_actual_selection_before_and_after_keyboard_activation() {
    fn selected_state(ctx: &egui::Context, app: &mut DesktopApp) -> Option<String> {
        let mut state = None;
        for _ in 0..3 {
            let mut out = ctx.run_ui(input(vec![]), |ui| app.show(ui));
            if let Some(tree) = &out.platform_output.accesskit_update {
                for (_, node) in &tree.nodes {
                    if node.label() == Some("A")
                        && let Some(toggled) = node.toggled()
                    {
                        state = Some(format!("{toggled:?}"));
                    }
                }
            }
            out.textures_delta.clear();
        }
        state
    }
    let ctx = context();
    let mut app = DesktopApp::demo();
    app.navigate(Route::Device(KEYBOARD_ID, DeviceSection::Lighting));
    assert_eq!(selected_state(&ctx, &mut app).as_deref(), Some("True"));
    activate(
        &ctx,
        &mut app,
        Id::unique(("lighting-keys", KEYBOARD_ID)).with("KeyA"),
    );
    assert_eq!(selected_state(&ctx, &mut app).as_deref(), Some("False"));
}
