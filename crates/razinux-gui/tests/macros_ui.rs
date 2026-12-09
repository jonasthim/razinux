use eframe::egui::{self, Event, Id, Key, Modifiers};
use razinux_gui::{
    app::DesktopApp,
    ui::{
        state::{RailPage, Route},
        theme,
    },
};
fn frame(
    ctx: &egui::Context,
    app: &mut DesktopApp,
    now: f64,
    events: Vec<Event>,
    focused: bool,
) -> Vec<String> {
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                theme::WINDOW_SIZE.into(),
            )),
            time: Some(now),
            events,
            focused,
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
                .filter_map(|(_, n)| n.label().or(n.value()))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    out.textures_delta.clear();
    labels
}
fn context() -> egui::Context {
    let ctx = egui::Context::default();
    DesktopApp::configure(&ctx);
    ctx.enable_accesskit();
    ctx
}
fn app() -> DesktopApp {
    let mut a = DesktopApp::demo();
    a.navigate(Route::Page(RailPage::Macros));
    a
}
fn activate(ctx: &egui::Context, a: &mut DesktopApp, id: Id, now: f64) {
    for _ in 0..3 {
        frame(ctx, a, now, vec![], true);
    }
    ctx.memory_mut(|m| m.request_focus(id));
    frame(
        ctx,
        a,
        now,
        vec![Event::Key {
            key: Key::Enter,
            physical_key: Some(Key::Enter),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        true,
    );
}
#[test]
fn macro_page_shows_data_and_dock_save_is_explicit() {
    let ctx = context();
    let mut a = app();
    let mut labels = vec![];
    for _ in 0..3 {
        labels.extend(frame(&ctx, &mut a, 0., vec![], true));
    }
    assert!(labels.iter().any(|s| s == "Playback"));
    assert!(labels.iter().any(|s| s == "Quick buy"));
    let id = a.workspace.macros[0].id;
    a.macro_editor.draft.as_mut().unwrap().edited.name = "Saved macro".into();
    frame(&ctx, &mut a, 0.1, vec![], true);
    assert_eq!(a.workspace.macros[0].name, "Quick buy");
    activate(&ctx, &mut a, Id::unique(("dock", "Save macro")), 0.2);
    assert_eq!(
        a.workspace.macros.iter().find(|m| m.id == id).unwrap().name,
        "Saved macro"
    );
    assert!(!a.macro_editor.dirty());
}
#[test]
fn recording_uses_real_frame_events_stops_on_focus_loss_and_can_be_discarded() {
    let ctx = context();
    let mut a = app();
    activate(&ctx, &mut a, Id::unique("macro-record"), 0.);
    assert!(a.macro_editor.recording());
    frame(
        &ctx,
        &mut a,
        0.05,
        vec![Event::Key {
            key: Key::B,
            physical_key: Some(Key::B),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        true,
    );
    frame(&ctx, &mut a, 0.15, vec![], false);
    assert!(!a.macro_editor.recording());
    let steps = &a.macro_editor.draft.as_ref().unwrap().edited.steps;
    assert_eq!(steps.len(), 2);
    assert_eq!(
        steps[0].action,
        razinux_core::workspace::StepAction::KeyDown(
            razinux_core::workspace::MacroKey::DesktopPhysical("KeyB".into())
        )
    );
    assert_eq!(steps[1].at_us, 100_000);
    activate(&ctx, &mut a, Id::unique(("dock", "Discard")), 0.2);
    assert!(!a.macro_editor.dirty());
    assert_eq!(a.macro_editor.draft.as_ref().unwrap().edited.steps.len(), 6);
}
#[test]
fn empty_page_record_creates_a_draft_and_test_output_is_explicitly_a_demo() {
    let ctx = context();
    let mut a = app();
    a.workspace.macros.clear();
    for p in &mut a.workspace.profiles {
        p.devices.clear();
        p.device_names.clear();
    }
    let mut labels = vec![];
    for _ in 0..3 {
        labels.extend(frame(&ctx, &mut a, 0., vec![], true));
    }
    assert!(labels.iter().any(|s| s == "Record your first macro"));
    activate(&ctx, &mut a, Id::unique("macro-first-record"), 0.1);
    assert!(a.macro_editor.recording());
    assert!(a.workspace.macros.is_empty());
    let mut a = app();
    activate(&ctx, &mut a, Id::unique("macro-test"), 0.2);
    let labels = frame(&ctx, &mut a, 0.5, vec![], true);
    assert!(labels.iter().any(|s| s.contains("Demonstration output")));
    assert!(a.macro_editor.output.total > 0);
}
#[test]
fn step_edits_removal_and_playback_options_stay_in_the_macro_draft() {
    use razinux_core::workspace::{RunMode, StepAction};
    use razinux_gui::ui::screens::macros::Dialog;
    let ctx = context();
    let mut a = app();
    activate(&ctx, &mut a, Id::unique(("macro-edit-step", 0usize)), 0.);
    let Some(Dialog::Step(form)) = &mut a.macro_pages.dialog else {
        panic!("No step dialog");
    };
    form.code = "KeyZ".into();
    activate(&ctx, &mut a, Id::unique("macro-dialog-confirm"), 0.1);
    assert!(a.macro_pages.dialog.is_none());
    assert_eq!(
        a.workspace.macros[0].steps[0].action,
        StepAction::KeyDown(razinux_core::workspace::MacroKey::DesktopPhysical(
            "KeyB".into()
        ))
    );
    assert_eq!(
        a.macro_editor.draft.as_ref().unwrap().edited.steps[0].action,
        StepAction::KeyDown(razinux_core::workspace::MacroKey::DesktopPhysical(
            "KeyZ".into()
        ))
    );
    activate(&ctx, &mut a, Id::unique(("macro-remove-step", 2usize)), 0.2);
    activate(&ctx, &mut a, Id::unique("macro-run").with(2usize), 0.3);
    activate(&ctx, &mut a, Id::unique("macro-keep-delays"), 0.4);
    let m = &a.macro_editor.draft.as_ref().unwrap().edited;
    assert_eq!(m.steps.len(), 5);
    assert_eq!(m.run, RunMode::Toggle);
    assert!(!m.keep_delays);
    assert!(a.macro_editor.dirty());
}
#[test]
fn deletion_defaults_to_cancel_and_assignment_links_open_the_device_editor() {
    use razinux_gui::ui::{screens::macros::Dialog, state::DeviceSection};
    let ctx = context();
    let mut a = app();
    for _ in 0..3 {
        frame(&ctx, &mut a, 0., vec![], true);
    }
    let id = a.workspace.macros[0].id;
    a.macro_pages.dialog = Some(Dialog::Delete(id));
    a.macro_pages.focus = true;
    for _ in 0..3 {
        frame(&ctx, &mut a, 0.1, vec![], true);
    }
    assert_eq!(
        ctx.memory(|m| m.focused()),
        Some(Id::unique("macro-dialog-cancel"))
    );
    activate(&ctx, &mut a, Id::unique("macro-dialog-cancel"), 0.2);
    assert!(a.workspace.macros.iter().any(|m| m.id == id));
    activate(&ctx, &mut a, Id::unique(("macro-assignment", 0usize)), 0.3);
    assert!(matches!(
        a.route,
        Route::Device(_, DeviceSection::Buttons | DeviceSection::Keys)
    ));
    a.navigate(Route::Page(RailPage::Macros));
    a.macro_pages.dialog = Some(Dialog::Delete(id));
    a.macro_pages.focus = true;
    activate(&ctx, &mut a, Id::unique("macro-dialog-confirm"), 0.4);
    assert!(!a.workspace.macros.iter().any(|m| m.id == id));
    a.workspace.validate().unwrap();
}
#[test]
fn stop_control_is_excluded_from_the_recorded_events_and_navigation_stops_recording() {
    let ctx = context();
    let mut a = app();
    activate(&ctx, &mut a, Id::unique("macro-record"), 0.);
    frame(
        &ctx,
        &mut a,
        0.05,
        vec![Event::Key {
            key: Key::B,
            physical_key: Some(Key::B),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        true,
    );
    activate(&ctx, &mut a, Id::unique("macro-stop"), 0.1);
    assert!(!a.macro_editor.recording());
    assert_eq!(a.macro_editor.draft.as_ref().unwrap().edited.steps.len(), 2);
    a.macro_editor.record(100).unwrap();
    a.navigate(Route::Page(RailPage::Gear));
    assert!(!a.macro_editor.recording());
    assert!(a.macro_editor.dirty());
}
#[test]
fn second_layer_assignment_link_selects_its_actual_layer_and_control() {
    let ctx = context();
    let mut a = app();
    activate(&ctx, &mut a, Id::unique(("macro-assignment", 1usize)), 0.);
    let Route::Device(device, _) = a.route else {
        panic!("No assignment route");
    };
    assert_eq!(a.mouse_pages[&device].layer, 1);
    frame(&ctx, &mut a, 0.1, vec![], true);
    assert!(ctx.memory(|m| m.focused()).is_some());
}
#[test]
fn long_valid_macros_register_only_visible_step_controls() {
    use razinux_core::workspace::{MacroStep, StepAction};
    let ctx = context();
    let mut a = app();
    a.workspace.macros[0].steps = (0..10000)
        .map(|i| MacroStep {
            at_us: 0,
            action: if i % 2 == 0 {
                StepAction::KeyDown(razinux_core::workspace::MacroKey::DesktopPhysical(
                    "KeyA".into(),
                ))
            } else {
                StepAction::KeyUp(razinux_core::workspace::MacroKey::DesktopPhysical(
                    "KeyA".into(),
                ))
            },
        })
        .collect();
    a.workspace.validate().unwrap();
    frame(&ctx, &mut a, 0., vec![], true);
    assert!(
        ctx.read_response(Id::unique(("macro-edit-step", 9999usize)))
            .is_none()
    );
    assert!(
        ctx.read_response(Id::unique(("macro-edit-step", 0usize)))
            .is_some()
    );
}
#[test]
fn an_unknown_saved_device_assignment_remains_visible_without_opening_an_empty_editor() {
    use razinux_core::{ProfileId, mock::MOUSE_ID};
    let ctx = context();
    let mut a = app();
    let unknown = ProfileId::from_u128(999);
    let profile = a
        .workspace
        .profiles
        .iter_mut()
        .find(|p| Some(p.id) == a.workspace.active_profile)
        .unwrap();
    let settings = profile.devices.remove(&MOUSE_ID).unwrap();
    profile.device_names.remove(&MOUSE_ID);
    profile.devices.insert(unknown, settings);
    profile
        .device_names
        .insert(unknown, "Saved offline mouse".into());
    a.workspace.validate().unwrap();
    let mut labels = vec![];
    for _ in 0..3 {
        labels.extend(frame(&ctx, &mut a, 0., vec![], true));
    }
    assert!(labels.iter().any(|s| s.contains("Saved offline mouse")));
    activate(&ctx, &mut a, Id::unique(("macro-assignment", 0usize)), 0.1);
    assert_eq!(a.route, Route::Page(RailPage::Macros));
    assert!(
        a.workspace
            .profiles
            .iter()
            .any(|p| p.devices.contains_key(&unknown))
    );
}
