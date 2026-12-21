use eframe::egui::{self, Event, Id, Key, Modifiers, PointerButton, Pos2, RawInput};
use razinux_core::mock::MOUSE_ID;
use razinux_gui::{
    app::DesktopApp,
    ui::{
        screens::profiles::{Dialog, Tab},
        state::*,
        theme,
    },
};
use std::path::Path;

const NAGA_EXPORT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../razinux/tests/fixtures/naga-performance-export.synapse4"
);
const MACRO_EXPORT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../razinux/tests/fixtures/mixed-pointer.synapse4"
);
const NAGA_LINKED_EXPORT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../razinux/tests/fixtures/naga-linked-macro.synapse4"
);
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
fn app() -> DesktopApp {
    let mut app = DesktopApp::demo();
    app.navigate(Route::Page(RailPage::Profiles));
    app
}
#[test]
fn active_profile_switcher_keeps_long_names_within_the_title_bar() {
    let name = "Basilisk V3 brightness off at 25";
    for size in [theme::WINDOW_SIZE, theme::WINDOW_MIN_SIZE] {
        let ctx = context();
        let mut app = app();
        let id = app.workspace.active_profile.unwrap();
        app.workspace
            .profiles
            .iter_mut()
            .find(|row| row.id == id)
            .unwrap()
            .name = name.into();
        let mut frame = input(vec![]);
        frame.screen_rect = Some(egui::Rect::from_min_size(Pos2::ZERO, size.into()));
        let mut output = ctx.run_ui(frame, |ui| app.show(ui));
        output.textures_delta.clear();
        let label = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text)
                    if text.pos.y < theme::TITLE_BAR && text.galley.text() == name =>
                {
                    Some(text)
                }
                _ => None,
            })
            .expect("active profile title");
        assert_eq!(label.galley.rows.len(), 1);
        assert!(label.galley.elided);
        assert!(label.pos.y + label.galley.rect.bottom() <= theme::TITLE_BAR);
        let tree = output.platform_output.accesskit_update.as_ref().unwrap();
        assert!(tree.nodes.iter().any(|(_, node)| {
            node.role() == egui::accesskit::Role::ComboBox
                && node.label() == Some("Active profile")
                && node.value() == Some(name)
        }));
    }
}

#[test]
fn first_profile_copy_is_centred_in_the_page_with_matching_accessibility_bounds() {
    let ctx = context();
    let mut app = app();
    app.workspace = Default::default();
    warm(&ctx, &mut app);
    let out = ctx.run_ui(input(vec![]), |ui| app.show(ui));
    let text = out
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text().starts_with("Your devices are using") => {
                Some(t)
            }
            _ => None,
        })
        .unwrap();
    let ink = text.galley.rect.translate(text.pos.to_vec2());
    let expected = (theme::WINDOW_SIZE[0] + theme::RAIL) / 2.;
    assert!((ink.center().x - expected).abs() < 1., "{ink:?}");
}
#[test]
fn export_cancel_preserves_file_and_confirm_reports_failure_then_allows_explicit_replace() {
    let ctx = context();
    let mut app = app();
    let file = std::env::temp_dir().join(format!(
        "razinux-export-{}.json",
        razinux_core::ProfileId::new_v4()
    ));
    std::fs::write(&file, b"existing profile").unwrap();
    let bundle = app
        .workspace
        .export_profile(app.workspace.profiles[0].id)
        .unwrap();
    let open = |app: &mut DesktopApp, replace| {
        app.profile_pages.open(Dialog::Export {
            path: file.to_str().unwrap().into(),
            bundle: bundle.clone(),
            replace,
        })
    };
    open(&mut app, false);
    activate(&ctx, &mut app, Id::unique("profile-cancel"));
    assert_eq!(std::fs::read(&file).unwrap(), b"existing profile");
    open(&mut app, false);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while app.profile_file_busy() {
        assert!(std::time::Instant::now() < deadline);
        frame(&ctx, &mut app, vec![]);
        std::thread::yield_now();
    }
    assert!(
        app.profile_pages
            .error
            .as_ref()
            .unwrap()
            .contains("already exists")
    );
    assert_eq!(std::fs::read(&file).unwrap(), b"existing profile");
    open(&mut app, true);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    // Forced exit must finish the already-authorised file operation too.
    eframe::App::on_exit(&mut app, None);
    assert_eq!(
        razinux_gui::profile_files::read_profile(&file).unwrap(),
        bundle
    );
    std::fs::remove_file(file).unwrap();
}
#[test]
fn cards_and_rules_expose_workspace_data_and_activation_is_explicit() {
    let ctx = context();
    let mut app = app();
    let labels = warm(&ctx, &mut app);
    assert!(
        labels
            .iter()
            .any(|v| v == "Default when nothing else matches")
    );
    let id = app.workspace.profiles[1].id;
    activate(&ctx, &mut app, Id::unique(("profile-activate", id)));
    assert_eq!(app.workspace.active_profile, Some(id));
    assert!(app.profile_application.as_ref().unwrap().outcomes.len() == 3);
    app.profile_pages.tab = Tab::Rules;
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|v| v == "steam_app_*"));
}
#[test]
fn first_profile_captures_current_drafts_and_finishes_preview_ownership() {
    use razinux_gui::ui::screens::mouse_edit::LightingEdit;
    let mut app = DesktopApp::demo();
    app.workspace.profiles.clear();
    app.workspace.active_profile = None;
    app.workspace.fallback_profile = None;
    app.workspace.rules.clear();
    app.navigate(Route::Device(MOUSE_ID, DeviceSection::Lighting));
    let zones = app.drafts[&MOUSE_ID]
        .edited
        .lighting()
        .zones
        .iter()
        .map(|z| z.zone.clone())
        .collect::<Vec<_>>();
    app.lighting_edit(MOUSE_ID, &zones, LightingEdit::Colour([1, 2, 3]))
        .unwrap();
    app.save_current_as_profile("Work".into(), String::new())
        .unwrap();
    assert_eq!(app.workspace.profiles.len(), 1);
    assert!(!app.drafts[&MOUSE_ID].has_preview());
    assert_eq!(app.drafts[&MOUSE_ID].dock(true), DockState::Hidden);
    assert_eq!(
        app.workspace.profiles[0].devices[&MOUSE_ID],
        app.drafts[&MOUSE_ID].edited
    );
}
#[test]
fn delete_defaults_to_cancel_and_confirmation_redirects_rules() {
    let ctx = context();
    let mut app = app();
    let id = app.workspace.profiles[1].id;
    app.profile_pages.open(Dialog::Delete(id));
    warm(&ctx, &mut app);
    assert_eq!(
        ctx.memory(|m| m.focused()),
        Some(Id::unique("profile-cancel"))
    );
    activate(&ctx, &mut app, Id::unique("profile-cancel"));
    assert!(app.workspace.profiles.iter().any(|p| p.id == id));
    app.profile_pages.open(Dialog::Delete(id));
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    assert!(!app.workspace.profiles.iter().any(|p| p.id == id));
    assert_eq!(
        Some(app.workspace.rules[0].profile),
        app.workspace.fallback_profile
    );
}
#[test]
fn rule_toggle_and_remove_preserve_the_fixed_fallback() {
    let ctx = context();
    let mut app = app();
    app.profile_pages.tab = Tab::Rules;
    let id = app.workspace.rules[0].id;
    activate(&ctx, &mut app, Id::unique(("rule-enabled", id)));
    assert!(!app.workspace.rules[0].enabled);
    activate(&ctx, &mut app, Id::unique(("rule-remove", id)));
    assert!(!app.workspace.rules.iter().any(|r| r.id == id));
    assert_eq!(app.workspace.fallback_profile, app.workspace.active_profile);
}

#[test]
fn new_profile_form_captures_current_intent_and_rename_conflicts_keep_the_dialog_open() {
    let ctx = context();
    let mut app = app();
    activate(&ctx, &mut app, Id::unique("profiles").with("new"));
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|v| v == "New profile"));
    if let Some(Dialog::New { name, .. }) = &mut app.profile_pages.dialog {
        *name = "Work".into();
    } else {
        panic!()
    };
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    assert_eq!(app.workspace.profiles.len(), 4);
    assert!(app.profile_pages.dialog.is_none());
    let id = app.workspace.profiles[3].id;
    assert_eq!(app.workspace.active_profile, Some(id));
    app.profile_pages.open(Dialog::Rename {
        id,
        name: "Desktop".into(),
        description: String::new(),
    });
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    assert_eq!(app.workspace.profiles[3].name, "Work");
    assert!(app.profile_pages.error.is_some());
    assert!(app.profile_pages.dialog.is_some());
}
#[test]
fn mouse_presets_open_saved_buttons_and_keep_existing_profile_active() {
    use razinux_gui::ui::screens::profiles::ProfileSource;

    let ctx = context();
    let mut app = app();
    let active = app.workspace.active_profile;
    let originals = app.workspace.profiles.clone();
    for (source, model, button_count, key_count) in [
        (ProfileSource::NagaDefaults, "Razer Naga Pro", 24, 36),
        (ProfileSource::ViperMiniDefaults, "Razer Viper Mini", 16, 0),
        (
            ProfileSource::BasiliskV3Defaults,
            "Razer Basilisk V3",
            26,
            0,
        ),
        (ProfileSource::CobraProDefaults, "Razer Cobra Pro", 20, 0),
        (
            ProfileSource::DeathAdderV3ProDefaults,
            "Razer DeathAdder V3 Pro",
            16,
            0,
        ),
        (
            ProfileSource::DeathAdderV3ProHyperPollingDefaults,
            "Razer DeathAdder V3 Pro Hyperpolling Technology",
            16,
            0,
        ),
    ] {
        app.navigate(Route::Page(RailPage::Profiles));
        activate(&ctx, &mut app, Id::unique("profiles").with("new"));
        let labels = warm(&ctx, &mut app);
        assert!(labels.iter().any(|label| label == "Start from"));
        let Some(Dialog::New {
            name,
            source: selection,
            ..
        }) = &mut app.profile_pages.dialog
        else {
            panic!("expected the new profile form");
        };
        *name = "Desktop".into();
        *selection = source;
        activate(&ctx, &mut app, Id::unique("profile-confirm"));
        assert!(app.profile_pages.error.is_some());
        let Some(Dialog::New {
            name, description, ..
        }) = &mut app.profile_pages.dialog
        else {
            panic!("naming conflict should leave the form open");
        };
        *name = format!("{model} preset");
        *description = "Offline reference settings".into();
        activate(&ctx, &mut app, Id::unique("profile-confirm"));
        let saved = app.workspace.profiles.last().unwrap();
        let (&entry, mouse) = saved.imported_mice.first_key_value().unwrap();
        assert_eq!(mouse.model, model);
        assert_eq!(mouse.polling_hz, Some(1000));
        assert_eq!(
            mouse.sensitivity.as_ref().unwrap().stages[mouse.sensitivity.as_ref().unwrap().active],
            [1600; 2]
        );
        assert!(mouse.target.is_none());
        assert!(saved.devices.is_empty());
        assert_eq!(saved.description, "Offline reference settings");
        assert_eq!(saved.mouse_buttons[&entry].len(), button_count);
        assert_eq!(saved.mouse_keys.get(&entry).map_or(0, Vec::len), key_count);
        assert_eq!(app.route, Route::SavedMouseButtons(saved.id, entry));
        assert!(app.profile_pages.dialog.is_none());
        assert_eq!(app.workspace.active_profile, active);
        assert_eq!(
            &app.workspace.profiles[..originals.len()],
            originals.as_slice()
        );
    }
}

#[test]
fn saved_mouse_performance_draft_stays_with_its_profile_across_mouse_pages() {
    use razinux_core::workspace::{ImportConflict, ProfileBundle};

    let ctx = context();
    let mut app = app();
    let bundle = ProfileBundle::viper_mini_default_profile("Wired Viper".into());
    let device = *bundle.profile.imported_mice.keys().next().unwrap();
    let profile = app
        .workspace
        .import_profile(bundle, ImportConflict::KeepBoth)
        .unwrap();
    let before = app.workspace.clone();
    app.navigate(Route::SavedMouseButtons(profile, device));
    activate(
        &ctx,
        &mut app,
        Id::unique(("device-section", device, 0_usize)),
    );
    assert_eq!(app.route, Route::SavedMousePerformance(profile, device));
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|label| label == "Sensitivity stages"));
    assert!(!labels.iter().any(|label| label == "Separate X and Y"));
    let rate = Id::unique(("saved-mouse-performance", profile, device)).with("polling");
    activate(&ctx, &mut app, rate.with(0_usize));
    assert_eq!(app.workspace, before);
    activate(
        &ctx,
        &mut app,
        Id::unique(("device-section", device, 1_usize)),
    );
    assert_eq!(app.route, Route::SavedMouseButtons(profile, device));
    activate(&ctx, &mut app, Id::unique(("dock", "Discard")));
    assert_eq!(app.workspace, before);
    activate(
        &ctx,
        &mut app,
        Id::unique(("device-section", device, 0_usize)),
    );
    activate(&ctx, &mut app, rate.with(1_usize));
    activate(
        &ctx,
        &mut app,
        Id::unique(("device-section", device, 1_usize)),
    );
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));
    let mut wanted = before;
    wanted
        .profiles
        .iter_mut()
        .find(|saved| saved.id == profile)
        .unwrap()
        .imported_mice
        .get_mut(&device)
        .unwrap()
        .polling_hz = Some(500);
    assert_eq!(app.workspace, wanted);
    assert!(app.profile_application.is_none());
}

#[test]
fn saved_dual_rate_profile_edits_wireless_and_wired_choices_independently() {
    use razinux_core::{synapse4::Synapse4File, workspace::ImportConflict};

    let file = Synapse4File::from_bytes(include_bytes!(
        "../../razinux/tests/fixtures/cobra-pro.synapse4"
    ))
    .unwrap();
    let bundle = file.draft_cobra_pro_profile(3).unwrap();
    let device = *bundle.profile.imported_mice.keys().next().unwrap();
    let ctx = context();
    let mut app = app();
    let profile = app
        .workspace
        .import_profile(bundle, ImportConflict::KeepBoth)
        .unwrap();
    let before = app.workspace.clone();
    app.navigate(Route::SavedMousePerformance(profile, device));
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|label| label == "Wired polling rate"));
    assert!(labels.iter().any(|label| label == "Wireless polling rate"));
    assert!(!labels.iter().any(|label| label.starts_with("Stage 3")));
    let page = Id::unique(("saved-mouse-performance", profile, device));
    activate(
        &ctx,
        &mut app,
        page.with("wireless").with("polling").with(4_usize),
    );
    activate(&ctx, &mut app, page.with("polling").with(1_usize));
    assert_eq!(app.workspace, before);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));
    let mut wanted = before;
    let mouse = wanted
        .profiles
        .iter_mut()
        .find(|saved| saved.id == profile)
        .unwrap()
        .imported_mice
        .get_mut(&device)
        .unwrap();
    mouse.polling_hz = Some(500);
    mouse.performance.as_mut().unwrap().wireless_polling_hz = Some(4000);
    assert_eq!(app.workspace, wanted);
}

#[test]
fn saved_basilisk_wheel_controls_stage_three_independent_changes_until_save() {
    use razinux_core::{
        synapse4::Synapse4File,
        workspace::{ImportConflict, MouseScrollMode, SavedMouseScrollWheel},
    };
    let source = Synapse4File::from_bytes(include_bytes!(
        "../../razinux/tests/fixtures/basilisk-v3.synapse4"
    ))
    .unwrap();
    let stock = source.draft_basilisk_v3_profile(0).unwrap();
    let device = *stock.profile.imported_mice.keys().next().unwrap();
    let ctx = context();
    let mut app = app();
    let profile = app
        .workspace
        .import_profile(stock, ImportConflict::KeepBoth)
        .unwrap();
    let before = app.workspace.clone();
    app.navigate(Route::SavedMousePerformance(profile, device));
    let labels = warm(&ctx, &mut app);
    for expected in [
        "Wheel mode",
        "Free-spin",
        "Scroll acceleration",
        "Automatic wheel switching",
    ] {
        assert!(labels.iter().any(|label| label == expected), "{expected}");
    }
    let wheel = Id::unique(("saved-mouse-performance", profile, device)).with("scroll-wheel");
    activate(&ctx, &mut app, wheel.with("mode").with(1_usize));
    activate(&ctx, &mut app, wheel.with("switching"));
    activate(&ctx, &mut app, wheel.with("acceleration"));
    assert_eq!(app.workspace, before);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));
    let mut wanted = before;
    wanted
        .profiles
        .iter_mut()
        .find(|row| row.id == profile)
        .unwrap()
        .imported_mice
        .get_mut(&device)
        .unwrap()
        .scroll_wheel = Some(SavedMouseScrollWheel {
        mode: MouseScrollMode::FreeSpin,
        acceleration: true,
        auto_switch: true,
    });
    assert_eq!(app.workspace, wanted);
    assert!(app.profile_application.is_none());
}

#[test]
fn saved_mouse_brightness_sliders_change_the_switch_at_zero() {
    use razinux_core::{
        synapse4::Synapse4File,
        workspace::{ImportConflict, SavedBrightness},
    };
    let naga = Synapse4File::from_bytes(include_bytes!(
        "../../razinux/tests/fixtures/naga-brightness.synapse4"
    ))
    .unwrap();
    let viper = Synapse4File::from_bytes(include_bytes!(
        "../../razinux/tests/fixtures/viper-mini-brightness.synapse4"
    ))
    .unwrap();
    let basilisk = Synapse4File::from_bytes(include_bytes!(
        "../../razinux/tests/fixtures/basilisk-v3-brightness.synapse4"
    ))
    .unwrap();
    for bundle in [
        naga.draft_unbound_naga_wired_profile(2, true).unwrap(),
        viper.draft_viper_mini_profile(2).unwrap(),
        basilisk.draft_basilisk_v3_profile(2).unwrap(),
    ] {
        let device = *bundle.profile.imported_mice.keys().next().unwrap();
        let ctx = context();
        let mut app = app();
        let profile = app
            .workspace
            .import_profile(bundle, ImportConflict::KeepBoth)
            .unwrap();
        let mut wanted = app.workspace.clone();
        app.navigate(Route::SavedMouseButtons(profile, device));
        activate(
            &ctx,
            &mut app,
            Id::unique(("device-section", device, 2_usize)),
        );
        assert_eq!(app.route, Route::SavedMouseLighting(profile, device));
        let labels = warm(&ctx, &mut app);
        assert!(labels.iter().any(|label| label == "Enable brightness"));
        assert!(!labels.iter().any(|label| label == "Smart dimming"));
        let slider = Id::unique(("saved-mouse-lighting", profile, device))
            .with("brightness")
            .with("slider");
        for (key, enabled, percent) in [(Key::End, true, 100), (Key::Home, false, 0)] {
            ctx.memory_mut(|memory| memory.request_focus(slider));
            frame(
                &ctx,
                &mut app,
                vec![Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
            );
            assert_eq!(app.workspace, wanted);
            activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));
            let row = wanted
                .profiles
                .iter_mut()
                .find(|row| row.id == profile)
                .unwrap();
            row.imported_mice.get_mut(&device).unwrap().brightness =
                Some(SavedBrightness { enabled, percent });
            assert_eq!(app.workspace, wanted);
        }
        assert!(app.profile_application.is_none());
    }
}

#[test]
fn saved_cobra_lighting_edits_stay_in_the_profile_until_save() {
    use razinux_core::{synapse4::Synapse4File, workspace::ImportConflict};
    let file = Synapse4File::from_bytes(include_bytes!(
        "../../razinux/tests/fixtures/cobra-pro.synapse4"
    ))
    .unwrap();
    let bundle = file.draft_cobra_pro_profile(2).unwrap();
    let device = *bundle.profile.imported_mice.keys().next().unwrap();
    let ctx = context();
    let mut app = app();
    let profile = app
        .workspace
        .import_profile(bundle, ImportConflict::KeepBoth)
        .unwrap();
    let before = app.workspace.clone();
    app.navigate(Route::SavedMouseButtons(profile, device));
    let nav_labels = warm(&ctx, &mut app);
    assert!(nav_labels.iter().any(|label| label == "Lighting"));
    activate(
        &ctx,
        &mut app,
        Id::unique(("device-section", device, 2_usize)),
    );
    assert_eq!(app.route, Route::SavedMouseLighting(profile, device));
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|label| label == "Smart dimming"));
    let page = Id::unique(("saved-mouse-lighting", profile, device));
    activate(&ctx, &mut app, page.with("brightness-enabled"));
    activate(&ctx, &mut app, page.with("dimming").with(1_usize));
    assert_eq!(app.workspace, before);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));
    let mut wanted = before;
    let row = wanted
        .profiles
        .iter_mut()
        .find(|row| row.id == profile)
        .unwrap();
    let values = row.imported_mice.get_mut(&device).unwrap();
    values.brightness.as_mut().unwrap().enabled = true;
    values.smart_dimming.as_mut().unwrap().percent = 25;
    assert_eq!(app.workspace, wanted);
    assert!(app.profile_application.is_none());
}

#[test]
fn import_preview_keeps_disconnected_devices_and_keep_both_is_a_real_action() {
    use razinux_core::workspace::ImportConflict;
    let ctx = context();
    let mut app = app();
    let mut bundle = app
        .workspace
        .export_profile(app.workspace.profiles[1].id)
        .unwrap();
    let unknown = razinux_core::ProfileId::new_v4();
    bundle
        .profile
        .devices
        .insert(unknown, bundle.profile.devices[&MOUSE_ID].clone());
    bundle
        .profile
        .device_names
        .insert(unknown, "Offline mouse".into());
    app.profile_pages.open(Dialog::Import {
        path: "/tmp/profile.json".into(),
        bundle: Some(bundle),
        policy: ImportConflict::KeepBoth,
    });
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|v| v == "Offline mouse"));
    assert!(labels.iter().any(|v| v == "Not connected · kept for later"));
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    assert_eq!(app.workspace.profiles.len(), 4);
    assert_eq!(app.workspace.profiles[3].name, "Shooter (2)");
    assert!(app.workspace.profiles[3].devices.contains_key(&unknown));
}
#[test]
fn an_import_path_reads_a_bounded_profile_file_on_the_worker() {
    use razinux_core::workspace::ImportConflict;
    let ctx = context();
    let mut app = app();
    let bundle = app
        .workspace
        .export_profile(app.workspace.profiles[1].id)
        .unwrap();
    let path = std::env::temp_dir().join(format!(
        "razinux-import-ui-{}-{}.json",
        std::process::id(),
        razinux_core::ProfileId::new_v4()
    ));
    std::fs::write(
        &path,
        razinux_service::workspace_repository::encode_profile(&bundle).unwrap(),
    )
    .unwrap();
    app.profile_pages.open(Dialog::Import {
        path: path.to_str().unwrap().into(),
        bundle: None,
        policy: ImportConflict::KeepBoth,
    });
    activate(&ctx, &mut app, Id::unique("profile-path"));
    let start = std::time::Instant::now();
    while app.profile_pages.loading {
        frame(&ctx, &mut app, vec![]);
        assert!(start.elapsed() < std::time::Duration::from_secs(5));
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(matches!(
        app.profile_pages.dialog,
        Some(Dialog::Import {
            bundle: Some(_),
            ..
        })
    ));
    std::fs::remove_file(path).unwrap();
}

fn load_synapse_file(ctx: &egui::Context, app: &mut DesktopApp, path: &Path) {
    app.profile_pages.open(Dialog::Import {
        path: path.to_str().unwrap().into(),
        bundle: None,
        policy: razinux_core::workspace::ImportConflict::KeepBoth,
    });
    activate(ctx, app, Id::unique("profile-path"));
    let start = std::time::Instant::now();
    while app.profile_pages.loading {
        frame(ctx, app, vec![]);
        assert!(start.elapsed() < std::time::Duration::from_secs(5));
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

fn profile_choice_position(
    ctx: &egui::Context,
    app: &mut DesktopApp,
    title: &str,
    combo: bool,
) -> Pos2 {
    warm(ctx, app);
    let mut output = ctx.run_ui(input(vec![]), |ui| app.show(ui));
    output.textures_delta.clear();
    let nodes = output.platform_output.accesskit_update.unwrap().nodes;
    let bounds = nodes
        .iter()
        .find(|(_, node)| {
            (node.role() == egui::Role::ComboBox) == combo
                && (node.value() == Some(title) || node.label() == Some(title))
                && !node.is_disabled()
        })
        .and_then(|(_, node)| node.bounds())
        .unwrap_or_else(|| {
            let labels: Vec<_> = nodes
                .iter()
                .filter(|(_, node)| {
                    node.role() == egui::Role::ComboBox || node.label() == Some(title)
                })
                .map(|(_, node)| (node.role(), node.label(), node.value(), node.is_disabled()))
                .collect();
            panic!("Missing enabled import choice {title}. Relevant nodes: {labels:?}");
        });
    Pos2::new(
        ((bounds.x0 + bounds.x1) / 2.) as f32,
        ((bounds.y0 + bounds.y1) / 2.) as f32,
    )
}

fn click_profile_choice(ctx: &egui::Context, app: &mut DesktopApp, title: &str, combo: bool) {
    let mut pos = profile_choice_position(ctx, app, title, combo);
    if combo
        && title.starts_with("Assignment for ")
        && matches!(app.route, Route::SavedMouseButtons(..))
    {
        // Keep the row away from the table's clipped edges before clicking it.
        for _ in 0..5 {
            if (174.0..560.0).contains(&pos.y) {
                break;
            }
            frame(
                ctx,
                app,
                vec![Event::PointerMoved(egui::pos2(pos.x, 410.0))],
            );
            frame(
                ctx,
                app,
                vec![Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, 360.0 - pos.y),
                    source: egui::MouseWheelSource::Wheel,
                    phase: egui::TouchPhase::Move,
                    modifiers: Modifiers::NONE,
                }],
            );
            for _ in 0..20 {
                frame(ctx, app, vec![]);
            }
            pos = profile_choice_position(ctx, app, title, combo);
        }
    }
    frame(ctx, app, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        frame(
            ctx,
            app,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
}

#[test]
fn saved_viper_mini_buttons_edit_the_selected_layer_without_applying_to_hardware() {
    use razinux_core::workspace::{MouseBindingInput, MouseButtonAction, MouseButtonLayer};
    let ctx = context();
    let mut app = app();
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/viper-mini-buttons.synapse4"
    ));
    load_synapse_file(&ctx, &mut app, source);
    click_profile_choice(&ctx, &mut app, "1. Viper Mini stock buttons", true);
    click_profile_choice(&ctx, &mut app, "2. Viper Mini edited buttons", false);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let before = app.workspace.clone();
    let profile = before.profiles.last().unwrap();
    let (&device, mouse) = profile.imported_mice.first_key_value().unwrap();
    assert!(mouse.target.is_none());
    app.navigate(Route::SavedMouseButtons(profile.id, device));
    click_profile_choice(&ctx, &mut app, "Second layer", false);
    click_profile_choice(&ctx, &mut app, "Middle click", true);
    click_profile_choice(&ctx, &mut app, "Forward", false);
    assert_eq!(app.workspace, before);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));
    let mut expected = before;
    let buttons = expected
        .profiles
        .last_mut()
        .unwrap()
        .mouse_buttons
        .get_mut(&device)
        .unwrap();
    let edited = buttons
        .iter_mut()
        .find(|row| {
            row.input == MouseBindingInput::SideBack && row.layer == MouseButtonLayer::Second
        })
        .unwrap();
    edited.action = MouseButtonAction::Forward;
    assert_eq!(app.workspace, expected);
}

#[test]
fn synapse_import_keeps_viper_mini_performance_in_an_unassigned_profile() {
    let ctx = context();
    let mut app = app();
    let before = app.workspace.clone();
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/viper-mini-performance.synapse4"
    ));
    load_synapse_file(&ctx, &mut app, source);
    assert!(
        warm(&ctx, &mut app)
            .iter()
            .any(|label| label == "Razer Viper Mini")
    );
    click_profile_choice(&ctx, &mut app, "1. Viper Mini defaults", true);
    click_profile_choice(&ctx, &mut app, "3. Edited Viper Mini performance", false);
    assert_eq!(app.workspace, before);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let profile = app.workspace.profiles.last().unwrap();
    assert_eq!(profile.name, "Edited Viper Mini performance");
    assert!(profile.devices.is_empty());
    assert!(profile.sole_imported_naga().is_none());
    let mouse = profile.imported_mice.values().next().unwrap();
    assert_eq!(mouse.polling_hz, Some(125));
    assert_eq!(
        mouse.sensitivity.as_ref().unwrap().stages[mouse.sensitivity.as_ref().unwrap().active],
        [1700; 2]
    );
    assert_eq!(mouse.target, None);
}

#[test]
fn the_first_synapse_profile_saves_supported_fields_without_a_physical_device_assignment() {
    let ctx = context();
    let mut app = app();
    app.workspace = razinux_core::workspace::Workspace::default();
    let original = app.workspace.clone();
    load_synapse_file(&ctx, &mut app, Path::new(NAGA_EXPORT));
    let preview = warm(&ctx, &mut app);
    assert!(preview.iter().any(|label| label == "Razer Naga Pro"));
    assert!(preview.iter().any(|label| label == "Not assigned"));
    assert_eq!(app.workspace, original);

    click_profile_choice(&ctx, &mut app, "Profile · 1. Coupled wired", true);
    click_profile_choice(&ctx, &mut app, "Profile · 2. Independent axes", false);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let profile = &app.workspace.profiles[0];
    assert_eq!(profile.name, "Independent axes");
    assert_eq!(app.workspace.active_profile, Some(profile.id));
    assert!(profile.devices.is_empty());
    let [mouse] = profile
        .imported_mice
        .values()
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    assert_eq!(mouse.model, "Razer Naga Pro");
    assert_eq!(
        mouse.sensitivity.as_ref().unwrap().stages[mouse.sensitivity.as_ref().unwrap().active],
        [1600, 1650]
    );
    assert_eq!(mouse.polling_hz, Some(500));
    app.activate_profile(profile.id).unwrap();
    let notice = app.notices.items.last().unwrap();
    assert_eq!(notice.title, "Profile activated");
    assert_eq!(
        notice.message,
        "Unassigned mouse settings were kept for later."
    );
    let saved = warm(&ctx, &mut app);
    assert!(
        saved
            .iter()
            .any(|label| label == "1600 × 1650 DPI · 500 Hz")
    );
    assert!(
        saved
            .iter()
            .any(|label| label == "Razer Naga Pro · Not assigned")
    );
}

#[test]
fn synapse_import_uses_the_selected_supported_record_on_confirmation() {
    use razinux_core::settings::DeviceSettings;
    let ctx = context();
    let mut app = app();
    let active = app.workspace.active_profile.unwrap();
    let template = app
        .workspace
        .profiles
        .iter_mut()
        .find(|p| p.id == active)
        .unwrap();
    template
        .device_names
        .insert(MOUSE_ID, "Razer Naga Pro".into());
    let original = app.workspace.clone();
    load_synapse_file(&ctx, &mut app, Path::new(NAGA_EXPORT));
    assert!(app.profile_pages.error.is_none());
    click_profile_choice(&ctx, &mut app, "Profile · 1. Coupled wired", true);
    click_profile_choice(&ctx, &mut app, "Profile · 3. Hidden row", false);
    assert!(
        app.profile_pages
            .error
            .as_ref()
            .is_some_and(|error| error.contains("disabled or hidden DPI stage"))
    );
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    assert_eq!(app.workspace, original);
    click_profile_choice(&ctx, &mut app, "Profile · 3. Hidden row", true);
    click_profile_choice(&ctx, &mut app, "Profile · 2. Independent axes", false);
    assert!(app.profile_pages.error.is_none());
    assert_eq!(app.workspace, original);

    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let imported = app.workspace.profiles.last().unwrap();
    assert_eq!(imported.name, "Independent axes");
    assert_eq!(app.workspace.active_profile, Some(active));
    assert_eq!(
        &app.workspace.profiles[..original.profiles.len()],
        &original.profiles
    );
    let DeviceSettings::Mouse(settings) = &imported.devices[&MOUSE_ID] else {
        panic!("missing mouse settings")
    };
    assert_eq!(settings.polling_hz, 500);
    assert_eq!(settings.sensitivity.active, 2);
    assert_eq!(settings.sensitivity.stages[2], [1600, 1650]);
}

#[test]
fn linked_synapse_import_previews_then_lists_saved_assignments_from_an_inactive_profile() {
    let ctx = context();
    let mut app = app();
    let active = app.workspace.active_profile.unwrap();
    app.workspace.profiles[0]
        .device_names
        .insert(MOUSE_ID, "Razer Naga Pro".into());
    let original = app.workspace.clone();
    load_synapse_file(&ctx, &mut app, Path::new(NAGA_LINKED_EXPORT));
    let Some(Dialog::Import {
        bundle: Some(bundle),
        ..
    }) = &app.profile_pages.dialog
    else {
        panic!("missing profile draft");
    };
    assert_eq!(bundle.profile.mouse_macros[&MOUSE_ID].len(), 4);
    let preview = warm(&ctx, &mut app);
    assert!(preview.iter().any(|text| text == "Macro assignments"));
    assert!(preview.iter().any(|text| text == "4"));
    assert_eq!(app.workspace, original);

    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let imported = app.workspace.profiles.last().unwrap();
    assert_eq!(imported.name, "Linked sideplates");
    assert_eq!(app.workspace.active_profile, Some(active));
    let id = imported.mouse_macros[&MOUSE_ID][0].macro_id;
    assert!(app.workspace.macros.iter().any(|item| item.id == id));
    assert!(
        imported.mouse_macros[&MOUSE_ID]
            .iter()
            .all(|link| link.macro_id == id)
    );

    app.navigate(Route::Page(RailPage::Macros));
    app.macro_editor.select(&app.workspace, id).unwrap();
    let rows = warm(&ctx, &mut app);
    assert!(rows.iter().any(|label| label == "Wheel click · Base layer"));
    assert!(
        rows.iter()
            .any(|label| label == "2-button · Button 1 · Second layer")
    );
    let assigned = Id::unique(("macro-saved-assignment", 0usize));
    assert!(ctx.read_response(assigned).is_some());
    activate(&ctx, &mut app, assigned);
    assert_eq!(app.route, Route::Page(RailPage::Macros));
    assert_eq!(app.workspace.active_profile, Some(active));
}

#[test]
fn saved_mouse_macro_links_can_be_retargeted_without_changing_playback() {
    use razinux_core::workspace::{
        MouseBindingInput, MouseButtonLayer, MouseMacroPlayback, MouseSideplate, WorkspaceEdit,
    };

    let ctx = context();
    let mut app = app();
    app.workspace.profiles[0]
        .device_names
        .insert(MOUSE_ID, "Razer Naga Pro".into());
    load_synapse_file(&ctx, &mut app, Path::new(NAGA_LINKED_EXPORT));
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let imported = app.workspace.profiles.last().unwrap();
    let profile = imported.id;
    assert!(imported.mouse_keys.is_empty());
    let (&device, links) = imported.mouse_macros.iter().next().unwrap();
    let target_index = links
        .iter()
        .position(|link| {
            link.input
                == MouseBindingInput::Side {
                    plate: MouseSideplate::TwelveButtons,
                    position: 1,
                }
                && link.layer == MouseButtonLayer::Second
        })
        .unwrap();
    let source = links[target_index];
    assert!(matches!(source.playback, MouseMacroPlayback::Repeat(count) if count.get() == 7));
    let mut replacement = app
        .workspace
        .macros
        .iter()
        .find(|item| item.id == source.macro_id)
        .unwrap()
        .clone();
    replacement.id = razinux_core::ProfileId::new_v4();
    replacement.name = "Replacement side macro".into();
    let replacement_id = replacement.id;
    app.workspace
        .edit(WorkspaceEdit::PutMacro(replacement))
        .unwrap();
    let before = app.workspace.clone();
    let live_settings = app.backend.read(MOUSE_ID).unwrap();

    warm(&ctx, &mut app);
    ctx.memory_mut(|memory| memory.request_focus(Id::unique(("profile-card", profile))));
    frame(
        &ctx,
        &mut app,
        vec![Event::Key {
            key: Key::F10,
            physical_key: Some(Key::F10),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::SHIFT,
        }],
    );
    click_profile_choice(&ctx, &mut app, "Edit saved settings", false);
    assert_eq!(app.route, Route::SavedMouseButtons(profile, device));
    click_profile_choice(&ctx, &mut app, "Second layer", false);

    let stage = |app: &mut DesktopApp| {
        click_profile_choice(&ctx, app, "Assignment for Side 1 · 12-button plate", true);
        click_profile_choice(&ctx, app, "Macro: Replacement side macro", false);
        assert_eq!(app.workspace, before);
        profile_choice_position(&ctx, app, "Macro: Replacement side macro", true);
        let output = ctx.run_ui(input(vec![]), |ui| app.show(ui));
        assert!(
            output
                .platform_output
                .accesskit_update
                .unwrap()
                .nodes
                .iter()
                .any(|(_, node)| { node.label() == Some("Apply to device") && node.is_disabled() })
        );
    };
    stage(&mut app);
    assert!(matches!(
        app.delete_macro(replacement_id),
        Err(razinux_gui::app::WorkspaceActionError::UnsavedChanges)
    ));
    assert_eq!(app.workspace, before);
    activate(&ctx, &mut app, Id::unique(("dock", "Discard")));
    assert_eq!(app.workspace, before);
    let replacement = before
        .macros
        .iter()
        .find(|item| item.id == replacement_id)
        .unwrap()
        .clone();
    app.delete_macro(replacement_id).unwrap();
    assert!(
        !app.workspace
            .macros
            .iter()
            .any(|item| item.id == replacement_id)
    );
    app.workspace
        .edit(WorkspaceEdit::PutMacro(replacement))
        .unwrap();
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));

    let mut expected = before;
    let saved = expected.profiles.last_mut().unwrap();
    saved.mouse_macros.get_mut(&device).unwrap()[target_index].macro_id = replacement_id;
    assert_eq!(app.workspace, expected);
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), live_settings);
    let export = app.workspace.export_profile(profile).unwrap();
    assert_eq!(
        export.profile.mouse_macros,
        expected.profiles.last().unwrap().mouse_macros
    );
    assert!(export.macros.iter().any(|item| item.id == source.macro_id));
    assert!(export.macros.iter().any(|item| item.id == replacement_id));
}

#[test]
fn saved_naga_macro_rows_restore_their_own_sideplate_defaults() {
    use razinux_core::workspace::{
        MouseBindingEdit, MouseBindingInput, MouseButtonAction, MouseButtonBinding,
        MouseButtonLayer, MouseKeyBinding, MouseSideplate, WorkspaceEdit,
    };

    let ctx = context();
    let mut app = app();
    load_synapse_file(&ctx, &mut app, Path::new(NAGA_LINKED_EXPORT));
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let imported = app.workspace.profiles.last().unwrap();
    let profile = imported.id;
    let &device = imported.mouse_macros.keys().next().unwrap();
    let disabled_input = MouseBindingInput::Side {
        plate: MouseSideplate::TwoButtons,
        position: 1,
    };
    let disabled_source = imported.mouse_buttons[&device]
        .iter()
        .find(|row| row.input == disabled_input && row.layer == MouseButtonLayer::Base)
        .unwrap()
        .clone();
    let unrelated = imported.mouse_buttons[&device]
        .iter()
        .find(|row| {
            row.input == MouseBindingInput::WheelUp && row.layer == MouseButtonLayer::Second
        })
        .unwrap()
        .clone();
    app.workspace
        .edit(WorkspaceEdit::EditMouseBindings {
            profile,
            device,
            changes: [disabled_source.clone(), unrelated]
                .into_iter()
                .map(|original| MouseBindingEdit::Button {
                    original,
                    action: MouseButtonAction::Disabled,
                    turbo: None,
                })
                .collect(),
        })
        .unwrap();
    let before = app.workspace.clone();
    let live_settings = app.backend.read(MOUSE_ID).unwrap();
    app.navigate(Route::SavedMouseButtons(profile, device));

    let stage = |app: &mut DesktopApp| {
        for (layer, row) in [
            ("Base layer", "Assignment for Side 1 · 6-button plate"),
            ("Second layer", "Assignment for Side 1 · 2-button plate"),
            ("Second layer", "Assignment for Side 1 · 12-button plate"),
        ] {
            click_profile_choice(&ctx, app, layer, false);
            click_profile_choice(&ctx, app, row, true);
            click_profile_choice(&ctx, app, "Restore defaults", false);
        }
        click_profile_choice(&ctx, app, "Base layer", false);
        let opposite =
            profile_choice_position(&ctx, app, "Assignment for Side 1 · 2-button plate", true);
        let restored = profile_choice_position(&ctx, app, "Forward", true);
        assert_eq!(opposite, restored);
        assert_eq!(app.workspace, before);
    };
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Discard")));
    assert_eq!(app.workspace, before);
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));

    let mut expected = before;
    let saved = expected.profiles.last_mut().unwrap();
    saved
        .mouse_macros
        .get_mut(&device)
        .unwrap()
        .retain(|binding| !matches!(binding.input, MouseBindingInput::Side { .. }));
    let side = |plate| MouseBindingInput::Side { plate, position: 1 };
    let restored = saved
        .mouse_buttons
        .get_mut(&device)
        .unwrap()
        .iter_mut()
        .find(|row| row.input == disabled_input && row.layer == MouseButtonLayer::Base)
        .unwrap();
    *restored = disabled_source;
    saved
        .mouse_buttons
        .entry(device)
        .or_default()
        .push(MouseButtonBinding {
            input: side(MouseSideplate::TwoButtons),
            layer: MouseButtonLayer::Second,
            action: MouseButtonAction::Forward,
            turbo: None,
        });
    saved.mouse_keys.entry(device).or_default().extend([
        MouseKeyBinding {
            input: side(MouseSideplate::SixButtons),
            layer: MouseButtonLayer::Base,
            hid_usage: 30,
            modifiers: Vec::new(),
        },
        MouseKeyBinding {
            input: side(MouseSideplate::TwelveButtons),
            layer: MouseButtonLayer::Second,
            hid_usage: 30,
            modifiers: Vec::new(),
        },
    ]);
    assert_eq!(app.workspace, expected);
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), live_settings);
}

#[test]
fn naga_key_assignments_are_previewed_and_saved_only_on_import() {
    let ctx = context();
    let mut app = app();
    let original = app.workspace.clone();
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/naga-modifier-chords.synapse4"
    ));
    load_synapse_file(&ctx, &mut app, source);
    let preview = warm(&ctx, &mut app);
    assert!(preview.iter().any(|text| text == "Key assignments"));
    assert!(preview.iter().any(|text| text == "38"));
    assert_eq!(app.workspace, original);

    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let imported = app.workspace.profiles.last().unwrap();
    let entry = imported.imported_mice.keys().next().unwrap();
    assert_eq!(imported.mouse_keys[entry].len(), 38);
    assert_eq!(
        imported.mouse_keys[entry]
            .iter()
            .filter(|binding| !binding.modifiers.is_empty())
            .count(),
        2
    );
    assert_eq!(app.workspace.active_profile, original.active_profile);
}

#[test]
fn saved_mouse_keys_can_be_edited_on_an_inactive_unassigned_profile() {
    use razinux_core::workspace::{MouseBindingInput, MouseButtonLayer};

    let ctx = context();
    let mut app = app();
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/naga-modifier-chords.synapse4"
    ));
    load_synapse_file(&ctx, &mut app, source);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let before = app.workspace.clone();
    let imported = before.profiles.last().unwrap();
    let profile = imported.id;
    let (&device, mouse) = imported.imported_mice.iter().next().unwrap();
    assert!(mouse.target.is_none());
    assert_ne!(before.active_profile, Some(profile));
    let live_settings = app.backend.read(MOUSE_ID).unwrap();

    warm(&ctx, &mut app);
    ctx.memory_mut(|memory| memory.request_focus(Id::unique(("profile-card", profile))));
    frame(
        &ctx,
        &mut app,
        vec![Event::Key {
            key: Key::F10,
            physical_key: Some(Key::F10),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::SHIFT,
        }],
    );
    click_profile_choice(&ctx, &mut app, "Edit saved settings", false);
    assert_eq!(app.route, Route::SavedMouseButtons(profile, device));
    click_profile_choice(&ctx, &mut app, "Second layer", false);

    let stage_key = |app: &mut DesktopApp| {
        click_profile_choice(&ctx, app, "Left Control + Right Shift + =", true);
        click_profile_choice(&ctx, app, "Left Control + Right Shift + A", false);
        assert_eq!(app.workspace, before);
        let out = ctx.run_ui(input(vec![]), |ui| app.show(ui));
        assert!(
            out.platform_output
                .accesskit_update
                .unwrap()
                .nodes
                .iter()
                .any(|(_, node)| { node.label() == Some("Apply to device") && node.is_disabled() })
        );
    };
    stage_key(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Discard")));
    assert_eq!(app.workspace, before);
    stage_key(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));

    let mut expected = before.clone();
    let saved = expected.profiles.last_mut().unwrap();
    let edited = saved
        .mouse_keys
        .get_mut(&device)
        .unwrap()
        .iter_mut()
        .find(|key| {
            key.input == MouseBindingInput::WheelClick && key.layer == MouseButtonLayer::Second
        })
        .unwrap();
    edited.hid_usage = 0x04;
    assert_eq!(app.workspace, expected);
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), live_settings);
    assert_eq!(
        app.workspace
            .export_profile(profile)
            .unwrap()
            .profile
            .mouse_keys,
        expected.profiles.last().unwrap().mouse_keys
    );
}

#[test]
fn saved_chord_modifier_edits_are_ordered_and_commit_only_to_the_profile() {
    use razinux_core::workspace::{MouseBindingInput, MouseButtonLayer, MouseKeyModifier};

    let ctx = context();
    let mut app = app();
    load_synapse_file(
        &ctx,
        &mut app,
        Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../razinux/tests/fixtures/naga-modifier-chords.synapse4"
        )),
    );
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let before = app.workspace.clone();
    let imported = before.profiles.last().unwrap();
    let profile = imported.id;
    let (&device, item) = imported.imported_mice.iter().next().unwrap();
    assert!(item.target.is_none());
    assert_ne!(before.active_profile, Some(profile));
    let live_settings = app.backend.read(MOUSE_ID).unwrap();
    app.navigate(Route::SavedMouseButtons(profile, device));
    click_profile_choice(&ctx, &mut app, "Second layer", false);

    let open_editor = |app: &mut DesktopApp| {
        click_profile_choice(&ctx, app, "Left Control + Right Shift + =", true);
        click_profile_choice(&ctx, app, "Keyboard key…", false);
    };
    open_editor(&mut app);
    click_profile_choice(&ctx, &mut app, "Left Alt", false);
    frame(
        &ctx,
        &mut app,
        vec![Event::Key {
            key: Key::K,
            physical_key: Some(Key::K),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL,
        }],
    );
    assert!(!app.search_open, "Search must wait for the keyboard dialog");
    click_profile_choice(&ctx, &mut app, "Cancel", false);
    assert_eq!(app.workspace, before);

    open_editor(&mut app);
    click_profile_choice(&ctx, &mut app, "Left Alt", false);
    app.navigate(Route::Page(RailPage::Profiles));
    app.navigate(Route::SavedMouseButtons(profile, device));
    assert!(
        !warm(&ctx, &mut app)
            .iter()
            .any(|label| label == "Choose key")
    );

    let stage = |app: &mut DesktopApp| {
        open_editor(app);
        click_profile_choice(&ctx, app, "Left Control", false);
        click_profile_choice(&ctx, app, "Left Alt", false);
        click_profile_choice(&ctx, app, "Left Control", false);
        click_profile_choice(&ctx, app, "Choose key", false);
        profile_choice_position(&ctx, app, "Right Shift + Left Alt + Left Control + =", true);
        assert_eq!(app.workspace, before);
    };
    stage(&mut app);
    click_profile_choice(
        &ctx,
        &mut app,
        "Right Shift + Left Alt + Left Control + =",
        true,
    );
    click_profile_choice(&ctx, &mut app, "Keyboard key…", false);
    let output = ctx.run_ui(input(vec![]), |ui| app.show(ui));
    let nodes = output.platform_output.accesskit_update.unwrap().nodes;
    assert!(
        nodes
            .iter()
            .any(|(_, node)| { node.label() == Some("Key code") && !node.is_disabled() })
    );
    assert!(nodes.iter().all(|(_, node)| {
        !matches!(
            node.label(),
            Some("Save to profile" | "Discard" | "Assignment for Wheel click")
        ) || node.is_disabled()
    }));
    app.navigate(Route::Page(RailPage::Profiles));
    app.navigate(Route::SavedMouseButtons(profile, device));
    profile_choice_position(
        &ctx,
        &mut app,
        "Right Shift + Left Alt + Left Control + =",
        true,
    );
    activate(&ctx, &mut app, Id::unique(("dock", "Discard")));
    assert_eq!(app.workspace, before);
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));

    let mut expected = before.clone();
    let saved = expected.profiles.last_mut().unwrap();
    let edited = saved
        .mouse_keys
        .get_mut(&device)
        .unwrap()
        .iter_mut()
        .find(|key| {
            key.input == MouseBindingInput::WheelClick && key.layer == MouseButtonLayer::Second
        })
        .unwrap();
    edited.modifiers = vec![
        MouseKeyModifier::RightShift,
        MouseKeyModifier::LeftAlt,
        MouseKeyModifier::LeftControl,
    ];
    assert_eq!(app.workspace, expected);
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), live_settings);
    assert_eq!(
        app.workspace
            .export_profile(profile)
            .unwrap()
            .profile
            .mouse_keys,
        expected.profiles.last().unwrap().mouse_keys
    );
}

#[test]
fn saved_buttons_switch_between_a_key_and_a_second_layer_hold() {
    use razinux_core::workspace::{
        MouseBindingEdit, MouseBindingInput, MouseButtonLayer, MouseKeyBinding, MouseSideplate,
        WorkspaceEdit,
    };

    let ctx = context();
    let mut app = app();
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/naga-layer-triggers.synapse4"
    ));
    load_synapse_file(&ctx, &mut app, source);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let before = app.workspace.clone();
    let profile = before.profiles.last().unwrap();
    let profile_id = profile.id;
    let &device = profile.mouse_layer_triggers.keys().next().unwrap();
    let invalid_key = MouseKeyBinding {
        input: MouseBindingInput::Side {
            plate: MouseSideplate::SixButtons,
            position: 5,
        },
        layer: MouseButtonLayer::Base,
        hid_usage: 0,
        modifiers: vec![],
    };
    assert!(
        app.workspace
            .edit(WorkspaceEdit::EditMouseBindings {
                profile: profile_id,
                device,
                changes: vec![
                    MouseBindingEdit::LayerTriggerToKey(invalid_key.clone()),
                    MouseBindingEdit::KeyToLayerTrigger(invalid_key),
                ],
            })
            .is_err()
    );
    assert_eq!(app.workspace, before);
    let live_settings = app.backend.read(MOUSE_ID).unwrap();
    app.navigate(Route::SavedMouseButtons(profile_id, device));

    let stage = |app: &mut DesktopApp| {
        profile_choice_position(&ctx, app, "Hold for second layer", true);
        click_profile_choice(&ctx, app, "Assignment for Side 5 · 6-button plate", true);
        click_profile_choice(&ctx, app, "Key B", false);
        click_profile_choice(&ctx, app, "Assignment for Side 1 · 6-button plate", true);
        click_profile_choice(&ctx, app, "Hold for second layer", false);
        let out = ctx.run_ui(input(vec![]), |ui| app.show(ui));
        assert!(
            out.platform_output
                .accesskit_update
                .unwrap()
                .nodes
                .iter()
                .any(|(_, node)| { node.label() == Some("Apply to device") && node.is_disabled() })
        );
        assert_eq!(app.workspace, before);
    };
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Discard")));
    assert_eq!(app.workspace, before);
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));

    let side = |position| MouseBindingInput::Side {
        plate: MouseSideplate::SixButtons,
        position,
    };
    let mut expected = before;
    let profile = expected.profiles.last_mut().unwrap();
    let keys = profile.mouse_keys.get_mut(&device).unwrap();
    keys.retain(|key| key.input != side(1) || key.layer != MouseButtonLayer::Base);
    keys.push(MouseKeyBinding {
        input: side(5),
        layer: MouseButtonLayer::Base,
        hid_usage: 0x05,
        modifiers: vec![],
    });
    let triggers = profile.mouse_layer_triggers.get_mut(&device).unwrap();
    triggers.retain(|&input| input != side(5));
    triggers.push(side(1));
    assert_eq!(app.workspace, expected);
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), live_settings);
    let export = app.workspace.export_profile(profile_id).unwrap();
    assert_eq!(
        export.profile.mouse_layer_triggers,
        expected.profiles.last().unwrap().mouse_layer_triggers
    );
    click_profile_choice(&ctx, &mut app, "Second layer", false);
    click_profile_choice(
        &ctx,
        &mut app,
        "Assignment for Side 1 · 6-button plate",
        true,
    );
    assert!(
        !warm(&ctx, &mut app)
            .iter()
            .any(|label| label == "Hold for second layer")
    );
}

#[test]
fn saved_naga_sideplate_keys_can_become_clicks_on_either_layer() {
    use razinux_core::workspace::{
        MouseBindingEdit, MouseBindingInput, MouseButtonAction, MouseButtonBinding,
        MouseButtonLayer, MouseSideplate, WorkspaceEdit, WorkspaceError,
    };

    let ctx = context();
    let mut app = app();
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/naga-button-actions.synapse4"
    ));
    load_synapse_file(&ctx, &mut app, source);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let profile = app.workspace.profiles.last_mut().unwrap();
    let profile_id = profile.id;
    let &device = profile.mouse_keys.keys().next().unwrap();
    let side = |position| MouseBindingInput::Side {
        plate: MouseSideplate::SixButtons,
        position,
    };
    profile
        .mouse_keys
        .get_mut(&device)
        .unwrap()
        .retain(|key| key.input == side(3));
    let keys = &profile.mouse_keys[&device];
    let mut stale = keys
        .iter()
        .find(|key| key.layer == MouseButtonLayer::Base)
        .unwrap()
        .clone();
    stale.hid_usage = if stale.hid_usage == 4 { 5 } else { 4 };
    let second_key = keys
        .iter()
        .find(|key| key.layer == MouseButtonLayer::Second)
        .unwrap()
        .clone();
    let before = app.workspace.clone();
    assert!(matches!(
        app.workspace.edit(WorkspaceEdit::EditMouseBindings {
            profile: profile_id,
            device,
            changes: vec![
                MouseBindingEdit::KeyToButton {
                    original: second_key,
                    action: MouseButtonAction::Disabled,
                    turbo: None,
                },
                MouseBindingEdit::KeyToButton {
                    original: stale,
                    action: MouseButtonAction::RightClick,
                    turbo: None,
                },
            ],
        }),
        Err(WorkspaceError::Conflict)
    ));
    assert_eq!(app.workspace, before);
    let live = app.backend.read(MOUSE_ID).unwrap();
    app.navigate(Route::SavedMouseButtons(profile_id, device));
    let key = "Assignment for Side 3 · 6-button plate";
    let click = "Assignment for Side 1 · 6-button plate";

    let stage = |app: &mut DesktopApp| {
        click_profile_choice(&ctx, app, "Base layer", false);
        click_profile_choice(&ctx, app, key, true);
        click_profile_choice(&ctx, app, "Left click", false);
        click_profile_choice(&ctx, app, click, true);
        click_profile_choice(&ctx, app, "Right click", false);
        click_profile_choice(&ctx, app, "Second layer", false);
        click_profile_choice(&ctx, app, key, true);
        click_profile_choice(&ctx, app, "Right click", false);
        assert_eq!(app.workspace, before);
    };
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Discard")));
    assert_eq!(app.workspace, before);
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));

    let mut expected = before;
    let profile = expected.profiles.last_mut().unwrap();
    profile.mouse_keys.remove(&device);
    let buttons = profile.mouse_buttons.get_mut(&device).unwrap();
    let old_click = buttons
        .iter_mut()
        .find(|row| row.input == side(1) && row.layer == MouseButtonLayer::Base)
        .unwrap();
    old_click.action = MouseButtonAction::RightClick;
    for (layer, action) in [
        (MouseButtonLayer::Base, MouseButtonAction::LeftClick),
        (MouseButtonLayer::Second, MouseButtonAction::RightClick),
    ] {
        buttons.push(MouseButtonBinding {
            input: side(3),
            layer,
            action,
            turbo: None,
        });
    }
    assert_eq!(app.workspace, expected);
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), live);
}

#[test]
fn saved_generic_mouse_keys_do_not_gain_naga_sideplate_actions() {
    use razinux_core::workspace::{
        MouseBindingEdit, MouseBindingInput, MouseButtonAction, MouseButtonLayer, MouseKeyBinding,
        MouseSideplate, WorkspaceEdit,
    };

    let ctx = context();
    let mut app = app();
    let profile = app.workspace.active_profile.unwrap();
    let binding = MouseKeyBinding {
        input: MouseBindingInput::Side {
            plate: MouseSideplate::SixButtons,
            position: 1,
        },
        layer: MouseButtonLayer::Base,
        hid_usage: 4,
        modifiers: vec![],
    };
    let saved = app
        .workspace
        .profiles
        .iter_mut()
        .find(|saved| saved.id == profile)
        .unwrap();
    assert!(!saved.imported_mice.contains_key(&MOUSE_ID));
    saved.mouse_keys.insert(MOUSE_ID, vec![binding.clone()]);
    app.workspace.validate().unwrap();
    app.navigate(Route::SavedMouseButtons(profile, MOUSE_ID));
    click_profile_choice(
        &ctx,
        &mut app,
        "Assignment for Side 1 · 6-button plate",
        true,
    );
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|label| label == "Key B"));
    assert!(!labels.iter().any(|label| label == "Hold for second layer"));
    assert!(!labels.iter().any(|label| label == "Right click"));

    let before = app.workspace.clone();
    assert!(
        app.workspace
            .edit(WorkspaceEdit::EditMouseBindings {
                profile,
                device: MOUSE_ID,
                changes: vec![MouseBindingEdit::KeyToLayerTrigger(binding.clone())],
            })
            .is_err()
    );
    assert_eq!(app.workspace, before);
    assert!(
        app.workspace
            .edit(WorkspaceEdit::EditMouseBindings {
                profile,
                device: MOUSE_ID,
                changes: vec![MouseBindingEdit::KeyToButton {
                    original: binding.clone(),
                    action: MouseButtonAction::RightClick,
                    turbo: None,
                }],
            })
            .is_err()
    );
    assert_eq!(app.workspace, before);
    app.workspace
        .profiles
        .iter_mut()
        .find(|saved| saved.id == profile)
        .unwrap()
        .device_names
        .insert(MOUSE_ID, "Naga Pro".into());
    app.workspace
        .edit(WorkspaceEdit::EditMouseBindings {
            profile,
            device: MOUSE_ID,
            changes: vec![MouseBindingEdit::KeyToLayerTrigger(binding.clone())],
        })
        .unwrap();
    let saved = app
        .workspace
        .profiles
        .iter()
        .find(|saved| saved.id == profile)
        .unwrap();
    assert_eq!(saved.mouse_layer_triggers[&MOUSE_ID], [binding.input]);
}

#[test]
fn current_settings_preserve_imported_headset_and_keyboard_profiles() {
    for (fixture, headset) in [
        ("headset-edited-1390.synapse4", true),
        ("keyboard-family-edited-600.synapse4", false),
    ] {
        let ctx = context();
        let mut app = app();
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../razinux/tests/fixtures")
            .join(fixture);
        load_synapse_file(&ctx, &mut app, &source);
        warm(&ctx, &mut app);
        activate(&ctx, &mut app, Id::unique("profile-confirm"));
        let imported = app.workspace.profiles.last().unwrap().clone();
        assert_eq!(imported.imported_headsets.len(), usize::from(headset));
        assert_eq!(imported.imported_keyboards.len(), usize::from(!headset));
        app.activate_profile(imported.id).unwrap();
        app.save_current_as_profile("Current settings copy".into(), String::new())
            .unwrap();
        let saved = app.workspace.profiles.last().unwrap();
        assert_eq!(saved.imported_headsets, imported.imported_headsets);
        assert_eq!(saved.imported_keyboards, imported.imported_keyboards);
        assert_eq!(app.workspace.active_profile, Some(saved.id));
    }
}

#[test]
fn naga_layer_triggers_survive_import_and_saving_a_profile_copy() {
    let ctx = context();
    let mut app = app();
    let original = app.workspace.clone();
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/naga-layer-triggers.synapse4"
    ));
    load_synapse_file(&ctx, &mut app, source);
    warm(&ctx, &mut app);
    assert_eq!(app.workspace, original);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));

    let imported = app.workspace.profiles.last().unwrap();
    let triggers = imported.mouse_layer_triggers.clone();
    assert_eq!(triggers.values().map(Vec::len).sum::<usize>(), 3);
    app.activate_profile(imported.id).unwrap();
    app.save_current_as_profile("Layer trigger copy".into(), String::new())
        .unwrap();
    assert_eq!(
        app.workspace.profiles.last().unwrap().mouse_layer_triggers,
        triggers
    );
}

#[test]
fn naga_click_and_disabled_assignments_are_previewed_and_copied_with_the_profile() {
    let ctx = context();
    let mut app = app();
    let original = app.workspace.clone();
    let live_settings = app.backend.read(MOUSE_ID).unwrap();
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/naga-button-actions.synapse4"
    ));
    load_synapse_file(&ctx, &mut app, source);
    let preview = warm(&ctx, &mut app);
    assert!(preview.iter().any(|text| text == "Button assignments"));
    assert!(preview.iter().any(|text| text == "32"));
    assert_eq!(app.workspace, original);

    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let imported = app.workspace.profiles.last().unwrap();
    let buttons = imported.mouse_buttons.clone();
    assert_eq!(buttons.values().map(Vec::len).sum::<usize>(), 32);
    app.activate_profile(imported.id).unwrap();
    app.save_current_as_profile("Button assignment copy".into(), String::new())
        .unwrap();
    assert_eq!(
        app.workspace.profiles.last().unwrap().mouse_buttons,
        buttons
    );
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), live_settings);
}

#[test]
fn saved_naga_clicks_are_editable_and_keep_the_last_left_click_on_that_plate_and_layer() {
    use razinux_core::workspace::{
        MouseBindingInput, MouseButtonAction, MouseButtonLayer, MouseSideplate,
    };

    let ctx = context();
    let mut app = app();
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/naga-button-actions.synapse4"
    ));
    load_synapse_file(&ctx, &mut app, source);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let profile = app.workspace.profiles.last_mut().unwrap();
    profile.mouse_keys.clear();
    let profile_id = profile.id;
    let &device = profile.mouse_buttons.keys().next().unwrap();
    profile
        .mouse_buttons
        .get_mut(&device)
        .unwrap()
        .retain(|row| row.input != MouseBindingInput::PrimaryClick);
    let live_settings = app.backend.read(MOUSE_ID).unwrap();
    let before = app.workspace.clone();
    app.navigate(Route::SavedMouseButtons(profile_id, device));

    let side_one = "Assignment for Side 1 · 6-button plate";
    let side_two = "Assignment for Side 2 · 6-button plate";
    click_profile_choice(&ctx, &mut app, side_one, true);
    let mut ui = ctx.run_ui(input(vec![]), |ui| app.show(ui));
    ui.textures_delta.clear();
    let nodes = ui.platform_output.accesskit_update.unwrap().nodes;
    assert!(nodes.iter().any(|(_, node)| node.label() == Some("Turbo…")));
    assert!(
        !nodes
            .iter()
            .any(|(_, node)| node.label() == Some("Disabled"))
    );
    click_profile_choice(&ctx, &mut app, "Left click", false);

    let stage = |app: &mut DesktopApp| {
        click_profile_choice(&ctx, app, side_two, true);
        click_profile_choice(&ctx, app, "Left click", false);
        click_profile_choice(&ctx, app, side_one, true);
        let menu = profile_choice_position(&ctx, app, "Left click", false);
        frame(&ctx, app, vec![Event::PointerMoved(menu)]);
        frame(
            &ctx,
            app,
            vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -160.0),
                source: egui::MouseWheelSource::Wheel,
                phase: egui::TouchPhase::Move,
                modifiers: Modifiers::NONE,
            }],
        );
        click_profile_choice(&ctx, app, "Disabled", false);
        let mut out = ctx.run_ui(input(vec![]), |ui| app.show(ui));
        out.textures_delta.clear();
        assert!(
            out.platform_output
                .accesskit_update
                .unwrap()
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some("Apply to device") && node.is_disabled())
        );
        assert_eq!(app.workspace, before);
    };
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Discard")));
    assert_eq!(app.workspace, before);
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));

    let mut expected = before;
    let buttons = expected
        .profiles
        .last_mut()
        .unwrap()
        .mouse_buttons
        .get_mut(&device)
        .unwrap();
    for (position, action) in [
        (1, MouseButtonAction::Disabled),
        (2, MouseButtonAction::LeftClick),
    ] {
        let input = MouseBindingInput::Side {
            plate: MouseSideplate::SixButtons,
            position,
        };
        let button = buttons
            .iter_mut()
            .find(|row| row.input == input && row.layer == MouseButtonLayer::Base)
            .unwrap();
        if action == MouseButtonAction::Disabled {
            button.turbo = None;
        }
        button.action = action;
    }
    assert_eq!(app.workspace, expected);
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), live_settings);
    assert_eq!(
        app.workspace
            .export_profile(profile_id)
            .unwrap()
            .profile
            .mouse_buttons,
        expected.profiles.last().unwrap().mouse_buttons
    );

    click_profile_choice(&ctx, &mut app, "Second layer", false);
    click_profile_choice(&ctx, &mut app, side_one, true);
    click_profile_choice(&ctx, &mut app, "Right click", false);
    click_profile_choice(&ctx, &mut app, side_two, true);
    click_profile_choice(&ctx, &mut app, "Left click", false);
    click_profile_choice(&ctx, &mut app, side_two, true);
    click_profile_choice(&ctx, &mut app, "Middle click", false);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));
    let buttons = expected
        .profiles
        .last_mut()
        .unwrap()
        .mouse_buttons
        .get_mut(&device)
        .unwrap();
    for (position, action) in [
        (1, MouseButtonAction::RightClick),
        (2, MouseButtonAction::MiddleClick),
    ] {
        let input = MouseBindingInput::Side {
            plate: MouseSideplate::SixButtons,
            position,
        };
        buttons
            .iter_mut()
            .find(|row| row.input == input && row.layer == MouseButtonLayer::Second)
            .unwrap()
            .action = action;
    }
    assert_eq!(app.workspace, expected);

    click_profile_choice(&ctx, &mut app, "Second layer", false);
    click_profile_choice(&ctx, &mut app, side_one, true);
    click_profile_choice(&ctx, &mut app, "Back", false);
    click_profile_choice(&ctx, &mut app, side_two, true);
    click_profile_choice(&ctx, &mut app, "Forward", false);
    assert_eq!(app.workspace, expected);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));
    let saved = app.workspace.profiles.last().unwrap();
    for (position, action) in [
        (1, MouseButtonAction::Back),
        (2, MouseButtonAction::Forward),
    ] {
        let input = MouseBindingInput::Side {
            plate: MouseSideplate::SixButtons,
            position,
        };
        let button = saved.mouse_buttons[&device]
            .iter()
            .find(|row| row.input == input && row.layer == MouseButtonLayer::Second)
            .unwrap();
        assert_eq!(button.action, action);
    }
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), live_settings);
}

#[test]
fn saved_naga_turbo_stages_updates_and_clears_the_protected_left_click() {
    use razinux_core::workspace::{
        MouseBindingInput, MouseButtonLayer, MouseButtonTurbo, MouseSideplate,
    };
    use std::num::NonZeroU32;

    let ctx = context();
    let mut app = app();
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/naga-button-actions.synapse4"
    ));
    load_synapse_file(&ctx, &mut app, source);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let profile = app.workspace.profiles.last_mut().unwrap();
    profile.mouse_keys.clear();
    let id = profile.id;
    let (&device, buttons) = profile.mouse_buttons.iter_mut().next().unwrap();
    buttons.retain(|row| row.input != MouseBindingInput::PrimaryClick);
    let index = buttons
        .iter()
        .position(|row| {
            row.input
                == MouseBindingInput::Side {
                    plate: MouseSideplate::SixButtons,
                    position: 1,
                }
                && row.layer == MouseButtonLayer::Base
        })
        .unwrap();
    buttons[index].turbo = None;
    let before = app.workspace.clone();
    let live = app.backend.read(MOUSE_ID).unwrap();
    app.navigate(Route::SavedMouseButtons(id, device));

    let open = |app: &mut DesktopApp| {
        click_profile_choice(&ctx, app, "Assignment for Side 1 · 6-button plate", true);
        click_profile_choice(&ctx, app, "Turbo…", false);
    };
    open(&mut app);
    click_profile_choice(&ctx, &mut app, "Repeat while held", false);
    assert!(profile_choice_position(&ctx, &mut app, "7 per second", true).is_finite());
    click_profile_choice(&ctx, &mut app, "Cancel", false);
    assert_eq!(app.workspace, before);
    open(&mut app);
    click_profile_choice(&ctx, &mut app, "Repeat while held", false);
    click_profile_choice(&ctx, &mut app, "Clicks per second", true);
    click_profile_choice(&ctx, &mut app, "4 per second", false);
    click_profile_choice(&ctx, &mut app, "Done", false);
    assert_eq!(app.workspace, before);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));
    let mut expected = before.clone();
    expected
        .profiles
        .last_mut()
        .unwrap()
        .mouse_buttons
        .get_mut(&device)
        .unwrap()[index]
        .turbo = Some(MouseButtonTurbo {
        enabled: true,
        keys_per_second: NonZeroU32::new(4),
    });
    assert_eq!(app.workspace, expected);
    assert_eq!(
        app.workspace
            .export_profile(id)
            .unwrap()
            .profile
            .mouse_buttons,
        expected.profiles.last().unwrap().mouse_buttons,
    );
    open(&mut app);
    click_profile_choice(&ctx, &mut app, "Repeat while held", false);
    click_profile_choice(&ctx, &mut app, "Done", false);
    activate(&ctx, &mut app, Id::unique(("dock", "Discard")));
    assert_eq!(app.workspace, expected);
    open(&mut app);
    click_profile_choice(&ctx, &mut app, "Repeat while held", false);
    click_profile_choice(&ctx, &mut app, "Done", false);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));
    assert_eq!(app.workspace, before);
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), live);
}

fn open_side_two_turbo(ctx: &egui::Context, app: &mut DesktopApp) {
    use egui::accesskit::{Action, ActionRequest, TreeId};

    click_profile_choice(ctx, app, "Assignment for Side 2 · 6-button plate", true);
    let mut output = ctx.run_ui(input(vec![]), |ui| app.show(ui));
    output.textures_delta.clear();
    let nodes = output.platform_output.accesskit_update.unwrap().nodes;
    let (option, _) = nodes
        .iter()
        .find(|(_, node)| {
            node.role() != egui::Role::ComboBox
                && node.supports_action(Action::Click)
                && node.label() == Some("Turbo…")
        })
        .unwrap_or_else(|| panic!("Missing Turbo assignment option"));
    frame(
        ctx,
        app,
        vec![Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            data: None,
            target_node: *option,
            target_tree: TreeId::ROOT,
        })],
    );
}

#[test]
fn saved_naga_turbo_preserves_imported_rates_until_changed() {
    use razinux_core::workspace::{
        MouseBindingInput, MouseButtonLayer, MouseButtonTurbo, MouseSideplate,
    };
    use std::num::NonZeroU32;

    for (enabled, rate, shown_rate) in [
        (true, None, "Unspecified"),
        (true, NonZeroU32::new(99), "99 per second"),
        (false, NonZeroU32::new(5), "5 per second"),
    ] {
        let ctx = context();
        let mut app = app();
        let source = Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../razinux/tests/fixtures/naga-button-actions.synapse4"
        ));
        load_synapse_file(&ctx, &mut app, source);
        activate(&ctx, &mut app, Id::unique("profile-confirm"));
        let profile = app.workspace.profiles.last_mut().unwrap();
        profile.mouse_keys.clear();
        let id = profile.id;
        let (&device, buttons) = profile.mouse_buttons.iter_mut().next().unwrap();
        buttons.retain(|row| {
            row.layer == MouseButtonLayer::Base
                && matches!(
                    row.input,
                    MouseBindingInput::Side {
                        plate: MouseSideplate::SixButtons,
                        ..
                    }
                )
        });
        let index = buttons
            .iter()
            .position(|row| {
                row.input
                    == MouseBindingInput::Side {
                        plate: MouseSideplate::SixButtons,
                        position: 2,
                    }
                    && row.layer == MouseButtonLayer::Base
            })
            .unwrap();
        buttons[index].turbo = Some(MouseButtonTurbo {
            enabled,
            keys_per_second: rate,
        });
        let before = app.workspace.clone();
        app.navigate(Route::SavedMouseButtons(id, device));

        let open = |app: &mut DesktopApp| {
            open_side_two_turbo(&ctx, app);
        };
        let pick_rate = |app: &mut DesktopApp| {
            if !enabled {
                click_profile_choice(&ctx, app, "Repeat while held", false);
            }
            assert!(profile_choice_position(&ctx, app, shown_rate, true).is_finite());
            click_profile_choice(&ctx, app, "Clicks per second", true);
            click_profile_choice(&ctx, app, "4 per second", false);
        };

        open(&mut app);
        pick_rate(&mut app);
        click_profile_choice(&ctx, &mut app, "Cancel", false);
        assert_eq!(app.workspace, before);
        assert!(
            !warm(&ctx, &mut app)
                .iter()
                .any(|label| label == "Save to profile")
        );
        open(&mut app);
        click_profile_choice(&ctx, &mut app, "Done", false);
        assert_eq!(app.workspace, before);
        assert!(
            !warm(&ctx, &mut app)
                .iter()
                .any(|label| label == "Save to profile")
        );

        open(&mut app);
        pick_rate(&mut app);
        click_profile_choice(&ctx, &mut app, "Done", false);
        assert_eq!(app.workspace, before);
        activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));
        let mut expected = before;
        expected
            .profiles
            .last_mut()
            .unwrap()
            .mouse_buttons
            .get_mut(&device)
            .unwrap()[index]
            .turbo = Some(MouseButtonTurbo {
            enabled: true,
            keys_per_second: NonZeroU32::new(4),
        });
        assert_eq!(app.workspace, expected);
    }
}

#[test]
fn saved_naga_mouse_actions_can_become_a_key_or_chord_on_either_layer() {
    use razinux_core::workspace::{
        MouseBindingEdit, MouseBindingInput, MouseButtonAction, MouseButtonLayer, MouseKeyBinding,
        MouseKeyModifier, MouseSideplate, WorkspaceEdit,
    };

    let ctx = context();
    let mut app = app();
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/naga-button-actions.synapse4"
    ));
    load_synapse_file(&ctx, &mut app, source);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let profile = app.workspace.profiles.last_mut().unwrap();
    profile.mouse_keys.clear();
    let profile_id = profile.id;
    let &device = profile.mouse_buttons.keys().next().unwrap();
    profile
        .mouse_buttons
        .get_mut(&device)
        .unwrap()
        .retain(|row| row.input != MouseBindingInput::PrimaryClick);
    let protected = profile.mouse_buttons[&device]
        .iter()
        .find(|button| {
            button.action == MouseButtonAction::LeftClick && button.layer == MouseButtonLayer::Base
        })
        .unwrap()
        .clone();
    let before = app.workspace.clone();
    assert!(
        app.workspace
            .edit(WorkspaceEdit::EditMouseBindings {
                profile: profile_id,
                device,
                changes: vec![MouseBindingEdit::ButtonToKey {
                    original: protected,
                    hid_usage: 4,
                    modifiers: vec![],
                }],
            })
            .is_err()
    );
    assert_eq!(app.workspace, before);
    let live = app.backend.read(MOUSE_ID).unwrap();
    app.navigate(Route::SavedMouseButtons(profile_id, device));
    let row = "Assignment for Side 2 · 6-button plate";
    let input_id = MouseBindingInput::Side {
        plate: MouseSideplate::SixButtons,
        position: 2,
    };

    let open_picker = |app: &mut DesktopApp, layer| {
        click_profile_choice(&ctx, app, layer, false);
        click_profile_choice(&ctx, app, row, true);
        let menu = profile_choice_position(&ctx, app, "Right click", false);
        frame(&ctx, app, vec![Event::PointerMoved(menu)]);
        frame(
            &ctx,
            app,
            vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -160.0),
                source: egui::MouseWheelSource::Wheel,
                phase: egui::TouchPhase::Move,
                modifiers: Modifiers::NONE,
            }],
        );
        click_profile_choice(&ctx, app, "Keyboard key…", false);
        let output = ctx.run_ui(input(vec![]), |ui| app.show(ui));
        assert!(
            output
                .platform_output
                .accesskit_update
                .unwrap()
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some("Choose key") && node.is_disabled())
        );
    };
    let stage = |app: &mut DesktopApp| {
        open_picker(app, "Base layer");
        click_profile_choice(&ctx, app, "Key code", true);
        click_profile_choice(&ctx, app, "Key B", false);
        click_profile_choice(&ctx, app, "Left Control", false);
        click_profile_choice(&ctx, app, "Right Shift", false);
        click_profile_choice(&ctx, app, "Choose key", false);
        open_picker(app, "Second layer");
        click_profile_choice(&ctx, app, "Key code", true);
        click_profile_choice(&ctx, app, "Key A", false);
        click_profile_choice(&ctx, app, "Choose key", false);
        assert_eq!(app.workspace, before);
    };
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Discard")));
    assert_eq!(app.workspace, before);
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));

    let mut expected = before;
    let profile = expected.profiles.last_mut().unwrap();
    profile
        .mouse_buttons
        .get_mut(&device)
        .unwrap()
        .retain(|button| button.input != input_id);
    profile.mouse_keys.insert(
        device,
        vec![
            MouseKeyBinding {
                input: input_id,
                layer: MouseButtonLayer::Base,
                hid_usage: 5,
                modifiers: vec![MouseKeyModifier::LeftControl, MouseKeyModifier::RightShift],
            },
            MouseKeyBinding {
                input: input_id,
                layer: MouseButtonLayer::Second,
                hid_usage: 4,
                modifiers: vec![],
            },
        ],
    );
    assert_eq!(app.workspace, expected);
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), live);
}

#[test]
fn saved_naga_key_and_mouse_rows_can_select_an_existing_macro() {
    use egui::accesskit::{Action, ActionRequest, TreeId};
    use razinux_core::workspace::{
        MouseBindingEdit, MouseBindingInput, MouseButtonLayer, MouseMacroBinding,
        MouseMacroPlayback, MouseSideplate, RunMode, WorkspaceEdit,
    };

    let ctx = context();
    let mut app = app();
    let mut selected_macro = app.workspace.macros[0].clone();
    selected_macro.id = razinux_core::ProfileId::new_v4();
    selected_macro.name = "Saved side macro".into();
    selected_macro.run = RunMode::Toggle;
    let macro_id = selected_macro.id;
    app.workspace
        .edit(WorkspaceEdit::PutMacro(selected_macro))
        .unwrap();
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/naga-button-actions.synapse4"
    ));
    load_synapse_file(&ctx, &mut app, source);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let side = |position| MouseBindingInput::Side {
        plate: MouseSideplate::SixButtons,
        position,
    };
    let profile = app.workspace.profiles.last_mut().unwrap();
    let profile_id = profile.id;
    let &device = profile.mouse_buttons.keys().next().unwrap();
    profile
        .mouse_buttons
        .get_mut(&device)
        .unwrap()
        .retain(|row| row.input != MouseBindingInput::PrimaryClick);
    profile
        .mouse_keys
        .get_mut(&device)
        .unwrap()
        .retain(|key| key.input == side(3));
    let protected = profile.mouse_buttons[&device]
        .iter()
        .find(|button| button.input == side(1) && button.layer == MouseButtonLayer::Base)
        .unwrap()
        .clone();
    let before = app.workspace.clone();
    assert!(
        app.workspace
            .edit(WorkspaceEdit::EditMouseBindings {
                profile: profile_id,
                device,
                changes: vec![MouseBindingEdit::ButtonToMacro {
                    original: protected,
                    macro_id,
                    playback: razinux_core::workspace::MacroBindingPlayback::Once,
                }],
            })
            .is_err()
    );
    assert_eq!(app.workspace, before);
    let live = app.backend.read(MOUSE_ID).unwrap();
    app.navigate(Route::SavedMouseButtons(profile_id, device));

    let assign = |app: &mut DesktopApp, layer, row| {
        click_profile_choice(&ctx, app, layer, false);
        click_profile_choice(&ctx, app, row, true);
        let out = ctx.run_ui(input(vec![]), |ui| app.show(ui));
        let nodes = out.platform_output.accesskit_update.unwrap().nodes;
        let (target_node, _) = nodes
            .iter()
            .find(|(_, node)| {
                node.label() == Some("Macro: Saved side macro")
                    && node.supports_action(Action::Click)
                    && node.role() != egui::Role::ComboBox
            })
            .expect("saved macro choice");
        frame(
            &ctx,
            app,
            vec![Event::AccessKitActionRequest(ActionRequest {
                action: Action::Click,
                data: None,
                target_tree: TreeId::ROOT,
                target_node: *target_node,
            })],
        );
        profile_choice_position(&ctx, app, "Macro: Saved side macro", true);
    };
    let stage = |app: &mut DesktopApp| {
        assign(app, "Base layer", "Assignment for Side 2 · 6-button plate");
        assign(
            app,
            "Second layer",
            "Assignment for Side 3 · 6-button plate",
        );
        assert_eq!(app.workspace, before);
    };
    stage(&mut app);
    assert!(matches!(
        app.delete_macro(macro_id),
        Err(razinux_gui::app::WorkspaceActionError::UnsavedChanges)
    ));
    activate(&ctx, &mut app, Id::unique(("dock", "Discard")));
    assert_eq!(app.workspace, before);
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));

    let mut expected = before;
    let profile = expected.profiles.last_mut().unwrap();
    profile
        .mouse_buttons
        .get_mut(&device)
        .unwrap()
        .retain(|button| button.input != side(2) || button.layer != MouseButtonLayer::Base);
    profile
        .mouse_keys
        .get_mut(&device)
        .unwrap()
        .retain(|key| key.input != side(3) || key.layer != MouseButtonLayer::Second);
    profile.mouse_macros.insert(
        device,
        vec![
            MouseMacroBinding {
                input: side(3),
                layer: MouseButtonLayer::Second,
                macro_id,
                playback: MouseMacroPlayback::Once,
            },
            MouseMacroBinding {
                input: side(2),
                layer: MouseButtonLayer::Base,
                macro_id,
                playback: MouseMacroPlayback::Once,
            },
        ],
    );
    assert_eq!(app.workspace, expected);
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), live);
    let exported = app.workspace.export_profile(profile_id).unwrap();
    assert_eq!(
        exported
            .macros
            .iter()
            .filter(|item| item.id == macro_id)
            .count(),
        1
    );
}

#[test]
fn saved_naga_mouse_and_key_assignments_can_save_media_on_either_layer() {
    use egui::accesskit::{Action, ActionRequest, TreeId};
    use razinux_core::{
        settings::MediaKey,
        workspace::{MouseBindingInput, MouseButtonAction, MouseButtonLayer, MouseSideplate},
    };

    let ctx = context();
    let mut app = app();
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/naga-button-actions.synapse4"
    ));
    load_synapse_file(&ctx, &mut app, source);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let side = |position| MouseBindingInput::Side {
        plate: MouseSideplate::SixButtons,
        position,
    };
    let profile = app.workspace.profiles.last_mut().unwrap();
    let profile_id = profile.id;
    let &device = profile.mouse_buttons.keys().next().unwrap();
    profile
        .mouse_keys
        .get_mut(&device)
        .unwrap()
        .retain(|key| key.input == side(3));
    let before = app.workspace.clone();
    let live = app.backend.read(MOUSE_ID).unwrap();
    app.navigate(Route::SavedMouseButtons(profile_id, device));
    let assign = |app: &mut DesktopApp, layer, row, label| {
        click_profile_choice(&ctx, app, layer, false);
        click_profile_choice(&ctx, app, row, true);
        let out = ctx.run_ui(input(vec![]), |ui| app.show(ui));
        let nodes = out.platform_output.accesskit_update.unwrap().nodes;
        let (target_node, _) = nodes
            .iter()
            .find(|(_, node)| {
                node.label() == Some(label)
                    && node.supports_action(Action::Click)
                    && node.role() != egui::Role::ComboBox
            })
            .unwrap_or_else(|| panic!("missing saved assignment {label}"));
        frame(
            &ctx,
            app,
            vec![Event::AccessKitActionRequest(ActionRequest {
                action: Action::Click,
                data: None,
                target_tree: TreeId::ROOT,
                target_node: *target_node,
            })],
        );
        profile_choice_position(&ctx, app, label, true);
    };
    let stage = |app: &mut DesktopApp| {
        assign(
            app,
            "Base layer",
            "Assignment for Side 2 · 6-button plate",
            "Media: Play / pause",
        );
        assign(
            app,
            "Second layer",
            "Assignment for Side 3 · 6-button plate",
            "Media: Volume up",
        );
        assert_eq!(app.workspace, before);
    };
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Discard")));
    assert_eq!(app.workspace, before);
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));

    let after = app.workspace.export_profile(profile_id).unwrap().profile;
    let bindings = &after.mouse_buttons[&device];
    for (input, layer, key, use_turbo) in [
        (side(2), MouseButtonLayer::Base, MediaKey::PlayPause, None),
        (
            side(3),
            MouseButtonLayer::Second,
            MediaKey::VolumeUp,
            Some(true),
        ),
    ] {
        let binding = bindings
            .iter()
            .find(|binding| binding.input == input && binding.layer == layer)
            .unwrap();
        assert!(binding.turbo.is_none());
        assert_eq!(binding.action, MouseButtonAction::Media { key, use_turbo });
        assert!(
            !after.mouse_keys[&device]
                .iter()
                .any(|old| old.input == input && old.layer == layer)
        );
    }
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), live);
}

#[test]
fn saved_naga_sensitivity_stages_a_profile_action_without_touching_the_device() {
    use egui::accesskit::{Action, ActionRequest, TreeId};
    use razinux_core::workspace::{
        MouseBindingInput, MouseButtonAction, MouseButtonLayer, MouseSensitivityAction,
        MouseSensitivityBinding, MouseSideplate,
    };

    let ctx = context();
    let mut app = app();
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/naga-button-actions.synapse4"
    ));
    load_synapse_file(&ctx, &mut app, source);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let profile = app.workspace.profiles.last_mut().unwrap();
    let profile_id = profile.id;
    let &device = profile.mouse_buttons.keys().next().unwrap();
    profile.mouse_keys.get_mut(&device).unwrap().retain(|key| {
        key.input
            == MouseBindingInput::Side {
                plate: MouseSideplate::SixButtons,
                position: 3,
            }
    });
    let workspace_before = app.workspace.clone();
    let live_before = app.backend.read(MOUSE_ID).unwrap();
    app.navigate(Route::SavedMouseButtons(profile_id, device));
    let stage = |app: &mut DesktopApp| {
        click_profile_choice(&ctx, app, "Base layer", false);
        click_profile_choice(&ctx, app, "Assignment for Side 2 · 6-button plate", true);
        let output = ctx.run_ui(input(vec![]), |ui| app.show(ui));
        let nodes = output.platform_output.accesskit_update.unwrap().nodes;
        let (target_node, _) = nodes
            .iter()
            .find(|(_, node)| {
                node.label() == Some("Sensitivity…")
                    && node.supports_action(Action::Click)
                    && node.role() != egui::Role::ComboBox
            })
            .unwrap_or_else(|| {
                let labels: Vec<_> = nodes.iter().filter_map(|(_, node)| node.label()).collect();
                panic!("Missing sensitivity assignment. Labels: {labels:?}");
            });
        frame(
            &ctx,
            app,
            vec![Event::AccessKitActionRequest(ActionRequest {
                action: Action::Click,
                data: None,
                target_tree: TreeId::ROOT,
                target_node: *target_node,
            })],
        );
        click_profile_choice(&ctx, app, "Sensitivity action", true);
        click_profile_choice(&ctx, app, "Cycle sensitivity stage", false);
        click_profile_choice(&ctx, app, "Done", false);
        assert_eq!(app.workspace, workspace_before);
    };
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Discard")));
    assert_eq!(app.workspace, workspace_before);
    stage(&mut app);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));

    let exported = app.workspace.export_profile(profile_id).unwrap().profile;
    let original = workspace_before.export_profile(profile_id).unwrap().profile;
    let mut expected = original.mouse_buttons[&device].clone();
    let target = expected
        .iter_mut()
        .find(|binding| {
            binding.layer == MouseButtonLayer::Base
                && binding.input
                    == MouseBindingInput::Side {
                        plate: MouseSideplate::SixButtons,
                        position: 2,
                    }
        })
        .unwrap();
    target.action = MouseButtonAction::Sensitivity(MouseSensitivityBinding::naga_default(
        MouseSensitivityAction::CycleUp,
    ));
    target.turbo = None;
    assert_eq!(exported.mouse_buttons[&device], expected);
    assert_eq!(exported.mouse_keys, original.mouse_keys);
    assert_eq!(exported.mouse_macros, original.mouse_macros);
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), live_before);
}

#[test]
fn saved_naga_text_draft_is_validated_and_commits_only_to_the_profile() {
    use egui::accesskit::{Action, ActionRequest, TreeId};
    use razinux_core::workspace::{
        MouseBindingInput, MouseButtonAction, MouseButtonLayer, MouseSideplate,
    };

    let ctx = context();
    let mut app = app();
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/naga-button-actions.synapse4"
    ));
    load_synapse_file(&ctx, &mut app, source);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let profile = app.workspace.profiles.last_mut().unwrap();
    let id = profile.id;
    let &device = profile.mouse_buttons.keys().next().unwrap();
    profile.mouse_keys.get_mut(&device).unwrap().retain(|key| {
        key.input
            == MouseBindingInput::Side {
                plate: MouseSideplate::SixButtons,
                position: 3,
            }
    });
    let before = app.workspace.clone();
    let live_before = app.backend.read(MOUSE_ID).unwrap();
    app.navigate(Route::SavedMouseButtons(id, device));
    click_profile_choice(&ctx, &mut app, "Base layer", false);

    let open = |app: &mut DesktopApp| {
        click_profile_choice(&ctx, app, "Assignment for Side 2 · 6-button plate", true);
        let output = ctx.run_ui(input(vec![]), |ui| app.show(ui));
        let nodes = output.platform_output.accesskit_update.unwrap().nodes;
        let (target_node, _) = nodes
            .iter()
            .find(|(_, node)| {
                node.label() == Some("Text function…")
                    && node.supports_action(Action::Click)
                    && node.role() != egui::Role::ComboBox
            })
            .unwrap_or_else(|| {
                let labels: Vec<_> = nodes.iter().filter_map(|(_, node)| node.label()).collect();
                panic!("Missing text assignment. Labels: {labels:?}");
            });
        frame(
            &ctx,
            app,
            vec![Event::AccessKitActionRequest(ActionRequest {
                action: Action::Click,
                data: None,
                target_tree: TreeId::ROOT,
                target_node: *target_node,
            })],
        );
        click_profile_choice(&ctx, app, "Assignment text", false);
    };
    open(&mut app);
    frame(&ctx, &mut app, vec![Event::Paste("🧪".repeat(126))]);
    let output = ctx.run_ui(input(vec![]), |ui| app.show(ui));
    let nodes = output.platform_output.accesskit_update.unwrap().nodes;
    assert!(
        nodes
            .iter()
            .any(|(_, node)| node.label() == Some("Done") && node.is_disabled())
    );
    click_profile_choice(&ctx, &mut app, "Cancel", false);
    assert_eq!(app.workspace, before);

    open(&mut app);
    let text = "  日本語 e\u{301}\nLine two\tend  ";
    frame(&ctx, &mut app, vec![Event::Paste(text.into())]);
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
    click_profile_choice(&ctx, &mut app, "Done", false);
    assert_eq!(app.workspace, before);
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));

    let saved = app.workspace.export_profile(id).unwrap().profile;
    let original = before.export_profile(id).unwrap().profile;
    let mut expected = original.mouse_buttons[&device].clone();
    let target = expected
        .iter_mut()
        .find(|row| {
            row.layer == MouseButtonLayer::Base
                && row.input
                    == MouseBindingInput::Side {
                        plate: MouseSideplate::SixButtons,
                        position: 2,
                    }
        })
        .unwrap();
    target.action = MouseButtonAction::Text(text.into());
    target.turbo = None;
    assert_eq!(saved.mouse_buttons[&device], expected);
    assert_eq!(saved.mouse_keys, original.mouse_keys);
    assert_eq!(saved.mouse_macros, original.mouse_macros);
    assert_eq!(app.backend.read(MOUSE_ID).unwrap(), live_before);
}

#[test]
fn unresolvable_macro_links_warn_and_leave_the_performance_preview_available() {
    let ctx = context();
    let mut app = app();
    app.workspace.profiles[0]
        .device_names
        .insert(MOUSE_ID, "Razer Naga Pro".into());
    let original = app.workspace.clone();
    let path = std::env::temp_dir().join(format!(
        "razinux-missing-linked-macro-{}.synapse4",
        razinux_core::ProfileId::new_v4()
    ));
    let file = std::fs::read_to_string(NAGA_LINKED_EXPORT).unwrap();
    let (profiles, _) = file.split_once("\n  \"macros\": [").unwrap();
    std::fs::write(&path, format!("{profiles}\n  \"macros\": []\n}}\n")).unwrap();
    load_synapse_file(&ctx, &mut app, &path);
    std::fs::remove_file(path).unwrap();
    let preview = warm(&ctx, &mut app);
    assert!(preview.iter().any(|text| text == "Macro assignments"));
    assert!(preview.iter().any(|text| text == "Skipped"));
    assert_eq!(app.workspace, original);

    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let imported = app.workspace.profiles.last().unwrap();
    assert_eq!(imported.name, "Linked sideplates");
    assert!(imported.mouse_macros.is_empty());
    assert_eq!(app.workspace.macros, original.macros);
}

#[test]
fn macro_only_export_previews_before_confirmation_and_refuses_duplicate_names() {
    let ctx = context();
    let mut app = app();
    app.workspace = Default::default();
    let original = app.workspace.clone();
    let path = Path::new(MACRO_EXPORT);
    load_synapse_file(&ctx, &mut app, path);
    let labels = warm(&ctx, &mut app);
    for label in ["Import macro", "Recorded pointer", "37", "Not assigned"] {
        assert!(labels.iter().any(|value| value == label), "{labels:?}");
    }
    activate(&ctx, &mut app, Id::unique("profile-cancel"));
    assert_eq!(app.workspace, original);

    load_synapse_file(&ctx, &mut app, path);
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    assert!(app.profile_pages.dialog.is_none());
    assert!(app.workspace.profiles.is_empty());
    let [saved] = &app.workspace.macros[..] else {
        panic!("expected one saved macro")
    };
    assert_eq!(saved.name, "Recorded pointer");
    assert_eq!(saved.steps.len(), 37);
    assert_eq!(saved.steps.last().unwrap().at_us, 3_112_000);

    let saved = app.workspace.clone();
    load_synapse_file(&ctx, &mut app, path);
    assert!(
        warm(&ctx, &mut app)
            .iter()
            .any(|value| value == "A macro named Recorded pointer already exists")
    );
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    assert_eq!(app.workspace, saved);
}

#[test]
fn mixed_export_selects_a_macro_independently_of_profile_template_and_rejected_records() {
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../razinux/tests/fixtures/naga-mixed-import.synapse4"
    ));
    let ctx = context();
    let mut app = app();
    let original = app.workspace.clone();
    load_synapse_file(&ctx, &mut app, path);
    assert!(app.profile_pages.error.is_none());

    click_profile_choice(&ctx, &mut app, "Profile · 1. Coupled wired", true);
    click_profile_choice(&ctx, &mut app, "Macro · 1. Recorded pointer", false);
    assert!(app.profile_pages.error.is_none());
    click_profile_choice(&ctx, &mut app, "Macro · 1. Recorded pointer", true);
    let menu = profile_choice_position(&ctx, &mut app, "Profile · 2. Independent axes", false);
    frame(&ctx, &mut app, vec![Event::PointerMoved(menu)]);
    frame(
        &ctx,
        &mut app,
        vec![Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -160.0),
            source: egui::MouseWheelSource::Wheel,
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
        }],
    );
    click_profile_choice(&ctx, &mut app, "Macro · 2. Bad record", false);
    assert!(
        app.profile_pages
            .error
            .as_ref()
            .is_some_and(|error| error.contains("failed file validation")),
        "Current error: {:?}",
        app.profile_pages.error
    );
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    assert_eq!(app.workspace, original);

    click_profile_choice(&ctx, &mut app, "Macro · 2. Bad record", true);
    click_profile_choice(&ctx, &mut app, "Macro · 1. Recorded pointer", false);
    assert!(app.profile_pages.error.is_none());
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    assert_eq!(app.workspace.profiles, original.profiles);
    assert_eq!(app.workspace.active_profile, original.active_profile);
    assert_eq!(app.workspace.macros.len(), original.macros.len() + 1);
    assert_eq!(
        app.workspace.macros.last().unwrap().name,
        "Recorded pointer"
    );
}

#[test]
fn new_profile_can_open_every_measured_audio_default_without_importing() {
    use razinux_core::workspace::{ProfileBundle, SavedHeadsetModel};
    use razinux_gui::ui::screens::profiles::ProfileSource;
    let ctx = context();
    let mut app = DesktopApp::demo();
    for model in SavedHeadsetModel::measured_stock_models() {
        app.navigate(Route::Page(RailPage::Profiles));
        activate(&ctx, &mut app, Id::unique("profiles").with("new"));
        let Some(Dialog::New {
            name,
            description,
            source,
        }) = &mut app.profile_pages.dialog
        else {
            panic!("expected a new profile dialog");
        };
        *name = format!("{} preset", model.name());
        *description = "Measured stock audio settings".into();
        *source = ProfileSource::AudioDefaults(model);
        let labels = warm(&ctx, &mut app);
        assert!(
            labels
                .iter()
                .any(|label| label == &format!("{} defaults", model.name()))
        );
        activate(&ctx, &mut app, Id::unique("profile-confirm"));
        let saved = app.workspace.profiles.last().unwrap();
        let (&device, headset) = saved.imported_headsets.first_key_value().unwrap();
        let expected =
            ProfileBundle::headset_default_profile(String::from("Expected"), model).unwrap();
        assert_eq!(
            headset,
            expected.profile.imported_headsets.values().next().unwrap()
        );
        assert!(saved.devices.is_empty());
        assert_eq!(saved.description, "Measured stock audio settings");
        assert_eq!(app.route, Route::SavedHeadsetAudio(saved.id, device));
        assert!(app.profile_pages.dialog.is_none());
    }
}

#[test]
fn new_profile_opens_measured_keyboard_defaults() {
    use razinux_core::workspace::ProfileBundle;
    use razinux_gui::ui::screens::profiles::ProfileSource;
    let ctx = context();
    let mut app = DesktopApp::demo();
    assert_eq!(ProfileBundle::measured_keyboard_stock_models().count(), 66);
    for (product, model) in ProfileBundle::measured_keyboard_stock_models() {
        app.navigate(Route::Page(RailPage::Profiles));
        activate(&ctx, &mut app, Id::unique("profiles").with("new"));
        let Some(Dialog::New {
            name,
            description,
            source,
        }) = &mut app.profile_pages.dialog
        else {
            panic!("expected a new profile dialog");
        };
        *name = format!("{model} {product} preset");
        *description = "Measured stock keyboard settings".into();
        *source = ProfileSource::KeyboardDefaults(product);
        assert!(
            warm(&ctx, &mut app)
                .iter()
                .any(|label| label == &format!("{model} defaults"))
        );
        activate(&ctx, &mut app, Id::unique("profile-confirm"));
        let saved = app.workspace.profiles.last().unwrap();
        let (&device, keyboard) = saved.imported_keyboards.first_key_value().unwrap();
        let expected = ProfileBundle::keyboard_default_profile("Expected".into(), product).unwrap();
        assert_eq!(
            Some(keyboard),
            expected.profile.imported_keyboards.values().next()
        );
        assert!(saved.devices.is_empty());
        assert_eq!(saved.description, "Measured stock keyboard settings");
        assert_eq!(app.route, Route::SavedKeyboardKeys(saved.id, device));
        assert!(app.profile_pages.dialog.is_none());
    }
}

#[test]
fn new_profile_opens_measured_mouse_stock_defaults() {
    use razinux_core::workspace::ProfileBundle;
    use razinux_gui::ui::screens::profiles::ProfileSource;
    let ctx = context();
    let mut app = DesktopApp::demo();
    assert_eq!(ProfileBundle::measured_mouse_stock_models().count(), 66);
    for (product, _) in ProfileBundle::measured_mouse_stock_models() {
        let label = ProfileBundle::measured_mouse_stock_label(product).unwrap();
        app.navigate(Route::Page(RailPage::Profiles));
        activate(&ctx, &mut app, Id::unique("profiles").with("new"));
        let Some(Dialog::New {
            name,
            description,
            source,
        }) = &mut app.profile_pages.dialog
        else {
            panic!("expected a new profile dialog");
        };
        *name = format!("{label} preset");
        *description = "Measured stock mouse settings".into();
        *source = ProfileSource::MouseDefaults(product);
        assert!(
            warm(&ctx, &mut app)
                .iter()
                .any(|text| text == &format!("{label} defaults"))
        );
        activate(&ctx, &mut app, Id::unique("profile-confirm"));
        let saved = app.workspace.profiles.last().unwrap();
        let (&device, mouse) = saved.imported_mice.first_key_value().unwrap();
        let expected = ProfileBundle::mouse_default_profile("Expected".into(), product).unwrap();
        assert_eq!(Some(mouse), expected.profile.imported_mice.values().next());
        assert!(saved.devices.is_empty() && mouse.target.is_none());
        assert_eq!(saved.description, "Measured stock mouse settings");
        assert_eq!(app.route, Route::SavedMouseButtons(saved.id, device));
        assert!(app.profile_pages.dialog.is_none());
    }
}

#[test]
fn new_profile_opens_every_measured_mouse_mat_default() {
    use razinux_core::workspace::{ProfileBundle, SavedMatModel};
    use razinux_gui::ui::screens::profiles::ProfileSource;
    let ctx = context();
    let mut app = DesktopApp::demo();
    for model in SavedMatModel::ALL {
        app.navigate(Route::Page(RailPage::Profiles));
        activate(&ctx, &mut app, Id::unique("profiles").with("new"));
        let Some(Dialog::New {
            name,
            description,
            source,
        }) = &mut app.profile_pages.dialog
        else {
            panic!("expected a new profile dialog");
        };
        *name = format!("{} preset", model.name());
        *description = "Measured stock lighting settings".into();
        *source = ProfileSource::MatDefaults(model);
        assert!(
            warm(&ctx, &mut app)
                .iter()
                .any(|label| label == &format!("{} defaults", model.name()))
        );
        activate(&ctx, &mut app, Id::unique("profile-confirm"));
        let saved = app.workspace.profiles.last().unwrap();
        let (&device, mat) = saved.imported_mats.first_key_value().unwrap();
        let expected = ProfileBundle::mat_default_profile("Expected".into(), model);
        assert_eq!(mat, expected.profile.imported_mats.values().next().unwrap());
        assert!(saved.devices.is_empty());
        assert_eq!(app.route, Route::SavedMatLighting(saved.id, device));
        assert!(app.profile_pages.dialog.is_none());
    }
}

#[test]
fn saved_strider_wave_and_brightness_keep_the_unconfigured_draft_until_save() {
    use razinux_core::workspace::{
        ImportConflict, ProfileBundle, SavedLightingEffect, SavedLightingEffectKind,
        SavedMatEffect, SavedMatModel, SavedWaveDirection,
    };
    let ctx = context();
    let mut app = app();
    let bundle = ProfileBundle::mat_default_profile("Strider".into(), SavedMatModel::StriderChroma);
    let device = *bundle.profile.imported_mats.keys().next().unwrap();
    let profile = app
        .workspace
        .import_profile(bundle, ImportConflict::KeepBoth)
        .unwrap();
    let before = app.workspace.clone();
    app.navigate(Route::SavedMatLighting(profile, device));
    let labels = warm(&ctx, &mut app);
    assert!(labels.iter().any(|label| label == "Brightness"));
    assert!(
        labels
            .iter()
            .any(|label| label.contains("Direction unspecified"))
    );
    let page = Id::unique(("saved-mat-lighting", profile, device));
    assert!(
        labels
            .iter()
            .any(|label| label == "Turn off lighting when display sleeps")
    );
    activate(&ctx, &mut app, page.with(SavedLightingEffectKind::Wave));
    activate(&ctx, &mut app, page.with("brightness-enabled"));
    activate(&ctx, &mut app, page.with("mat-display-off"));
    assert_eq!(app.workspace, before);
    activate(&ctx, &mut app, Id::unique(("dock", "Apply to device")));
    assert_eq!(app.workspace, before);
    assert!(app.profile_application.is_none());
    activate(&ctx, &mut app, Id::unique(("dock", "Discard")));
    assert_eq!(app.workspace, before);
    assert!(
        warm(&ctx, &mut app)
            .iter()
            .any(|label| label.contains("Direction unspecified"))
    );
    activate(&ctx, &mut app, page.with(SavedLightingEffectKind::Wave));
    activate(&ctx, &mut app, page.with("mat-display-off"));
    activate(&ctx, &mut app, page.with("brightness-enabled"));
    activate(&ctx, &mut app, Id::unique(("dock", "Save to profile")));
    let mut wanted = before;
    let mat = wanted
        .profiles
        .iter_mut()
        .find(|saved| saved.id == profile)
        .unwrap()
        .imported_mats
        .get_mut(&device)
        .unwrap();
    mat.brightness.enabled = false;
    mat.switch_off.display_off = true;
    mat.quick_effect = SavedMatEffect::Configured(SavedLightingEffect::Wave {
        direction: SavedWaveDirection::Anticlockwise,
    });
    assert_eq!(app.workspace, wanted);
    assert!(app.profile_application.is_none());
}

#[test]
fn synapse_mouse_mat_import_previews_the_profile_and_opens_saved_settings() {
    use razinux_core::workspace::{SavedMatEffect, SavedMatModel};
    let ctx = context();
    let mut app = app();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../razinux/tests/fixtures/mousemat/stock-3077.synapse4");
    let original = app.workspace.clone();
    load_synapse_file(&ctx, &mut app, &source);
    assert!(app.profile_pages.error.is_none());
    assert!(
        matches!(&app.profile_pages.dialog, Some(Dialog::Import { bundle: Some(bundle), .. }) if bundle.profile.imported_mats.len() == 1)
    );
    assert_eq!(app.workspace, original);
    assert!(
        warm(&ctx, &mut app)
            .iter()
            .any(|label| label == "Razer Strider Chroma")
    );
    activate(&ctx, &mut app, Id::unique("profile-confirm"));
    let profile = app.workspace.profiles.last().unwrap();
    let (&device, mat) = profile.imported_mats.first_key_value().unwrap();
    assert_eq!(mat.model, SavedMatModel::StriderChroma);
    assert_eq!(mat.brightness.percent, 66);
    assert_eq!(mat.quick_effect, SavedMatEffect::UnconfiguredWave);
    assert!(profile.devices.is_empty());
    app.navigate(Route::SavedMatLighting(profile.id, device));
    assert!(
        warm(&ctx, &mut app)
            .iter()
            .any(|label| label.contains("Direction unspecified"))
    );
}
