use razinux_core::{
    device::{DeviceId, NagaIdentityKey},
    mock::{MOUSE_ID, MockBackend},
    settings::DeviceSettings,
    synapse4::{Record, Rejection, Synapse4File},
    workspace::{
        ImportConflict, LinuxInputEvent, LinuxRelativeAxis, MacroKey, MouseBindingInput,
        MouseButtonLayer, MouseMacroPlayback, MouseSideplate, ProfileBundle, RunMode, StepAction,
        Workspace, WorkspaceEdit, WorkspaceError,
    },
};
use razinux_service::workspace_repository::{
    decode_profile, decode_workspace, encode_profile, encode_workspace,
};
use serde_json::Value;
use std::{fs, path::Path, process::Command};

const FIXTURE: &str = "fixtures/naga-profile-reference.synapse4";
const PERFORMANCE_FIXTURE: &str = "fixtures/naga-performance-export.synapse4";
const LINKED_MACRO_FIXTURE: &str = "fixtures/naga-linked-macro.synapse4";
const VIPER_V3_PRO_PERFORMANCE: &[u8] =
    include_bytes!("fixtures/viper-v3-pro-performance.synapse4");
const VIPER_V3_PRO_DYNAMIC_SENSITIVITY: &[u8] =
    include_bytes!("fixtures/viper-v3-pro-dynamic-sensitivity.synapse4");

const DEATHADDER_V3_HYPERSPEED_PERFORMANCE: &[u8] =
    include_bytes!("fixtures/deathadder-v3-hyperspeed-performance.synapse4");

#[test]
fn deathadder_v3_hyperspeed_imports_and_reopens_reference_performance() {
    use razinux_core::workspace::SensitivityCurveMode::{Classic, Custom, Jump, Natural};

    let file = Synapse4File::from_bytes(DEATHADDER_V3_HYPERSPEED_PERFORMANCE).unwrap();
    assert_eq!(file.profiles.len(), 7);
    let mut workspace = Workspace::default();
    let mut imported = Vec::new();
    for (index, (curve, stage_bank)) in [
        (None, true),
        (Some((Classic, true, 0)), true),
        (Some((Natural, true, 0)), true),
        (Some((Jump, true, 0)), false),
        (Some((Custom, true, 250)), true),
        (Some((Custom, false, 250)), true),
        (Some((Custom, true, 0)), true),
    ]
    .into_iter()
    .enumerate()
    {
        let import = file.draft_deathadder_v3_hyperspeed_profile(index).unwrap();
        let draft = import.bundle;
        let (&device, mouse) = draft.profile.imported_mice.first_key_value().unwrap();
        assert_eq!(mouse.model, "Razer DeathAdder V3 HyperSpeed");
        assert!(mouse.target.is_none() && draft.profile.devices.is_empty());
        assert_eq!(import.skipped_assignments, 0);
        let (limits, expected) = mouse.editable_performance().unwrap();
        assert_eq!(
            (limits.dpi.min, limits.dpi.max, limits.dpi.step),
            (100, 26_000, 50)
        );
        let performance = mouse.performance.as_ref().unwrap();
        assert_eq!(performance.dpi_stages_enabled, stage_bank);
        assert_eq!(
            performance.dynamic_sensitivity.as_ref().map(|settings| (
                settings.mode,
                settings.enabled,
                settings.samples.len()
            )),
            curve
        );
        if let Some(curve) = &performance.dynamic_sensitivity {
            let Record::Decoded { payload, .. } = &file.profiles[index] else {
                panic!("Expected vendor-generated profile record");
            };
            let reference = &payload["dynamicSensitivity"];
            assert_eq!(
                serde_json::to_value(&curve.points).unwrap(),
                reference["points"]
            );
            assert_eq!(
                serde_json::to_value(&curve.samples).unwrap(),
                reference["customSensorAccelerations"]
            );
        }
        let rotation = performance.rotation.unwrap();
        if index == 1 {
            assert_eq!(
                mouse.sensitivity.as_ref().unwrap().stages[4],
                [26_000, 25_950]
            );
            assert_eq!(mouse.sensitivity.as_ref().unwrap().active, 4);
            assert!(mouse.sensitivity.as_ref().unwrap().separate_xy);
            assert_eq!(
                performance.independent_dpi_stages.as_deref(),
                Some([false, false, false, false, true].as_slice())
            );
            assert_eq!(
                (
                    mouse.polling_hz.unwrap(),
                    performance.wireless_polling_hz.unwrap()
                ),
                (500, 8000)
            );
            assert_eq!(
                performance.visible_dpi_stages,
                [true, false, true, true, true]
            );
            let game = performance.in_game_polling.unwrap();
            assert_eq!(
                (game.enabled, game.wired_hz, game.wireless_hz),
                (true, 125, 4000)
            );
            assert_eq!((rotation.enabled, rotation.angle_degrees), (true, -44));
        }
        if index == 5 {
            assert_eq!((rotation.enabled, rotation.angle_degrees), (false, -44));
        }

        let profile = workspace
            .import_profile(draft.clone(), ImportConflict::Reject)
            .unwrap();
        let mut edited = expected.clone();
        edited.polling_hz = 125;
        if index == 1 {
            let mut hidden_edit = edited.clone();
            hidden_edit
                .dual_rate
                .as_mut()
                .unwrap()
                .independent_dpi_stages
                .as_mut()
                .unwrap()[1] = true;
            assert!(!expected.permits_edit(&hidden_edit, limits));
            edited
                .dual_rate
                .as_mut()
                .unwrap()
                .independent_dpi_stages
                .as_mut()
                .unwrap()[4] = false;
            edited.sensitivity.separate_xy = false;
            edited.sensitivity.stages[4][1] = 26_000;
        }
        workspace
            .edit(WorkspaceEdit::EditSavedMousePerformance {
                profile,
                device,
                expected,
                edited,
            })
            .unwrap();
        let mut draft = draft;
        let edited = draft.profile.imported_mice.get_mut(&device).unwrap();
        edited.polling_hz = Some(125);
        if index == 1 {
            edited.performance.as_mut().unwrap().independent_dpi_stages = Some(vec![false; 5]);
            edited.sensitivity.as_mut().unwrap().separate_xy = false;
            edited.sensitivity.as_mut().unwrap().stages[4][1] = 26_000;
        }
        imported.push((profile, draft));
    }

    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    for (profile, expected) in imported {
        assert_eq!(reopened.export_profile(profile).unwrap(), expected);
    }
}

#[test]
fn deathadder_v3_hyperspeed_validates_scope_and_reports_omitted_buttons() {
    let parse = || Synapse4File::from_bytes(DEATHADDER_V3_HYPERSPEED_PERFORMANCE).unwrap();
    for (field, value) in [
        ("pollingRate", serde_json::json!(2000)),
        (
            "inGamePollingRate",
            serde_json::json!({"state": 1, "wired": 1000, "wireless": 10_000}),
        ),
        (
            "rotation",
            serde_json::json!({"isEnabled": true, "value": 45}),
        ),
    ] {
        let mut file = parse();
        let Record::Decoded { payload, .. } = &mut file.profiles[1] else {
            panic!("Expected vendor-generated profile record");
        };
        payload[field] = value;
        assert!(
            file.draft_deathadder_v3_hyperspeed_profile(1).is_err(),
            "{field}"
        );
    }
    let mut file = parse();
    let Record::Decoded { payload, .. } = &mut file.profiles[1] else {
        panic!("Expected vendor-generated profile record");
    };
    payload["mappings"] = serde_json::json!([{}, {}]);
    let import = file.draft_deathadder_v3_hyperspeed_profile(1).unwrap();
    assert_eq!(import.skipped_assignments, 2);
    assert!(import.bundle.profile.mouse_buttons.is_empty());
    assert!(import.bundle.profile.mouse_keys.is_empty());
    assert!(import.bundle.profile.mouse_macros.is_empty());

    for dpi in [26_001, 26_050] {
        let mut file = parse();
        let Record::Decoded { payload, .. } = &mut file.profiles[1] else {
            panic!("Expected vendor-generated profile record");
        };
        payload["dpiStages"]["stages"][4]["x"] = serde_json::json!(dpi);
        assert!(file.draft_deathadder_v3_hyperspeed_profile(1).is_err());
    }
    for product in [182, 197] {
        file.product_id = product;
        assert!(file.draft_deathadder_v3_hyperspeed_profile(1).is_err());
    }
}

#[test]
fn deathadder_v3_hyperspeed_cli_prepares_numbered_profile() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/deathadder-v3-hyperspeed-performance.synapse4");
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-deathadder-v3-hyperspeed")
        .arg(fixture)
        .arg("2")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let decoded = decode_profile(&output.stdout).unwrap();
    let file = Synapse4File::from_bytes(DEATHADDER_V3_HYPERSPEED_PERFORMANCE).unwrap();
    let reference = file
        .draft_deathadder_v3_hyperspeed_profile(1)
        .unwrap()
        .bundle;
    assert_eq!(decoded.profile.name, reference.profile.name);
    assert_eq!(decoded.profile.imported_mice.len(), 1);
    assert_eq!(
        decoded.profile.imported_mice.values().next(),
        reference.profile.imported_mice.values().next()
    );
    assert!(decoded.profile.devices.is_empty());
}

#[test]
fn deathadder_v3_hyperspeed_imports_and_edits_saved_button_layers() {
    use MouseBindingInput::{
        SecondaryClick, SensitivityCycle, SideBack, SideFront, WheelDown, WheelUp,
    };
    use MouseButtonLayer::{Base, Second};
    use razinux_core::{
        settings::MediaKey,
        workspace::{
            MouseBindingEdit, MouseButtonAction as Action, MouseKeyModifier, MouseSensitivityAction,
        },
    };

    let file = Synapse4File::from_bytes(include_bytes!(
        "fixtures/deathadder-v3-hyperspeed-buttons.synapse4"
    ))
    .unwrap();
    let drafts: Vec<_> = (0..5)
        .map(|index| {
            let import = file.draft_deathadder_v3_hyperspeed_profile(index).unwrap();
            assert_eq!(
                (import.skipped_assignments, import.skipped_macro_assignments),
                (0, 0)
            );
            assert!(import.bundle.profile.devices.is_empty());
            import.bundle
        })
        .collect();
    let device_of =
        |draft: &ProfileBundle| *draft.profile.imported_mice.first_key_value().unwrap().0;
    let stock = &drafts[0].profile.mouse_buttons[&device_of(&drafts[0])];
    assert_eq!(stock.len(), 16);
    for layer in [Base, Second] {
        assert!(stock.contains(&SideFront.standard_mouse_default_button(layer).unwrap()));
    }

    let edited = &drafts[1];
    let device = device_of(edited);
    let buttons = &edited.profile.mouse_buttons[&device];
    let secondary = buttons
        .iter()
        .find(|row| row.input == SecondaryClick && row.layer == Second)
        .unwrap();
    assert_eq!(secondary.action, Action::Forward);
    assert!(buttons.contains(&SecondaryClick.standard_mouse_default_button(Base).unwrap()));
    let keys = &edited.profile.mouse_keys[&device];
    assert_eq!(
        (keys[0].input, keys[0].layer, keys[0].hid_usage),
        (SideBack, Second, 6)
    );
    assert_eq!(keys[0].modifiers, [MouseKeyModifier::LeftControl]);
    assert_eq!(edited.profile.mouse_layer_triggers[&device], [SideFront]);

    let media = &drafts[2];
    let media_rows = &media.profile.mouse_buttons[&device_of(media)];
    assert!(media_rows.iter().any(|row| row.input == SideFront
        && row.layer == Base
        && row.action
            == Action::Media {
                key: MediaKey::VolumeUp,
                use_turbo: Some(true)
            }));
    assert!(media_rows.iter().any(|row| row.input == SensitivityCycle && row.layer == Base
        && matches!(row.action, Action::Sensitivity(settings) if settings.action == MouseSensitivityAction::CycleDown)));
    let turbo = media_rows
        .iter()
        .find(|row| row.input == SecondaryClick && row.layer == Second)
        .unwrap()
        .turbo
        .unwrap();
    assert!(turbo.enabled);
    assert_eq!(turbo.keys_per_second, std::num::NonZeroU32::new(10));

    let wheel = &drafts[3];
    let wheel_id = device_of(wheel);
    let wheel_rows = &wheel.profile.mouse_buttons[&wheel_id];
    assert!(!wheel.profile.mouse_layer_triggers.contains_key(&wheel_id));
    assert!(wheel_rows.iter().any(|row| row.input == SensitivityCycle
        && row.layer == Second
        && row.action == Action::Disabled));
    assert!(
        wheel_rows
            .iter()
            .any(|row| row.input == WheelUp && row.layer == Base && row.action == Action::Disabled)
    );
    assert!(
        wheel_rows.iter().any(|row| row.input == WheelDown
            && row.layer == Second
            && row.action == Action::Forward)
    );
    let hold_layout = wheel.profile.paired_layer_hold_layout(wheel_id).unwrap();
    assert!(!hold_layout.supports(WheelUp));
    assert!(!hold_layout.supports(SensitivityCycle));
    assert!(!hold_layout.supports_mouse_turbo(SensitivityCycle));
    assert!(!hold_layout.supports_sensitivity(WheelUp));

    let linked = &drafts[4];
    let linked_id = device_of(linked);
    let macro_binding = linked.profile.mouse_macros[&linked_id][0];
    assert_eq!((macro_binding.input, macro_binding.layer), (SideBack, Base));
    assert!(
        matches!(macro_binding.playback, MouseMacroPlayback::Repeat(count) if count.get() == 3)
    );
    assert_eq!(macro_binding.macro_id, linked.macros[0].id);
    let macro_layout = linked
        .profile
        .standard_mouse_macro_layout(linked_id)
        .unwrap();
    assert!(!macro_layout.supports(SensitivityCycle, MouseMacroPlayback::WhileHeld));
    assert!(!macro_layout.supports(WheelUp, MouseMacroPlayback::Toggle));

    let mut workspace = Workspace::default();
    let editing = workspace
        .import_profile(edited.clone(), ImportConflict::Reject)
        .unwrap();
    let macro_profile = workspace
        .import_profile(linked.clone(), ImportConflict::Reject)
        .unwrap();
    workspace
        .edit(WorkspaceEdit::EditMouseBindings {
            profile: editing,
            device,
            changes: vec![MouseBindingEdit::Button {
                original: secondary.clone(),
                action: Action::Back,
                turbo: None,
            }],
        })
        .unwrap();

    let mut expected = edited.clone();
    expected
        .profile
        .mouse_buttons
        .get_mut(&device)
        .unwrap()
        .iter_mut()
        .find(|row| *row == secondary)
        .unwrap()
        .action = Action::Back;
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.export_profile(editing).unwrap(), expected);
    assert_eq!(reopened.export_profile(macro_profile).unwrap(), *linked);
}

#[test]
fn viper_v3_pro_import_keeps_fine_dpi_and_separate_game_polling() {
    let file = Synapse4File::from_bytes(VIPER_V3_PRO_PERFORMANCE).unwrap();
    let rates = [
        (1000, 1000),
        (500, 2000),
        (125, 4000),
        (1000, 8000),
        (1000, 1000),
        (1000, 1000),
    ];
    for (index, (wired, wireless)) in rates.into_iter().enumerate() {
        let draft = file.draft_viper_v3_pro_profile(index).unwrap();
        let mouse = draft.profile.imported_mice.values().next().unwrap();
        let performance = mouse.performance.as_ref().unwrap();
        assert_eq!(mouse.model, "Razer Viper V3 Pro");
        assert!(mouse.target.is_none() && draft.profile.devices.is_empty());
        assert_eq!(
            (
                mouse.polling_hz.unwrap(),
                performance.wireless_polling_hz.unwrap()
            ),
            (wired, wireless)
        );
        assert_eq!(performance.dpi_stages_enabled, index != 4);
        assert!(mouse.editable_performance().is_some());
        assert_eq!(
            decode_profile(&encode_profile(&draft).unwrap()).unwrap(),
            draft
        );
    }

    let draft = file.draft_viper_v3_pro_profile(3).unwrap();
    let (&device, mouse) = draft.profile.imported_mice.iter().next().unwrap();
    let (limits, expected) = mouse.editable_performance().unwrap();
    assert_eq!(
        (limits.dpi.min, limits.dpi.max, limits.dpi.step),
        (100, 35_000, 1)
    );
    assert_eq!(
        mouse.sensitivity.as_ref().unwrap().stages[4],
        [35_000, 34_999]
    );
    assert_eq!(mouse.sensitivity.as_ref().unwrap().active, 4);
    let dual_rate = expected.dual_rate.as_ref().unwrap();
    assert_eq!(
        dual_rate.visible_dpi_stages,
        [true, true, false, true, true]
    );
    let game = dual_rate.in_game_polling.unwrap();
    assert_eq!(
        (game.enabled, game.wired_hz, game.wireless_hz),
        (true, 500, 4000)
    );

    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(draft, ImportConflict::KeepBoth)
        .unwrap();
    let mut edited = expected.clone();
    edited.dual_rate.as_mut().unwrap().wireless_polling_hz = Some(2000);
    let edit = |edited| WorkspaceEdit::EditSavedMousePerformance {
        profile,
        device,
        expected: expected.clone(),
        edited,
    };
    let mut lost_game_rates = edited.clone();
    lost_game_rates.dual_rate.as_mut().unwrap().in_game_polling = None;
    assert!(matches!(
        workspace.edit(edit(lost_game_rates)),
        Err(WorkspaceError::Invalid(_))
    ));
    workspace.edit(edit(edited)).unwrap();
    let restored = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    let saved = restored.export_profile(profile).unwrap();
    let mouse = &saved.profile.imported_mice[&device];
    let performance = mouse.performance.as_ref().unwrap();
    assert_eq!(performance.wireless_polling_hz.unwrap(), 2000);
    assert_eq!(performance.in_game_polling, Some(game));
    assert_eq!(
        mouse.sensitivity.as_ref().unwrap().stages[4],
        [35_000, 34_999]
    );
}

#[test]
fn saved_in_game_polling_edits_keep_transport_preferences_and_ordinary_rates() {
    use razinux_core::workspace::SavedMouseGamePolling;

    let viper = Synapse4File::from_bytes(VIPER_V3_PRO_PERFORMANCE).unwrap();
    let deathadder = Synapse4File::from_bytes(DEATHADDER_V3_HYPERSPEED_PERFORMANCE).unwrap();
    let profiles = [
        viper.draft_viper_v3_pro_profile(3).unwrap(),
        deathadder
            .draft_deathadder_v3_hyperspeed_profile(1)
            .unwrap()
            .bundle,
    ];
    let mut workspace = Workspace::default();
    let mut saved_profiles = Vec::new();
    for draft in profiles {
        let (&device, mouse) = draft.profile.imported_mice.first_key_value().unwrap();
        let (limits, expected) = mouse.editable_performance().unwrap();
        assert!(limits.in_game_polling);
        let profile = workspace
            .import_profile(draft.clone(), ImportConflict::Reject)
            .unwrap();
        let mut edited = expected.clone();
        let settings = edited.dual_rate.as_mut().unwrap();
        let new_game = SavedMouseGamePolling {
            enabled: false,
            wired_hz: 1000,
            wireless_hz: 2000,
        };
        settings.in_game_polling = Some(new_game);
        let edit = |edited| WorkspaceEdit::EditSavedMousePerformance {
            profile,
            device,
            expected: expected.clone(),
            edited,
        };
        for (wired, wireless) in [(2000, 2000), (1000, 10_000)] {
            let mut invalid = edited.clone();
            invalid.dual_rate.as_mut().unwrap().in_game_polling = Some(SavedMouseGamePolling {
                wired_hz: wired,
                wireless_hz: wireless,
                ..new_game
            });
            assert!(matches!(
                workspace.edit(edit(invalid)),
                Err(WorkspaceError::Invalid(_))
            ));
        }
        assert_eq!(workspace.export_profile(profile).unwrap(), draft);
        workspace.edit(edit(edited.clone())).unwrap();

        let mut enabled = edited.clone();
        enabled
            .dual_rate
            .as_mut()
            .unwrap()
            .in_game_polling
            .as_mut()
            .unwrap()
            .enabled = true;
        workspace
            .edit(WorkspaceEdit::EditSavedMousePerformance {
                profile,
                device,
                expected: edited,
                edited: enabled,
            })
            .unwrap();
        let mut expected = draft;
        expected
            .profile
            .imported_mice
            .get_mut(&device)
            .unwrap()
            .performance
            .as_mut()
            .unwrap()
            .in_game_polling = Some(SavedMouseGamePolling {
            enabled: true,
            ..new_game
        });
        saved_profiles.push((profile, expected));
    }
    let restored = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    for (profile, expected) in saved_profiles {
        assert_eq!(restored.export_profile(profile).unwrap(), expected);
        assert!(expected.profile.devices.is_empty());
    }
}

#[test]
fn saved_stage_bank_edits_active_dpi_while_disabled_and_preserves_other_stages() {
    let mut viper = Synapse4File::from_bytes(VIPER_V3_PRO_PERFORMANCE).unwrap();
    let deathadder = Synapse4File::from_bytes(DEATHADDER_V3_HYPERSPEED_PERFORMANCE).unwrap();
    for draft in [
        viper.draft_viper_v3_pro_profile(4).unwrap(),
        deathadder
            .draft_deathadder_v3_hyperspeed_profile(3)
            .unwrap()
            .bundle,
    ] {
        let mouse = draft.profile.imported_mice.values().next().unwrap();
        let performance = mouse.performance.as_ref().unwrap();
        assert!(!performance.dpi_stages_enabled);
        assert_ne!(mouse.displayed_dpi(), Some(performance.dpi));
        assert_eq!(
            mouse.displayed_dpi(),
            Some(
                mouse.sensitivity.as_ref().unwrap().stages
                    [mouse.sensitivity.as_ref().unwrap().active]
            )
        );
    }

    let Record::Decoded { payload, .. } = &mut viper.profiles[3] else {
        panic!("Expected decoded Viper profile");
    };
    payload["dpiStages"]["stages"][0]["independent"] = serde_json::json!(false);
    payload["dpiStages"]["stages"][0]["y"] = serde_json::json!(400);
    let drafts = [
        viper.draft_viper_v3_pro_profile(3).unwrap(),
        deathadder
            .draft_deathadder_v3_hyperspeed_profile(1)
            .unwrap()
            .bundle,
    ];
    let mut workspace = Workspace::default();
    let mut saved_profiles = Vec::new();
    for draft in drafts {
        let (&device, mouse) = draft.profile.imported_mice.first_key_value().unwrap();
        let (limits, expected) = mouse.editable_performance().unwrap();
        let active = mouse.sensitivity.as_ref().unwrap().active;
        let performance = mouse.performance.as_ref().unwrap();
        let hidden = performance
            .visible_dpi_stages
            .iter()
            .position(|visible| !visible)
            .unwrap();
        let modes = performance.independent_dpi_stages.as_ref().unwrap();
        assert!(limits.switch_dpi_stages);
        assert!(!modes[0] && modes[active]);
        let profile = workspace
            .import_profile(draft.clone(), ImportConflict::Reject)
            .unwrap();

        let mut disabled = expected.clone();
        disabled.dual_rate.as_mut().unwrap().dpi_stages_enabled = false;
        workspace
            .edit(WorkspaceEdit::EditSavedMousePerformance {
                profile,
                device,
                expected,
                edited: disabled.clone(),
            })
            .unwrap();

        let mut changed = disabled.clone();
        changed.sensitivity.stages[active] = [1650, 1850];
        let edit = |edited| WorkspaceEdit::EditSavedMousePerformance {
            profile,
            device,
            expected: disabled.clone(),
            edited,
        };
        let mut invalid = changed.clone();
        invalid.sensitivity.stages[hidden][0] = 1700;
        assert!(matches!(
            workspace.edit(edit(invalid)),
            Err(WorkspaceError::Invalid(_))
        ));
        let mut invalid = changed.clone();
        invalid.dual_rate.as_mut().unwrap().dpi = [1650, 1850];
        assert!(matches!(
            workspace.edit(edit(invalid)),
            Err(WorkspaceError::Invalid(_))
        ));
        workspace.edit(edit(changed.clone())).unwrap();

        let mut expected = draft;
        let mouse = expected.profile.imported_mice.get_mut(&device).unwrap();
        mouse.sensitivity.as_mut().unwrap().stages[active] = [1650, 1850];
        mouse.performance.as_mut().unwrap().dpi_stages_enabled = false;
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.export_profile(profile).unwrap(), expected);

        let mut enabled = changed.clone();
        enabled.dual_rate.as_mut().unwrap().dpi_stages_enabled = true;
        workspace
            .edit(WorkspaceEdit::EditSavedMousePerformance {
                profile,
                device,
                expected: changed,
                edited: enabled,
            })
            .unwrap();
        expected
            .profile
            .imported_mice
            .get_mut(&device)
            .unwrap()
            .performance
            .as_mut()
            .unwrap()
            .dpi_stages_enabled = true;
        saved_profiles.push((profile, expected));
    }
    let restored = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    for (profile, expected) in saved_profiles {
        assert_eq!(restored.export_profile(profile).unwrap(), expected);
    }
}

#[test]
fn viper_v3_pro_imports_edits_and_reopens_signed_mouse_rotation() {
    use razinux_core::workspace::SavedMouseRotation;

    let file = Synapse4File::from_bytes(include_bytes!("fixtures/viper-v3-pro-rotation.synapse4"))
        .unwrap();
    let read = |index| file.draft_viper_v3_pro_profile(index).unwrap();
    for (index, (enabled, angle_degrees)) in [(false, 0), (true, -44), (true, 44), (false, 44)]
        .into_iter()
        .enumerate()
    {
        let bundle = read(index);
        let settings = bundle.profile.imported_mice.values().next().unwrap();
        let rotation = settings.performance.as_ref().unwrap().rotation.unwrap();
        assert_eq!(
            rotation,
            SavedMouseRotation {
                enabled,
                angle_degrees
            }
        );
    }

    let bundle = read(1);
    let (&device, mouse) = bundle.profile.imported_mice.first_key_value().unwrap();
    let (limits, expected) = mouse.editable_performance().unwrap();
    assert!(limits.rotation);
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle.clone(), ImportConflict::Reject)
        .unwrap();
    let change = |angle_degrees| {
        let mut edited = expected.clone();
        edited.dual_rate.as_mut().unwrap().rotation = Some(SavedMouseRotation {
            enabled: false,
            angle_degrees,
        });
        WorkspaceEdit::EditSavedMousePerformance {
            profile,
            device,
            expected: expected.clone(),
            edited,
        }
    };
    assert!(matches!(
        workspace.edit(change(-45)),
        Err(WorkspaceError::Invalid(_))
    ));
    assert_eq!(workspace.export_profile(profile).unwrap(), bundle);
    workspace.edit(change(-12)).unwrap();

    let mut expected = bundle;
    expected
        .profile
        .imported_mice
        .get_mut(&device)
        .unwrap()
        .performance
        .as_mut()
        .unwrap()
        .rotation = Some(SavedMouseRotation {
        enabled: false,
        angle_degrees: -12,
    });
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.export_profile(profile).unwrap(), expected);
}

#[test]
fn viper_v3_pro_import_keeps_presets_custom_curve_and_pending_samples() {
    use razinux_core::workspace::SensitivityCurveMode::{Classic, Custom, Jump, Natural};

    let file = Synapse4File::from_bytes(VIPER_V3_PRO_DYNAMIC_SENSITIVITY).unwrap();
    let stock = file.draft_viper_v3_pro_profile(0).unwrap();
    let mouse = stock.profile.imported_mice.values().next().unwrap();
    assert!(
        mouse
            .performance
            .as_ref()
            .unwrap()
            .dynamic_sensitivity
            .is_none()
    );

    let mut workspace = Workspace::default();
    let mut imported = Vec::new();
    for (index, (mode, enabled, points, samples)) in [
        (Classic, true, 0, 0),
        (Natural, true, 0, 0),
        (Jump, true, 0, 0),
        (Custom, true, 5, 250),
        (Custom, false, 5, 250),
        (Custom, true, 0, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let index = index + 1;
        let draft = file.draft_viper_v3_pro_profile(index).unwrap();
        let (&device, mouse) = draft.profile.imported_mice.first_key_value().unwrap();
        assert!(mouse.target.is_none() && draft.profile.devices.is_empty());
        let curve = mouse
            .performance
            .as_ref()
            .unwrap()
            .dynamic_sensitivity
            .as_ref()
            .unwrap();
        assert_eq!(
            (
                curve.mode,
                curve.enabled,
                curve.points.len(),
                curve.samples.len()
            ),
            (mode, enabled, points, samples)
        );
        assert_eq!(
            curve.template,
            Some(if samples > 0 { Custom } else { Classic })
        );
        let Record::Decoded { payload, .. } = &file.profiles[index] else {
            panic!("Expected vendor-generated profile record");
        };
        let reference = &payload["dynamicSensitivity"];
        assert_eq!(
            serde_json::to_value(&curve.points).unwrap(),
            reference["points"]
        );
        assert_eq!(
            serde_json::to_value(&curve.samples).unwrap(),
            reference["customSensorAccelerations"]
        );

        let profile = workspace
            .import_profile(draft.clone(), ImportConflict::Reject)
            .unwrap();
        let (_, expected) = mouse.editable_performance().unwrap();
        let mut edited = expected.clone();
        edited.polling_hz = 500;
        workspace
            .edit(WorkspaceEdit::EditSavedMousePerformance {
                profile,
                device,
                expected,
                edited,
            })
            .unwrap();
        let mut expected = draft;
        expected
            .profile
            .imported_mice
            .get_mut(&device)
            .unwrap()
            .polling_hz = Some(500);
        imported.push((profile, expected));
    }
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    for (profile, expected) in imported {
        assert_eq!(reopened.export_profile(profile).unwrap(), expected);
    }
}

#[test]
fn saved_viper_v3_pro_curve_edits_match_synapse_samples_and_keep_profile_intent() {
    use razinux_core::workspace::{SavedDynamicSensitivity, SensitivityCurveMode};

    #[derive(serde::Deserialize)]
    struct ReferencePoint {
        x: f64,
        y: f64,
    }
    #[derive(serde::Deserialize)]
    struct ReferenceCurve {
        label: String,
        points: [ReferencePoint; SavedDynamicSensitivity::ANCHORS],
        values: Vec<f64>,
    }
    let fixture: Value =
        serde_json::from_slice(include_bytes!("fixtures/viper-v3-pro-curve-samples.json")).unwrap();
    let references: Vec<ReferenceCurve> =
        serde_json::from_value(fixture["scenarios"].clone()).unwrap();
    assert_eq!(references.len(), 4);
    for reference in references {
        let mut curve = SavedDynamicSensitivity::default();
        let points = reference.points.map(|point| [point.x, point.y]);
        assert!(curve.set_custom_points(points));
        assert_eq!(curve.control_points(), Some(points));
        let values = curve
            .samples
            .iter()
            .map(|number| number.as_f64().unwrap() as f32)
            .collect::<Vec<_>>();
        assert_eq!(
            values,
            reference
                .values
                .iter()
                .map(|&sample| sample as f32)
                .collect::<Vec<_>>(),
            "{}",
            reference.label
        );
    }

    let file = Synapse4File::from_bytes(VIPER_V3_PRO_DYNAMIC_SENSITIVITY).unwrap();
    let original = file.draft_viper_v3_pro_profile(6).unwrap();
    let (&device, mouse) = original.profile.imported_mice.first_key_value().unwrap();
    let (limits, expected) = mouse.editable_performance().unwrap();
    assert!(limits.dynamic_sensitivity);
    let mut edited = expected.clone();
    let curve = edited
        .dual_rate
        .as_mut()
        .unwrap()
        .dynamic_sensitivity
        .as_mut()
        .unwrap();
    curve.choose_mode(SensitivityCurveMode::Custom);
    assert_eq!(curve.template, Some(SensitivityCurveMode::Classic));
    assert_eq!(curve.samples.len(), 250);
    let mut points = curve.control_points().unwrap();
    points[2][1] = 1.65;
    assert!(curve.set_custom_points(points));
    let custom = curve.clone();
    curve.choose_mode(SensitivityCurveMode::Jump);
    curve.choose_mode(SensitivityCurveMode::Custom);
    assert_eq!(*curve, custom);
    assert!(!curve.set_custom_points([[1.0, 1.0]; SavedDynamicSensitivity::ANCHORS]));
    assert_eq!(*curve, custom);

    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(original.clone(), ImportConflict::Reject)
        .unwrap();
    workspace
        .edit(WorkspaceEdit::EditSavedMousePerformance {
            profile,
            device,
            expected,
            edited,
        })
        .unwrap();
    let mut expected = original;
    let mouse = expected.profile.imported_mice.get_mut(&device).unwrap();
    mouse.performance.as_mut().unwrap().dynamic_sensitivity = Some(custom);
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.export_profile(profile).unwrap(), expected);
}

#[test]
fn viper_v3_pro_import_rejects_malformed_dynamic_sensitivity() {
    for (path, replacement) in [
        ("/state", Value::from(2)),
        ("/mode", Value::from(4)),
        ("/templateId", Value::from(9)),
        ("/points/1/x", Value::from(0)),
        ("/customSensorAccelerations", serde_json::json!([1.0, 1.1])),
    ] {
        let mut file = Synapse4File::from_bytes(VIPER_V3_PRO_DYNAMIC_SENSITIVITY).unwrap();
        let Record::Decoded { payload, .. } = &mut file.profiles[4] else {
            panic!("Expected vendor-generated profile record");
        };
        *payload["dynamicSensitivity"].pointer_mut(path).unwrap() = replacement;
        assert!(file.draft_viper_v3_pro_profile(4).is_err(), "{path}");
    }
}

#[test]
fn viper_v3_pro_import_validates_rate_limits_and_game_state() {
    let file = Synapse4File::from_bytes(VIPER_V3_PRO_PERFORMANCE).unwrap();
    let draft = file.draft_viper_v3_pro_profile(5).unwrap();
    let mouse = draft.profile.imported_mice.values().next().unwrap();
    let game = mouse.performance.as_ref().unwrap().in_game_polling.unwrap();
    assert_eq!(
        (game.enabled, game.wired_hz, game.wireless_hz),
        (false, 125, 2000)
    );

    for (path, value) in [
        ("/pollingRate", 8000),
        ("/pollingRateWireless", 9000),
        ("/inGamePollingRate/state", 2),
        ("/inGamePollingRate/wired", 2000),
        ("/inGamePollingRate/wireless", 750),
        ("/dpiStages/stages/4/x", 35_001),
    ] {
        let mut file = Synapse4File::from_bytes(VIPER_V3_PRO_PERFORMANCE).unwrap();
        let Record::Decoded { payload, .. } = &mut file.profiles[3] else {
            panic!("Expected decoded Viper V3 Pro profile");
        };
        *payload.pointer_mut(path).unwrap() = value.into();
        assert!(file.draft_viper_v3_pro_profile(3).is_err(), "{path}");
    }
}

#[test]
fn viper_v3_pro_import_keeps_both_layers_and_edits_saved_assignments() {
    use MouseBindingInput::{PrimaryClick, SecondaryClick, SensitivityCycle, SideBack, SideFront};
    use MouseButtonLayer::{Base, Second};
    use razinux_core::workspace::{
        MouseBindingEdit, MouseButtonAction as Action, MouseKeyBinding, MouseKeyModifier,
        PairedLayerHoldEdit, PairedLayerHoldLayout,
    };

    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/viper-v3-pro-buttons.synapse4")).unwrap();
    let stock = file.draft_viper_v3_pro_profile(0).unwrap();
    let edited = file.draft_viper_v3_pro_profile(1).unwrap();
    let device = |draft: &ProfileBundle| *draft.profile.imported_mice.first_key_value().unwrap().0;
    let stock = &stock.profile.mouse_buttons[&device(&stock)];
    for layer in [Base, Second] {
        assert_eq!(stock.iter().filter(|row| row.layer == layer).count(), 8);
        assert!(
            stock.contains(
                &SensitivityCycle
                    .standard_mouse_default_button(layer)
                    .unwrap()
            )
        );
    }

    let id = device(&edited);
    assert_eq!(
        edited.profile.paired_layer_hold_layout(id),
        Some(PairedLayerHoldLayout::ViperV3Pro)
    );
    assert_eq!(edited.profile.mouse_layer_triggers[&id], [SideFront]);
    assert_eq!(
        edited.profile.mouse_keys[&id],
        [MouseKeyBinding {
            input: SideBack,
            layer: Second,
            hid_usage: 6,
            modifiers: vec![MouseKeyModifier::LeftControl],
        }]
    );
    let expected: Vec<_> = stock
        .iter()
        .filter_map(|row| match (row.input, row.layer) {
            (SideFront, _) | (SideBack, Second) => None,
            (SecondaryClick, Second) => Some(row.clone().with_action(Action::Forward)),
            (SensitivityCycle, Base) => Some(row.clone().with_action(Action::Disabled)),
            _ => Some(row.clone()),
        })
        .collect();
    assert_eq!(edited.profile.mouse_buttons[&id], expected);

    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(edited, ImportConflict::KeepBoth)
        .unwrap();
    let apply = |change| WorkspaceEdit::EditMouseBindings {
        profile,
        device: id,
        changes: vec![change],
    };
    let before = workspace.clone();
    let disable = |input: MouseBindingInput| MouseBindingEdit::Button {
        original: input.standard_mouse_default_button(Base).unwrap(),
        action: Action::Disabled,
        turbo: None,
    };
    assert!(matches!(
        workspace.edit(apply(disable(PrimaryClick))),
        Err(WorkspaceError::Invalid(_))
    ));
    assert_eq!(workspace, before);
    workspace
        .edit(apply(MouseBindingEdit::PairedLayerHold(
            PairedLayerHoldEdit::Remove {
                input: SideFront,
                base: None,
            },
        )))
        .unwrap();
    workspace.edit(apply(disable(SecondaryClick))).unwrap();
    let saved = decode_workspace(&encode_workspace(&workspace).unwrap())
        .unwrap()
        .export_profile(profile)
        .unwrap();
    assert!(!saved.profile.mouse_layer_triggers.contains_key(&id));
    assert_eq!(
        saved.profile.mouse_keys[&id],
        before.profiles[0].mouse_keys[&id]
    );
    assert_eq!(
        saved.profile.imported_mice,
        before.profiles[0].imported_mice
    );
    assert!(saved.profile.imported_mice[&id].target.is_none());
    for layer in [Base, Second] {
        assert!(
            saved.profile.mouse_buttons[&id]
                .contains(&SideFront.standard_mouse_default_button(layer).unwrap())
        );
    }
    assert!(
        saved.profile.mouse_buttons[&id].contains(
            &SecondaryClick
                .standard_mouse_default_button(Base)
                .unwrap()
                .with_action(Action::Disabled)
        )
    );
}

#[test]
fn viper_v3_pro_import_keeps_wheel_sensitivity_media_and_turbo() {
    use MouseBindingInput::{SecondaryClick, SensitivityCycle, SideFront, WheelDown, WheelUp};
    use MouseButtonLayer::{Base, Second};
    use razinux_core::{
        settings::MediaKey,
        workspace::{MouseButtonAction as Action, MouseSensitivityAction, PairedLayerHoldLayout},
    };

    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/viper-v3-pro-buttons.synapse4")).unwrap();
    let draft = file.draft_viper_v3_pro_profile(2).unwrap();
    let rows = draft.profile.mouse_buttons.values().next().unwrap();
    let row = |input, layer| {
        rows.iter()
            .find(|row| row.input == input && row.layer == layer)
            .unwrap()
    };
    assert_eq!(
        row(SideFront, Base).action,
        Action::Media {
            key: MediaKey::VolumeUp,
            use_turbo: Some(true),
        }
    );
    let Action::Sensitivity(step) = &row(SensitivityCycle, Base).action else {
        panic!("Sensitivity cycle missing");
    };
    assert_eq!(step.action, MouseSensitivityAction::CycleDown);
    assert_eq!((step.x, step.y, step.independent), (800, 800, false));
    let repeated = row(SecondaryClick, Second);
    assert_eq!(repeated.action, Action::Forward);
    let turbo = repeated.turbo.unwrap();
    assert!(turbo.enabled);
    assert_eq!(turbo.keys_per_second.unwrap().get(), 10);

    let draft = file.draft_viper_v3_pro_profile(3).unwrap();
    let actual = |input, layer| {
        &draft
            .profile
            .mouse_buttons
            .values()
            .next()
            .unwrap()
            .iter()
            .find(|row| row.input == input && row.layer == layer)
            .unwrap()
            .action
    };
    assert_eq!(actual(WheelUp, Base), &Action::Disabled);
    assert_eq!(actual(WheelDown, Second), &Action::Forward);
    assert_eq!(actual(SensitivityCycle, Second), &Action::Disabled);
    for input in [WheelUp, WheelDown, SensitivityCycle] {
        assert!(!PairedLayerHoldLayout::ViperV3Pro.supports(input));
        assert!(!PairedLayerHoldLayout::ViperV3Pro.supports_mouse_turbo(input));
    }
}

#[test]
fn viper_v3_pro_import_keeps_macro_modes_and_supports_saved_assignment() {
    use MouseBindingInput as Input;
    use MouseButtonLayer::{Base, Second};
    use MouseMacroPlayback as Playback;
    use razinux_core::workspace::MouseBindingEdit;

    let file = Synapse4File::from_bytes(include_bytes!(
        "fixtures/viper-v3-pro-macro-linked.synapse4"
    ))
    .unwrap();
    let report = file.draft_viper_v3_pro_profile_report(1).unwrap();
    assert_eq!(report.skipped_macro_assignments, 0);
    let bundle = report.bundle;
    let (&device, mouse) = bundle.profile.imported_mice.first_key_value().unwrap();
    assert!(mouse.target.is_none() && bundle.profile.devices.is_empty());
    assert_eq!(
        bundle.profile.mouse_layer_triggers[&device],
        [Input::SideFront]
    );
    let [item] = bundle.macros.as_slice() else {
        panic!("Expected one saved macro");
    };
    let rows = &bundle.profile.mouse_buttons[&device];
    let links = &bundle.profile.mouse_macros[&device];
    let expected = [
        (Input::SecondaryClick, Base, Playback::Once),
        (
            Input::SecondaryClick,
            Second,
            Playback::Repeat(std::num::NonZeroU32::new(4).unwrap()),
        ),
        (Input::SideBack, Base, Playback::WhileHeld),
        (Input::WheelClick, Second, Playback::Toggle),
        (Input::SensitivityCycle, Second, Playback::Toggle),
        (Input::WheelDown, Base, Playback::Queue),
    ];
    assert_eq!(links.len(), expected.len());
    assert_eq!(rows.len(), 8);
    for (input, layer, playback) in expected {
        assert!(links.iter().any(|row| row.input == input
            && row.layer == layer
            && row.playback == playback
            && row.macro_id == item.id));
        assert!(
            !rows
                .iter()
                .any(|row| row.input == input && row.layer == layer)
        );
    }

    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle.clone(), ImportConflict::Reject)
        .unwrap();
    let assign = |input| WorkspaceEdit::EditMouseBindings {
        profile,
        device,
        changes: vec![MouseBindingEdit::ButtonToMacro {
            original: rows
                .iter()
                .find(|row| row.input == input && row.layer == Base)
                .unwrap()
                .clone(),
            macro_id: item.id,
            playback: Playback::Queue,
        }],
    };
    assert!(matches!(
        workspace.edit(assign(Input::PrimaryClick)),
        Err(WorkspaceError::Invalid(_))
    ));
    assert_eq!(workspace.export_profile(profile).unwrap(), bundle);
    workspace.edit(assign(Input::WheelUp)).unwrap();
    let saved = decode_workspace(&encode_workspace(&workspace).unwrap())
        .unwrap()
        .export_profile(profile)
        .unwrap();
    assert_eq!(saved.profile.imported_mice, bundle.profile.imported_mice);
    assert_eq!(
        saved.profile.mouse_layer_triggers,
        bundle.profile.mouse_layer_triggers
    );
    let updated = &saved.profile.mouse_macros[&device];
    assert_eq!(updated.len(), links.len() + 1);
    assert!(links.iter().all(|row| updated.contains(row)));
    assert!(updated.iter().any(|row| row.input == Input::WheelUp
        && row.layer == Base
        && row.macro_id == item.id
        && row.playback == Playback::Queue));
}

#[test]
fn viper_v3_pro_edits_an_existing_macro_mode_with_input_limits() {
    use MouseMacroPlayback as Playback;
    use razinux_core::workspace::MouseBindingEdit;
    use std::num::NonZeroU32;

    let file = Synapse4File::from_bytes(include_bytes!(
        "fixtures/viper-v3-pro-macro-linked.synapse4"
    ))
    .unwrap();
    let bundle = file.draft_viper_v3_pro_profile(1).unwrap();
    let (&device, links) = bundle.profile.mouse_macros.first_key_value().unwrap();
    let original = *links
        .iter()
        .find(|row| row.input == MouseBindingInput::WheelDown)
        .unwrap();
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle.clone(), ImportConflict::Reject)
        .unwrap();
    let edit = |playback| WorkspaceEdit::EditMouseBindings {
        profile,
        device,
        changes: vec![MouseBindingEdit::Macro {
            original,
            macro_id: original.macro_id,
            playback,
        }],
    };
    for rejected in [
        Playback::Toggle,
        Playback::WhileHeld,
        Playback::Repeat(NonZeroU32::new(100).unwrap()),
    ] {
        assert!(matches!(
            workspace.edit(edit(rejected)),
            Err(WorkspaceError::Invalid(_))
        ));
        assert_eq!(workspace.export_profile(profile).unwrap(), bundle);
    }

    let playback = Playback::Repeat(NonZeroU32::new(99).unwrap());
    workspace.edit(edit(playback)).unwrap();
    assert!(matches!(
        workspace.edit(edit(Playback::Once)),
        Err(WorkspaceError::Conflict)
    ));
    let saved = decode_workspace(&encode_workspace(&workspace).unwrap())
        .unwrap()
        .export_profile(profile)
        .unwrap();
    let mut expected = bundle;
    expected
        .profile
        .mouse_macros
        .get_mut(&device)
        .unwrap()
        .iter_mut()
        .find(|row| **row == original)
        .unwrap()
        .playback = playback;
    assert_eq!(saved, expected);
}

#[test]
fn viper_v3_pro_replaces_saved_macros_on_their_original_slots() {
    use MouseBindingInput::{SecondaryClick, SensitivityCycle, SideBack, WheelDown};
    use MouseButtonLayer::{Base, Second};
    use razinux_core::workspace::{MouseBindingEdit, SavedMouseAssignment};

    let open = |bytes| {
        Synapse4File::from_bytes(bytes)
            .unwrap()
            .draft_viper_v3_pro_profile(1)
            .unwrap()
    };
    let bundle = open(include_bytes!(
        "fixtures/viper-v3-pro-macro-linked.synapse4"
    ));
    let reference = open(include_bytes!(
        "fixtures/viper-v3-pro-macro-replacement.synapse4"
    ));
    let (&device, original_links) = bundle.profile.mouse_macros.first_key_value().unwrap();
    let (&reference_device, retained_links) =
        reference.profile.mouse_macros.first_key_value().unwrap();
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle.clone(), ImportConflict::Reject)
        .unwrap();
    let replace = |input, layer, replacement| MouseBindingEdit::ReplaceMacro {
        original: *original_links
            .iter()
            .find(|row| row.input == input && row.layer == layer)
            .unwrap(),
        replacement,
    };
    let edit = |changes| WorkspaceEdit::EditMouseBindings {
        profile,
        device,
        changes,
    };
    let reference_buttons = &reference.profile.mouse_buttons[&reference_device];
    let button = |input| {
        SavedMouseAssignment::Button(
            reference_buttons
                .iter()
                .find(|row| row.input == input && row.layer == Base)
                .unwrap()
                .clone(),
        )
    };
    assert!(matches!(
        workspace.edit(edit(vec![
            replace(SideBack, Base, button(SideBack)),
            replace(SecondaryClick, Base, button(WheelDown)),
        ])),
        Err(WorkspaceError::Conflict)
    ));
    assert_eq!(workspace.export_profile(profile).unwrap(), bundle);
    workspace
        .edit(edit(vec![
            replace(SecondaryClick, Base, button(SecondaryClick)),
            replace(WheelDown, Base, button(WheelDown)),
            replace(SideBack, Base, button(SideBack)),
            replace(
                SensitivityCycle,
                Second,
                SavedMouseAssignment::Key(
                    reference.profile.mouse_keys[&reference_device][0].clone(),
                ),
            ),
        ]))
        .unwrap();

    let saved = decode_workspace(&encode_workspace(&workspace).unwrap())
        .unwrap()
        .export_profile(profile)
        .unwrap();
    let mut buttons = saved.profile.mouse_buttons[&device].clone();
    buttons.sort_by_key(|row| (row.input, row.layer));
    assert_eq!(buttons, *reference_buttons);
    assert_eq!(
        saved.profile.mouse_keys[&device],
        reference.profile.mouse_keys[&reference_device]
    );
    let links = &saved.profile.mouse_macros[&device];
    assert_eq!(links.len(), retained_links.len());
    assert!(links.iter().zip(retained_links).all(|(updated, expected)| {
        (updated.input, updated.layer, updated.playback)
            == (expected.input, expected.layer, expected.playback)
    }));
    assert_eq!(saved.macros, bundle.macros);
    assert_eq!(
        saved.profile.mouse_layer_triggers,
        bundle.profile.mouse_layer_triggers
    );
    assert_eq!(saved.profile.imported_mice, bundle.profile.imported_mice);
}

#[test]
fn viper_v3_pro_import_reports_absent_and_unsupported_macro_links() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/viper-v3-pro-macro-excluded.synapse4");
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-viper-v3-pro")
        .arg(fixture)
        .arg("2")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(output.stderr, b"Skipped 6 macro assignments\n");
    let unavailable = decode_profile(&output.stdout).unwrap();
    let (&device, rows) = unavailable.profile.mouse_buttons.first_key_value().unwrap();
    assert_eq!(rows.len(), 8);
    assert!(
        !rows
            .iter()
            .any(|row| row.input == MouseBindingInput::SecondaryClick)
    );
    assert!(unavailable.macros.is_empty() && unavailable.profile.mouse_macros.is_empty());
    assert_eq!(
        unavailable.profile.mouse_layer_triggers[&device],
        [MouseBindingInput::SideFront]
    );

    let mut file = Synapse4File::from_bytes(include_bytes!(
        "fixtures/viper-v3-pro-macro-linked.synapse4"
    ))
    .unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[1] else {
        panic!("Expected a decoded macro profile");
    };
    let mappings = payload["mappings"].as_array_mut().unwrap();
    for (input, mode) in [
        ("DKM_SB_03", "ContinuousHeld"),
        ("ScrollDown", "ContinuousToggle"),
    ] {
        mappings
            .iter_mut()
            .find(|row| row["inputID"] == input)
            .unwrap()["macroGroup"]["macroPlaybackOption"] = mode.into();
    }
    let report = file.draft_viper_v3_pro_profile_report(1).unwrap();
    assert_eq!(report.skipped_macro_assignments, 2);
    let links = report.bundle.profile.mouse_macros.values().next().unwrap();
    assert_eq!(links.len(), 4);
    assert!(!links.iter().any(|row| matches!(
        row.input,
        MouseBindingInput::SensitivityCycle | MouseBindingInput::WheelDown
    )));
}

#[test]
fn viper_mini_import_preserves_saved_brightness_and_enable_state() {
    use razinux_core::workspace::SavedBrightness;

    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/viper-mini-brightness.synapse4"))
            .unwrap();
    let mut workspace = Workspace::default();
    for (index, (enabled, percent)) in [(true, 100), (true, 25), (false, 25), (false, 0)]
        .into_iter()
        .enumerate()
    {
        let expected = Some(SavedBrightness { enabled, percent });
        let draft = file.draft_viper_mini_profile(index).unwrap();
        let mouse = draft.profile.imported_mice.values().next().unwrap();
        assert_eq!(mouse.brightness, expected);
        assert_eq!(mouse.target, None);
        assert_eq!(
            decode_profile(&encode_profile(&draft).unwrap()).unwrap(),
            draft
        );
        let selected = workspace
            .import_profile(draft, ImportConflict::KeepBoth)
            .unwrap();
        let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        let saved = reloaded.export_profile(selected).unwrap();
        assert_eq!(
            saved
                .profile
                .imported_mice
                .values()
                .next()
                .unwrap()
                .brightness,
            expected
        );
    }

    let stock = file.draft_viper_mini_profile(0).unwrap();
    let preset = ProfileBundle::viper_mini_default_profile("Viper Mini defaults".into());
    assert_eq!(
        preset
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap()
            .editable_lighting(),
        stock
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap()
            .editable_lighting()
    );
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("expected a decoded record");
    };
    payload.as_object_mut().unwrap().remove("brightness");
    let old = file.draft_viper_mini_profile(0).unwrap();
    let old_mouse = old.profile.imported_mice.values().next().unwrap();
    assert_eq!(old_mouse.brightness, None);
    assert!(old_mouse.editable_lighting().is_none());
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("expected a decoded record");
    };
    payload["brightness"] = serde_json::json!({"isEnabled": true, "value": 101});
    assert!(file.draft_viper_mini_profile(0).is_err());
}

#[test]
fn naga_import_preserves_saved_brightness_without_assigning_the_mouse() {
    use razinux_core::workspace::SavedBrightness;

    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-brightness.synapse4")).unwrap();
    let mut workspace = Workspace::default();
    for (index, (enabled, percent)) in [(true, 33), (true, 25), (false, 25), (false, 0)]
        .into_iter()
        .enumerate()
    {
        let draft = file.draft_unbound_naga_wired_profile(index, true).unwrap();
        let profile_id = workspace
            .import_profile(draft, ImportConflict::KeepBoth)
            .unwrap();
        let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        let profile = reloaded.export_profile(profile_id).unwrap().profile;
        let mouse = profile.imported_mice.values().next().unwrap();
        assert_eq!(mouse.brightness, Some(SavedBrightness { enabled, percent }));
        assert_eq!(mouse.target, None);
        assert!(profile.devices.is_empty());
    }
}

#[test]
fn naga_quick_effects_survive_profile_and_workspace_round_trips() {
    use razinux_core::workspace::{
        SavedAudioGain, SavedEffectColor, SavedLightingEffect as Effect, SavedReactiveDuration,
        SavedTidalDirection,
    };

    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-quick-effects.synapse4")).unwrap();
    let green = SavedEffectColor::Rgb([0, 255, 0]);
    let cases = [
        Effect::Spectrum,
        Effect::Audio {
            color: None,
            gain: SavedAudioGain::try_from(7).unwrap(),
        },
        Effect::Breathing {
            first: green,
            second: SavedEffectColor::Rgb([0x13, 0x57, 0x9b]),
            random: false,
        },
        Effect::Reactive {
            color: [0xfe, 0xdc, 0xba],
            duration: SavedReactiveDuration::Long,
        },
        Effect::Spectrum,
        Effect::Static {
            color: [0x24, 0x68, 0xac],
        },
        Effect::Tidal {
            first: SavedEffectColor::Rgb([0x11, 0x22, 0x33]),
            second: SavedEffectColor::Rgb([0xaa, 0xbb, 0xcc]),
            random: false,
            direction: SavedTidalDirection::In,
        },
        Effect::Audio {
            color: Some([0, 255, 0]),
            gain: SavedAudioGain::try_from(4).unwrap(),
        },
        Effect::Breathing {
            first: green,
            second: SavedEffectColor::Blank,
            random: false,
        },
        Effect::Breathing {
            first: green,
            second: SavedEffectColor::Blank,
            random: true,
        },
        Effect::Reactive {
            color: [0, 255, 0],
            duration: SavedReactiveDuration::Short,
        },
        Effect::Tidal {
            first: green,
            second: SavedEffectColor::Rgb([0, 0, 255]),
            random: false,
            direction: SavedTidalDirection::Out,
        },
    ];
    assert_eq!(file.profiles.len(), cases.len());
    let mut workspace = Workspace::default();
    let mut imported = Vec::new();
    for (index, expected) in cases.into_iter().enumerate() {
        let draft = file
            .draft_unbound_naga_wired_profile(index, index % 2 == 0)
            .unwrap();
        let exported = decode_profile(&encode_profile(&draft).unwrap()).unwrap();
        let mouse = exported.profile.imported_mice.values().next().unwrap();
        assert_eq!(mouse.quick_effect, Some(expected));
        assert_eq!(mouse.target, None);
        assert!(exported.profile.devices.is_empty());
        let id = workspace
            .import_profile(exported, ImportConflict::KeepBoth)
            .unwrap();
        imported.push((id, expected));
    }
    let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    for (id, expected) in imported {
        let bundle = reloaded.export_profile(id).unwrap();
        let mouse = bundle.profile.imported_mice.values().next().unwrap();
        assert_eq!(mouse.quick_effect, Some(expected));
    }
}

#[test]
fn edit_saved_naga_effect_checks_profile_scope_and_stale_baseline() {
    use razinux_core::workspace::{SavedLightingEffect, SavedLightingEffectKind};

    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-quick-effects.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[5] else {
        panic!("expected a decoded record");
    };
    payload.as_object_mut().unwrap().remove("brightness");
    let draft = file.draft_unbound_naga_wired_profile(5, false).unwrap();
    let (&device, mouse) = draft.profile.imported_mice.first_key_value().unwrap();
    let (_, mut baseline) = mouse.editable_lighting().unwrap();
    assert_eq!(baseline.brightness, None);
    assert_eq!(
        baseline.effect_choices(),
        &SavedLightingEffectKind::NAGA_PRO
    );
    assert!(matches!(
        baseline.quick_effect,
        Some(SavedLightingEffect::Static { .. })
    ));

    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(draft, ImportConflict::KeepBoth)
        .unwrap();
    let before = workspace.clone();
    let remove = WorkspaceEdit::EditSavedMouseLighting {
        profile,
        device,
        expected: baseline,
        edited: razinux_core::workspace::SavedMouseLighting {
            quick_effect: None,
            ..baseline
        },
    };
    assert!(matches!(
        workspace.edit(remove),
        Err(WorkspaceError::Invalid(_))
    ));
    assert_eq!(workspace, before);

    let mut wanted = baseline;
    let effect = SavedLightingEffectKind::Tidal.naga_default();
    wanted.quick_effect = Some(effect);
    let change = || WorkspaceEdit::EditSavedMouseLighting {
        profile,
        device,
        expected: baseline,
        edited: wanted,
    };
    workspace.edit(change()).unwrap();
    assert!(matches!(
        workspace.edit(change()),
        Err(WorkspaceError::Conflict)
    ));
    let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    let exported = reloaded.export_profile(profile).unwrap();
    let saved = exported.profile.imported_mice.get(&device).unwrap();
    assert_eq!(saved.quick_effect, Some(effect));
    assert_eq!(saved.target, None);
    assert!(exported.profile.devices.is_empty());

    baseline.quick_effect = None;
    let mut foreign_profile = file.draft_unbound_naga_wired_profile(0, false).unwrap();
    let mouse = foreign_profile
        .profile
        .imported_mice
        .values_mut()
        .next()
        .unwrap();
    mouse.model = "Razer Viper Mini".into();
    assert!(foreign_profile.validate().is_err());
    assert!(baseline.effect_choices().is_empty());
}

#[test]
fn unsupported_naga_quick_effect_leaves_other_imported_settings_intact() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-quick-effects.synapse4")).unwrap();
    let expected = file.draft_unbound_naga_wired_profile(5, false).unwrap();
    let baseline = expected.profile.imported_mice.values().next().unwrap();
    for setting in [
        serde_json::Value::Null,
        serde_json::json!({"selectedEffectId":99}),
        serde_json::json!({"selectedEffectId":3,"regionId":17}),
        serde_json::json!({"selectedEffectId":3,"isGlobalQuickEffect":true}),
        serde_json::json!({"selectedEffectId":3,"selectedEffectSetting":{"effectId":2}}),
        serde_json::json!({"selectedEffectId":3,"selectedEffectSetting":{"color1":"#123456"}}),
        serde_json::json!({"selectedEffectId":1,"selectedEffectSetting":{"color1":"#1234é"}}),
        serde_json::json!({"selectedEffectId":12,"selectedEffectSetting":{"colorBoost":1.1}}),
        serde_json::json!({"selectedEffectId":12,"selectedEffectSetting":{"colorBoost":4.25}}),
    ] {
        let Record::Decoded { payload, .. } = &mut file.profiles[5] else {
            panic!("expected a decoded record");
        };
        payload["quickEffects"] = setting;
        let draft = file.draft_unbound_naga_wired_profile(5, false).unwrap();
        let mouse = draft.profile.imported_mice.values().next().unwrap();
        assert_eq!(mouse.quick_effect, None);
        assert_eq!(mouse.brightness, baseline.brightness);
        assert_eq!(mouse.sensitivity, baseline.sensitivity);
    }
}

#[test]
fn naga_stock_import_shows_both_layers_and_reserves_explicit_assignments() {
    use MouseBindingInput::{PrimaryClick, SecondaryClick, Side};
    use MouseButtonLayer::{Base, Second};
    use MouseSideplate::{SixButtons, TwelveButtons, TwoButtons};
    use razinux_core::workspace::MouseButtonAction;

    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-brightness.synapse4")).unwrap();
    let stock = file.draft_unbound_naga_wired_profile(0, true).unwrap();
    let (entry, imported_mouse) = stock.profile.sole_imported_naga().unwrap();
    let preset = ProfileBundle::naga_default_profile("Stock".into());
    let (preset_entry, preset_mouse) = preset.profile.sole_imported_naga().unwrap();
    assert_eq!(
        preset_mouse.editable_lighting(),
        imported_mouse.editable_lighting()
    );
    let mut keys = preset.profile.mouse_keys[&preset_entry].clone();
    keys.sort_by_key(|row| (row.input, row.layer));
    let mut buttons = preset.profile.mouse_buttons[&preset_entry].clone();
    buttons.sort_by_key(|row| (row.input, row.layer));
    assert_eq!(stock.profile.mouse_keys[&entry], keys);
    assert_eq!(stock.profile.mouse_buttons[&entry], buttons);
    assert_eq!(keys.len() + buttons.len(), 60);

    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("expected a decoded record");
    };
    payload["mappings"] = serde_json::json!([
        {"inputID":"LeftClick", "inputType":"MouseInput", "outputType":"defaultGroup"},
        {"inputID":"RightClick", "inputType":"MouseInput", "outputType":"disableGroup"}
    ]);
    payload["sidePanelMappings"]["2ButtonSide"] = serde_json::json!([
        {"inputID":"Button4", "inputType":"MouseInput", "isHyperShift":true, "outputType":"disableGroup"}
    ]);
    payload["sidePanelMappings"]["6ButtonSide"] = serde_json::json!([
        {"inputID":"HPAD_NUM_2", "inputType":"KeyInput", "isHyperShift":true, "outputType":"disableGroup"}
    ]);
    payload["sidePanelMappings"]["12ButtonSide"] = serde_json::json!([
        {"inputID":"SPAD_NUM_2", "inputType":"KeyInput", "isHyperShift":true, "outputType":"launchGroup"}
    ]);
    let edited = file.draft_unbound_naga_wired_profile(0, true).unwrap();
    let (edited_entry, _) = edited.profile.sole_imported_naga().unwrap();
    for (input, layer) in [
        (SecondaryClick, Base),
        (
            Side {
                plate: TwoButtons,
                position: 2,
            },
            Second,
        ),
        (
            Side {
                plate: SixButtons,
                position: 2,
            },
            Second,
        ),
    ] {
        buttons.retain(|row| (row.input, row.layer) != (input, layer));
        buttons.push(razinux_core::workspace::MouseButtonBinding {
            input,
            layer,
            action: MouseButtonAction::Disabled,
            turbo: None,
        });
    }
    buttons.sort_by_key(|row| (row.input, row.layer));
    keys.retain(|row| {
        !(row.layer == Second
            && [SixButtons, TwelveButtons]
                .into_iter()
                .any(|plate| row.input == Side { plate, position: 2 }))
    });
    assert!(
        buttons
            .iter()
            .any(|row| row.input == PrimaryClick && row.layer == Base)
    );
    assert_eq!(edited.profile.mouse_keys[&edited_entry], keys);
    assert_eq!(edited.profile.mouse_buttons[&edited_entry], buttons);
}

#[test]
fn viper_mini_button_import_keeps_both_layers_and_paired_holds() {
    use MouseBindingInput::{SecondaryClick, SensitivityCycle, SideBack, SideFront, WheelClick};
    use MouseButtonLayer::{Base, Second};
    use razinux_core::{
        settings::MediaKey,
        workspace::{MouseBindingEdit, MouseButtonAction, MouseSensitivityAction},
    };

    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/viper-mini-buttons.synapse4")).unwrap();
    let edited = file.draft_viper_mini_profile(1).unwrap();
    let (&device, _) = edited.profile.imported_mice.first_key_value().unwrap();
    let buttons = &edited.profile.mouse_buttons[&device];
    let find = |input, layer| {
        buttons
            .iter()
            .find(|row| row.input == input && row.layer == layer)
            .unwrap()
    };
    assert_eq!(buttons.len(), 14);
    assert_eq!(find(SideBack, Base).action, MouseButtonAction::Back);
    assert_eq!(
        find(SideBack, Second).action,
        MouseButtonAction::MiddleClick
    );
    assert_eq!(find(SideFront, Second).action, MouseButtonAction::Disabled);
    assert_eq!(
        find(SecondaryClick, Base)
            .turbo
            .unwrap()
            .keys_per_second
            .unwrap()
            .get(),
        7
    );
    assert_eq!(edited.profile.mouse_keys[&device].len(), 2);
    assert!(
        edited.profile.mouse_keys[&device]
            .iter()
            .all(|row| row.input == WheelClick && row.hid_usage == 4)
    );
    let secondary = find(SideBack, Second).clone();

    let media = file.draft_viper_mini_profile(2).unwrap();
    let media_rows = media.profile.mouse_buttons.values().next().unwrap();
    assert!(media_rows.iter().any(|row| row.input == SideFront
        && row.layer == Second
        && row.action
            == MouseButtonAction::Media {
                key: MediaKey::VolumeUp,
                use_turbo: Some(true)
            }));
    assert!(media_rows.iter().any(|row| row.input == SensitivityCycle && matches!(row.action, MouseButtonAction::Sensitivity(binding) if binding.action == MouseSensitivityAction::CycleDown)));

    let held = file.draft_viper_mini_profile(3).unwrap();
    assert_eq!(
        held.profile.mouse_buttons.values().next().unwrap().len(),
        14
    );
    assert_eq!(
        held.profile.mouse_layer_triggers.values().next().unwrap(),
        &[SideBack]
    );
    assert_eq!(
        decode_profile(&encode_profile(&held).unwrap()).unwrap(),
        held
    );

    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(edited, ImportConflict::KeepBoth)
        .unwrap();
    workspace
        .edit(WorkspaceEdit::EditMouseBindings {
            profile,
            device,
            changes: vec![MouseBindingEdit::ButtonToKey {
                original: secondary,
                hid_usage: 5,
                modifiers: vec![],
            }],
        })
        .unwrap();
    let saved = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert!(
        saved.profiles[0].mouse_keys[&device]
            .iter()
            .any(|row| row.input == SideBack && row.layer == Second && row.hid_usage == 5)
    );
    assert!(
        saved.profiles[0].mouse_buttons[&device]
            .iter()
            .any(|row| row.input == SideBack
                && row.layer == Base
                && row.action == MouseButtonAction::Back)
    );
}

#[test]
fn viper_mini_import_keeps_macros_and_paired_holds_on_their_own_slots() {
    use MouseBindingInput as Input;
    use MouseButtonLayer::{Base, Second};
    use MouseMacroPlayback as Playback;
    use razinux_core::workspace::MouseBindingEdit;

    for (bytes, index, paired) in [
        (
            include_bytes!("fixtures/viper-mini-linked-macros.synapse4").as_slice(),
            1,
            false,
        ),
        (
            include_bytes!("fixtures/viper-mini-paired-hold-linked-macros.synapse4").as_slice(),
            2,
            true,
        ),
    ] {
        let source = Synapse4File::from_bytes(bytes).unwrap();
        assert_eq!(source.macros.len(), if paired { 2 } else { 1 });
        let report = source.draft_viper_mini_profile_report(index).unwrap();
        assert_eq!(report.skipped_macro_assignments, 0);
        let bundle = report.bundle;
        let (&device, mouse) = bundle.profile.imported_mice.first_key_value().unwrap();
        assert!(mouse.target.is_none() && bundle.profile.devices.is_empty());
        let [item] = bundle.macros.as_slice() else {
            panic!("expected one referenced macro");
        };
        let buttons = &bundle.profile.mouse_buttons[&device];
        let links = &bundle.profile.mouse_macros[&device];
        let mut expected = vec![
            (Input::SecondaryClick, Base, Playback::Once),
            (
                Input::SecondaryClick,
                Second,
                Playback::Repeat(std::num::NonZeroU32::new(4).unwrap()),
            ),
            (Input::SideFront, Base, Playback::WhileHeld),
            (Input::WheelDown, Base, Playback::Queue),
        ];
        if paired {
            assert_eq!(
                bundle.profile.mouse_layer_triggers[&device],
                [Input::SideBack]
            );
        } else {
            assert!(bundle.profile.mouse_layer_triggers.is_empty());
            expected.push((Input::SideBack, Second, Playback::Toggle));
        }
        assert_eq!(links.len(), expected.len());
        assert_eq!(buttons.len(), if paired { 10 } else { 11 });
        for (input, layer, playback) in expected {
            assert!(links.iter().any(|row| row.input == input
                && row.layer == layer
                && row.playback == playback
                && row.macro_id == item.id));
            assert!(
                !buttons
                    .iter()
                    .any(|row| row.input == input && row.layer == layer)
            );
        }
        assert_eq!(
            decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
            bundle
        );

        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(bundle.clone(), ImportConflict::Reject)
            .unwrap();
        let assign = |input| WorkspaceEdit::EditMouseBindings {
            profile,
            device,
            changes: vec![MouseBindingEdit::ButtonToMacro {
                original: buttons
                    .iter()
                    .find(|row| row.input == input && row.layer == Base)
                    .unwrap()
                    .clone(),
                macro_id: item.id,
                playback: MouseMacroPlayback::Once,
            }],
        };
        assert!(matches!(
            workspace.edit(assign(Input::PrimaryClick)),
            Err(WorkspaceError::Invalid(_))
        ));
        assert_eq!(workspace.export_profile(profile).unwrap(), bundle);
        workspace.edit(assign(Input::WheelUp)).unwrap();
        let restored = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        let saved = restored.export_profile(profile).unwrap();
        assert_eq!(
            saved.profile.mouse_layer_triggers,
            bundle.profile.mouse_layer_triggers
        );
        assert!(saved.profile.mouse_macros[&device].iter().any(|row| {
            row.input == Input::WheelUp
                && row.layer == Base
                && row.playback == Playback::Once
                && row.macro_id == item.id
        }));
        assert!(
            links
                .iter()
                .all(|row| saved.profile.mouse_macros[&device].contains(row))
        );
    }
}

#[test]
fn viper_mini_import_reports_omitted_macro_records_without_restoring_defaults() {
    use MouseBindingInput as Input;

    for (filename, index, missing, button_count) in [
        ("viper-mini-excluded-macros.synapse4", 1, 5, 11),
        ("viper-mini-paired-hold-excluded-macros.synapse4", 2, 4, 10),
    ] {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(filename);
        let source = Synapse4File::from_bytes(&fs::read(&fixture).unwrap()).unwrap();
        let report = source.draft_viper_mini_profile_report(index).unwrap();
        assert_eq!(report.skipped_macro_assignments, missing);
        let bundle = report.bundle;
        assert!(bundle.macros.is_empty() && bundle.profile.mouse_macros.is_empty());
        let buttons = bundle.profile.mouse_buttons.values().next().unwrap();
        assert_eq!(buttons.len(), button_count);
        assert!(!buttons.iter().any(|row| row.input == Input::SecondaryClick));
        if index == 2 {
            assert_eq!(
                bundle.profile.mouse_layer_triggers.values().next().unwrap(),
                &[Input::SideBack]
            );
        }
        let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
            .arg("prepare-synapse4-viper-mini")
            .arg(fixture)
            .arg((index + 1).to_string())
            .output()
            .unwrap();
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            format!("Skipped {missing} macro assignments\n")
        );
        let profile = decode_profile(&output.stdout).unwrap().profile;
        assert_eq!(profile.mouse_buttons.values().next(), Some(buttons));
        assert_eq!(
            profile.mouse_layer_triggers.values().next(),
            bundle.profile.mouse_layer_triggers.values().next()
        );
    }
}

#[test]
fn viper_mini_import_skips_unsupported_wheel_playback_and_rejects_hold_conflicts() {
    let mut source = Synapse4File::from_bytes(include_bytes!(
        "fixtures/viper-mini-paired-hold-linked-macros.synapse4"
    ))
    .unwrap();
    let Record::Decoded { payload, .. } = &mut source.profiles[2] else {
        panic!("expected a profile with paired hold and macro links");
    };
    payload["mappings"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["inputID"] == "ScrollDown" && row["outputType"] == "macroGroup")
        .unwrap()["macroGroup"]["macroPlaybackOption"] = "ContinuousHeld".into();

    let report = source.draft_viper_mini_profile_report(2).unwrap();
    assert_eq!(report.skipped_macro_assignments, 1);
    let links = report.bundle.profile.mouse_macros.values().next().unwrap();
    assert_eq!(links.len(), 3);
    assert!(
        !links
            .iter()
            .any(|row| row.input == MouseBindingInput::WheelDown)
    );

    let Record::Decoded { payload, .. } = &mut source.profiles[2] else {
        unreachable!();
    };
    payload["mappings"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["inputID"] == "Button5" && row["outputType"] == "macroGroup")
        .unwrap()["inputID"] = "Button4".into();
    let error = source.draft_viper_mini_profile_report(2).err().unwrap();
    assert!(error.to_string().contains("overlaps another assignment"));
}

#[test]
fn viper_mini_layer_hold_edits_commit_both_layers_or_neither() {
    use MouseBindingInput::{PrimaryClick, SideBack, WheelClick, WheelUp};
    use MouseButtonLayer::{Base, Second};
    use razinux_core::workspace::{
        MouseBindingEdit, MouseButtonAction, MouseKeyBinding, PairedLayerHoldEdit,
        SavedMouseAssignment,
    };

    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/viper-mini-buttons.synapse4")).unwrap();
    let bundle = file.draft_viper_mini_profile(1).unwrap();
    let device = *bundle.profile.imported_mice.first_key_value().unwrap().0;
    let before = bundle.profile.clone();
    let button = |input, layer| {
        before.mouse_buttons[&device]
            .iter()
            .find(|row| row.input == input && row.layer == layer)
            .unwrap()
            .clone()
    };
    let create = |input| {
        MouseBindingEdit::PairedLayerHold(PairedLayerHoldEdit::Set {
            base: SavedMouseAssignment::Button(button(input, Base)),
            second: SavedMouseAssignment::Button(button(input, Second)),
        })
    };
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle, ImportConflict::KeepBoth)
        .unwrap();
    let edit = |changes| WorkspaceEdit::EditMouseBindings {
        profile,
        device,
        changes,
    };
    let unchanged = workspace.clone();
    let base = button(SideBack, Base);
    let second = button(SideBack, Second);
    assert_eq!(second.action, MouseButtonAction::MiddleClick);
    let second_edit = MouseBindingEdit::Button {
        original: second.clone(),
        action: MouseButtonAction::Back,
        turbo: None,
    };
    for conflict in [
        vec![create(SideBack), second_edit.clone()],
        vec![second_edit, create(SideBack)],
        vec![MouseBindingEdit::PairedLayerHold(
            PairedLayerHoldEdit::Set {
                base: SavedMouseAssignment::Button(base.clone()),
                second: SavedMouseAssignment::Button(button(PrimaryClick, Second)),
            },
        )],
    ] {
        assert!(matches!(
            workspace.edit(edit(conflict)),
            Err(WorkspaceError::Conflict)
        ));
        assert_eq!(workspace, unchanged);
    }
    for input in [PrimaryClick, WheelUp] {
        assert!(matches!(
            workspace.edit(edit(vec![create(input)])),
            Err(WorkspaceError::Invalid(_))
        ));
        assert_eq!(workspace, unchanged);
    }

    workspace.edit(edit(vec![create(SideBack)])).unwrap();
    let saved = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(saved.profiles[0].mouse_layer_triggers[&device], &[SideBack]);
    assert_eq!(saved.profiles[0].mouse_keys, before.mouse_keys);
    let remaining: Vec<_> = before.mouse_buttons[&device]
        .iter()
        .filter(|row| row.input != SideBack)
        .cloned()
        .collect();
    assert_eq!(saved.profiles[0].mouse_buttons[&device], remaining);

    let mut reset = saved.clone();
    reset
        .edit(edit(vec![MouseBindingEdit::PairedLayerHold(
            PairedLayerHoldEdit::Remove {
                input: SideBack,
                base: None,
            },
        )]))
        .unwrap();
    assert!(reset.profiles[0].mouse_layer_triggers.is_empty());
    for layer in [Base, Second] {
        assert!(
            reset.profiles[0].mouse_buttons[&device]
                .contains(&SideBack.standard_mouse_default_button(layer).unwrap())
        );
    }
    let replacement = MouseKeyBinding {
        input: SideBack,
        layer: Base,
        hid_usage: 5,
        modifiers: vec![],
    };
    let mut reassigned = saved;
    reassigned
        .edit(edit(vec![MouseBindingEdit::PairedLayerHold(
            PairedLayerHoldEdit::Remove {
                input: SideBack,
                base: Some(SavedMouseAssignment::Key(replacement.clone())),
            },
        )]))
        .unwrap();
    assert!(reassigned.profiles[0].mouse_layer_triggers.is_empty());
    assert!(reassigned.profiles[0].mouse_keys[&device].contains(&replacement));
    assert!(
        reassigned.profiles[0].mouse_buttons[&device]
            .contains(&SideBack.standard_mouse_default_button(Second).unwrap())
    );
    assert!(reassigned.profiles[0].devices.is_empty());

    let key = |layer| {
        SavedMouseAssignment::Key(
            before.mouse_keys[&device]
                .iter()
                .find(|row| row.input == WheelClick && row.layer == layer)
                .unwrap()
                .clone(),
        )
    };
    reassigned
        .edit(edit(vec![MouseBindingEdit::PairedLayerHold(
            PairedLayerHoldEdit::Set {
                base: key(Base),
                second: key(Second),
            },
        )]))
        .unwrap();
    assert_eq!(
        reassigned.profiles[0].mouse_layer_triggers[&device],
        &[WheelClick]
    );
    assert_eq!(reassigned.profiles[0].mouse_keys[&device], &[replacement]);
}

#[test]
fn viper_mini_performance_import_is_unbound_and_preserves_measured_settings() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/viper-mini-performance.synapse4");
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-viper-mini")
        .arg(&source)
        .arg("2")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let draft = decode_profile(&output.stdout).unwrap();
    assert!(draft.profile.devices.is_empty());
    assert!(draft.profile.sole_imported_naga().is_none());
    let (&entry, mouse) = draft.profile.imported_mice.first_key_value().unwrap();
    assert_eq!(mouse.model, "Razer Viper Mini");
    assert_eq!(mouse.polling_hz.unwrap(), 500);
    assert_eq!(mouse.sensitivity.as_ref().unwrap().active, 3);
    assert_eq!(
        mouse.sensitivity.as_ref().unwrap().stages,
        [[400; 2], [800; 2], [1600; 2], [3200; 2], [6400; 2]]
    );
    assert!(!mouse.sensitivity.as_ref().unwrap().separate_xy);
    assert!(draft.profile.mouse_buttons.is_empty());
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(draft.clone(), ImportConflict::KeepBoth)
        .unwrap();
    assert!(matches!(
        workspace.edit(WorkspaceEdit::AssignImportedNaga {
            profile,
            entry,
            target: NagaIdentityKey([1; 32])
        }),
        Err(WorkspaceError::Missing)
    ));
    let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reloaded.export_profile(profile).unwrap(), draft);

    let file = Synapse4File::from_bytes(&fs::read(source).unwrap()).unwrap();
    for (record, reason) in [
        (3, "disabled or hidden"),
        (4, "unsupported DPI stage"),
        (5, "disabled or hidden"),
    ] {
        let error = file.draft_viper_mini_profile(record).unwrap_err();
        assert!(error.to_string().contains(reason), "{error}");
    }
    assert!(file.draft_unbound_naga_wired_profile(1, false).is_err());
}

#[test]
fn viper_mini_defaults_only_unmapped_slots_in_a_known_layout() {
    use MouseBindingInput::*;
    use MouseButtonLayer::{Base, Second};
    use razinux_core::workspace::MouseScrollDirection::{Down, Up};
    use razinux_core::workspace::{MouseButtonAction as Action, MouseSensitivityAction};
    use serde_json::json;

    let source = include_bytes!("fixtures/viper-mini-performance.synapse4");
    let mut file = Synapse4File::from_bytes(source).unwrap();
    let disable =
        json!({"inputID":"Button5", "inputType":"MouseInput", "outputType":"disableGroup"});
    let unsupported = json!({"inputID":"ScrollButton", "inputType":"MouseInput", "isHyperShift":true, "outputType":"macroGroup"});
    let bindings = |file: &mut Synapse4File, mappings| {
        let Record::Decoded { payload, .. } = &mut file.profiles[1] else {
            panic!("expected a decoded Viper Mini export");
        };
        payload["mappings"] = mappings;
        let draft = file.draft_viper_mini_profile(1).unwrap();
        draft.profile.mouse_buttons.into_values().next().unwrap()
    };
    let buttons = bindings(&mut file, json!([]));
    assert_eq!(buttons.len(), 16);
    for layer in [Base, Second] {
        let find = |input| {
            buttons
                .iter()
                .find(|row| row.input == input && row.layer == layer)
                .unwrap()
        };
        for (input, action) in [
            (PrimaryClick, Action::LeftClick),
            (SecondaryClick, Action::RightClick),
            (WheelClick, Action::MiddleClick),
            (WheelUp, Action::Scroll(Up)),
            (WheelDown, Action::Scroll(Down)),
            (SideBack, Action::Back),
            (SideFront, Action::Forward),
        ] {
            assert_eq!(find(input).action, action);
        }
        assert!(
            matches!(find(SensitivityCycle).action, Action::Sensitivity(binding)
            if binding.action == MouseSensitivityAction::CycleUp)
        );
    }

    let buttons = bindings(&mut file, json!([disable, unsupported]));
    assert_eq!(buttons.len(), 15);
    let action_at = |input, layer| {
        buttons
            .iter()
            .find(|row| row.input == input && row.layer == layer)
            .map(|row| &row.action)
    };
    assert_eq!(action_at(SideFront, Base), Some(&Action::Disabled));
    assert_eq!(action_at(SideFront, Second), Some(&Action::Forward));
    assert_eq!(action_at(WheelClick, Base), Some(&Action::MiddleClick));
    assert_eq!(action_at(WheelClick, Second), None);

    let buttons = bindings(&mut file, json!([disable, {"inputID":"ScrollButton"}]));
    assert_eq!(buttons.len(), 1);
    assert_eq!(buttons[0].action, Action::Disabled);
}

#[test]
fn mixed_import_preserves_five_button_pairs_and_both_scroll_axes() {
    let file = Synapse4File::from_bytes(include_bytes!("fixtures/mixed-pointer.synapse4")).unwrap();
    let draft = file.draft_standard_macro(0).unwrap();
    assert_eq!(draft.name, "Recorded pointer");
    let edges: Vec<_> = draft
        .steps
        .iter()
        .filter_map(|step| match &step.action {
            StepAction::KeyDown(MacroKey::LinuxEvdev(code)) => Some((step.at_us, *code, true)),
            StepAction::KeyUp(MacroKey::LinuxEvdev(code)) => Some((step.at_us, *code, false)),
            _ => None,
        })
        .collect();
    assert_eq!(
        edges,
        [
            (0, 272, true),
            (1_000, 272, false),
            (142_000, 273, true),
            (142_000, 273, false),
            (266_000, 274, true),
            (266_000, 274, false),
            (392_000, 275, true),
            (392_000, 275, false),
            (522_000, 276, true),
            (522_000, 276, false),
            (1_177_000, 272, true),
            (1_177_000, 272, false),
            (1_177_000, 30, true),
            (1_187_000, 30, false),
            (2_125_000, 28, true),
            (2_136_000, 28, false),
            (3_091_000, 96, true),
            (3_112_000, 96, false),
        ]
    );

    use LinuxRelativeAxis::{HWheel, HWheelHighResolution, Wheel, WheelHighResolution};
    let reports: Vec<_> = draft
        .steps
        .iter()
        .filter_map(|step| match &step.action {
            StepAction::LinuxInputFrame(frame) => Some((step.at_us, &frame.samples)),
            _ => None,
        })
        .collect();
    let expected = [
        (650_000, Wheel, WheelHighResolution, 1),
        (783_000, Wheel, WheelHighResolution, -1),
        (909_000, HWheel, HWheelHighResolution, 1),
        (1_041_000, HWheel, HWheelHighResolution, -1),
    ];
    assert_eq!(reports.len(), expected.len());
    for ((at_us, samples), (expected_time, legacy, precise, value)) in
        reports.into_iter().zip(expected)
    {
        assert_eq!(at_us, expected_time);
        assert_eq!(samples.len(), 2);
        for (sample, (axis, value)) in samples
            .iter()
            .zip([(legacy, value), (precise, value * 120)])
        {
            assert_eq!(sample.at_us, at_us);
            assert_eq!(sample.event, LinuxInputEvent::Relative { axis, value });
        }
    }
    assert!(razinux::linux_macro_playback::LinuxMacroPlan::prepare(draft).is_ok());
}

#[test]
fn mixed_import_rejects_an_unbalanced_button_or_release_only_scroll() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/mixed-pointer.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut file.macros[0] else {
        panic!("record rejected")
    };
    let original = payload["macroEvents"].clone();
    payload["macroEvents"][2]["MouseEvent"]["State"] = Value::from(1);
    assert!(
        file.draft_standard_macro(0)
            .unwrap_err()
            .to_string()
            .contains("do not match")
    );
    let Record::Decoded { payload, .. } = &mut file.macros[0] else {
        unreachable!()
    };
    payload["macroEvents"] = original;
    let wheel = payload["macroEvents"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["MouseEvent"]["MouseButton"] == 8)
        .unwrap();
    wheel["MouseEvent"]["State"] = Value::from(1);
    assert!(
        file.draft_standard_macro(0)
            .unwrap_err()
            .to_string()
            .contains("wheel action")
    );
}

#[test]
fn keyboard_import_preserves_measured_key_edges_and_compiled_relative_delays() {
    let file = Synapse4File::from_bytes(include_bytes!("fixtures/recorded-keys.synapse4")).unwrap();
    let draft = file.draft_standard_macro(0).unwrap();
    assert_eq!(draft.name, "Recorded keys");
    assert_eq!(draft.run, RunMode::Once);
    assert!(draft.keep_delays);
    assert_eq!(draft.speed_pct, 100);
    let edges: Vec<_> = draft
        .steps
        .iter()
        .filter_map(|step| match &step.action {
            StepAction::KeyDown(MacroKey::LinuxEvdev(code)) => Some((step.at_us, *code, true)),
            StepAction::KeyUp(MacroKey::LinuxEvdev(code)) => Some((step.at_us, *code, false)),
            _ => None,
        })
        .collect();
    assert_eq!(
        edges,
        [
            (0, 30, true),
            (10_000, 30, false),
            (948_000, 28, true),
            (959_000, 28, false),
            (1_914_000, 96, true),
            (1_935_000, 96, false),
        ]
    );
}

#[test]
fn keyboard_import_resolves_all_replayed_keys_without_collapsing_extended_keys() {
    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/keyboard-matrix.synapse4")).unwrap();
    let draft = file.draft_standard_macro(0).unwrap();
    let keys: Vec<_> = draft
        .steps
        .iter()
        .filter_map(|step| match &step.action {
            StepAction::KeyDown(MacroKey::LinuxEvdev(code)) => Some(*code),
            _ => None,
        })
        .collect();
    assert_eq!(
        keys,
        [
            30, 48, 46, 32, 18, 33, 34, 35, 23, 36, 37, 38, 50, 49, 24, 25, 16, 19, 31, 20, 22, 47,
            17, 45, 21, 44, 11, 2, 3, 4, 5, 6, 7, 8, 9, 10, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68,
            87, 88, 28, 96, 1, 57, 15, 14, 105, 106, 103, 108, 102, 107, 110, 111, 104, 109, 42,
            54, 29, 97, 56, 100,
        ]
    );
}

#[test]
fn keyboard_import_rejects_unmapped_or_unbalanced_events_and_preserves_a_trailing_delay() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/recorded-keys.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut file.macros[0] else {
        panic!("record rejected")
    };
    let original = payload["macroEvents"].clone();
    for (row, replacement, expected) in [
        (
            1,
            serde_json::json!({"Type":0,"Number":{"min":0.1,"max":0.5}}),
            "fixed",
        ),
        (
            2,
            serde_json::json!({"Type":1,"ScanCode":29,"KeyEvent":{"Makecode":65,"State":0}}),
            "scan code",
        ),
        (
            2,
            serde_json::json!({"Type":1,"ScanCode":30,"KeyEvent":{"Makecode":65,"State":1}}),
            "do not match",
        ),
        (
            4,
            serde_json::json!({"Type":3,"MouseEvent":{"Buffer":[]}}),
            "Unsupported event",
        ),
    ] {
        let Record::Decoded { payload, .. } = &mut file.macros[0] else {
            unreachable!()
        };
        payload["macroEvents"] = original.clone();
        payload["macroEvents"][row] = replacement;
        assert!(
            file.draft_standard_macro(0)
                .unwrap_err()
                .to_string()
                .contains(expected)
        );
    }
    let Record::Decoded { payload, .. } = &mut file.macros[0] else {
        unreachable!()
    };
    payload["macroEvents"] = original;
    payload["macroEvents"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"Type":0,"Number":0.012}));
    let draft = file.draft_standard_macro(0).unwrap();
    let trailing = draft.steps.last().unwrap();
    assert_eq!(trailing.at_us, 1_935_000);
    assert_eq!(trailing.action, StepAction::DelayUs(12_000));
}

#[test]
fn cli_inspects_the_pinned_writer_fixture_and_keeps_both_checksum_styles() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(FIXTURE);
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("inspect-synapse4")
        .arg(path)
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["product_id"], 143);
    assert_eq!(value["profiles"][0]["checksum"], "sorted_json");
    assert_eq!(value["profiles"][0]["name"], "Lab Ångström");
    assert_eq!(value["profiles"][0]["payload"]["gamemode"], 1);
    assert_eq!(value["profiles"][1]["checksum"], "escaped_less_than");
    assert_eq!(value["profiles"][1]["name"], "Lab <Ångström");
    let macros = value["macros"].as_array().unwrap();
    assert_eq!(macros.len(), 2);
    assert_eq!(macros[0], macros[1]);
    assert_eq!(macros[0]["payload"]["guid"], "macro-id");
}

#[test]
fn cli_separates_huntsman_profile_values_from_raw_primary_key_thresholds() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/huntsman-actuation.synapse4");
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("inspect-synapse4")
        .arg(path)
        .arg("--huntsman-actuation")
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        report,
        serde_json::json!({
            "product_id": 678,
            "device_name": "Razer Huntsman V3 Pro",
            "profiles": [
                {
                    "profile_number": 1,
                    "status": "decoded",
                    "name": "Actuation fixture",
                    "profile_actuation": {"actuation": 1.2, "release": 1.2},
                    "key_actuation": [
                        {"source_row": 1, "input_id": "KEY_A", "layer": "normal", "raw": {"actuation": 32760, "release": 31122}},
                        {"source_row": 2, "input_id": "KEY_A", "layer": "hypershift", "raw": {"actuation": 32760, "release": 31122}}
                    ],
                    "unreadable_mappings": false,
                    "unreadable_analog_rows": [3]
                },
                {"profile_number": 2, "status": "rejected", "name": "Altered actuation fixture", "reason": "checksum_mismatch"}
            ]
        })
    );
}

#[test]
fn blackwidow_import_keeps_both_layers_and_disabled_keys() {
    use razinux_core::workspace::{
        ImportedKeyboardProfile, SavedKeyboardAction, SavedKeyboardLayer,
    };

    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/blackwidow-saved-keys.synapse4");
    let file = Synapse4File::from_bytes(&fs::read(&fixture).unwrap()).unwrap();
    let mut workspace = Workspace::default();
    for index in 0..2 {
        let import = file.draft_blackwidow_v4_profile(index).unwrap();
        assert_eq!(import.skipped_assignments, 0);
        let draft = import.bundle;
        assert!(draft.profile.devices.is_empty());
        assert_eq!(
            draft.profile.name,
            ["BlackWidow edited keys", "BlackWidow stock"][index]
        );
        let Some(ImportedKeyboardProfile::BlackWidowV4 { assignments, .. }) =
            draft.profile.imported_keyboards.values().next()
        else {
            panic!("expected an unassigned BlackWidow V4");
        };
        let expected = [
            (
                "KEY_A",
                4,
                SavedKeyboardLayer::Base,
                SavedKeyboardAction::Key {
                    usage: 5,
                    modifiers: vec![],
                    repeat_per_second: None,
                },
            ),
            (
                "KEY_A",
                4,
                SavedKeyboardLayer::Second,
                SavedKeyboardAction::Key {
                    usage: 58,
                    modifiers: vec![],
                    repeat_per_second: None,
                },
            ),
            (
                "KEY_B",
                5,
                SavedKeyboardLayer::Base,
                SavedKeyboardAction::Disabled,
            ),
        ];
        let observed: Vec<_> = assignments
            .iter()
            .map(|entry| {
                (
                    entry.input_id.as_str(),
                    entry.input_usage,
                    entry.layer,
                    entry.action.clone(),
                )
            })
            .collect();
        assert_eq!(observed, if index == 0 { expected.as_slice() } else { &[] });
        let prepared = Command::new(env!("CARGO_BIN_EXE_razinux"))
            .arg("prepare-synapse4-blackwidow-v4")
            .arg(&fixture)
            .arg((index + 1).to_string())
            .output()
            .unwrap();
        assert!(prepared.status.success(), "{:?}", prepared.stderr);
        assert!(prepared.stderr.is_empty());
        let mut portable = decode_profile(&prepared.stdout).unwrap();
        assert_eq!(portable.profile.name, draft.profile.name);
        assert_eq!(
            portable.profile.imported_keyboards.values().next(),
            draft.profile.imported_keyboards.values().next(),
        );
        portable.profile.name = format!("{} · copy", draft.profile.name);
        let id = workspace
            .import_profile(portable.clone(), ImportConflict::KeepBoth)
            .unwrap();
        let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reloaded.export_profile(id).unwrap(), portable);
    }
}

#[test]
fn blackwidow_import_reports_unsupported_assignments_and_rejects_ambiguous_rows() {
    let source = include_bytes!("fixtures/blackwidow-saved-keys.synapse4");
    let mut file = Synapse4File::from_bytes(source).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!();
    };
    payload["mappings"][0]["keyboardGroup"]["mouseGroup"] =
        serde_json::json!({"mouseAssignment": "Click"});
    payload["mappings"][1]["keyboardGroup"]["modifiers"] = serde_json::json!(["Left_Control"]);
    let import = file.draft_blackwidow_v4_profile(0).unwrap();
    assert_eq!(import.skipped_assignments, 2);

    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!();
    };
    payload["mappings"][2]["keyInput"]["HID"] = serde_json::json!("09");
    assert!(file.draft_blackwidow_v4_profile(0).is_err());
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!();
    };
    let rows = payload["mappings"].as_array_mut().unwrap();
    rows[2]["keyInput"]["HID"] = serde_json::json!("5");
    rows.push(rows[0].clone());
    assert!(file.draft_blackwidow_v4_profile(0).is_err());

    let huntsman =
        Synapse4File::from_bytes(include_bytes!("fixtures/huntsman-saved-actuation.synapse4"))
            .unwrap();
    assert!(huntsman.draft_blackwidow_v4_profile(0).is_err());
}

#[test]
fn blackwidow_import_keeps_a_manually_selected_super_modifier() {
    use razinux_core::workspace::{SavedKeyboardAction, SavedKeyboardLayer};

    let file = Synapse4File::from_bytes(include_bytes!(
        "fixtures/blackwidow-chord-controls.synapse4"
    ))
    .unwrap();
    let draft = file.draft_blackwidow_v4_profile(0).unwrap();
    assert_eq!(draft.skipped_assignments, 0);
    let keyboard = draft
        .bundle
        .profile
        .imported_keyboards
        .values()
        .next()
        .unwrap();
    let assignments = keyboard.assignments();
    assert_eq!(assignments.len(), 5);
    let shortcut = assignments
        .iter()
        .find(|row| row.input_id == "KEY_C")
        .unwrap();
    assert_eq!(shortcut.layer, SavedKeyboardLayer::Base);
    assert_eq!(shortcut.input_usage, 6);
    assert_eq!(
        shortcut.action,
        SavedKeyboardAction::Key {
            usage: 59,
            modifiers: vec![225, 228, 230, 227],
            repeat_per_second: None,
        }
    );
    let repeat = assignments
        .iter()
        .find(|row| row.input_id == "KEY_D")
        .unwrap();
    assert_eq!(
        repeat.action,
        SavedKeyboardAction::Key {
            usage: 59,
            modifiers: vec![224, 226],
            repeat_per_second: Some(1),
        }
    );
}

#[test]
fn blackwidow_import_keeps_current_editor_shortcuts_and_repeat() {
    use razinux_core::workspace::{
        ImportedKeyboardProfile, SavedKeyboardAction, SavedKeyboardLayer,
    };

    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/blackwidow-saved-shortcuts.synapse4");
    let file = Synapse4File::from_bytes(&fs::read(&fixture).unwrap()).unwrap();
    let draft = file.draft_blackwidow_v4_profile(0).unwrap();
    assert_eq!(draft.skipped_assignments, 0);
    assert!(draft.bundle.profile.devices.is_empty());
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-blackwidow-v4")
        .arg(&fixture)
        .arg("1")
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    assert!(output.stderr.is_empty());
    let portable = decode_profile(&output.stdout).unwrap();
    assert_eq!(
        portable.profile.imported_keyboards.values().next(),
        draft.bundle.profile.imported_keyboards.values().next()
    );
    let mut workspace = Workspace::default();
    let id = workspace
        .import_profile(portable.clone(), ImportConflict::KeepBoth)
        .unwrap();
    let restored = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(restored.export_profile(id).unwrap(), portable);

    let Some(ImportedKeyboardProfile::BlackWidowV4 { assignments, .. }) =
        portable.profile.imported_keyboards.values().next()
    else {
        panic!("expected an unassigned BlackWidow V4");
    };
    let expected = [
        (
            "KEY_A",
            4,
            SavedKeyboardLayer::Base,
            5,
            &[228, 225][..],
            Some(13),
        ),
        (
            "KEY_A",
            4,
            SavedKeyboardLayer::Second,
            58,
            &[230][..],
            Some(20),
        ),
        ("KEY_B", 5, SavedKeyboardLayer::Base, 74, &[][..], None),
    ];
    assert_eq!(assignments.len(), expected.len());
    for (row, (name, input_usage, layer, usage, modifiers, repeat_per_second)) in
        assignments.iter().zip(expected)
    {
        assert_eq!(
            (row.input_id.as_str(), row.input_usage, row.layer),
            (name, input_usage, layer)
        );
        assert_eq!(
            row.action,
            SavedKeyboardAction::Key {
                usage,
                modifiers: modifiers.to_vec(),
                repeat_per_second
            }
        );
    }
}

#[test]
fn blackwidow_import_refuses_conflicting_usages_and_out_of_range_repeat() {
    let source = include_bytes!("fixtures/blackwidow-saved-shortcuts.synapse4");
    let mut file = Synapse4File::from_bytes(source).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!();
    };
    payload["mappings"][0]["keyInput"] = serde_json::json!({"pageID": "7", "HID": "5"});
    let error = file.draft_blackwidow_v4_profile(0).err().unwrap();
    assert!(error.to_string().contains("name and usage differ"));

    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!();
    };
    payload["mappings"][0]
        .as_object_mut()
        .unwrap()
        .remove("keyInput");
    payload["mappings"][0]["keyboardGroup"]["turboMode"]["keysPerSecond"] = serde_json::json!("21");
    let error = file.draft_blackwidow_v4_profile(0).err().unwrap();
    assert!(error.to_string().contains("Invalid saved key repeat rate"));
}

#[test]
fn blackwidow_game_mode_import_and_edits_match_the_reference_profiles() {
    use razinux_core::workspace::{
        SavedGameModeEdit,
        SavedGameModeSetting::{AltF4, AltTab, Enabled, FocusOnly},
        SavedGameModeState::{InGame, Off, On},
    };

    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/blackwidow-game-mode.synapse4")).unwrap();
    let sources: Vec<_> = (0..6)
        .map(|index| file.draft_blackwidow_v4_profile(index).unwrap().bundle)
        .collect();
    let modes: Vec<_> = sources
        .iter()
        .map(|bundle| {
            bundle
                .profile
                .imported_keyboards
                .values()
                .next()
                .unwrap()
                .game_mode()
                .unwrap()
        })
        .collect();
    assert_eq!(
        modes
            .iter()
            .map(|settings| settings.state)
            .collect::<Vec<_>>(),
        [Off, On, InGame, Off, InGame, On]
    );
    assert_eq!(modes[0].focus_only, None);
    assert_eq!(modes[3].focus_only, Some(true));
    assert_eq!(modes[3].super_key_disabled, Some(false));
    assert_eq!(modes[3].alt_tab_disabled, Some(true));
    assert_eq!(modes[3].alt_f4_disabled, Some(true));

    let first = sources.into_iter().next().unwrap();
    let profile = first.profile.id;
    let device = *first.profile.imported_keyboards.keys().next().unwrap();
    let mut workspace = Workspace::default();
    workspace
        .import_profile(first, ImportConflict::Reject)
        .unwrap();
    let change = |expected, changes| WorkspaceEdit::EditBlackWidowSettings {
        profile,
        device,
        expected: Vec::new(),
        assignments: Vec::new(),
        game_mode: Some(SavedGameModeEdit { expected, changes }),
        brightness: None,
        quick_effect: None,
    };
    for (before, after, edits) in [
        (0, 1, vec![Enabled(true), AltTab(true), AltF4(true)]),
        (1, 2, vec![FocusOnly(true)]),
        (2, 3, vec![Enabled(false)]),
        (3, 4, vec![Enabled(true)]),
        (4, 5, vec![FocusOnly(false)]),
    ] {
        workspace
            .edit(change(modes[before].clone(), edits))
            .unwrap();
        let current = &workspace.profiles[0].imported_keyboards[&device];
        assert_eq!(current.game_mode(), Some(modes[after].clone()));
        assert!(current.assignments().is_empty());
        assert!(workspace.profiles[0].devices.is_empty());
        let decoded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(decoded, workspace);
        workspace = decoded;
    }

    let before = workspace.clone();
    assert_eq!(
        workspace
            .edit(change(modes[0].clone(), vec![Enabled(true)]))
            .unwrap_err(),
        WorkspaceError::Conflict
    );
    assert_eq!(workspace, before);
}

#[test]
fn blackwidow_saved_edit_keeps_other_layers_and_rejects_stale_profile_state() {
    use razinux_core::workspace::{ImportedKeyboardProfile, SavedKeyboardAction};

    let file = Synapse4File::from_bytes(include_bytes!(
        "fixtures/blackwidow-saved-shortcuts.synapse4"
    ))
    .unwrap();
    let bundle = file.draft_blackwidow_v4_profile(0).unwrap().bundle;
    let profile = bundle.profile.id;
    let (&device, keyboard) = bundle.profile.imported_keyboards.iter().next().unwrap();
    let ImportedKeyboardProfile::BlackWidowV4 { assignments, .. } = keyboard else {
        unreachable!();
    };
    let original = assignments.clone();
    let game_mode = keyboard.game_mode();
    let brightness = keyboard.brightness();
    let quick_effect = keyboard.quick_effect();
    let mut edited = original.clone();
    let SavedKeyboardAction::Key { usage, .. } = &mut edited[0].action else {
        unreachable!();
    };
    *usage = 6;
    let mut workspace = Workspace::default();
    workspace
        .import_profile(bundle, ImportConflict::Reject)
        .unwrap();
    let edit = || WorkspaceEdit::EditBlackWidowSettings {
        profile,
        device,
        expected: original.clone(),
        assignments: edited.clone(),
        game_mode: None,
        brightness: None,
        quick_effect: None,
    };
    workspace.edit(edit()).unwrap();
    let restored = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(
        restored.profiles[0].imported_keyboards[&device],
        ImportedKeyboardProfile::BlackWidowV4 {
            assignments: edited.clone(),
            game_mode,
            brightness,
            quick_effect,
        }
    );
    let mut newer = restored.clone();
    assert_eq!(newer.edit(edit()).unwrap_err(), WorkspaceError::Conflict);
    assert_eq!(newer, restored);
    assert!(newer.profiles[0].devices.is_empty());
}

#[test]
fn blackwidow_import_keeps_standard_macro_links_on_both_layers() {
    use razinux_core::workspace::{
        MacroBindingPlayback as Playback, SavedKeyboardAction, SavedKeyboardLayer::*,
    };
    use std::num::NonZeroU32;

    let source = include_bytes!("fixtures/blackwidow-linked-macros.synapse4");
    let file = Synapse4File::from_bytes(source).unwrap();
    let import = file.draft_blackwidow_v4_profile(0).unwrap();
    assert_eq!(import.skipped_assignments, 0);
    let bundle = import.bundle;
    assert!(bundle.profile.devices.is_empty());
    let [item] = bundle.macros.as_slice() else {
        panic!("expected one shared macro")
    };
    assert_eq!(item.name, "Recorded keys");
    let item_id = item.id;
    let macro_links = |bundle: &ProfileBundle| {
        bundle
            .profile
            .imported_keyboards
            .values()
            .next()
            .unwrap()
            .assignments()
            .iter()
            .filter_map(|row| match row.action {
                SavedKeyboardAction::Macro { macro_id, playback } => {
                    Some((row.input_usage, row.layer, macro_id, playback))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        macro_links(&bundle),
        [
            (4, Base, item_id, Playback::Once),
            (
                4,
                Second,
                item_id,
                Playback::Repeat(NonZeroU32::new(4).unwrap())
            ),
            (8, Base, item_id, Playback::WhileHeld),
            (6, Second, item_id, Playback::Toggle),
            (7, Base, item_id, Playback::Queue),
        ]
    );
    let mut broken = bundle.clone();
    broken.macros.clear();
    assert!(broken.validate().is_err());
    let mut workspace = Workspace::default();
    let mut unrelated = item.clone();
    unrelated.name = "Existing macro with the imported ID".into();
    workspace
        .edit(WorkspaceEdit::PutMacro(unrelated.clone()))
        .unwrap();
    let profile = workspace
        .import_profile(bundle, ImportConflict::Reject)
        .unwrap();
    let restored = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    let exported = restored.export_profile(profile).unwrap();
    let [imported] = exported.macros.as_slice() else {
        panic!("expected only the referenced macro")
    };
    let imported_id = imported.id;
    assert_ne!(imported_id, item_id);
    let links = macro_links(&exported);
    assert_eq!(links.len(), 5);
    assert!(links.iter().all(|link| link.2 == imported_id));
    assert_eq!(
        decode_profile(&encode_profile(&exported).unwrap()).unwrap(),
        exported
    );
    let mut workspace = restored;
    let before = workspace.clone();
    assert_eq!(
        workspace
            .edit(WorkspaceEdit::DeleteMacro {
                id: imported_id,
                unassign: false
            })
            .unwrap_err(),
        WorkspaceError::InUse
    );
    assert_eq!(workspace, before);
    workspace
        .edit(WorkspaceEdit::DeleteMacro {
            id: imported_id,
            unassign: true,
        })
        .unwrap();
    assert_eq!(workspace.macros, [unrelated]);
    let remaining = workspace.export_profile(profile).unwrap();
    assert!(remaining.macros.is_empty());
    assert!(macro_links(&remaining).is_empty());
    let rows = remaining
        .profile
        .imported_keyboards
        .values()
        .next()
        .unwrap()
        .assignments();
    let [row] = rows else {
        panic!("expected the independent key mapping to remain")
    };
    assert_eq!(row.input_usage, 5);
    assert_eq!(
        row.action,
        SavedKeyboardAction::Key {
            usage: 74,
            modifiers: vec![],
            repeat_per_second: None
        }
    );
}

#[test]
fn blackwidow_import_skips_absent_macro_records_without_dropping_plain_keys() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/blackwidow-excluded-macros.synapse4");
    let file = Synapse4File::from_bytes(&fs::read(&fixture).unwrap()).unwrap();
    let import = file.draft_blackwidow_v4_profile(0).unwrap();
    assert_eq!(import.skipped_assignments, 5);
    let keyboard = import
        .bundle
        .profile
        .imported_keyboards
        .values()
        .next()
        .unwrap();
    assert_eq!(keyboard.assignments().len(), 1);
    assert_eq!(keyboard.assignments()[0].input_usage, 5);
    assert!(import.bundle.macros.is_empty());
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-blackwidow-v4")
        .arg(fixture)
        .arg("1")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "Skipped 5 key assignments\n"
    );
    let bundle = decode_profile(&output.stdout).unwrap();
    assert_eq!(
        bundle.profile.imported_keyboards.values().next(),
        Some(keyboard)
    );
    assert!(bundle.macros.is_empty());
}

#[test]
fn blackwidow_import_preserves_valid_links_when_one_playback_is_out_of_range() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/blackwidow-linked-macros.synapse4"))
            .unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!()
    };
    payload["mappings"][1]["macroGroup"]["repeatCount"] = "100".into();
    let import = file.draft_blackwidow_v4_profile(0).unwrap();
    assert_eq!(import.skipped_assignments, 1);
    assert_eq!(import.bundle.macros.len(), 1);
    let keyboard = import
        .bundle
        .profile
        .imported_keyboards
        .values()
        .next()
        .unwrap();
    assert_eq!(
        keyboard
            .assignments()
            .iter()
            .filter(|row| row.action.macro_id().is_some())
            .count(),
        4
    );
}

#[test]
fn huntsman_import_preserves_saved_pairs_and_all_mapping_entries() {
    use razinux_core::workspace::{ActuationPair, ImportedKeyboardProfile, SavedKeyboardLayer};

    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/huntsman-saved-actuation.synapse4"))
            .unwrap();
    let mut workspace = Workspace::default();
    for index in 0..2 {
        let draft = file.draft_huntsman_actuation_profile(index).unwrap();
        assert_eq!(
            draft.profile.name,
            ["Huntsman actuation edits", "Huntsman stock"][index],
        );
        assert!(draft.profile.devices.is_empty());
        assert!(draft.profile.imported_mice.is_empty());
        let Some(ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. }) =
            draft.profile.imported_keyboards.values().next()
        else {
            panic!("expected an unassigned Huntsman V3 Pro");
        };
        assert_eq!(
            actuation.profile.as_ref().unwrap(),
            &ActuationPair {
                actuation: serde_json::Number::from_f64(1.2).unwrap(),
                release: serde_json::Number::from_f64(1.2).unwrap(),
            }
        );
        assert_eq!(actuation.key_count(), [2, 0][index]);
        if index == 0 {
            use SavedKeyboardLayer::{Base, Second};
            let expected = [
                ("KEY_A", Base, 32760, 31122),
                ("KEY_A", Second, 32760, 31122),
                ("KEY_B", Base, 65520, 63882),
                ("KEY_B", Second, 65520, 63882),
            ];
            assert_eq!(actuation.keys.len(), expected.len());
            for (input_id, layer, pressed, released) in expected {
                let key = actuation
                    .keys
                    .iter()
                    .find(|key| key.input_id == input_id && key.layer == layer)
                    .unwrap();
                assert_eq!(
                    key.thresholds,
                    vec![
                        Some(ActuationPair {
                            actuation: pressed,
                            release: released,
                        });
                        2
                    ]
                );
            }
        } else {
            assert!(actuation.keys.is_empty());
        }
        let portable = decode_profile(&encode_profile(&draft).unwrap()).unwrap();
        assert_eq!(portable, draft);
        let id = workspace
            .import_profile(portable, ImportConflict::KeepBoth)
            .unwrap();
        let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reloaded.export_profile(id).unwrap(), draft);
    }
}

#[test]
fn huntsman_import_keeps_rapid_trigger_and_thresholds_on_both_layers() {
    use razinux_core::workspace::{ImportedKeyboardProfile, SavedKeyboardLayer};

    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/huntsman-saved-rapid-trigger.synapse4");
    let file = Synapse4File::from_bytes(&fs::read(&fixture).unwrap()).unwrap();
    let mut workspace = Workspace::default();
    for index in 0..2 {
        let draft = file.draft_huntsman_actuation_profile(index).unwrap();
        assert!(draft.profile.devices.is_empty());
        let Some(ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. }) =
            draft.profile.imported_keyboards.values().next()
        else {
            panic!("expected Huntsman V3 Pro profile");
        };
        assert_eq!(actuation.continuous_rapid_trigger, Some(index == 0));
        assert_eq!(actuation.rapid_trigger_key_count(), [2, 0][index]);
        if index == 0 {
            use SavedKeyboardLayer::{Base, Second};
            assert_eq!(actuation.key_count(), 2);
            let expected = [
                ("KEY_A", Base, 6, 4, true, 32760),
                ("KEY_A", Second, 6, 4, true, 32760),
                ("KEY_B", Base, 3, 3, false, 65520),
                ("KEY_B", Second, 3, 3, false, 65520),
            ];
            assert_eq!(actuation.keys.len(), expected.len());
            for (id, layer, press, release, split, threshold) in expected {
                let key = actuation
                    .keys
                    .iter()
                    .find(|key| key.input_id == id && key.layer == layer)
                    .unwrap();
                let rapid = key.rapid_trigger.as_ref().unwrap();
                assert_eq!(rapid.make_sensitivity.as_u64(), Some(press));
                assert_eq!(rapid.break_sensitivity.as_u64(), Some(release));
                assert_eq!(rapid.separate_release, Some(split));
                assert_eq!(rapid.continuous, None);
                assert_eq!(key.thresholds.len(), 2);
                assert!(key.thresholds.iter().all(|pair| {
                    pair.as_ref()
                        .is_some_and(|pair| pair.actuation == threshold)
                }));
            }
        }
        let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
            .arg("prepare-synapse4-huntsman-v3-pro")
            .arg(&fixture)
            .arg((index + 1).to_string())
            .output()
            .unwrap();
        assert!(output.status.success());
        let portable = decode_profile(&output.stdout).unwrap();
        assert_eq!(
            portable.profile.imported_keyboards.values().next(),
            draft.profile.imported_keyboards.values().next()
        );
        let id = workspace
            .import_profile(portable.clone(), ImportConflict::KeepBoth)
            .unwrap();
        let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reloaded.export_profile(id).unwrap(), portable);
    }
}

#[test]
fn saved_huntsman_stage_edits_match_synapse_and_preserve_other_settings() {
    use razinux_core::workspace::{
        ImportedKeyboardProfile, SavedKeyboardAction, SavedKeyboardLayer, SavedStageChange,
        SavedStageEdit,
    };

    let load = |bytes| {
        Synapse4File::from_bytes(bytes)
            .unwrap()
            .draft_huntsman_actuation_profile(0)
            .unwrap()
    };
    let before = load(include_bytes!(
        "fixtures/huntsman-staged-linked-macros.synapse4"
    ));
    let after = load(include_bytes!("fixtures/huntsman-edited-stages.synapse4"));
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(before, ImportConflict::KeepBoth)
        .unwrap();
    let previous = workspace.export_profile(profile).unwrap();
    let (device, keyboard) = previous.profile.imported_keyboards.iter().next().unwrap();
    let ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. } = keyboard else {
        unreachable!()
    };
    use SavedKeyboardAction::{Disabled, Key};
    use SavedKeyboardLayer::{Base, Second};
    let edits = [
        (
            Base,
            0,
            Key {
                usage: 6,
                modifiers: vec![],
                repeat_per_second: None,
            },
        ),
        (
            Base,
            1,
            Key {
                usage: 7,
                modifiers: vec![],
                repeat_per_second: None,
            },
        ),
        (Second, 0, Disabled),
    ]
    .into_iter()
    .map(|(layer, stage, action)| {
        let row = actuation
            .keys
            .iter()
            .find(|row| row.input_id == "KEY_A" && row.layer == layer)
            .unwrap();
        SavedStageEdit {
            input_id: row.input_id.clone(),
            layer,
            stage,
            expected: row.stage_assignments[stage].clone(),
            change: SavedStageChange::Assign(action),
        }
    })
    .collect::<Vec<_>>();
    let edit = |changes: Vec<_>| WorkspaceEdit::EditHuntsmanSettings {
        brightness: None,
        quick_effect: None,
        game_mode: None,
        snap_tap: None,
        profile,
        device: *device,
        changes: changes
            .into_iter()
            .map(razinux_core::workspace::SavedHuntsmanKeyEdit::Stage)
            .collect(),
        continuous_rapid_trigger: None,
    };
    let mut stale = edits[..2].to_vec();
    stale[1].expected = Some(Disabled);
    assert_eq!(
        workspace.edit(edit(stale)).unwrap_err(),
        WorkspaceError::Conflict
    );
    assert_eq!(workspace.export_profile(profile).unwrap(), previous);
    let mut duplicate = edits[..1].to_vec();
    duplicate.push(edits[0].clone());
    assert_eq!(
        workspace.edit(edit(duplicate)).unwrap_err(),
        WorkspaceError::Conflict
    );
    assert_eq!(workspace.export_profile(profile).unwrap(), previous);

    workspace.edit(edit(edits.clone())).unwrap();
    let actual = workspace.export_profile(profile).unwrap();
    assert_huntsman_saved_matches_reference(&actual, &after);
    assert_eq!(actual.macros.len(), 1);
    assert_eq!(actual.macros[0].name, "Deep key macro");
    assert_eq!(
        decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap(),
        actual
    );
    assert_eq!(
        workspace.edit(edit(edits)).unwrap_err(),
        WorkspaceError::Conflict
    );
}

fn assert_huntsman_saved_matches_reference(actual: &ProfileBundle, after: &ProfileBundle) {
    use razinux_core::workspace::{ImportedKeyboardProfile, SavedKeyboardAction};
    let mut expected = after
        .profile
        .imported_keyboards
        .values()
        .next()
        .unwrap()
        .clone();
    let ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. } = &mut expected else {
        unreachable!()
    };
    for key in &mut actuation.keys {
        for action in key.stage_assignments.iter_mut().flatten() {
            if let SavedKeyboardAction::Macro { macro_id, .. } = action {
                let name = &after
                    .macros
                    .iter()
                    .find(|item| item.id == *macro_id)
                    .unwrap()
                    .name;
                *macro_id = actual
                    .macros
                    .iter()
                    .find(|item| &item.name == name)
                    .unwrap()
                    .id;
            }
        }
    }
    assert_eq!(
        actual.profile.imported_keyboards.values().next().unwrap(),
        &expected
    );
}

#[test]
fn removing_saved_huntsman_deeper_stages_matches_synapse() {
    use SavedKeyboardLayer::{Base, Second};
    use razinux_core::workspace::{
        ImportedKeyboardProfile, SavedKeyboardLayer, SavedStageChange, SavedStageEdit,
    };

    let load = |bytes| {
        Synapse4File::from_bytes(bytes)
            .unwrap()
            .draft_huntsman_actuation_profile(0)
            .unwrap()
    };
    let before = load(include_bytes!(
        "fixtures/huntsman-before-stage-removal.synapse4"
    ));
    let after = load(include_bytes!(
        "fixtures/huntsman-removed-stage-linked.synapse4"
    ));
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(before, ImportConflict::KeepBoth)
        .unwrap();
    let previous = workspace.export_profile(profile).unwrap();
    let (device, keyboard) = previous.profile.imported_keyboards.iter().next().unwrap();
    let ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. } = keyboard else {
        unreachable!()
    };
    let edits = [(Base, "KEY_A"), (Base, "KEY_B"), (Second, "KEY_A")]
        .into_iter()
        .map(|(layer, input)| {
            let row = actuation
                .keys
                .iter()
                .find(|row| row.input_id == input && row.layer == layer)
                .unwrap();
            SavedStageEdit {
                input_id: input.into(),
                layer,
                stage: 1,
                expected: row.stage_assignments[1].clone(),
                change: SavedStageChange::RemoveDeeper {
                    expected: row.deeper_removal_threshold().unwrap().clone(),
                },
            }
        })
        .collect::<Vec<_>>();
    let edit = |changes: Vec<_>| WorkspaceEdit::EditHuntsmanSettings {
        brightness: None,
        quick_effect: None,
        game_mode: None,
        snap_tap: None,
        profile,
        device: *device,
        changes: changes
            .into_iter()
            .map(razinux_core::workspace::SavedHuntsmanKeyEdit::Stage)
            .collect(),
        continuous_rapid_trigger: None,
    };

    let mut stale = edits.clone();
    let SavedStageChange::RemoveDeeper { expected } = &mut stale[2].change else {
        unreachable!()
    };
    expected.actuation -= 1;
    assert_eq!(
        workspace.edit(edit(stale)).unwrap_err(),
        WorkspaceError::Conflict
    );
    assert_eq!(workspace.export_profile(profile).unwrap(), previous);

    workspace.edit(edit(edits.clone())).unwrap();
    let actual = workspace.export_profile(profile).unwrap();
    assert_huntsman_saved_matches_reference(&actual, &after);
    assert_eq!(actual.macros.len(), 2);
    assert_eq!(
        workspace.edit(edit(edits)).unwrap_err(),
        WorkspaceError::Missing
    );
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.export_profile(profile).unwrap(), actual);
}

#[test]
fn saved_huntsman_primary_defaults_match_synapse() {
    use SavedKeyboardLayer::{Base, Second};
    use razinux_core::workspace::{
        ImportedKeyboardProfile, SavedKeyboardAction, SavedKeyboardLayer, SavedStageChange,
        SavedStageEdit,
    };

    let load = |bytes| {
        Synapse4File::from_bytes(bytes)
            .unwrap()
            .draft_huntsman_actuation_profile(0)
            .unwrap()
    };
    let common = [
        ("KEY_A", Base),
        ("KEY_A", Second),
        ("KEY_B", Second),
        ("KEY_C", Base),
    ];
    let wide = [("KEY_B", Base), ("KEY_D", Base), ("KEY_E", Base)];
    let cases = [
        (
            load(include_bytes!(
                "fixtures/huntsman-before-stage-removal.synapse4"
            )),
            load(include_bytes!(
                "fixtures/huntsman-default-primary-linked.synapse4"
            )),
            common.as_slice(),
        ),
        (
            load(include_bytes!(
                "fixtures/huntsman-before-primary-reset-wide.synapse4"
            )),
            load(include_bytes!(
                "fixtures/huntsman-after-primary-reset-wide.synapse4"
            )),
            wide.as_slice(),
        ),
    ];
    for (before, after, targets) in cases {
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(before, ImportConflict::KeepBoth)
            .unwrap();
        let previous = workspace.export_profile(profile).unwrap();
        let (device, keyboard) = previous.profile.imported_keyboards.iter().next().unwrap();
        let ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. } = keyboard else {
            unreachable!()
        };
        let mut draft = actuation.keys.clone();
        let mut changes = Vec::new();
        for &(input, layer) in targets {
            let reset = SavedStageEdit::restore_default(&draft, input, layer).unwrap();
            assert_eq!(
                reset.resets_both_layers(),
                (input, layer) == ("KEY_B", Base)
            );
            // A draft may first change an output and then restore that same key.
            if (input, layer) == ("KEY_C", Base) {
                let mut assign = reset.clone();
                assign.change = SavedStageChange::Assign(SavedKeyboardAction::Key {
                    usage: 4,
                    modifiers: Vec::new(),
                    repeat_per_second: None,
                });
                assign.apply(&mut draft).unwrap();
                changes.push(assign);
            }
            let reset = SavedStageEdit::restore_default(&draft, input, layer).unwrap();
            reset.apply(&mut draft).unwrap();
            changes.push(reset);
        }
        let edit = |changes: Vec<_>| WorkspaceEdit::EditHuntsmanSettings {
            brightness: None,
            quick_effect: None,
            game_mode: None,
            snap_tap: None,
            profile,
            device: *device,
            changes: changes
                .into_iter()
                .map(razinux_core::workspace::SavedHuntsmanKeyEdit::Stage)
                .collect(),
            continuous_rapid_trigger: None,
        };
        let stale = vec![changes[0].clone(), changes[0].clone()];
        assert_eq!(
            workspace.edit(edit(stale)).unwrap_err(),
            WorkspaceError::Conflict
        );
        assert_eq!(workspace.export_profile(profile).unwrap(), previous);
        workspace.edit(edit(changes)).unwrap();
        let actual = workspace.export_profile(profile).unwrap();
        assert_huntsman_saved_matches_reference(&actual, &after);
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.export_profile(profile).unwrap(), actual);
    }
}

#[test]
fn first_saved_huntsman_assignments_match_synapse() {
    use SavedKeyboardLayer::{Base, Second};
    use razinux_core::workspace::{
        ImportedKeyboardProfile, SavedKeyboardAction, SavedKeyboardLayer, SavedStageChange,
        SavedStageEdit,
    };

    let load = |bytes| {
        Synapse4File::from_bytes(bytes)
            .unwrap()
            .draft_huntsman_actuation_profile(0)
            .unwrap()
    };
    let before = load(include_bytes!(
        "fixtures/huntsman-before-first-assignment.synapse4"
    ));
    let after = load(include_bytes!(
        "fixtures/huntsman-first-assignment-linked.synapse4"
    ));
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(before, ImportConflict::KeepBoth)
        .unwrap();
    let previous = workspace.export_profile(profile).unwrap();
    let (device, keyboard) = previous.profile.imported_keyboards.iter().next().unwrap();
    let ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. } = keyboard else {
        unreachable!()
    };
    let key = |usage| SavedKeyboardAction::Key {
        usage,
        modifiers: Vec::new(),
        repeat_per_second: None,
    };
    let targets = [
        ("KEY_H", Base, key(13)),
        ("KEY_F", Second, key(10)),
        ("KEY_A", Base, key(14)),
        ("KEY_D", Second, key(27)),
        ("KEY_E", Second, SavedKeyboardAction::Disabled),
    ];
    let mut draft = actuation.keys.clone();
    let edits = targets
        .into_iter()
        .map(|(input, layer, action)| {
            let edit = SavedStageEdit::assign_first(&draft, input, layer, action).unwrap();
            edit.apply(&mut draft).unwrap();
            edit
        })
        .collect::<Vec<_>>();
    let edit = |changes: Vec<_>| WorkspaceEdit::EditHuntsmanSettings {
        brightness: None,
        quick_effect: None,
        game_mode: None,
        snap_tap: None,
        profile,
        device: *device,
        changes: changes
            .into_iter()
            .map(razinux_core::workspace::SavedHuntsmanKeyEdit::Stage)
            .collect(),
        continuous_rapid_trigger: None,
    };
    assert!(SavedStageEdit::assign_first(&actuation.keys, "KEY_D", Base, key(27)).is_none());

    // A changed paired row invalidates creation, including earlier changes in the same save.
    let change_base = SavedStageEdit {
        input_id: "KEY_D".into(),
        layer: Base,
        stage: 0,
        expected: actuation
            .keys
            .iter()
            .find(|row| row.input_id == "KEY_D" && row.layer == Base)
            .unwrap()
            .stage_assignments[0]
            .clone(),
        change: SavedStageChange::Assign(key(5)),
    };
    let mut stale = vec![change_base];
    stale.extend(edits.clone());
    assert_eq!(
        workspace.edit(edit(stale)).unwrap_err(),
        WorkspaceError::Conflict
    );
    assert_eq!(workspace.export_profile(profile).unwrap(), previous);

    workspace.edit(edit(edits.clone())).unwrap();
    let actual = workspace.export_profile(profile).unwrap();
    assert_huntsman_saved_matches_reference(&actual, &after);
    assert_eq!(
        workspace.edit(edit(edits)).unwrap_err(),
        WorkspaceError::Conflict
    );
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.export_profile(profile).unwrap(), actual);
}

#[test]
fn new_saved_huntsman_deeper_stages_match_synapse() {
    use SavedKeyboardLayer::{Base, Second};
    use razinux_core::workspace::{
        ImportedKeyboardProfile, SavedKeyboardAction, SavedKeyboardLayer, SavedStageEdit,
    };

    let load = |bytes| {
        Synapse4File::from_bytes(bytes)
            .unwrap()
            .draft_huntsman_actuation_profile(0)
            .unwrap()
    };
    let before = load(include_bytes!(
        "fixtures/huntsman-before-deeper-assignment.synapse4"
    ));
    let after_add = load(include_bytes!(
        "fixtures/huntsman-new-deeper-linked.synapse4"
    ));
    let after_remove = load(include_bytes!(
        "fixtures/huntsman-after-implicit-deeper-removal.synapse4"
    ));
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(before, ImportConflict::KeepBoth)
        .unwrap();
    let previous = workspace.export_profile(profile).unwrap();
    let (device, keyboard) = previous.profile.imported_keyboards.iter().next().unwrap();
    let ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. } = keyboard else {
        unreachable!()
    };
    let key = |usage| SavedKeyboardAction::Key {
        usage,
        modifiers: Vec::new(),
        repeat_per_second: None,
    };
    let targets = [
        ("KEY_H", Base, key(13), false, false),
        ("KEY_F", Second, SavedKeyboardAction::Disabled, false, false),
        ("KEY_A", Second, key(10), true, false),
        ("KEY_P", Base, key(12), false, true),
        ("KEY_E", Second, key(26), false, false),
        ("KEY_N", Second, key(10), true, false),
    ];
    let mut draft = actuation.keys.clone();
    let mut adds = Vec::new();
    for (input, layer, action, clears_rapid, both_layers) in targets {
        let effects = SavedStageEdit::deeper_assignment_effects(&draft, input, layer).unwrap();
        assert_eq!(effects.clears_rapid_trigger, clears_rapid);
        assert_eq!(effects.adds_other_layer, both_layers);
        let update = SavedStageEdit::assign_deeper(&draft, input, layer, action).unwrap();
        update.apply(&mut draft).unwrap();
        adds.push(update);
    }
    assert!(SavedStageEdit::assign_deeper(&draft, "KEY_Z", Base, key(27)).is_none());
    assert!(SavedStageEdit::assign_deeper(&draft, "KEY_J", Base, key(14)).is_none());
    let edit = |changes: Vec<_>| WorkspaceEdit::EditHuntsmanSettings {
        brightness: None,
        quick_effect: None,
        game_mode: None,
        snap_tap: None,
        profile,
        device: *device,
        changes: changes
            .into_iter()
            .map(razinux_core::workspace::SavedHuntsmanKeyEdit::Stage)
            .collect(),
        continuous_rapid_trigger: None,
    };
    let paired = SavedStageEdit::assign_first(&actuation.keys, "KEY_P", Second, key(5)).unwrap();
    let mut stale = vec![paired];
    stale.extend(adds.clone());
    assert_eq!(
        workspace.edit(edit(stale)).unwrap_err(),
        WorkspaceError::Conflict
    );
    assert_eq!(workspace.export_profile(profile).unwrap(), previous);
    workspace.edit(edit(adds)).unwrap();
    let actual = workspace.export_profile(profile).unwrap();
    assert_huntsman_saved_matches_reference(&actual, &after_add);

    let mut removals = Vec::new();
    for input in ["KEY_A", "KEY_N", "KEY_P"] {
        let update = SavedStageEdit::remove_deeper(&draft, input, Second).unwrap();
        update.apply(&mut draft).unwrap();
        removals.push(update);
    }
    workspace.edit(edit(removals)).unwrap();
    let actual = workspace.export_profile(profile).unwrap();
    assert_huntsman_saved_matches_reference(&actual, &after_remove);
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.export_profile(profile).unwrap(), actual);
}

#[test]
fn saved_huntsman_actuation_edits_match_synapse() {
    use SavedKeyboardLayer::{Base, Second};
    use razinux_core::workspace::{ImportedKeyboardProfile, SavedKeyboardLayer, SavedStageEdit};

    let load = |bytes| {
        Synapse4File::from_bytes(bytes)
            .unwrap()
            .draft_huntsman_actuation_profile(0)
            .unwrap()
    };
    let before = load(include_bytes!(
        "fixtures/huntsman-before-actuation-edit.synapse4"
    ));
    let after = load(include_bytes!(
        "fixtures/huntsman-edited-actuation-linked.synapse4"
    ));
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(before, ImportConflict::KeepBoth)
        .unwrap();
    let previous = workspace.export_profile(profile).unwrap();
    let (device, keyboard) = previous.profile.imported_keyboards.iter().next().unwrap();
    let ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. } = keyboard else {
        unreachable!()
    };
    assert!(SavedStageEdit::actuation_control(&actuation.keys, "KEY_L", Base, 1).is_none());
    assert!(SavedStageEdit::set_actuation(&actuation.keys, "KEY_F", Second, 1, 10).is_none());
    let mut draft = actuation.keys.clone();
    let changes = [
        ("KEY_A", Second, 1, 24, false),
        ("KEY_F", Second, 1, 11, false),
        ("KEY_P", Second, 1, 28, false),
        ("KEY_M", Base, 1, 25, false),
        ("KEY_H", Base, 0, 29, false),
        ("KEY_H", Base, 0, 38, false),
        ("KEY_Z", Base, 0, 20, false),
        ("KEY_U", Base, 0, 15, false),
        ("KEY_E", Second, 0, 23, false),
        ("KEY_A", Second, 1, 22, true),
        ("KEY_P", Second, 0, 12, true),
    ]
    .into_iter()
    .map(|(input, layer, stage, tenths, clears)| {
        let control = SavedStageEdit::actuation_control(&draft, input, layer, stage).unwrap();
        assert_eq!(control.clears_deeper_at(tenths), clears);
        let change = SavedStageEdit::set_actuation(&draft, input, layer, stage, tenths).unwrap();
        change.apply(&mut draft).unwrap();
        change
    })
    .collect::<Vec<_>>();
    let edit = |changes: Vec<_>| WorkspaceEdit::EditHuntsmanSettings {
        brightness: None,
        quick_effect: None,
        game_mode: None,
        snap_tap: None,
        profile,
        device: *device,
        changes: changes
            .into_iter()
            .map(razinux_core::workspace::SavedHuntsmanKeyEdit::Stage)
            .collect(),
        continuous_rapid_trigger: None,
    };
    let paired = SavedStageEdit::set_actuation(&actuation.keys, "KEY_A", Base, 0, 19).unwrap();
    let mut stale = vec![paired];
    stale.extend(changes.clone());
    assert_eq!(
        workspace.edit(edit(stale)).unwrap_err(),
        WorkspaceError::Conflict
    );
    assert_eq!(workspace.export_profile(profile).unwrap(), previous);
    workspace.edit(edit(changes)).unwrap();
    let actual = workspace.export_profile(profile).unwrap();
    assert_huntsman_saved_matches_reference(&actual, &after);
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.export_profile(profile).unwrap(), actual);
}

#[test]
fn saved_huntsman_continuous_rapid_trigger_preserves_other_settings() {
    use razinux_core::workspace::{
        ImportedKeyboardProfile, SavedContinuousRapidTriggerEdit, SavedKeyboardLayer,
        SavedStageEdit,
    };

    let file = Synapse4File::from_bytes(include_bytes!(
        "fixtures/huntsman-before-actuation-edit.synapse4"
    ))
    .unwrap();
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(
            file.draft_huntsman_actuation_profile(0).unwrap(),
            ImportConflict::KeepBoth,
        )
        .unwrap();
    let previous = workspace.export_profile(profile).unwrap();
    let (&device, keyboard) = previous.profile.imported_keyboards.iter().next().unwrap();
    let ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. } = keyboard else {
        unreachable!()
    };
    assert_eq!(actuation.continuous_rapid_trigger, Some(true));
    let stage =
        SavedStageEdit::set_actuation(&actuation.keys, "KEY_A", SavedKeyboardLayer::Base, 0, 19)
            .unwrap();
    let edit = |expected, enabled, changes: Vec<_>| WorkspaceEdit::EditHuntsmanSettings {
        brightness: None,
        quick_effect: None,
        game_mode: None,
        snap_tap: None,
        profile,
        device,
        changes: changes
            .into_iter()
            .map(razinux_core::workspace::SavedHuntsmanKeyEdit::Stage)
            .collect(),
        continuous_rapid_trigger: Some(SavedContinuousRapidTriggerEdit { expected, enabled }),
    };
    assert_eq!(
        workspace.edit(edit(Some(true), false, vec![stage.clone(), stage.clone()])),
        Err(WorkspaceError::Conflict)
    );
    assert_eq!(workspace.export_profile(profile).unwrap(), previous);
    assert_eq!(
        workspace.edit(edit(Some(false), true, vec![stage.clone()])),
        Err(WorkspaceError::Conflict)
    );
    assert_eq!(workspace.export_profile(profile).unwrap(), previous);

    workspace.edit(edit(Some(true), false, vec![])).unwrap();
    let mut disabled = previous.clone();
    let Some(ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. }) =
        disabled.profile.imported_keyboards.get_mut(&device)
    else {
        unreachable!()
    };
    actuation.continuous_rapid_trigger = Some(false);
    assert_eq!(workspace.export_profile(profile).unwrap(), disabled);
    workspace = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(workspace.export_profile(profile).unwrap(), disabled);

    workspace
        .edit(edit(Some(false), true, vec![stage.clone()]))
        .unwrap();
    let mut both_edits = previous;
    let Some(ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. }) =
        both_edits.profile.imported_keyboards.get_mut(&device)
    else {
        unreachable!()
    };
    stage.apply(&mut actuation.keys).unwrap();
    assert_eq!(workspace.export_profile(profile).unwrap(), both_edits);
}

#[test]
fn huntsman_import_preserves_saved_game_mode_and_disabled_shortcuts() {
    use razinux_core::workspace::{ImportedKeyboardProfile, SavedGameMode, SavedGameModeState::*};

    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/huntsman-game-mode.synapse4")).unwrap();
    let mut workspace = Workspace::default();
    for (index, state, focus_only, super_key, other_shortcuts) in [
        (0, Off, None, false, false),
        (1, On, Some(false), true, true),
        (2, InGame, Some(true), true, true),
        (3, Off, Some(true), false, true),
    ] {
        let bundle = file.draft_huntsman_actuation_profile(index).unwrap();
        let id = workspace
            .import_profile(bundle, ImportConflict::Reject)
            .unwrap();
        let saved = workspace.export_profile(id).unwrap();
        assert!(saved.profile.devices.is_empty());
        let Some(ImportedKeyboardProfile::HuntsmanV3Pro { game_mode, .. }) =
            saved.profile.imported_keyboards.values().next()
        else {
            unreachable!();
        };
        assert_eq!(
            game_mode.clone(),
            Some(SavedGameMode {
                state,
                focus_only,
                super_key_disabled: Some(super_key),
                alt_tab_disabled: Some(other_shortcuts),
                alt_f4_disabled: Some(other_shortcuts),
                alt_space_disabled: None,
                custom_combinations: None,
            })
        );
        assert_eq!(
            decode_profile(&encode_profile(&saved).unwrap()).unwrap(),
            saved
        );
    }

    let Record::Decoded { payload, .. } = &mut file.profiles[2] else {
        unreachable!();
    };
    let saved = payload.as_object_mut().unwrap();
    for field in ["actuationPoint", "continuousRapidTrigger", "snapTap"] {
        saved.remove(field);
    }
    let only_game_mode = file.draft_huntsman_actuation_profile(2).unwrap();
    let Some(ImportedKeyboardProfile::HuntsmanV3Pro {
        actuation,
        game_mode,
        ..
    }) = only_game_mode.profile.imported_keyboards.values().next()
    else {
        unreachable!();
    };
    assert!(actuation.profile.is_none());
    assert_eq!(game_mode.as_ref().unwrap().state, InGame);

    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!();
    };
    payload["gamingMode"]["state"] = serde_json::json!(99);
    let unknown = file.draft_huntsman_actuation_profile(0).unwrap();
    assert!(matches!(
        unknown.profile.imported_keyboards.values().next(),
        Some(ImportedKeyboardProfile::HuntsmanV3Pro {
            game_mode: None,
            ..
        })
    ));
}

#[test]
fn saved_huntsman_game_mode_edits_match_synapse_after_reenabling() {
    use razinux_core::workspace::{
        ImportedKeyboardProfile, SavedGameModeEdit,
        SavedGameModeSetting::{AltF4, AltTab, Enabled, FocusOnly},
    };

    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/huntsman-game-mode.synapse4")).unwrap();
    let reference = Synapse4File::from_bytes(include_bytes!(
        "fixtures/huntsman-game-mode-reenabled.synapse4"
    ))
    .unwrap();
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(
            file.draft_huntsman_actuation_profile(0).unwrap(),
            ImportConflict::Reject,
        )
        .unwrap();
    let original = workspace.export_profile(profile).unwrap();
    let (&device, keyboard) = original
        .profile
        .imported_keyboards
        .first_key_value()
        .unwrap();
    let ImportedKeyboardProfile::HuntsmanV3Pro {
        game_mode: Some(stock),
        ..
    } = keyboard
    else {
        unreachable!()
    };
    let edit = |expected, changes| WorkspaceEdit::EditHuntsmanSettings {
        brightness: None,
        quick_effect: None,
        profile,
        device,
        changes: Vec::new(),
        continuous_rapid_trigger: None,
        snap_tap: None,
        game_mode: Some(SavedGameModeEdit { expected, changes }),
    };
    assert!(matches!(
        workspace.edit(edit(stock.clone(), vec![AltTab(true)])),
        Err(WorkspaceError::Invalid(_))
    ));
    assert_eq!(workspace.export_profile(profile).unwrap(), original);
    let steps = vec![
        Enabled(true),
        AltTab(true),
        AltF4(true),
        FocusOnly(true),
        Enabled(false),
    ];
    workspace.edit(edit(stock.clone(), steps)).unwrap();

    let off = workspace.export_profile(profile).unwrap();
    let off_reference = file.draft_huntsman_actuation_profile(3).unwrap();
    assert_huntsman_saved_matches_reference(&off, &off_reference);
    assert_eq!(
        workspace.edit(edit(stock.clone(), vec![Enabled(true)])),
        Err(WorkspaceError::Conflict)
    );
    let ImportedKeyboardProfile::HuntsmanV3Pro {
        game_mode: Some(saved_off),
        ..
    } = &off.profile.imported_keyboards[&device]
    else {
        unreachable!()
    };
    workspace
        .edit(edit(saved_off.clone(), vec![Enabled(true)]))
        .unwrap();
    let enabled = workspace.export_profile(profile).unwrap();
    assert_huntsman_saved_matches_reference(
        &enabled,
        &reference.draft_huntsman_actuation_profile(0).unwrap(),
    );
    let ImportedKeyboardProfile::HuntsmanV3Pro {
        game_mode: Some(saved_on),
        ..
    } = &enabled.profile.imported_keyboards[&device]
    else {
        unreachable!()
    };
    workspace
        .edit(edit(saved_on.clone(), vec![FocusOnly(false)]))
        .unwrap();
    let actual = workspace.export_profile(profile).unwrap();
    assert_huntsman_saved_matches_reference(
        &actual,
        &reference.draft_huntsman_actuation_profile(1).unwrap(),
    );
    assert_eq!(
        decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap(),
        actual
    );
}

#[test]
fn huntsman_stock_preset_matches_reference_without_binding_live_hardware() {
    let source =
        Synapse4File::from_bytes(include_bytes!("fixtures/huntsman-stock-us.synapse4")).unwrap();
    let mut workspace = Workspace::default();
    let mut entries = Vec::new();
    for (index, name) in ["First Huntsman preset", "Second Huntsman preset"]
        .into_iter()
        .enumerate()
    {
        let expected = source.draft_huntsman_actuation_profile(index).unwrap();
        let preset = ProfileBundle::huntsman_v3_pro_default_profile(name.into());
        assert_eq!(preset.profile.name, name);
        assert!(preset.profile.devices.is_empty());
        assert!(preset.macros.is_empty());
        let (&entry, actual) = preset.profile.imported_keyboards.first_key_value().unwrap();
        let reference = expected.profile.imported_keyboards.values().next().unwrap();
        assert_eq!(actual, reference);
        let id = workspace
            .import_profile(preset, ImportConflict::Reject)
            .unwrap();
        assert_eq!(
            workspace
                .export_profile(id)
                .unwrap()
                .profile
                .imported_keyboards[&entry],
            *reference
        );
        entries.push((id, entry));
    }
    assert_ne!(entries[0].0, entries[1].0);
    assert_ne!(entries[0].1, entries[1].1);
    assert_eq!(workspace.active_profile, Some(entries[0].0));
}

#[test]
fn saved_huntsman_snap_tap_edits_match_synapse_and_preserve_profile() {
    use razinux_core::workspace::{
        ImportedKeyboardProfile, SavedSnapTap, SavedSnapTapEdit,
        SavedSnapTapSetting::{Enabled, FirstKey, SecondKey},
    };

    let load = |bytes| {
        Synapse4File::from_bytes(bytes)
            .unwrap()
            .draft_huntsman_actuation_profile(0)
            .unwrap()
    };
    let before = load(include_bytes!(
        "fixtures/huntsman-before-actuation-edit.synapse4"
    ));
    let edited = load(include_bytes!("fixtures/huntsman-snap-tap-edited.synapse4"));
    let default_enabled = load(include_bytes!(
        "fixtures/huntsman-snap-tap-default-enabled.synapse4"
    ));
    for (has_saved_pair, reference) in [(true, edited), (false, default_enabled)] {
        let mut input = before.clone();
        let (&device, keyboard) = input.profile.imported_keyboards.iter_mut().next().unwrap();
        let ImportedKeyboardProfile::HuntsmanV3Pro { snap_tap, .. } = keyboard else {
            unreachable!()
        };
        if !has_saved_pair {
            *snap_tap = None;
        }
        let expected = snap_tap.clone();
        let pair = expected.clone().unwrap_or_default();
        assert!(!pair.enabled);
        assert!(pair.with_setting(FirstKey("KEY_C".into())).is_none());

        let mut next = pair.with_setting(Enabled(true)).unwrap();
        assert!(
            next.with_setting(FirstKey(next.second_key.clone()))
                .is_none()
        );
        assert!(next.with_setting(FirstKey("KEY_LEFT_GUI".into())).is_none());
        assert!(
            next.with_setting(SecondKey("KEY_APPLICATION".into()))
                .is_none()
        );
        if has_saved_pair {
            next = next
                .with_setting(FirstKey("KEY_C".into()))
                .unwrap()
                .with_setting(SecondKey("KEY_B".into()))
                .unwrap();
        }

        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(input, ImportConflict::KeepBoth)
            .unwrap();
        let before_edit = workspace.export_profile(profile).unwrap();
        let edit = |expected: Option<SavedSnapTap>, setting| WorkspaceEdit::EditHuntsmanSettings {
            brightness: None,
            quick_effect: None,
            game_mode: None,
            profile,
            device,
            changes: Vec::new(),
            continuous_rapid_trigger: None,
            snap_tap: Some(SavedSnapTapEdit { expected, setting }),
        };
        let mut invalid = next.clone();
        invalid.second_key = "KEY_APPLICATION".into();
        assert!(matches!(
            workspace.edit(edit(expected.clone(), invalid)),
            Err(WorkspaceError::Invalid(_))
        ));
        assert_eq!(workspace.export_profile(profile).unwrap(), before_edit);

        workspace
            .edit(edit(expected.clone(), next.clone()))
            .unwrap();
        let actual = workspace.export_profile(profile).unwrap();
        assert_huntsman_saved_matches_reference(&actual, &reference);
        assert_eq!(
            workspace.edit(edit(expected, next.clone())),
            Err(WorkspaceError::Conflict)
        );
        assert_eq!(workspace.export_profile(profile).unwrap(), actual);

        let disabled = next.with_setting(Enabled(false)).unwrap();
        workspace.edit(edit(Some(next), disabled.clone())).unwrap();
        let mut expected = actual;
        let ImportedKeyboardProfile::HuntsmanV3Pro { snap_tap, .. } = expected
            .profile
            .imported_keyboards
            .get_mut(&device)
            .unwrap()
        else {
            unreachable!()
        };
        *snap_tap = Some(disabled);
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.export_profile(profile).unwrap(), expected);
    }
}

#[test]
fn saved_huntsman_per_key_rapid_trigger_preserves_unrelated_assignments() {
    use razinux_core::workspace::{
        ImportedKeyboardProfile, SavedHuntsmanKeyEdit, SavedKeyRapidTriggerEdit,
        SavedKeyboardLayer::{Base, Second},
        SavedRapidTriggerSetting::{Enabled, Press, Release, SeparateRelease},
    };

    let load = |bytes| {
        Synapse4File::from_bytes(bytes)
            .unwrap()
            .draft_huntsman_actuation_profile(0)
            .unwrap()
    };
    let before = load(include_bytes!(
        "fixtures/huntsman-before-actuation-edit.synapse4"
    ));
    let mut reference = load(include_bytes!(
        "fixtures/huntsman-per-key-rapid-edited.synapse4"
    ));
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(before, ImportConflict::KeepBoth)
        .unwrap();
    let original = workspace.export_profile(profile).unwrap();
    let (&device, keyboard) = original.profile.imported_keyboards.iter().next().unwrap();
    let ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. } = keyboard else {
        unreachable!()
    };
    let mut keys = actuation.keys.clone();
    let edit = |changes| WorkspaceEdit::EditHuntsmanSettings {
        brightness: None,
        quick_effect: None,
        game_mode: None,
        snap_tap: None,
        profile,
        device,
        changes,
        continuous_rapid_trigger: None,
    };

    for input in [
        "KEY_B",
        "KEY_D",
        "KEY_E",
        "KEY_M",
        "KEY_N",
        "KEY_P",
        "KEY_INSERT",
    ] {
        assert!(
            SavedKeyRapidTriggerEdit::new(&keys, input, Base, Enabled(true)).is_none(),
            "{input}"
        );
    }
    let mut reversed = keys.clone();
    reversed.reverse();
    assert!(SavedKeyRapidTriggerEdit::new(&reversed, "KEY_A", Base, Enabled(true)).is_none());

    let mut edits = Vec::new();
    let mut stage = |keys: &mut Vec<_>, input, layer, change| {
        let action = SavedHuntsmanKeyEdit::RapidTrigger(
            SavedKeyRapidTriggerEdit::new(keys, input, layer, change).unwrap(),
        );
        action.apply(keys).unwrap();
        edits.push(action);
    };
    stage(&mut keys, "KEY_C", Base, Enabled(true));
    assert_eq!(keys.iter().filter(|row| row.input_id == "KEY_C").count(), 2);
    stage(&mut keys, "KEY_C", Second, Press(1));
    stage(&mut keys, "KEY_C", Second, SeparateRelease(true));
    stage(&mut keys, "KEY_C", Second, Release(10));
    let split = SavedKeyRapidTriggerEdit::settings(&keys, "KEY_C", Second).unwrap();
    assert_eq!(split.make_sensitivity.as_u64(), Some(1));
    assert_eq!(split.break_sensitivity.as_u64(), Some(10));
    stage(&mut keys, "KEY_C", Base, SeparateRelease(false));
    let joined = SavedKeyRapidTriggerEdit::settings(&keys, "KEY_C", Base).unwrap();
    assert_eq!(joined.make_sensitivity, joined.break_sensitivity);
    stage(&mut keys, "KEY_C", Base, Enabled(false));
    assert_eq!(keys, actuation.keys);

    stage(&mut keys, "KEY_Z", Base, Enabled(true));
    assert_eq!(keys.iter().filter(|row| row.input_id == "KEY_Z").count(), 1);
    stage(&mut keys, "KEY_Z", Base, Enabled(false));
    stage(&mut keys, "KEY_F", Second, Enabled(true));
    assert!(SavedKeyRapidTriggerEdit::settings(&keys, "KEY_F", Base).is_some());
    assert_eq!(keys.iter().filter(|row| row.input_id == "KEY_F").count(), 1);
    stage(&mut keys, "KEY_F", Second, Enabled(false));
    assert_eq!(keys, actuation.keys);

    stage(&mut keys, "KEY_A", Second, Enabled(true));
    stage(&mut keys, "KEY_A", Second, SeparateRelease(true));
    stage(&mut keys, "KEY_A", Second, Release(4));
    stage(&mut keys, "KEY_A", Base, Press(4));
    let mut conflicting = edits.clone();
    conflicting.push(edits[edits.len() - 2].clone());
    assert_eq!(
        workspace.edit(edit(conflicting)),
        Err(WorkspaceError::Conflict)
    );
    assert_eq!(workspace.export_profile(profile).unwrap(), original);

    workspace.edit(edit(edits)).unwrap();
    let saved = workspace.export_profile(profile).unwrap();
    let reference_keyboard = reference
        .profile
        .imported_keyboards
        .values_mut()
        .next()
        .unwrap();
    let ImportedKeyboardProfile::HuntsmanV3Pro {
        actuation: expected,
        ..
    } = reference_keyboard
    else {
        unreachable!()
    };
    // Synapse drops this Fn-only deeper mapping during its global row filter.
    let index = actuation
        .keys
        .iter()
        .position(|row| row.input_id == "KEY_N")
        .unwrap();
    assert!(!expected.keys.iter().any(|row| row.input_id == "KEY_N"));
    expected.keys.insert(index, actuation.keys[index].clone());
    assert_huntsman_saved_matches_reference(&saved, &reference);
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.export_profile(profile).unwrap(), saved);
}

#[test]
fn saved_huntsman_rapid_trigger_sync_matches_selected_and_full_us_exports() {
    use razinux_core::workspace::{
        ImportedKeyboardProfile, SavedHuntsmanKeyEdit, SavedKeyRapidTriggerEdit,
        SavedKeyboardLayer::{Base, Second},
        SavedRapidTriggerSetting, SavedRapidTriggerSyncEdit,
    };

    let load = |bytes| {
        Synapse4File::from_bytes(bytes)
            .unwrap()
            .draft_huntsman_actuation_profile(0)
            .unwrap()
    };
    let mut before = load(include_bytes!(
        "fixtures/huntsman-before-actuation-edit.synapse4"
    ));
    let selected_reference = load(include_bytes!(
        "fixtures/huntsman-rapid-sync-selected.synapse4"
    ));
    let mut all_reference = load(include_bytes!("fixtures/huntsman-rapid-sync-all.synapse4"));
    let (_, reference_keyboard) = selected_reference
        .profile
        .imported_keyboards
        .iter()
        .next()
        .unwrap();
    let ImportedKeyboardProfile::HuntsmanV3Pro {
        actuation: selected,
        ..
    } = reference_keyboard
    else {
        unreachable!()
    };
    let (&device, keyboard) = before.profile.imported_keyboards.iter_mut().next().unwrap();
    let ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. } = keyboard else {
        unreachable!()
    };
    let source = SavedKeyRapidTriggerEdit::settings(&selected.keys, "KEY_A", Base)
        .unwrap()
        .clone();
    assert_eq!(source.continuous, Some(false));
    actuation
        .keys
        .iter_mut()
        .find(|row| row.input_id == "KEY_A" && row.layer == Base)
        .unwrap()
        .rapid_trigger = Some(source);
    let independent_index = actuation
        .keys
        .iter()
        .position(|row| row.input_id == "KEY_N")
        .unwrap();
    let ImportedKeyboardProfile::HuntsmanV3Pro { actuation: all, .. } = all_reference
        .profile
        .imported_keyboards
        .values_mut()
        .next()
        .unwrap()
    else {
        unreachable!()
    };
    assert!(all.keys.iter().all(|row| row.input_id != "KEY_N"));
    all.keys
        .insert(independent_index, actuation.keys[independent_index].clone());
    let initial_keys = actuation.keys.clone();

    let run = |sync: Box<SavedRapidTriggerSyncEdit>, reference: &ProfileBundle| {
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(before.clone(), ImportConflict::KeepBoth)
            .unwrap();
        let edit = |change| WorkspaceEdit::EditHuntsmanSettings {
            brightness: None,
            quick_effect: None,
            game_mode: None,
            snap_tap: None,
            profile,
            device,
            changes: vec![change],
            continuous_rapid_trigger: None,
        };
        let mut changed_source = workspace.clone();
        let revision = SavedKeyRapidTriggerEdit::new(
            &initial_keys,
            "KEY_A",
            Base,
            SavedRapidTriggerSetting::Press(7),
        )
        .unwrap();
        changed_source
            .edit(edit(SavedHuntsmanKeyEdit::RapidTrigger(revision)))
            .unwrap();
        let changed = changed_source.export_profile(profile).unwrap();
        assert_eq!(
            changed_source.edit(edit(SavedHuntsmanKeyEdit::SyncRapidTrigger(sync.clone()))),
            Err(WorkspaceError::Conflict)
        );
        assert_eq!(changed_source.export_profile(profile).unwrap(), changed);

        workspace
            .edit(edit(SavedHuntsmanKeyEdit::SyncRapidTrigger(sync)))
            .unwrap();
        let actual = workspace.export_profile(profile).unwrap();
        assert_huntsman_saved_matches_reference(&actual, reference);
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reopened.export_profile(profile).unwrap(), actual);
    };
    assert!(SavedRapidTriggerSyncEdit::selected(&initial_keys, "KEY_A", Base, ["KEY_B"]).is_none());
    assert!(SavedRapidTriggerSyncEdit::selected(&initial_keys, "KEY_A", Base, ["KEY_A"]).is_none());
    assert!(SavedRapidTriggerSyncEdit::all_us_layout(&initial_keys, "KEY_C", Base).is_none());
    run(
        SavedRapidTriggerSyncEdit::selected(
            &initial_keys,
            "KEY_A",
            Second,
            ["KEY_A", "KEY_C", "KEY_C"],
        )
        .unwrap(),
        &selected_reference,
    );
    run(
        SavedRapidTriggerSyncEdit::all_us_layout(&initial_keys, "KEY_A", Base).unwrap(),
        &all_reference,
    );
}

#[test]
fn huntsman_import_keeps_staged_macro_links_when_the_record_is_included() {
    use razinux_core::workspace::{
        ImportedKeyboardProfile, MacroBindingPlayback, SavedKeyboardAction, SavedKeyboardLayer,
    };

    let all = [
        include_bytes!("fixtures/huntsman-staged-linked-macros.synapse4").as_slice(),
        include_bytes!("fixtures/huntsman-staged-partial-macros.synapse4").as_slice(),
        include_bytes!("fixtures/huntsman-staged-excluded-macros.synapse4").as_slice(),
    ];
    let mut before = None;
    for (index, bytes) in all.into_iter().enumerate() {
        let file = Synapse4File::from_bytes(bytes).unwrap();
        let import = file.draft_huntsman_profile_report(0).unwrap();
        let bundle = import.bundle;
        assert_eq!(bundle.macros.len(), [2, 1, 0][index]);
        assert_eq!(import.skipped_macro_assignments, [0, 2, 5][index]);
        assert!(bundle.profile.devices.is_empty());
        let Some(ImportedKeyboardProfile::HuntsmanV3Pro {
            actuation,
            snap_tap,
            ..
        }) = bundle.profile.imported_keyboards.values().next()
        else {
            panic!("expected a Huntsman profile");
        };
        let thresholds: Vec<_> = actuation
            .keys
            .iter()
            .map(|key| {
                (
                    key.input_id.clone(),
                    key.layer,
                    key.thresholds.clone(),
                    key.rapid_trigger.clone(),
                )
            })
            .collect();
        let expected = before.get_or_insert(thresholds.clone());
        assert_eq!(expected, &thresholds);
        assert!(!snap_tap.as_ref().unwrap().enabled);
        assert_eq!(actuation.continuous_rapid_trigger, Some(true));
        assert_eq!(
            actuation.keys[2].stage_assignments.iter().flatten().count(),
            2
        );

        let mut linked = Vec::new();
        for key in &actuation.keys {
            for (stage, action) in key.stage_assignments.iter().enumerate() {
                if let Some(SavedKeyboardAction::Macro { macro_id, playback }) = action {
                    let item = bundle
                        .macros
                        .iter()
                        .find(|item| item.id == *macro_id)
                        .unwrap();
                    linked.push((
                        key.input_id.as_str(),
                        key.layer,
                        stage,
                        item.name.as_str(),
                        *playback,
                    ));
                }
            }
        }
        use MacroBindingPlayback::{Once, Queue, Repeat, Toggle, WhileHeld};
        use SavedKeyboardLayer::{Base, Second};
        let expected = [
            ("KEY_A", Base, 0, "Recorded keys", Once),
            (
                "KEY_A",
                Base,
                1,
                "Recorded keys",
                Repeat(std::num::NonZeroU32::new(4).unwrap()),
            ),
            ("KEY_A", Second, 0, "Recorded keys", Queue),
            ("KEY_B", Second, 0, "Deep key macro", WhileHeld),
            ("KEY_C", Base, 0, "Deep key macro", Toggle),
        ];
        assert_eq!(linked, expected[..[5, 3, 0][index]]);
        assert_eq!(
            decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
            bundle
        );
    }
}

#[test]
fn huntsman_staged_macro_ids_follow_workspace_import_and_delete() {
    use razinux_core::workspace::{ImportedKeyboardProfile, WorkspaceEdit, WorkspaceError};

    let source = include_bytes!("fixtures/huntsman-staged-linked-macros.synapse4");
    let bundle = Synapse4File::from_bytes(source)
        .unwrap()
        .draft_huntsman_actuation_profile(0)
        .unwrap();
    let mut unrelated = bundle
        .macros
        .iter()
        .find(|item| item.name == "Recorded keys")
        .unwrap()
        .clone();
    unrelated.name = "Existing macro".into();
    let original = unrelated.id;
    let mut workspace = Workspace::default();
    workspace
        .edit(WorkspaceEdit::PutMacro(unrelated.clone()))
        .unwrap();
    let profile = workspace
        .import_profile(bundle, ImportConflict::KeepBoth)
        .unwrap();
    let exported = workspace.export_profile(profile).unwrap();
    assert!(workspace.macros.contains(&unrelated));
    let remapped = exported
        .macros
        .iter()
        .find(|item| item.name == "Recorded keys")
        .unwrap()
        .id;
    assert_ne!(original, remapped);
    let keyboard = exported.profile.imported_keyboards.values().next().unwrap();
    assert_eq!(keyboard.macro_ids().filter(|id| *id == remapped).count(), 3);
    assert_eq!(keyboard.macro_ids().count(), 5);
    assert_eq!(
        workspace
            .edit(WorkspaceEdit::DeleteMacro {
                id: remapped,
                unassign: false
            })
            .unwrap_err(),
        WorkspaceError::InUse
    );
    workspace
        .edit(WorkspaceEdit::DeleteMacro {
            id: remapped,
            unassign: true,
        })
        .unwrap();
    let restored = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    let exported = restored.export_profile(profile).unwrap();
    assert_eq!(exported.macros.len(), 1);
    assert_eq!(exported.macros[0].name, "Deep key macro");
    let Some(ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. }) =
        exported.profile.imported_keyboards.values().next()
    else {
        panic!("expected a Huntsman profile");
    };
    assert_eq!(actuation.keys.len(), 5);
    assert!(actuation.keys[0].stage_assignments.is_empty());
    assert!(actuation.keys[1].stage_assignments.is_empty());
    assert_eq!(actuation.keys[0].thresholds.len(), 2);
    assert_eq!(
        actuation.keys[2].stage_assignments.iter().flatten().count(),
        2
    );
}

#[test]
fn huntsman_import_preserves_actuation_stage_assignments_on_each_layer() {
    use razinux_core::workspace::{
        ImportedKeyboardProfile, SavedKeyboardAction, SavedKeyboardLayer,
    };

    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/huntsman-saved-key-assignments.synapse4");
    let file = Synapse4File::from_bytes(&fs::read(&fixture).unwrap()).unwrap();
    let draft = file.draft_huntsman_actuation_profile(0).unwrap();
    assert!(draft.profile.devices.is_empty());
    let Some(ImportedKeyboardProfile::HuntsmanV3Pro {
        actuation,
        snap_tap,
        ..
    }) = draft.profile.imported_keyboards.values().next()
    else {
        panic!("expected a Huntsman profile");
    };
    use SavedKeyboardLayer::{Base, Second};
    let stages = |key, layer| {
        actuation
            .keys
            .iter()
            .find(|row| row.input_id == key && row.layer == layer)
            .unwrap()
    };
    let output = |usage, modifiers, repeat_per_second| {
        Some(SavedKeyboardAction::Key {
            usage,
            modifiers,
            repeat_per_second,
        })
    };
    let base_a = stages("KEY_A", Base);
    let second_a = stages("KEY_A", Second);
    let base_b = stages("KEY_B", Base);
    let second_b = stages("KEY_B", Second);
    assert_eq!(
        base_a.stage_assignments,
        [output(5, vec![228, 225], Some(13)), None]
    );
    assert_eq!(
        second_a.stage_assignments,
        [Some(SavedKeyboardAction::Disabled), None]
    );
    assert_eq!(
        base_b.stage_assignments,
        [output(74, vec![], None), output(58, vec![230], None)]
    );
    assert!(second_b.stage_assignments.is_empty());
    let thresholds = |key: &razinux_core::workspace::SavedKeyActuation| {
        key.thresholds
            .iter()
            .map(|value| {
                let pair = value.as_ref().unwrap();
                (pair.actuation, pair.release)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(thresholds(base_a), [(32760, 31122), (19656, 18018)]);
    assert_eq!(thresholds(second_a), thresholds(base_a));
    assert_eq!(thresholds(base_b), [(32760, 31122), (49140, 47502)]);
    assert_eq!(thresholds(second_b), [(32760, 31122), (65520, 63882)]);
    assert_eq!(
        base_a
            .rapid_trigger
            .as_ref()
            .unwrap()
            .make_sensitivity
            .as_u64(),
        Some(6)
    );
    assert!(base_b.rapid_trigger.is_none());
    assert_eq!(
        second_b
            .rapid_trigger
            .as_ref()
            .unwrap()
            .make_sensitivity
            .as_u64(),
        Some(3)
    );
    assert_eq!(actuation.continuous_rapid_trigger, Some(true));
    assert_eq!(actuation.assignment_count(), 4);
    assert!(!snap_tap.as_ref().unwrap().enabled);

    let cli = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-huntsman-v3-pro")
        .arg(&fixture)
        .arg("1")
        .output()
        .unwrap();
    assert!(cli.status.success());
    let portable = decode_profile(&cli.stdout).unwrap();
    assert_eq!(
        portable.profile.imported_keyboards.values().next(),
        draft.profile.imported_keyboards.values().next()
    );
    let mut workspace = Workspace::default();
    let id = workspace
        .import_profile(portable.clone(), ImportConflict::KeepBoth)
        .unwrap();
    let restored = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(restored.export_profile(id).unwrap(), portable);
}

#[test]
fn huntsman_stage_assignment_slots_allow_an_unmapped_primary_but_reject_invalid_actions() {
    use razinux_core::workspace::{ImportedKeyboardProfile, SavedKeyboardAction};
    use serde_json::json;

    let data = include_bytes!("fixtures/huntsman-saved-key-assignments.synapse4");
    let mut file = Synapse4File::from_bytes(data).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!()
    };
    payload["mappings"][2]["mapping"][0]["outputType"] = json!("unsupportedFixtureAction");
    let mut draft = file.draft_huntsman_actuation_profile(0).unwrap();
    let Some(ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. }) =
        draft.profile.imported_keyboards.values_mut().next()
    else {
        unreachable!()
    };
    let key = &mut actuation.keys[2];
    assert!(matches!(
        key.stage_assignments.as_slice(),
        [None, Some(SavedKeyboardAction::Key { usage: 58, .. })]
    ));
    key.stage_assignments.pop();
    assert!(draft.validate().is_err());

    let mut file = Synapse4File::from_bytes(data).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!()
    };
    payload["mappings"][0]["mapping"][0]["keyboardGroup"]["turboMode"]["keysPerSecond"] = json!(21);
    assert!(
        file.draft_huntsman_actuation_profile(0)
            .unwrap_err()
            .to_string()
            .contains("Invalid saved key repeat rate")
    );
}

#[test]
fn huntsman_import_preserves_the_saved_snap_tap_pair() {
    use razinux_core::workspace::{ImportedKeyboardProfile, SavedSnapTapMode};

    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/huntsman-saved-snap-tap.synapse4"))
            .unwrap();
    let mut workspace = Workspace::default();
    for (index, enabled, first, second, mode) in [
        (0, true, "KEY_C", "KEY_B", Some(SavedSnapTapMode::LastInput)),
        (
            1,
            false,
            "KEY_C",
            "KEY_B",
            Some(SavedSnapTapMode::LastInput),
        ),
        (2, false, "KEY_A", "KEY_D", None),
    ] {
        let draft = file.draft_huntsman_actuation_profile(index).unwrap();
        assert!(draft.profile.devices.is_empty());
        let Some(ImportedKeyboardProfile::HuntsmanV3Pro {
            snap_tap: Some(snap_tap),
            actuation,
            ..
        }) = draft.profile.imported_keyboards.values().next()
        else {
            panic!("expected a Huntsman profile with Snap Tap");
        };
        assert_eq!(snap_tap.enabled, enabled);
        assert_eq!(snap_tap.first_key, first);
        assert_eq!(snap_tap.second_key, second);
        assert_eq!(snap_tap.id, 1);
        assert_eq!(snap_tap.mode, mode);
        assert_eq!(actuation.continuous_rapid_trigger, Some(false));
        assert!(actuation.profile.is_some());

        let portable = decode_profile(&encode_profile(&draft).unwrap()).unwrap();
        assert_eq!(portable, draft);
        let id = workspace
            .import_profile(portable, ImportConflict::KeepBoth)
            .unwrap();
        let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reloaded.export_profile(id).unwrap(), draft);
    }
}

#[test]
fn huntsman_import_validates_snap_tap_without_requiring_actuation() {
    use razinux_core::workspace::ImportedKeyboardProfile;
    use serde_json::json;

    let source = include_bytes!("fixtures/huntsman-saved-snap-tap.synapse4");
    let mut file = Synapse4File::from_bytes(source).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!()
    };
    let snap_tap = payload["snapTap"].clone();
    let base = payload.as_object_mut().unwrap();
    base.remove("actuationPoint");
    base.remove("continuousRapidTrigger");
    let draft = file.draft_huntsman_actuation_profile(0).unwrap();
    assert!(matches!(
        draft.profile.imported_keyboards.values().next(),
        Some(ImportedKeyboardProfile::HuntsmanV3Pro { snap_tap: Some(_), actuation, .. })
            if actuation.profile.is_none() && actuation.keys.is_empty()
    ));

    for (field, invalid) in [
        ("isEnabled", json!("true")),
        ("keyList", json!([])),
        (
            "keyList",
            json!([snap_tap["keyList"][0], snap_tap["keyList"][0]]),
        ),
        ("keyList", json!([{"key1":"KEY_C","key2":"KEY_C","id":1}])),
        ("keyList", json!([{"key1":"KEY_C","key2":"KEY_B","id":0}])),
        (
            "keyList",
            json!([{"key1":"KEY_C","key2":"KEY_B","id":1,"mode":"UNKNOWN"}]),
        ),
    ] {
        let mut file = Synapse4File::from_bytes(source).unwrap();
        let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
            unreachable!()
        };
        payload["snapTap"][field] = invalid;
        assert!(
            file.draft_huntsman_actuation_profile(0)
                .unwrap_err()
                .to_string()
                .contains("Snap Tap")
        );
    }

    let mut file = Synapse4File::from_bytes(source).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!()
    };
    payload.as_object_mut().unwrap().remove("snapTap");
    let draft = file.draft_huntsman_actuation_profile(0).unwrap();
    assert!(matches!(
        draft.profile.imported_keyboards.values().next(),
        Some(ImportedKeyboardProfile::HuntsmanV3Pro { snap_tap: None, .. })
    ));
}

#[test]
fn huntsman_import_checks_rapid_trigger_settings_and_accepts_absent_fields() {
    let source = include_bytes!("fixtures/huntsman-saved-rapid-trigger.synapse4");
    let mut file = Synapse4File::from_bytes(source).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!()
    };
    payload
        .as_object_mut()
        .unwrap()
        .remove("continuousRapidTrigger");
    for row in payload["mappings"].as_array_mut().unwrap() {
        row["mapping"][0]
            .as_object_mut()
            .unwrap()
            .remove("rapidTrigger");
    }
    let previous = file.draft_huntsman_actuation_profile(0).unwrap();
    let Some(razinux_core::workspace::ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. }) =
        previous.profile.imported_keyboards.values().next()
    else {
        unreachable!()
    };
    assert_eq!(actuation.continuous_rapid_trigger, None);
    assert_eq!(actuation.key_count(), 2);
    assert_eq!(actuation.rapid_trigger_key_count(), 0);

    for invalid in [
        serde_json::json!(0),
        serde_json::json!(11),
        serde_json::json!("6"),
    ] {
        let mut file = Synapse4File::from_bytes(source).unwrap();
        let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
            unreachable!()
        };
        payload["mappings"][0]["mapping"][0]["rapidTrigger"]["makeSensitivity"] = invalid;
        assert!(
            file.draft_huntsman_actuation_profile(0)
                .unwrap_err()
                .to_string()
                .contains("Keyboard mapping row 1")
        );
    }
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!()
    };
    payload["continuousRapidTrigger"] = "true".into();
    assert!(
        file.draft_huntsman_actuation_profile(0)
            .unwrap_err()
            .to_string()
            .contains("Continuous Rapid Trigger")
    );
}

#[test]
fn huntsman_import_keeps_mapping_positions_and_rejects_bad_thresholds() {
    let bad =
        Synapse4File::from_bytes(include_bytes!("fixtures/huntsman-actuation.synapse4")).unwrap();
    assert!(
        bad.draft_huntsman_actuation_profile(0)
            .unwrap_err()
            .to_string()
            .contains("Invalid raw keyboard threshold")
    );
    assert!(bad.draft_huntsman_actuation_profile(1).is_err());

    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/huntsman-saved-actuation.synapse4"))
            .unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!();
    };
    payload["mappings"][0]["mapping"][0]
        .as_object_mut()
        .unwrap()
        .remove("actuationPoint");
    let draft = file.draft_huntsman_actuation_profile(0).unwrap();
    let Some(razinux_core::workspace::ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. }) =
        draft.profile.imported_keyboards.values().next()
    else {
        panic!("expected an unassigned Huntsman V3 Pro");
    };
    let key = &actuation.keys[0];
    assert!(key.thresholds[0].is_none());
    assert_eq!(key.thresholds[1].as_ref().unwrap().actuation, 32760);

    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        unreachable!();
    };
    let rows = payload["mappings"].as_array_mut().unwrap();
    rows.push(rows[0].clone());
    assert!(file.draft_huntsman_actuation_profile(0).is_err());
}

#[test]
fn huntsman_prepare_cli_exports_an_editable_saved_profile() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/huntsman-saved-actuation.synapse4");
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-huntsman-v3-pro")
        .arg(fixture)
        .arg("1")
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let mut draft = decode_profile(&output.stdout).unwrap();
    let Some(razinux_core::workspace::ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. }) =
        draft.profile.imported_keyboards.values_mut().next()
    else {
        panic!("expected an unassigned Huntsman V3 Pro");
    };
    actuation.keys[0].thresholds[1].as_mut().unwrap().actuation = 32000;
    let edited = decode_profile(&encode_profile(&draft).unwrap()).unwrap();
    let mut workspace = Workspace::default();
    let id = workspace
        .import_profile(edited, ImportConflict::Reject)
        .unwrap();
    assert_eq!(workspace.export_profile(id).unwrap(), draft);
}

#[test]
fn huntsman_inspection_refuses_another_product() {
    let file = Synapse4File::from_bytes(include_bytes!("fixtures/naga-profile-reference.synapse4"))
        .unwrap();
    assert_eq!(
        file.inspect_huntsman_actuation().unwrap_err().kind(),
        std::io::ErrorKind::InvalidInput
    );
}

#[test]
fn one_bad_record_does_not_hide_the_rest_of_the_file() {
    let mut envelope: Value =
        serde_json::from_str(include_str!("fixtures/naga-profile-reference.synapse4")).unwrap();
    envelope["profiles"][0]["payload"] = envelope["profiles"][1]["payload"].clone();
    envelope["macros"][0] = Value::Null;
    let parsed = Synapse4File::from_bytes(&serde_json::to_vec(&envelope).unwrap()).unwrap();
    assert!(matches!(
        &parsed.profiles[..],
        [
            Record::Rejected {
                reason: Rejection::ChecksumMismatch,
                ..
            },
            Record::Decoded { .. }
        ]
    ));
    assert!(matches!(
        &parsed.macros[..],
        [
            Record::Rejected {
                reason: Rejection::InvalidFields,
                ..
            },
            Record::Decoded { .. }
        ]
    ));
}

fn naga_template() -> ProfileBundle {
    let mock = MockBackend::new();
    let mut profile = mock.profiles()[0].clone();
    profile
        .device_names
        .insert(MOUSE_ID, "Razer Naga Pro".into());
    ProfileBundle {
        profile,
        macros: mock.macros().to_vec(),
    }
}

#[test]
fn cli_imports_without_a_template_and_retains_macro_links_in_profile_round_trips() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(LINKED_MACRO_FIXTURE);
    let result = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-naga")
        .arg(source)
        .arg("1")
        .arg("--with-macros")
        .output()
        .unwrap();
    assert!(result.status.success(), "{:?}", result.stderr);
    let bundle = decode_profile(&result.stdout).unwrap();
    assert!(bundle.profile.devices.is_empty());
    assert!(bundle.profile.device_names.is_empty());
    let [(device, settings)] = bundle
        .profile
        .imported_mice
        .iter()
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    assert_eq!(settings.model, "Razer Naga Pro");
    assert_eq!(
        settings.sensitivity.as_ref().unwrap().stages
            [settings.sensitivity.as_ref().unwrap().active],
        [1600, 1650]
    );
    assert_eq!(settings.polling_hz, Some(500));
    assert_eq!(bundle.macros.len(), 1);
    let bindings = &bundle.profile.mouse_macros[device];
    assert_eq!(bindings.len(), 4);
    assert!(
        bindings
            .iter()
            .all(|binding| binding.macro_id == bundle.macros[0].id)
    );

    let mut workspace = Workspace::default();
    let id = workspace
        .import_profile(bundle.clone(), ImportConflict::KeepBoth)
        .unwrap();
    assert_eq!(workspace.export_profile(id).unwrap(), bundle);
    assert_eq!(workspace.active_profile, Some(id));
    let target = NagaIdentityKey([0xa3; 32]);
    workspace
        .edit(WorkspaceEdit::AssignImportedNaga {
            profile: id,
            entry: *device,
            target,
        })
        .unwrap();
    let saved = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(saved.profiles[0].imported_mice[device].target, Some(target));
    assert_eq!(saved.profiles[0].mouse_macros[device], *bindings);
    assert_eq!(workspace.export_profile(id).unwrap(), bundle);

    let mut supplied_target = bundle.clone();
    supplied_target
        .profile
        .imported_mice
        .get_mut(device)
        .unwrap()
        .target = Some(target);
    let mut received = Workspace::default();
    received
        .import_profile(supplied_target, ImportConflict::Reject)
        .unwrap();
    assert_eq!(received.profiles[0].imported_mice[device].target, None);

    let mut ambiguous = saved;
    let second_entry = DeviceId::new_v4();
    ambiguous.profiles[0]
        .imported_mice
        .insert(second_entry, settings.clone());
    let original = ambiguous.clone();
    assert_eq!(
        ambiguous.edit(WorkspaceEdit::AssignImportedNaga {
            profile: id,
            entry: second_entry,
            target,
        }),
        Err(WorkspaceError::Conflict)
    );
    assert_eq!(ambiguous, original);
    let copy = workspace
        .edit(WorkspaceEdit::DuplicateProfile {
            id,
            name: "Copy".into(),
        })
        .unwrap()
        .profile
        .unwrap();
    assert_eq!(
        workspace
            .export_profile(copy)
            .unwrap()
            .profile
            .imported_mice,
        bundle.profile.imported_mice
    );
    workspace
        .edit(WorkspaceEdit::DeleteMacro {
            id: bundle.macros[0].id,
            unassign: true,
        })
        .unwrap();
    assert!(
        workspace
            .profiles
            .iter()
            .all(|profile| profile.mouse_macros.is_empty())
    );
}

#[test]
fn cli_preserves_linked_macro_across_sideplates_layers_and_profile_edits() {
    let template = naga_template();
    let original = encode_profile(&template).unwrap();
    let root = std::env::temp_dir().join(format!("rz-profile-{}", DeviceId::new_v4()));
    fs::create_dir(&root).unwrap();
    let template_path = root.join("template.json");
    fs::write(&template_path, &original).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(LINKED_MACRO_FIXTURE);
    let result = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-naga")
        .arg(source)
        .arg("1")
        .arg(&template_path)
        .arg(MOUSE_ID.to_string())
        .arg("--with-macros")
        .output()
        .unwrap();
    assert_eq!(fs::read(&template_path).unwrap(), original);
    fs::remove_dir_all(root).unwrap();
    assert!(result.status.success(), "{:?}", result.stderr);

    let draft = decode_profile(&result.stdout).unwrap();
    assert_eq!(draft.profile.name, "Linked sideplates");
    assert_eq!(draft.macros.len(), template.macros.len() + 1);
    let macro_data = draft.macros.last().unwrap();
    assert_eq!(macro_data.name, "Recorded keys");
    let side = |plate| MouseBindingInput::Side { plate, position: 1 };
    let bindings = &draft.profile.mouse_macros[&MOUSE_ID];
    assert_eq!(bindings.len(), 4);
    assert!(
        bindings
            .iter()
            .all(|binding| binding.macro_id == macro_data.id)
    );
    assert_eq!(
        bindings
            .iter()
            .map(|binding| (binding.input, binding.layer, binding.playback))
            .collect::<Vec<_>>(),
        [
            (
                MouseBindingInput::WheelClick,
                MouseButtonLayer::Base,
                MouseMacroPlayback::Once
            ),
            (
                side(MouseSideplate::TwoButtons),
                MouseButtonLayer::Second,
                MouseMacroPlayback::Toggle
            ),
            (
                side(MouseSideplate::SixButtons),
                MouseButtonLayer::Base,
                MouseMacroPlayback::WhileHeld
            ),
            (
                side(MouseSideplate::TwelveButtons),
                MouseButtonLayer::Second,
                MouseMacroPlayback::Repeat(7.try_into().unwrap())
            )
        ]
    );

    let mut conflicting = macro_data.clone();
    conflicting.name = "Conflicting local macro".into();
    let mut workspace = Workspace {
        macros: vec![conflicting.clone()],
        ..Default::default()
    };
    let id = workspace
        .import_profile(draft.clone(), ImportConflict::KeepBoth)
        .unwrap();
    let exported = workspace.export_profile(id).unwrap();
    let linked = exported
        .macros
        .iter()
        .find(|m| m.name == "Recorded keys")
        .unwrap();
    assert_ne!(linked.id, conflicting.id);
    assert!(
        exported.profile.mouse_macros[&MOUSE_ID]
            .iter()
            .all(|binding| binding.macro_id == linked.id)
    );
    assert_eq!(
        workspace.edit(WorkspaceEdit::DeleteMacro {
            id: linked.id,
            unassign: false
        }),
        Err(WorkspaceError::InUse)
    );
    workspace
        .edit(WorkspaceEdit::DeleteMacro {
            id: linked.id,
            unassign: true,
        })
        .unwrap();
    assert!(
        workspace
            .export_profile(id)
            .unwrap()
            .profile
            .mouse_macros
            .is_empty()
    );
    assert!(workspace.macros.contains(&conflicting));
}

#[test]
fn linked_import_rejects_missing_ambiguous_and_misplaced_links() {
    let read =
        || Synapse4File::from_bytes(include_bytes!("fixtures/naga-linked-macro.synapse4")).unwrap();
    let mut file = read();
    file.macros.clear();
    let prepare = |file: &Synapse4File| {
        file.draft_naga_wired_profile_with_macros(0, MOUSE_ID, naga_template())
            .unwrap_err()
            .to_string()
    };
    assert!(prepare(&file).contains("No decoded macro record"));
    assert!(
        file.draft_naga_wired_profile(0, MOUSE_ID, naga_template())
            .is_ok()
    );

    let mut file = read();
    let Record::Decoded { name, .. } = &mut file.macros[1] else {
        panic!("record rejected")
    };
    *name = "Another macro under the same GUID".into();
    assert!(prepare(&file).contains("Conflicting macro records"));

    let mut file = read();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("record rejected")
    };
    payload["sidePanelMappings"]["6ButtonSide"][0]["inputID"] = Value::from("SPAD_NUM_1");
    assert!(prepare(&file).contains("Unknown mouse macro input SPAD_NUM_1"));
}

#[test]
fn cli_prepares_a_native_import_with_the_active_stage_and_wired_rate() {
    let template = naga_template();
    let original = encode_profile(&template).unwrap();
    let root = std::env::temp_dir().join(format!("rz-profile-{}", DeviceId::new_v4()));
    fs::create_dir(&root).unwrap();
    let template_path = root.join("template.json");
    fs::write(&template_path, &original).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(PERFORMANCE_FIXTURE);
    let result = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-naga")
        .arg(source)
        .arg("2")
        .arg(&template_path)
        .arg(MOUSE_ID.to_string())
        .output();
    let after = fs::read(&template_path).unwrap();
    fs::remove_file(template_path).unwrap();
    fs::remove_dir(root).unwrap();
    let result = result.unwrap();
    assert!(result.status.success(), "{:?}", result.stderr);
    assert_eq!(after, original);

    let draft = decode_profile(&result.stdout).unwrap();
    assert_eq!(draft.profile.name, "Independent axes");
    assert_ne!(draft.profile.id, template.profile.id);
    let DeviceSettings::Mouse(settings) = &draft.profile.devices[&MOUSE_ID] else {
        panic!("expected a mouse template");
    };
    assert_eq!(settings.polling_hz, 500);
    assert_eq!(settings.sensitivity.active, 2);
    assert!(settings.sensitivity.separate_xy);
    assert_eq!(settings.sensitivity.stages[2], [1600, 1650]);

    let mut expected = template;
    expected.profile.id = draft.profile.id;
    expected.profile.name.clone_from(&draft.profile.name);
    let Some(DeviceSettings::Mouse(mouse)) = expected.profile.devices.get_mut(&MOUSE_ID) else {
        panic!("expected a mouse template");
    };
    mouse.polling_hz = 500;
    mouse.sensitivity = settings.sensitivity.clone();
    assert_eq!(draft, expected);

    let mut workspace = Workspace::default();
    let id = workspace
        .import_profile(draft, ImportConflict::KeepBoth)
        .unwrap();
    assert_eq!(workspace.profiles[0].id, id);
    assert_eq!(workspace.profiles[0].devices, expected.profile.devices);
}

#[test]
fn offline_naga_sideplate_starter_imports_and_edits_each_plate() {
    use razinux_core::workspace::{MouseBindingEdit, MouseButtonAction};

    let result = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .args(["prepare-naga-sideplate-profile", "Sideplate starter"])
        .output()
        .unwrap();
    assert!(result.status.success(), "{:?}", result.stderr);
    let draft = decode_profile(&result.stdout).unwrap();
    assert_eq!(draft.profile.name, "Sideplate starter");
    assert!(draft.profile.devices.is_empty());
    let [entry] = draft
        .profile
        .imported_mice
        .keys()
        .copied()
        .collect::<Vec<_>>()[..]
    else {
        panic!("expected one unbound Naga Pro entry");
    };
    assert_eq!(draft.profile.imported_mice[&entry].target, None);
    assert_eq!(draft.profile.mouse_buttons[&entry].len(), 4);
    assert_eq!(draft.profile.mouse_keys[&entry].len(), 36);
    let mut changes = Vec::new();
    for layer in [MouseButtonLayer::Base, MouseButtonLayer::Second] {
        let original = draft.profile.mouse_buttons[&entry]
            .iter()
            .find(|row| row.layer == layer && row.action == MouseButtonAction::Back)
            .unwrap();
        changes.push(MouseBindingEdit::ButtonToKey {
            original: original.clone(),
            hid_usage: 4,
            modifiers: Vec::new(),
        });
        for (plate, position, usage) in [
            (MouseSideplate::SixButtons, 6, 35),
            (MouseSideplate::TwelveButtons, 12, 46),
        ] {
            let original = draft.profile.mouse_keys[&entry]
                .iter()
                .find(|row| {
                    row.layer == layer && row.input == MouseBindingInput::Side { plate, position }
                })
                .unwrap();
            assert_eq!(original.hid_usage, usage);
            changes.push(MouseBindingEdit::Key {
                original: original.clone(),
                hid_usage: 4,
                modifiers: Vec::new(),
            });
        }
    }
    let mut workspace = Workspace::default();
    let id = workspace
        .import_profile(draft, ImportConflict::KeepBoth)
        .unwrap();
    workspace
        .edit(WorkspaceEdit::EditMouseBindings {
            profile: id,
            device: entry,
            changes,
        })
        .unwrap();
    let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reloaded, workspace);
    assert_eq!(
        reloaded.profiles[0].mouse_keys[&entry]
            .iter()
            .filter(|row| row.hid_usage == 4)
            .count(),
        6
    );
    assert_eq!(reloaded.profiles[0].mouse_buttons[&entry].len(), 2);
}

#[test]
fn saved_wired_performance_edit_matches_reference_and_preserves_other_settings() {
    use razinux_core::workspace::ImportedMouseProfile;
    let naga =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-performance-export.synapse4"))
            .unwrap();
    let viper =
        Synapse4File::from_bytes(include_bytes!("fixtures/viper-mini-performance.synapse4"))
            .unwrap();
    let basilisk =
        Synapse4File::from_bytes(include_bytes!("fixtures/basilisk-v3.synapse4")).unwrap();
    for (before, reference) in [
        (
            naga.draft_unbound_naga_wired_profile(0, false).unwrap(),
            naga.draft_unbound_naga_wired_profile(1, false).unwrap(),
        ),
        (
            viper.draft_viper_mini_profile(0).unwrap(),
            viper.draft_viper_mini_profile(2).unwrap(),
        ),
        (
            basilisk.draft_basilisk_v3_profile(0).unwrap(),
            basilisk.draft_basilisk_v3_profile(4).unwrap(),
        ),
    ] {
        let (&device, original) = before.profile.imported_mice.first_key_value().unwrap();
        let (_, baseline) = original.editable_performance().unwrap();
        let baseline_mouse = original.clone();
        let reference_mouse = reference.profile.imported_mice.values().next().unwrap();
        let mut edited = baseline.clone();
        edited.sensitivity = reference_mouse.sensitivity.clone().unwrap();
        edited.polling_hz = reference_mouse.polling_hz.unwrap();
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(before, ImportConflict::KeepBoth)
            .unwrap();
        let original_workspace = workspace.clone();
        let change = |edited| WorkspaceEdit::EditSavedMousePerformance {
            profile,
            device,
            expected: baseline.clone(),
            edited,
        };
        let mut invalid = edited.clone();
        invalid.polling_hz = 2000;
        assert!(matches!(
            workspace.edit(change(invalid)),
            Err(WorkspaceError::Invalid(_))
        ));
        assert_eq!(workspace, original_workspace);
        workspace.edit(change(edited.clone())).unwrap();
        let mut wanted = original_workspace;
        wanted.profiles[0].imported_mice.insert(
            device,
            ImportedMouseProfile {
                sensitivity: Some(edited.sensitivity),
                polling_hz: Some(edited.polling_hz),
                ..baseline_mouse
            },
        );
        assert_eq!(workspace, wanted);
        assert!(matches!(
            workspace.edit(change(baseline.clone())),
            Err(WorkspaceError::Conflict)
        ));
        assert_eq!(
            decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap(),
            wanted
        );
    }
}

#[test]
fn a_hidden_or_disabled_bank_never_becomes_a_different_draft() {
    let bytes = include_bytes!("fixtures/naga-performance-export.synapse4");
    let source = Synapse4File::from_bytes(bytes).unwrap();
    for index in [2, 3] {
        let error = source
            .draft_naga_wired_profile(index, MOUSE_ID, naga_template())
            .unwrap_err();
        assert!(error.to_string().contains("disabled or hidden DPI stage"));
    }
}

#[test]
fn direct_naga_keys_survive_cli_import_all_three_sideplates_and_workspace_round_trip() {
    use MouseButtonLayer::{Base, Second};
    use MouseSideplate::{SixButtons, TwelveButtons, TwoButtons};

    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/naga-key-assignments.synapse4");
    let result = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .args(["prepare-synapse4-naga"])
        .arg(&source)
        .arg("1")
        .output()
        .unwrap();
    assert!(result.status.success(), "{:?}", result.stderr);
    let bundle = decode_profile(&result.stdout).unwrap();
    let [entry] = bundle
        .profile
        .imported_mice
        .keys()
        .copied()
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let read = |bindings: &[razinux_core::workspace::MouseKeyBinding]| {
        bindings
            .iter()
            .map(|row| (row.input, row.layer, row.hid_usage))
            .collect::<Vec<_>>()
    };
    let side = |plate, position| MouseBindingInput::Side { plate, position };
    let expected = [
        (MouseBindingInput::WheelClick, Base, 45),
        (side(TwoButtons, 1), Base, 35),
        (side(TwoButtons, 1), Second, 36),
        (side(SixButtons, 1), Base, 5),
        (side(SixButtons, 1), Second, 4),
        (side(SixButtons, 2), Base, 10),
        (side(TwelveButtons, 1), Base, 5),
        (side(TwelveButtons, 1), Second, 4),
        (side(TwelveButtons, 12), Second, 46),
    ];
    let imported: Vec<_> = read(&bundle.profile.mouse_keys[&entry])
        .into_iter()
        .filter(|&(input, layer, _)| {
            expected.iter().any(|&(expected_input, expected_layer, _)| {
                (input, layer) == (expected_input, expected_layer)
            })
        })
        .collect();
    assert_eq!(imported, expected);
    assert!(bundle.profile.mouse_macros.is_empty());

    let mut workspace = Workspace::default();
    let id = workspace
        .import_profile(bundle.clone(), ImportConflict::KeepBoth)
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.export_profile(id).unwrap(), bundle);

    let file = Synapse4File::from_bytes(&fs::read(source).unwrap()).unwrap();
    let mut template =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-linked-macro.synapse4"))
            .unwrap()
            .draft_naga_wired_profile_with_macros(0, MOUSE_ID, naga_template())
            .unwrap();
    assert!(
        template.profile.mouse_macros[&MOUSE_ID]
            .iter()
            .any(|row| { row.input == MouseBindingInput::WheelClick && row.layer == Base })
    );
    let existing = template.profile.mouse_macros.get_mut(&MOUSE_ID).unwrap();
    let unrelated = razinux_core::workspace::MouseMacroBinding {
        input: MouseBindingInput::WheelUp,
        ..existing[0]
    };
    existing.push(unrelated);
    let bound = file
        .draft_naga_wired_profile(0, MOUSE_ID, template)
        .unwrap();
    assert_eq!(read(&bound.profile.mouse_keys[&MOUSE_ID]), expected);
    assert_eq!(bound.profile.mouse_macros[&MOUSE_ID], [unrelated]);
}

#[test]
fn naga_modifier_chords_round_trip_with_side_and_order() {
    use MouseButtonLayer::Second;
    use razinux_core::workspace::MouseKeyModifier::{LeftControl, RightShift};

    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/naga-modifier-chords.synapse4");
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-naga")
        .arg(source)
        .arg("1")
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let bundle = decode_profile(&output.stdout).unwrap();
    let entry = bundle.profile.imported_mice.keys().next().unwrap();
    let bindings = &bundle.profile.mouse_keys[entry];
    assert_eq!(bindings.len(), 38);
    let chords: Vec<_> = bindings
        .iter()
        .filter(|binding| !binding.modifiers.is_empty())
        .map(|binding| {
            (
                binding.input,
                binding.layer,
                binding.hid_usage,
                binding.modifiers.as_slice(),
            )
        })
        .collect();
    assert_eq!(
        chords,
        [
            (
                MouseBindingInput::WheelClick,
                Second,
                46,
                [LeftControl, RightShift].as_slice()
            ),
            (
                MouseBindingInput::Side {
                    plate: MouseSideplate::TwoButtons,
                    position: 1
                },
                Second,
                36,
                [RightShift, LeftControl].as_slice(),
            ),
        ]
    );

    let mut workspace = Workspace::default();
    let id = workspace
        .import_profile(bundle.clone(), ImportConflict::KeepBoth)
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.export_profile(id).unwrap(), bundle);
}

#[test]
fn naga_layer_triggers_preserve_sideplate_and_replace_only_the_base_assignment() {
    use razinux_core::workspace::MouseKeyBinding;

    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/naga-layer-triggers.synapse4");
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-naga")
        .arg(&path)
        .arg("1")
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let bundle = decode_profile(&output.stdout).unwrap();
    let entry = bundle.profile.imported_mice.keys().next().unwrap();
    let two = MouseBindingInput::Side {
        plate: MouseSideplate::TwoButtons,
        position: 2,
    };
    let six = MouseBindingInput::Side {
        plate: MouseSideplate::SixButtons,
        position: 5,
    };
    let twelve = MouseBindingInput::Side {
        plate: MouseSideplate::TwelveButtons,
        position: 5,
    };
    assert_eq!(
        bundle.profile.mouse_layer_triggers[entry],
        [two, six, twelve]
    );
    assert_eq!(bundle.profile.mouse_keys[entry].len(), 37);
    let mut workspace = Workspace::default();
    let id = workspace
        .import_profile(bundle.clone(), ImportConflict::KeepBoth)
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.export_profile(id).unwrap(), bundle);

    let mut template = naga_template();
    let base = MouseKeyBinding {
        input: six,
        layer: MouseButtonLayer::Base,
        hid_usage: 34,
        modifiers: Vec::new(),
    };
    let alternate = MouseKeyBinding {
        layer: MouseButtonLayer::Second,
        ..base.clone()
    };
    template
        .profile
        .mouse_keys
        .insert(MOUSE_ID, vec![base.clone(), alternate.clone()]);
    let file = Synapse4File::from_bytes(&fs::read(path).unwrap()).unwrap();
    let mut bound = file
        .draft_naga_wired_profile(0, MOUSE_ID, template)
        .unwrap();
    assert_eq!(
        bound.profile.mouse_layer_triggers[&MOUSE_ID],
        [two, six, twelve]
    );
    let bindings = bound.profile.mouse_keys.get_mut(&MOUSE_ID).unwrap();
    assert!(bindings.contains(&alternate));
    assert!(!bindings.contains(&base));
    bindings.push(base);
    assert!(bound.validate().is_err());
}

#[test]
fn naga_clicks_disabled_and_turbo_survive_draft_workspace_and_export() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/naga-button-actions.synapse4");
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-naga")
        .arg(&path)
        .arg("1")
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let bundle = decode_profile(&output.stdout).unwrap();
    let entry = *bundle.profile.imported_mice.keys().next().unwrap();
    let encoded = serde_json::to_value(&bundle.profile).unwrap();
    let actions = encoded["mouse_buttons"][entry.to_string()]
        .as_array()
        .expect("the draft must retain the saved click and Disabled assignments");
    assert_eq!(actions.len(), 32);
    let side_actions: Vec<_> = actions
        .iter()
        .filter(|row| row["input"].get("Side").is_some())
        .cloned()
        .collect();
    assert_eq!(side_actions.len(), 12);
    assert_eq!(bundle.profile.mouse_keys[&entry].len(), 28);
    let cases = [
        (
            "Base",
            1,
            "LeftClick",
            Some(serde_json::json!({"enabled":true})),
        ),
        (
            "Base",
            2,
            "RightClick",
            Some(serde_json::json!({"enabled":true,"keys_per_second":9})),
        ),
        (
            "Second",
            1,
            "MiddleClick",
            Some(serde_json::json!({"enabled":false,"keys_per_second":5})),
        ),
        ("Second", 2, "Disabled", None),
    ];
    for plate in ["TwoButtons", "SixButtons", "TwelveButtons"] {
        for (layer, position, action, turbo) in &cases {
            let input = serde_json::json!({"Side":{"plate":plate,"position":position}});
            let row = actions
                .iter()
                .find(|row| row["input"] == input && row["layer"] == *layer)
                .unwrap();
            assert_eq!(row["action"], *action);
            assert_eq!(row.get("turbo"), turbo.as_ref());
        }
    }

    let mut workspace = Workspace::default();
    let id = workspace
        .import_profile(bundle.clone(), ImportConflict::KeepBoth)
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.export_profile(id).unwrap(), bundle);
    assert_eq!(
        decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
        bundle
    );

    let file = Synapse4File::from_bytes(&fs::read(path).unwrap()).unwrap();
    let mut template = naga_template();
    let displaced = razinux_core::workspace::MouseKeyBinding {
        input: MouseBindingInput::Side {
            plate: MouseSideplate::SixButtons,
            position: 2,
        },
        layer: MouseButtonLayer::Second,
        hid_usage: 4,
        modifiers: vec![],
    };
    template
        .profile
        .mouse_keys
        .insert(MOUSE_ID, vec![displaced.clone()]);
    let bound = file
        .draft_naga_wired_profile(0, MOUSE_ID, template)
        .unwrap();
    assert!(!bound.profile.mouse_keys[&MOUSE_ID].contains(&displaced));
    let bound = serde_json::to_value(bound.profile).unwrap();
    assert_eq!(
        bound["mouse_buttons"][MOUSE_ID.to_string()],
        Value::Array(side_actions)
    );
}

#[test]
fn naga_draft_retains_a_click_when_synapse_exports_the_turbo_rate_as_text() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-button-actions.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("record rejected");
    };
    let row = payload["sidePanelMappings"]["6ButtonSide"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["inputID"] == "HPAD_NUM_2" && row["outputType"] == "mouseGroup")
        .unwrap();
    row["mouseGroup"]["turboMode"]["keysPerSecond"] = Value::String("99".into());

    let bundle = file.draft_unbound_naga_wired_profile(0, false).unwrap();
    let entry = *bundle.profile.imported_mice.keys().next().unwrap();
    let buttons = &bundle.profile.mouse_buttons[&entry];
    assert_eq!(
        buttons
            .iter()
            .filter(|row| matches!(row.input, MouseBindingInput::Side { .. }))
            .count(),
        12,
        "one textual rate must not drop its click"
    );
    let click = buttons
        .iter()
        .find(|row| {
            row.input
                == MouseBindingInput::Side {
                    plate: MouseSideplate::SixButtons,
                    position: 2,
                }
                && row.layer == MouseButtonLayer::Base
        })
        .unwrap();
    assert_eq!(
        click.action,
        razinux_core::workspace::MouseButtonAction::RightClick
    );
    let turbo = click.turbo.unwrap();
    assert!(turbo.enabled);
    assert_eq!(turbo.keys_per_second.unwrap().get(), 99);
}

#[test]
fn naga_draft_preserves_media_action_and_optional_repeat_from_each_plate() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-button-actions.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("record rejected");
    };
    let mappings = [
        ("VolumeDown", "VolumeDown", true),
        ("VolumeUp", "VolumeUp", true),
        ("MuteVolume", "Mute", false),
        ("MicVolumeUp", "MicVolumeUp", false),
        ("MicVolumeDown", "MicVolumeDown", false),
        ("MuteMic", "MuteMic", false),
        ("MuteAll", "MuteAll", false),
        ("Play", "PlayPause", false),
        ("PrevTrack", "Previous", false),
        ("NextTrack", "Next", false),
    ];
    let panels = payload["sidePanelMappings"].as_object_mut().unwrap();
    for (index, row) in panels
        .values_mut()
        .flat_map(|panel| panel.as_array_mut().unwrap())
        .filter(|row| {
            matches!(
                row["outputType"].as_str(),
                Some("mouseGroup" | "disableGroup")
            )
        })
        .enumerate()
    {
        let Some(&(vendor, _, repeat)) = mappings.get(index) else {
            break;
        };
        let fields = row.as_object_mut().unwrap();
        fields.remove("mouseGroup");
        fields.insert("outputType".into(), "multimediaGroup".into());
        let mut group = serde_json::json!({"multimediaAssignment":vendor});
        if repeat {
            group["useTurbo"] = true.into();
        }
        fields.insert("multimediaGroup".into(), group);
    }

    let bundle = file.draft_unbound_naga_wired_profile(0, false).unwrap();
    let entry = *bundle.profile.imported_mice.keys().next().unwrap();
    let actions = serde_json::to_value(&bundle.profile.mouse_buttons[&entry]).unwrap();
    let rows = actions.as_array().unwrap();
    let mut observed = 0;
    for (_, key, repeat) in mappings {
        let row = rows
            .iter()
            .find(|row| row["action"]["Media"]["key"] == key)
            .unwrap_or_else(|| panic!("missing media assignment {key}"));
        let media = &row["action"]["Media"];
        assert_eq!(
            media.get("use_turbo").and_then(Value::as_bool),
            repeat.then_some(true)
        );
        assert!(row.get("turbo").is_none());
        observed |= match row["input"]["Side"]["plate"].as_str().unwrap() {
            "TwoButtons" => 1,
            "SixButtons" => 2,
            "TwelveButtons" => 4,
            _ => panic!("unexpected sideplate"),
        };
    }
    assert_eq!(observed, 7);
    assert_eq!(
        decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
        bundle
    );
}

#[test]
fn naga_draft_preserves_windows_shortcuts_by_plate_and_layer() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-button-actions.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("record rejected");
    };
    let mut panels = serde_json::Map::new();
    for (plate, input, kind) in [
        ("2ButtonSide", "Button5", "MouseInput"),
        ("6ButtonSide", "HPAD_NUM_1", "KeyInput"),
        ("12ButtonSide", "SPAD_NUM_1", "KeyInput"),
    ] {
        panels.insert(plate.into(), serde_json::json!([
            {"inputID":input,"inputType":kind,"isHyperShift":false,"outputType":"win8ShortcutsGroup",
             "win8ShortcutsGroup":{"windowsShortcutAssignment":"Copy"}},
            {"inputID":input,"inputType":kind,"isHyperShift":true,"outputType":"win8ShortcutsGroup",
             "win8ShortcutsGroup":{"windowsShortcutAssignment":"Paste"}},
        ]));
    }
    panels
        .get_mut("6ButtonSide")
        .unwrap()
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "inputID":"HPAD_NUM_2","inputType":"KeyInput","outputType":"win8ShortcutsGroup",
            "win8ShortcutsGroup":{"windowsShortcutAssignment":"UnrecognisedAction"},
        }));
    payload["sidePanelMappings"] = panels.into();

    let bundle = file.draft_unbound_naga_wired_profile(0, false).unwrap();
    let entry = *bundle.profile.imported_mice.keys().next().unwrap();
    let rows = serde_json::to_value(&bundle.profile.mouse_buttons[&entry]).unwrap();
    let rows = rows.as_array().unwrap();
    assert_eq!(
        rows.iter()
            .filter(|row| row["action"].get("WindowsShortcut").is_some())
            .count(),
        6
    );
    for plate in ["TwoButtons", "SixButtons", "TwelveButtons"] {
        for (layer, shortcut) in [("Base", "Copy"), ("Second", "Paste")] {
            assert!(rows.iter().any(|row| row["input"]["Side"]["plate"] == plate
                && row["layer"] == layer
                && row["action"]["WindowsShortcut"] == shortcut));
        }
    }
    assert_eq!(
        decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
        bundle
    );
}

#[test]
fn naga_draft_preserves_text_across_sideplates_and_layers_with_the_renderer_limit() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-button-actions.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("record rejected");
    };
    let unicode_boundary = format!("{}🧪", "x".repeat(248));
    let multiline = "  日本語 e\u{301}\nLine two\tend  ";
    let mut panels = serde_json::Map::new();
    for (plate, input, kind) in [
        ("2ButtonSide", "Button5", "MouseInput"),
        ("6ButtonSide", "HPAD_NUM_1", "KeyInput"),
        ("12ButtonSide", "SPAD_NUM_1", "KeyInput"),
    ] {
        panels.insert(plate.into(), serde_json::json!([
            {"inputID":input,"inputType":kind,"isHyperShift":false,"outputType":"textBlockGroup",
             "textBlockGroup":{"text":multiline}},
            {"inputID":input,"inputType":kind,"isHyperShift":true,"outputType":"textBlockGroup",
             "textBlockGroup":{"text":unicode_boundary}},
        ]));
    }
    let six = panels["6ButtonSide"].as_array_mut().unwrap();
    for (input, text) in [
        ("HPAD_NUM_2", format!("{unicode_boundary}x")),
        ("HPAD_NUM_3", String::new()),
        ("HPAD_NUM_4", "   ".into()),
    ] {
        six.push(serde_json::json!({
            "inputID":input,"inputType":"KeyInput","isHyperShift":false,"outputType":"textBlockGroup",
            "textBlockGroup":{"text":text},
        }));
    }
    payload["sidePanelMappings"] = panels.into();

    let bundle = file.draft_unbound_naga_wired_profile(0, false).unwrap();
    let entry = *bundle.profile.imported_mice.keys().next().unwrap();
    let rows = serde_json::to_value(&bundle.profile.mouse_buttons[&entry]).unwrap();
    let rows = rows.as_array().unwrap();
    assert_eq!(
        rows.iter()
            .filter(|row| row["action"].get("Text").is_some())
            .count(),
        7
    );
    for plate in ["TwoButtons", "SixButtons", "TwelveButtons"] {
        for (layer, text) in [("Base", multiline), ("Second", unicode_boundary.as_str())] {
            assert!(rows.iter().any(|row| row["input"]["Side"]["plate"] == plate
                && row["input"]["Side"]["position"] == 1
                && row["layer"] == layer
                && row["action"]["Text"] == text));
        }
    }
    assert!(
        rows.iter()
            .any(|row| row["input"]["Side"]["position"] == 4 && row["action"]["Text"] == "   ")
    );
    assert_eq!(
        decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
        bundle
    );
}

#[test]
fn naga_draft_preserves_direct_profile_switches_and_reference_identity() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-button-actions.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("record rejected");
    };
    payload["sidePanelMappings"] = serde_json::json!({"6ButtonSide":[
        {"inputID":"HPAD_NUM_1","inputType":"KeyInput","isHyperShift":false,
         "outputType":"profileNavigationGroup","profileNavigationGroup":{"profileNavigationAssignment":"NextProfile"}},
        {"inputID":"HPAD_NUM_1","inputType":"KeyInput","isHyperShift":true,
         "outputType":"profileNavigationGroup","profileNavigationGroup":{"profileNavigationAssignment":"Specific",
         "guid":"6cf5ba91-fee5-4db4-b45b-3cc5f80db800","lightpacId":"1c5f06b2-a262-4b9e-9fe5-fadab3bbdc5c"}},
    ]});

    let bundle = file.draft_unbound_naga_wired_profile(0, false).unwrap();
    let entry = *bundle.profile.imported_mice.keys().next().unwrap();
    let rows = serde_json::to_value(&bundle.profile.mouse_buttons[&entry]).unwrap();
    let rows: Vec<_> = rows
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| {
            row["input"] == serde_json::json!({"Side":{"plate":"SixButtons","position":1}})
        })
        .collect();
    assert_eq!(rows.len(), 2);
    let base = rows.iter().find(|row| row["layer"] == "Base").unwrap();
    assert_eq!(base["action"]["SwitchProfile"], "Next");
    let second = rows.iter().find(|row| row["layer"] == "Second").unwrap();
    assert_eq!(
        second["action"]["SwitchProfile"]["Specific"],
        serde_json::json!({
            "guid":"6cf5ba91-fee5-4db4-b45b-3cc5f80db800",
            "lighting_effect":"1c5f06b2-a262-4b9e-9fe5-fadab3bbdc5c"
        })
    );
    assert_eq!(
        decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
        bundle
    );
}

#[test]
fn naga_draft_preserves_all_saved_sensitivity_assignments() {
    use razinux_core::workspace::{
        MouseButtonAction, MouseButtonLayer, MouseSensitivityAction, MouseSensitivityBinding,
    };

    let actions = [
        ("DPI_Clutch", MouseSensitivityAction::Clutch),
        ("DPI_Up", MouseSensitivityAction::StageUp),
        ("DPI_Down", MouseSensitivityAction::StageDown),
        ("DPI_OnTheFly", MouseSensitivityAction::OnTheFly),
        ("DPI_CycleUp", MouseSensitivityAction::CycleUp),
        ("DPI_CycleDown", MouseSensitivityAction::CycleDown),
    ];
    for (vendor, action) in actions {
        let mut file =
            Synapse4File::from_bytes(include_bytes!("fixtures/naga-button-actions.synapse4"))
                .unwrap();
        let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
            panic!("record rejected");
        };
        let mut panels = serde_json::Map::new();
        for (panel, input_type, input) in [
            ("2ButtonSide", "MouseInput", "Button5"),
            ("6ButtonSide", "KeyInput", "HPAD_NUM_1"),
            ("12ButtonSide", "KeyInput", "SPAD_NUM_1"),
        ] {
            let rows = [false, true].map(|second| {
                let (x, y, independent) = match (action, second) {
                    (MouseSensitivityAction::Clutch, false) => (1250, 1250, false),
                    (MouseSensitivityAction::Clutch, true) => (1250, 2350, true),
                    _ => (800, 800, false),
                };
                serde_json::json!({
                    "inputType": input_type,
                    "inputID": input,
                    "isHyperShift": second,
                    "outputType": "sensitivityGroup",
                    "sensitivityGroup": {
                        "sensitivityAssignment": vendor,
                        "x": x,
                        "y": y,
                        "independent": independent,
                    }
                })
            });
            panels.insert(panel.to_owned(), Value::Array(rows.into()));
        }
        payload["sidePanelMappings"] = Value::Object(panels);

        let bundle = file.draft_unbound_naga_wired_profile(0, false).unwrap();
        let entry = *bundle.profile.imported_mice.keys().next().unwrap();
        let buttons: Vec<_> = bundle.profile.mouse_buttons[&entry]
            .iter()
            .filter(|row| matches!(row.input, MouseBindingInput::Side { position: 1, .. }))
            .collect();
        assert_eq!(
            buttons.len(),
            if action == MouseSensitivityAction::OnTheFly {
                3
            } else {
                6
            }
        );
        for button in buttons {
            let expected = match (action, button.layer) {
                (MouseSensitivityAction::Clutch, MouseButtonLayer::Base) => {
                    MouseSensitivityBinding {
                        action,
                        x: 1250,
                        y: 1250,
                        independent: false,
                    }
                }
                (MouseSensitivityAction::Clutch, MouseButtonLayer::Second) => {
                    MouseSensitivityBinding {
                        action,
                        x: 1250,
                        y: 2350,
                        independent: true,
                    }
                }
                _ => MouseSensitivityBinding::naga_default(action),
            };
            assert_eq!(button.action, MouseButtonAction::Sensitivity(expected));
            assert!(button.turbo.is_none());
            assert!(action.allows_layer(button.layer));
        }
        assert_eq!(
            decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
            bundle
        );
    }
}

#[test]
fn naga_draft_preserves_inter_device_actions_and_unresolved_targets() {
    use serde_json::json;

    let mut variants = Vec::new();
    for (vendor, action) in [
        ("NextProfile", "Next"),
        ("PreviousProfile", "Previous"),
        ("CycleUp", "CycleUp"),
        ("CycleDown", "CycleDown"),
    ] {
        variants.push((
            "profileNavigationGroup",
            json!({"profileNavigationAssignment":vendor}),
            json!({"Profile":action}),
        ));
    }
    variants.push((
        "profileNavigationGroup",
        json!({
            "profileNavigationAssignment":"Specific",
            "guid":"saved-profile",
            "name":"Left-handed",
            "lightpacId":"light-effect",
        }),
        json!({"Profile":{"Specific":{
            "guid":"saved-profile","name":"Left-handed","lighting_effect":"light-effect"
        }}}),
    ));
    for (vendor, action) in [
        ("nextKeymap", "Next"),
        ("previousKeymap", "Previous"),
        ("cycleUpKeymap", "CycleUp"),
        ("cycleDownKeymap", "CycleDown"),
    ] {
        variants.push((
            "keymapGroup",
            json!({"type":vendor}),
            json!({"Keymap":action}),
        ));
    }
    for (vendor, action) in [
        ("DPI_Clutch", "Clutch"),
        ("DPI_Up", "StageUp"),
        ("DPI_Down", "StageDown"),
        ("DPI_OnTheFly", "OnTheFly"),
        ("DPI_CycleUp", "CycleUp"),
        ("DPI_CycleDown", "CycleDown"),
    ] {
        let (x, y, independent) = if action == "Clutch" {
            (1250, 2350, true)
        } else {
            (800, 800, false)
        };
        let mut fields = json!({"sensitivityAssignment":vendor,"x":x,"y":y});
        if independent {
            fields["independent"] = json!(true);
        }
        variants.push((
            "sensitivityGroup",
            fields,
            json!({"Sensitivity":{"action":action,"x":x,"y":y,"independent":independent}}),
        ));
    }

    for (kind, fields, action) in variants {
        let mut file =
            Synapse4File::from_bytes(include_bytes!("fixtures/naga-button-actions.synapse4"))
                .unwrap();
        let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
            panic!("record rejected");
        };
        let mut panels = serde_json::Map::new();
        let mut expected = Vec::new();
        for (panel, plate, input_type, input) in [
            ("2ButtonSide", "TwoButtons", "MouseInput", "Button5"),
            ("6ButtonSide", "SixButtons", "KeyInput", "HPAD_NUM_1"),
            ("12ButtonSide", "TwelveButtons", "KeyInput", "SPAD_NUM_1"),
        ] {
            let rows = [false, true].map(|second| {
                if !second || fields["sensitivityAssignment"] != "DPI_OnTheFly" {
                    expected.push(json!({
                        "input":{"Side":{"plate":plate,"position":1}},
                        "layer":if second {"Second"} else {"Base"},
                        "action":{"InterDevice":{"product_id":182,"target_name":"Target", "action":action}},
                    }));
                }
                json!({
                    "inputID":input,
                    "inputType":input_type,
                    "isHyperShift":second,
                    "outputType":"interDeviceGroup",
                    "interDeviceGroup":{
                        "interPID":182,"name":"Target","interDeviceType":kind,(kind):fields
                    }
                })
            });
            panels.insert(panel.to_owned(), Value::Array(rows.into()));
        }
        payload["sidePanelMappings"] = Value::Object(panels);
        let bundle = file.draft_unbound_naga_wired_profile(0, false).unwrap();
        let (&entry, source) = bundle.profile.imported_mice.iter().next().unwrap();
        assert!(source.target.is_none());
        let buttons: Vec<_> = bundle.profile.mouse_buttons[&entry]
            .iter()
            .filter(|row| matches!(row.input, MouseBindingInput::Side { position: 1, .. }))
            .collect();
        assert_eq!(
            serde_json::to_value(buttons).unwrap(),
            Value::Array(expected),
            "{kind}: {fields}"
        );
        assert_eq!(
            decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
            bundle
        );
    }
}

#[test]
fn naga_draft_preserves_scroll_repeat_and_double_click_from_each_plate() {
    use serde_json::json;

    let actions = [
        ("ScrollUp", json!({"Scroll":"Up"}), true),
        ("ScrollDown", json!({"Scroll":"Down"}), true),
        ("ScrollLeft", json!({"Scroll":"Left"}), true),
        ("ScrollRight", json!({"Scroll":"Right"}), true),
        ("RepeatScrollUp", json!({"RepeatScroll":"Up"}), false),
        ("RepeatScrollDown", json!({"RepeatScroll":"Down"}), false),
        ("RepeatScrollLeft", json!({"RepeatScroll":"Left"}), false),
        ("RepeatScrollRight", json!({"RepeatScroll":"Right"}), false),
        ("DoubleClick", json!("DoubleClick"), true),
    ];
    for (vendor, action, supports_turbo) in actions {
        let mut file =
            Synapse4File::from_bytes(include_bytes!("fixtures/naga-button-actions.synapse4"))
                .unwrap();
        let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
            panic!("record rejected");
        };
        let mut panels = serde_json::Map::new();
        let mut expected = Vec::new();
        for (panel, plate, input_type, input) in [
            ("2ButtonSide", "TwoButtons", "MouseInput", "Button5"),
            ("6ButtonSide", "SixButtons", "KeyInput", "HPAD_NUM_1"),
            ("12ButtonSide", "TwelveButtons", "KeyInput", "SPAD_NUM_1"),
        ] {
            let rows = [false, true].map(|second| {
                let mut group = json!({"mouseAssignment":vendor});
                let mut binding = json!({
                    "input":{"Side":{"plate":plate,"position":1}},
                    "layer":if second {"Second"} else {"Base"},
                    "action":action
                });
                if second && supports_turbo {
                    group["turboMode"] = json!({"isTurbo":true,"keysPerSecond":9});
                    binding["turbo"] = json!({"enabled":true,"keys_per_second":9});
                }
                expected.push(binding);
                json!({
                    "inputID":input,
                    "inputType":input_type,
                    "isHyperShift":second,
                    "outputType":"mouseGroup",
                    "mouseGroup":group,
                })
            });
            panels.insert(panel.to_owned(), Value::Array(rows.into()));
        }
        payload["sidePanelMappings"] = Value::Object(panels);
        let bundle = file.draft_unbound_naga_wired_profile(0, false).unwrap();
        let entry = *bundle.profile.imported_mice.keys().next().unwrap();
        let buttons: Vec<_> = bundle.profile.mouse_buttons[&entry]
            .iter()
            .filter(|row| matches!(row.input, MouseBindingInput::Side { position: 1, .. }))
            .collect();
        assert_eq!(
            serde_json::to_value(buttons).unwrap(),
            Value::Array(expected),
            "{vendor}"
        );
        assert_eq!(
            decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
            bundle
        );
    }
}

#[test]
fn naga_click_and_disabled_assignments_cannot_share_a_saved_input_with_other_kinds() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-button-actions.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("record rejected");
    };
    payload["sidePanelMappings"]["6ButtonSide"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "inputID":"HPAD_NUM_2",
            "inputType":"KeyInput",
            "isHyperShift":true,
            "outputType":"keyboardGroup",
            "keyboardGroup":{"key":"KEY_A","modifiers":[]}
        }));
    assert!(
        file.draft_unbound_naga_wired_profile(0, false)
            .unwrap_err()
            .to_string()
            .contains("duplicate bindings")
    );
}

#[test]
fn contradictory_naga_macro_and_click_rows_fail_even_without_importing_macros() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-button-actions.synapse4")).unwrap();
    let macro_file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-linked-macro.synapse4")).unwrap();
    let Record::Decoded { payload: mac, .. } = &macro_file.macros[0] else {
        panic!("macro record rejected");
    };
    let guid = mac["guid"].as_str().unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("record rejected");
    };
    payload["sidePanelMappings"]["6ButtonSide"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "inputID":"HPAD_NUM_1",
            "inputType":"KeyInput",
            "outputType":"macroGroup",
            "macroGroup":{"guid":guid,"macroPlaybackOption":"Once"}
        }));
    file.macros = macro_file.macros;
    for include_macros in [true, false] {
        assert!(
            file.draft_unbound_naga_wired_profile(0, include_macros)
                .expect_err("the conflict must block both desktop import attempts")
                .to_string()
                .contains("overlaps another assignment")
        );
    }
}

fn naga_profile_with_sideplate_left_clicks() -> ProfileBundle {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-button-actions.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("expected a decoded record");
    };
    payload["mappings"] = serde_json::json!([
        {"inputID":"LeftClick", "inputType":"MouseInput", "outputType":"disableGroup"}
    ]);
    file.draft_unbound_naga_wired_profile(0, false).unwrap()
}

#[test]
fn editing_saved_clicks_validates_the_whole_transaction_for_the_selected_plate_and_layer() {
    use razinux_core::workspace::{MouseBindingEdit, MouseButtonAction};

    let bundle = naga_profile_with_sideplate_left_clicks();
    let &device = bundle.profile.imported_mice.keys().next().unwrap();
    let button = |position, layer| {
        let input = MouseBindingInput::Side {
            plate: MouseSideplate::SixButtons,
            position,
        };
        bundle.profile.mouse_buttons[&device]
            .iter()
            .find(|row| row.input == input && row.layer == layer)
            .unwrap()
            .clone()
    };
    let left = button(1, MouseButtonLayer::Base);
    let right = button(2, MouseButtonLayer::Base);
    let second = button(1, MouseButtonLayer::Second);
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle, ImportConflict::KeepBoth)
        .unwrap();
    let before = workspace.clone();
    let disable = MouseBindingEdit::Button {
        original: left.clone(),
        action: MouseButtonAction::Disabled,
        turbo: None,
    };
    let edit = |changes| WorkspaceEdit::EditMouseBindings {
        profile,
        device,
        changes,
    };
    assert!(matches!(
        workspace.edit(edit(vec![disable.clone()])),
        Err(WorkspaceError::Invalid(_))
    ));
    assert!(matches!(
        workspace.edit(edit(vec![
            disable.clone(),
            MouseBindingEdit::Button {
                original: second.clone(),
                action: MouseButtonAction::LeftClick,
                turbo: second.turbo,
            }
        ])),
        Err(WorkspaceError::Invalid(_))
    ));
    assert_eq!(workspace, before);
    workspace
        .edit(edit(vec![
            disable.clone(),
            MouseBindingEdit::Button {
                original: right.clone(),
                action: MouseButtonAction::LeftClick,
                turbo: right.turbo,
            },
        ]))
        .unwrap();
    let after = workspace.clone();
    assert!(matches!(
        workspace.edit(edit(vec![disable])),
        Err(WorkspaceError::Conflict)
    ));
    assert_eq!(workspace, after);
    let buttons = &workspace.profiles[0].mouse_buttons[&device];
    assert!(buttons.contains(&left.with_action(MouseButtonAction::Disabled)));
    assert!(buttons.contains(&right.with_action(MouseButtonAction::LeftClick)));
    assert!(buttons.contains(&second));
}

#[test]
fn imported_naga_main_buttons_are_editable_and_keep_a_shared_left_click() {
    use razinux_core::workspace::{
        MouseBindingEdit, MouseButtonAction, MouseProfileNavigation, MouseScrollDirection,
        MouseSensitivityAction,
    };
    use serde_json::json;

    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-button-actions.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("record rejected");
    };
    payload["mappings"] = json!([
        {"inputID":"LeftClick","inputType":"MouseInput","outputType":"mouseGroup","mouseGroup":{"mouseAssignment":"Click"}},
        {"inputID":"RightClick","inputType":"MouseInput","outputType":"mouseGroup","mouseGroup":{"mouseAssignment":"Menu"}},
        {"inputID":"RightClick","inputType":"MouseInput","isHyperShift":true,"outputType":"mouseGroup","mouseGroup":{"mouseAssignment":"Next"}},
        {"inputID":"ScrollButton","inputType":"MouseInput","outputType":"mouseGroup","mouseGroup":{"mouseAssignment":"Menu"}},
        {"inputID":"ScrollLeft","inputType":"MouseInput","outputType":"mouseGroup","mouseGroup":{"mouseAssignment":"ScrollUp","turboMode":{"isTurbo":true,"keysPerSecond":50}}},
        {"inputID":"ScrollUp","inputType":"MouseInput","outputType":"mouseGroup","mouseGroup":{"mouseAssignment":"Click"}},
        {"inputID":"DKM_M_01","inputType":"DKMInput","outputType":"sensitivityGroup","sensitivityGroup":{"sensitivityAssignment":"DPI_Up"}},
        {"inputID":"DKM_SB_01","inputType":"DKMInput","outputType":"profileNavigationGroup","profileNavigationGroup":{"profileNavigationAssignment":"CycleUp"}},
    ]);
    let draft = file.draft_unbound_naga_wired_profile(0, false).unwrap();
    let (&device, _) = draft.profile.imported_mice.first_key_value().unwrap();
    let buttons = &draft.profile.mouse_buttons[&device];
    let find = |input, layer| {
        buttons
            .iter()
            .find(|row| row.input == input && row.layer == layer)
            .unwrap()
            .clone()
    };
    let base = MouseButtonLayer::Base;
    let primary = find(MouseBindingInput::PrimaryClick, base);
    let secondary = find(MouseBindingInput::SecondaryClick, base);
    let wheel = find(MouseBindingInput::WheelClick, base);
    let tilt = find(MouseBindingInput::WheelLeft, base);
    assert_eq!(
        tilt.action,
        MouseButtonAction::Scroll(MouseScrollDirection::Up)
    );
    assert_eq!(tilt.turbo.unwrap().keys_per_second.unwrap().get(), 50);
    let MouseButtonAction::Sensitivity(step) = find(MouseBindingInput::SensitivityUp, base).action
    else {
        panic!("stock sensitivity step missing");
    };
    assert_eq!(step.action, MouseSensitivityAction::StageUp);
    assert_eq!(
        find(MouseBindingInput::ProfileCycle, base).action,
        MouseButtonAction::SwitchProfile(MouseProfileNavigation::CycleUp)
    );
    let second = find(MouseBindingInput::SecondaryClick, MouseButtonLayer::Second);
    assert_eq!(second.action, MouseButtonAction::Forward);

    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(draft, ImportConflict::KeepBoth)
        .unwrap();
    let before = workspace.clone();
    let edit = |changes| WorkspaceEdit::EditMouseBindings {
        profile,
        device,
        changes,
    };
    let change_primary = MouseBindingEdit::ButtonToKey {
        original: primary.clone(),
        hid_usage: 4,
        modifiers: vec![],
    };
    assert!(matches!(
        workspace.edit(edit(vec![change_primary.clone()])),
        Err(WorkspaceError::Invalid(_))
    ));
    assert_eq!(workspace, before);

    // Transfer the main left click in the same transaction, then restore both rows.
    let transfer = MouseBindingEdit::Button {
        original: secondary.clone(),
        action: MouseButtonAction::LeftClick,
        turbo: None,
    };
    workspace
        .edit(edit(vec![change_primary, transfer]))
        .unwrap();
    let saved = &workspace.profiles[0];
    let replacement = secondary.with_action(MouseButtonAction::LeftClick);
    assert!(saved.mouse_buttons[&device].contains(&replacement));
    assert!(saved.mouse_buttons[&device].contains(&second));
    assert!(saved.mouse_buttons[&device].contains(&wheel));
    let key = saved.mouse_keys[&device]
        .iter()
        .find(|row| row.input == MouseBindingInput::PrimaryClick && row.layer == base)
        .unwrap()
        .clone();
    workspace
        .edit(edit(vec![
            MouseBindingEdit::KeyToButton {
                original: key,
                action: MouseButtonAction::LeftClick,
                turbo: None,
            },
            MouseBindingEdit::Button {
                original: replacement,
                action: MouseButtonAction::RightClick,
                turbo: None,
            },
        ]))
        .unwrap();
    let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    let restored_buttons = &reloaded.profiles[0].mouse_buttons[&device];
    assert_eq!(
        restored_buttons.len(),
        before.profiles[0].mouse_buttons[&device].len()
    );
    assert!(
        before.profiles[0].mouse_buttons[&device]
            .iter()
            .all(|row| restored_buttons.contains(row))
    );
}

#[test]
fn saving_a_bound_naga_key_cannot_remove_the_last_saved_left_click() {
    use razinux_core::workspace::{MouseBindingEdit, MouseButtonAction, MouseKeyBinding};

    let bundle = naga_profile_with_sideplate_left_clicks();
    let &device = bundle.profile.imported_mice.keys().next().unwrap();
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle, ImportConflict::KeepBoth)
        .unwrap();
    let target = NagaIdentityKey([0xa3; 32]);
    workspace
        .edit(WorkspaceEdit::AssignImportedNaga {
            profile,
            entry: device,
            target,
        })
        .unwrap();
    let input = |position| MouseBindingInput::Side {
        plate: MouseSideplate::SixButtons,
        position,
    };
    let layer = MouseButtonLayer::Base;
    let key = WorkspaceEdit::SaveBoundNagaKey {
        profile,
        target,
        binding: MouseKeyBinding {
            input: input(1),
            layer,
            hid_usage: 4,
            modifiers: vec![],
        },
    };
    let before = workspace.clone();
    assert!(matches!(
        workspace.edit(key.clone()),
        Err(WorkspaceError::Invalid(_))
    ));
    assert_eq!(workspace, before);
    let right = workspace.profiles[0].mouse_buttons[&device]
        .iter()
        .find(|row| row.input == input(2) && row.layer == layer)
        .unwrap()
        .clone();
    workspace
        .edit(WorkspaceEdit::EditMouseBindings {
            profile,
            device,
            changes: vec![MouseBindingEdit::Button {
                original: right.clone(),
                action: MouseButtonAction::LeftClick,
                turbo: right.turbo,
            }],
        })
        .unwrap();
    workspace.edit(key).unwrap();
    let saved = &workspace.profiles[0];
    assert!(
        saved.mouse_buttons[&device].contains(&right.with_action(MouseButtonAction::LeftClick))
    );
    assert!(
        !saved.mouse_buttons[&device]
            .iter()
            .any(|row| row.input == input(1) && row.layer == layer)
    );
    assert!(
        saved.mouse_keys[&device]
            .iter()
            .any(|row| row.input == input(1) && row.layer == layer)
    );
}

#[test]
fn naga_draft_keeps_back_and_forward_assignments_on_each_sideplate() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-button-actions.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("record rejected");
    };
    for rows in payload["sidePanelMappings"]
        .as_object_mut()
        .unwrap()
        .values_mut()
    {
        for row in rows.as_array_mut().unwrap() {
            let Some(assignment) = row
                .get_mut("mouseGroup")
                .and_then(|group| group.get_mut("mouseAssignment"))
            else {
                continue;
            };
            match assignment.as_str() {
                Some("Click") => *assignment = Value::String("Previous".into()),
                Some("Menu") => *assignment = Value::String("Next".into()),
                _ => {}
            }
        }
    }

    let draft = file.draft_unbound_naga_wired_profile(0, false).unwrap();
    let entry = *draft.profile.imported_mice.keys().next().unwrap();
    let buttons = &draft.profile.mouse_buttons[&entry];
    assert_eq!(
        buttons
            .iter()
            .filter(|row| matches!(row.input, MouseBindingInput::Side { .. }))
            .count(),
        12,
        "navigation assignments must survive import"
    );
    for plate in [
        MouseSideplate::TwoButtons,
        MouseSideplate::SixButtons,
        MouseSideplate::TwelveButtons,
    ] {
        for (position, action, rate) in [(1, "Back", None), (2, "Forward", Some(9))] {
            let click = buttons
                .iter()
                .find(|row| {
                    row.input == MouseBindingInput::Side { plate, position }
                        && row.layer == MouseButtonLayer::Base
                })
                .unwrap();
            assert_eq!(serde_json::to_value(&click.action).unwrap(), action);
            assert_eq!(
                click
                    .turbo
                    .unwrap()
                    .keys_per_second
                    .map(|value| value.get()),
                rate
            );
        }
    }
}

#[test]
fn saved_basilisk_brightness_matches_reference_switch_and_slider_states() {
    use razinux_core::workspace::SavedBrightnessSlider;

    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/basilisk-v3-brightness.synapse4"))
            .unwrap();
    let stock = file.draft_basilisk_v3_profile(0).unwrap();
    let (&device, mouse) = stock.profile.imported_mice.first_key_value().unwrap();
    let (slider, expected) = mouse.editable_lighting().unwrap();
    assert_eq!(slider, SavedBrightnessSlider::SetSwitchFromLevel);
    assert_eq!(expected.smart_dimming, None);
    let preset = ProfileBundle::basilisk_v3_default_profile("Basilisk V3 defaults".into());
    assert_eq!(
        preset
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap()
            .editable_lighting(),
        Some((slider, expected)),
    );
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(stock, ImportConflict::KeepBoth)
        .unwrap();
    let before = workspace.clone();
    let mut current = expected;
    for index in 1..5 {
        let reference = file.draft_basilisk_v3_profile(index).unwrap();
        let wanted = reference
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap()
            .brightness
            .unwrap();
        let mut edited = current;
        let level = edited.brightness.as_mut().unwrap();
        if index == 2 {
            level.enabled = false;
        } else {
            slider.set_level(level, wanted.percent);
        }
        assert_eq!(*level, wanted);
        workspace
            .edit(WorkspaceEdit::EditSavedMouseLighting {
                profile,
                device,
                expected: current,
                edited,
            })
            .unwrap();
        let mut expected_workspace = before.clone();
        expected_workspace.profiles[0]
            .imported_mice
            .get_mut(&device)
            .unwrap()
            .brightness = Some(wanted);
        assert_eq!(
            decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap(),
            expected_workspace
        );
        current = edited;
    }

    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("expected a decoded Basilisk record");
    };
    payload.as_object_mut().unwrap().remove("brightness");
    let older = file.draft_basilisk_v3_profile(0).unwrap();
    assert!(
        older
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap()
            .editable_lighting()
            .is_none()
    );
}

#[test]
fn saved_basilisk_wheel_edits_match_each_reference_record_and_only_change_the_wheel() {
    let source = Synapse4File::from_bytes(include_bytes!("fixtures/basilisk-v3.synapse4")).unwrap();
    let stock = source.draft_basilisk_v3_profile(0).unwrap();
    let (&device, original) = stock.profile.imported_mice.first_key_value().unwrap();
    let (_, expected) = original.editable_performance().unwrap();
    let mut before = Workspace::default();
    let profile = before
        .import_profile(stock, ImportConflict::KeepBoth)
        .unwrap();
    let edit = |edited| WorkspaceEdit::EditSavedMousePerformance {
        profile,
        device,
        expected: expected.clone(),
        edited,
    };
    for index in 1..5 {
        let reference = source.draft_basilisk_v3_profile(index).unwrap();
        let scroll_wheel = reference
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap()
            .scroll_wheel;
        let mut edited = expected.clone();
        edited.scroll_wheel = scroll_wheel;
        let mut workspace = before.clone();
        workspace.edit(edit(edited.clone())).unwrap();
        let mut wanted = before.clone();
        wanted.profiles[0]
            .imported_mice
            .get_mut(&device)
            .unwrap()
            .scroll_wheel = scroll_wheel;
        assert_eq!(
            decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap(),
            wanted
        );
        assert!(matches!(
            workspace.edit(edit(edited)),
            Err(WorkspaceError::Conflict)
        ));
    }
    let mut workspace = before.clone();
    let mut invalid = expected.clone();
    invalid.scroll_wheel = None;
    assert!(matches!(
        workspace.edit(edit(invalid)),
        Err(WorkspaceError::Invalid(_))
    ));
    assert_eq!(workspace, before);
}

#[test]
fn basilisk_v3_import_keeps_each_wheel_setting_and_independent_axes() {
    use razinux_core::workspace::{MouseScrollMode, SavedBrightness, SavedMouseScrollWheel};

    let file = Synapse4File::from_bytes(include_bytes!("fixtures/basilisk-v3.synapse4")).unwrap();
    let stock = file.draft_basilisk_v3_profile(0).unwrap();
    let preset = ProfileBundle::basilisk_v3_default_profile("New Basilisk".into());
    let (stock_entry, stock_mouse) = stock.profile.imported_mice.first_key_value().unwrap();
    let (preset_entry, preset_mouse) = preset.profile.imported_mice.first_key_value().unwrap();
    assert_ne!(preset_entry, stock_entry);
    assert_eq!(preset_mouse, stock_mouse);
    assert_eq!(
        preset.profile.mouse_buttons[preset_entry],
        stock.profile.mouse_buttons[stock_entry]
    );
    assert_eq!(preset.profile.name, "New Basilisk");
    assert!(preset.profile.devices.is_empty());
    let mut workspace = Workspace::default();
    for (index, (mode, acceleration, auto_switch)) in [
        (MouseScrollMode::Tactile, false, false),
        (MouseScrollMode::FreeSpin, false, false),
        (MouseScrollMode::Tactile, true, false),
        (MouseScrollMode::Tactile, false, true),
        (MouseScrollMode::FreeSpin, true, true),
    ]
    .into_iter()
    .enumerate()
    {
        let draft = file.draft_basilisk_v3_profile(index).unwrap();
        let mouse = draft.profile.imported_mice.values().next().unwrap();
        assert_eq!(mouse.model, "Razer Basilisk V3");
        assert_eq!(mouse.target, None);
        assert!(draft.profile.devices.is_empty());
        assert_eq!(
            mouse.scroll_wheel,
            Some(SavedMouseScrollWheel {
                mode,
                acceleration,
                auto_switch
            })
        );
        assert_eq!(
            mouse.brightness,
            Some(SavedBrightness {
                enabled: true,
                percent: 70
            })
        );
        if index == 4 {
            assert_eq!(
                mouse.sensitivity.as_ref().unwrap().stages,
                [
                    [400, 450],
                    [800, 850],
                    [1600, 1650],
                    [3200, 3250],
                    [26000, 25950]
                ]
            );
            assert_eq!(mouse.sensitivity.as_ref().unwrap().active, 4);
            assert!(mouse.sensitivity.as_ref().unwrap().separate_xy);
            assert_eq!(mouse.polling_hz.unwrap(), 500);
        } else {
            assert_eq!(
                mouse.sensitivity.as_ref().unwrap().stages,
                [[400; 2], [800; 2], [1600; 2], [3200; 2], [6400; 2]]
            );
            assert_eq!(mouse.sensitivity.as_ref().unwrap().active, 2);
            assert!(!mouse.sensitivity.as_ref().unwrap().separate_xy);
            assert_eq!(mouse.polling_hz.unwrap(), 1000);
        }
        assert_eq!(
            decode_profile(&encode_profile(&draft).unwrap()).unwrap(),
            draft
        );
        let id = workspace
            .import_profile(draft.clone(), ImportConflict::KeepBoth)
            .unwrap();
        let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reloaded.export_profile(id).unwrap(), draft);
    }
}

#[test]
fn basilisk_v3_import_saves_known_macro_links_and_keeps_remaining_stock_buttons() {
    use MouseBindingInput as Input;
    use MouseButtonLayer::{Base, Second};
    use MouseMacroPlayback as Playback;
    use razinux_core::workspace::MouseBindingEdit;
    use std::num::NonZeroU32;

    let bytes = include_bytes!("fixtures/basilisk-v3-linked-macros.synapse4");
    let source = Synapse4File::from_bytes(bytes).unwrap();
    let stock = source.draft_basilisk_v3_profile(0).unwrap();
    let draft = source.draft_basilisk_v3_profile_report(1).unwrap();
    assert_eq!(draft.skipped_macro_assignments, 0);
    let bundle = draft.bundle;
    let (&device, mouse) = bundle.profile.imported_mice.first_key_value().unwrap();
    assert_eq!(mouse, stock.profile.imported_mice.values().next().unwrap());
    assert!(bundle.profile.devices.is_empty());
    let [item] = bundle.macros.as_slice() else {
        panic!("expected one referenced macro")
    };
    assert_eq!(item.name, "Recorded keys");
    let recorded = item.id;
    let rows = &bundle.profile.mouse_macros[&device];
    let expected = [
        (Input::SecondaryClick, Base, Playback::Once),
        (
            Input::SecondaryClick,
            Second,
            Playback::Repeat(NonZeroU32::new(4).unwrap()),
        ),
        (Input::SideFront, Base, Playback::WhileHeld),
        (Input::SensitivityClutch, Second, Playback::Toggle),
        (Input::WheelLeft, Base, Playback::Queue),
    ];
    assert_eq!(rows.len(), expected.len());
    for (input, layer, playback) in expected {
        assert!(rows.iter().any(|row| row.input == input
            && row.layer == layer
            && row.playback == playback
            && row.macro_id == recorded));
    }
    let stock_rows = stock.profile.mouse_buttons.values().next().unwrap();
    let buttons = &bundle.profile.mouse_buttons[&device];
    assert_eq!(buttons.len() + rows.len(), stock_rows.len());
    assert!(stock_rows.iter().all(|row| {
        buttons.contains(row)
            || expected
                .iter()
                .any(|&(input, layer, _)| (row.input, row.layer) == (input, layer))
    }));
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle.clone(), ImportConflict::Reject)
        .unwrap();
    let restored = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(restored.export_profile(profile).unwrap(), bundle);

    let button = |input| {
        buttons
            .iter()
            .find(|row| row.input == input && row.layer == Base)
            .unwrap()
            .clone()
    };
    let assign = |input| WorkspaceEdit::EditMouseBindings {
        profile,
        device,
        changes: vec![MouseBindingEdit::ButtonToMacro {
            original: button(input),
            macro_id: recorded,
            playback: MouseMacroPlayback::Once,
        }],
    };
    assert!(matches!(
        workspace.edit(assign(Input::PrimaryClick)),
        Err(WorkspaceError::Invalid(_))
    ));
    assert_eq!(workspace, restored);
    workspace.edit(assign(Input::WheelUp)).unwrap();
    let saved = workspace.export_profile(profile).unwrap();
    assert_eq!(saved.macros, bundle.macros);
    assert!(
        saved.profile.mouse_macros[&device]
            .iter()
            .any(|row| row.input == Input::WheelUp
                && row.layer == Base
                && row.macro_id == recorded
                && row.playback == Playback::Once)
    );
    assert!(
        rows.iter()
            .all(|row| saved.profile.mouse_macros[&device].contains(row))
    );
}

#[test]
fn basilisk_v3_import_reports_missing_macros_and_preserves_unrelated_settings() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/basilisk-v3-excluded-macros.synapse4");
    let source = Synapse4File::from_bytes(&fs::read(&fixture).unwrap()).unwrap();
    let draft = source.draft_basilisk_v3_profile_report(1).unwrap();
    assert_eq!(draft.skipped_macro_assignments, 5);
    let bundle = draft.bundle;
    assert!(bundle.macros.is_empty() && bundle.profile.mouse_macros.is_empty());
    let stock_buttons = bundle.profile.mouse_buttons.values().next().unwrap();
    assert_eq!(stock_buttons.len(), 21);
    let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
        .arg("prepare-synapse4-basilisk-v3")
        .arg(fixture)
        .arg("2")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "Skipped 5 macro assignments\n"
    );
    let portable = decode_profile(&output.stdout).unwrap();
    assert_eq!(
        portable.profile.mouse_buttons.values().next(),
        Some(stock_buttons)
    );
    assert_eq!(
        portable.profile.imported_mice.values().next(),
        bundle.profile.imported_mice.values().next()
    );
    assert!(portable.macros.is_empty() && portable.profile.mouse_macros.is_empty());
}

#[test]
fn basilisk_v3_import_skips_individual_missing_or_unsupported_assignments() {
    let mut source = Synapse4File::from_bytes(include_bytes!(
        "fixtures/basilisk-v3-linked-macros.synapse4"
    ))
    .unwrap();
    let Record::Decoded { payload, .. } = &mut source.profiles[1] else {
        panic!("expected macro profile")
    };
    let rows = payload["mappings"].as_array_mut().unwrap();
    rows[0]["macroGroup"]["guid"] = "00000000-0000-4000-8000-000000000001".into();
    rows[1]["macroGroup"]["repeatCount"] = "04".into();
    // The pinned renderer offers Once, Repeat and Queue for vertical wheel steps.
    rows[2]["inputID"] = "ScrollUp".into();
    let report = source.draft_basilisk_v3_profile_report(1).unwrap();
    assert_eq!(report.skipped_macro_assignments, 2);
    assert_eq!(report.bundle.macros.len(), 1);
    assert_eq!(
        report
            .bundle
            .profile
            .mouse_macros
            .values()
            .next()
            .unwrap()
            .len(),
        3
    );
    let links = report.bundle.profile.mouse_macros.values().next().unwrap();
    assert!(links.iter().any(
        |link| matches!(link.playback, MouseMacroPlayback::Repeat(count) if count.get() == 4)
    ));
    let Record::Decoded { payload, .. } = &mut source.profiles[1] else {
        unreachable!()
    };
    let rows = payload["mappings"].as_array_mut().unwrap();
    rows.push(rows[1].clone());
    let error = source.draft_basilisk_v3_profile_report(1).err().unwrap();
    assert!(error.to_string().contains("duplicate macro links"));
}

#[test]
fn basilisk_v3_import_rejects_malformed_wheel_settings_and_foreign_model() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/basilisk-v3.synapse4")).unwrap();
    let mut draft = file.draft_basilisk_v3_profile(0).unwrap();
    draft
        .profile
        .imported_mice
        .values_mut()
        .next()
        .unwrap()
        .model = "Razer Viper Mini".into();
    assert!(draft.validate().is_err());

    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("expected a decoded record");
    };
    payload["scrollWheel"]["scrollMode"] = serde_json::json!("Unknown");
    assert!(file.draft_basilisk_v3_profile(0).is_err());
    assert!(file.draft_viper_mini_profile(1).is_err());
}

#[test]
fn basilisk_v3_import_preserves_omitted_defaults_and_independent_layer_edits() {
    use MouseBindingInput as Input;
    use MouseButtonLayer::{Base, Second};
    use razinux_core::workspace::{
        MouseBindingEdit, MouseButtonAction as Action, MouseKeyBinding, MouseKeyModifier,
        MouseProfileNavigation, MouseScrollDirection, MouseSensitivityAction,
    };

    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/basilisk-v3-buttons.synapse4")).unwrap();
    let stock = file.draft_basilisk_v3_profile(0).unwrap();
    let edited = file.draft_basilisk_v3_profile(1).unwrap();
    let device = |draft: &ProfileBundle| *draft.profile.imported_mice.first_key_value().unwrap().0;
    let stock_device = device(&stock);
    let edited_device = device(&edited);
    let stock_rows = &stock.profile.mouse_buttons[&stock_device];
    let edited_rows = &edited.profile.mouse_buttons[&edited_device];
    let find_row = |input, layer| {
        stock_rows
            .iter()
            .find(|row| row.input == input && row.layer == layer)
            .unwrap()
    };
    assert!(!stock.profile.mouse_keys.contains_key(&stock_device));
    assert_eq!(stock_rows.len(), 26);
    for layer in [Base, Second] {
        assert_eq!(
            stock_rows.iter().filter(|row| row.layer == layer).count(),
            13
        );
        assert_eq!(
            find_row(Input::WheelLeft, layer).action,
            Action::RepeatScroll(MouseScrollDirection::Left)
        );
        assert_eq!(
            find_row(Input::WheelRight, layer).action,
            Action::RepeatScroll(MouseScrollDirection::Right)
        );
        assert_eq!(
            find_row(Input::WheelModeToggle, layer).action,
            Action::ToggleWheelMode
        );
        assert_eq!(
            find_row(Input::ProfileCycle, layer).action,
            Action::SwitchProfile(MouseProfileNavigation::CycleUp)
        );
        let Action::Sensitivity(clutch) = &find_row(Input::SensitivityClutch, layer).action else {
            panic!("stock clutch missing");
        };
        assert_eq!(clutch.action, MouseSensitivityAction::Clutch);
        assert_eq!((clutch.x, clutch.y, clutch.independent), (400, 400, false));
    }
    let expected_key = MouseKeyBinding {
        input: Input::SensitivityClutch,
        layer: Second,
        hid_usage: 6,
        modifiers: vec![MouseKeyModifier::LeftControl],
    };
    assert_eq!(
        edited.profile.mouse_keys[&edited_device].as_slice(),
        std::slice::from_ref(&expected_key)
    );
    let expected_rows: Vec<_> = stock_rows
        .iter()
        .filter_map(|row| match (row.input, row.layer) {
            (Input::SensitivityClutch, Second) => None,
            (Input::SecondaryClick, Second) => Some(row.clone().with_action(Action::Forward)),
            (Input::WheelModeToggle, Base) => Some(row.clone().with_action(Action::Disabled)),
            _ => Some(row.clone()),
        })
        .collect();
    assert_eq!(edited_rows.len(), expected_rows.len());
    assert!(edited_rows.iter().all(|row| expected_rows.contains(row)));
    assert_eq!(edited.profile.imported_mice[&edited_device].target, None);

    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(stock.clone(), ImportConflict::KeepBoth)
        .unwrap();
    let convert =
        |row: &razinux_core::workspace::MouseButtonBinding| WorkspaceEdit::EditMouseBindings {
            profile,
            device: stock_device,
            changes: vec![MouseBindingEdit::ButtonToKey {
                original: row.clone(),
                hid_usage: expected_key.hid_usage,
                modifiers: expected_key.modifiers.clone(),
            }],
        };
    let before = workspace.clone();
    assert!(matches!(
        workspace.edit(convert(find_row(Input::PrimaryClick, Base))),
        Err(WorkspaceError::Invalid(_))
    ));
    assert_eq!(workspace, before);
    workspace
        .edit(convert(find_row(Input::SensitivityClutch, Second)))
        .unwrap();
    let saved = decode_workspace(&encode_workspace(&workspace).unwrap())
        .unwrap()
        .export_profile(profile)
        .unwrap();
    assert_eq!(saved.profile.mouse_keys[&stock_device], [expected_key]);
    assert_eq!(saved.profile.imported_mice[&stock_device].target, None);

    let mut unsupported = file;
    let Record::Decoded { payload, .. } = &mut unsupported.profiles[0] else {
        panic!("stock record rejected");
    };
    payload["mappings"] = serde_json::json!([
        {"inputID":"DKM_M_106","inputType":"DKMInput","outputType":"unknownGroup"},
        {"inputID":"DKM_M_01","inputType":"DKMInput","outputType":"disableGroup"}
    ]);
    let draft = unsupported.draft_basilisk_v3_profile(0).unwrap();
    let rows = &draft.profile.mouse_buttons[&device(&draft)];
    assert_eq!(rows.len(), 25);
    assert!(rows.iter().all(|row| row.input != Input::SensitivityUp));
    assert!(
        rows.iter()
            .all(|row| (row.input, row.layer) != (Input::WheelModeToggle, Base))
    );
}

#[test]
fn deathadder_macro_import_keeps_variant_playback_and_paired_holds() {
    use MouseBindingInput as Input;
    use MouseButtonLayer::{Base, Second};
    use MouseMacroPlayback as Playback;
    use razinux_core::workspace::MouseBindingEdit;

    for (bytes, top_mode) in [
        (
            include_bytes!("fixtures/deathadder-182-linked-macros.synapse4").as_slice(),
            Playback::Toggle,
        ),
        (
            include_bytes!("fixtures/deathadder-194-linked-macros.synapse4").as_slice(),
            Playback::WhileHeld,
        ),
    ] {
        let source = Synapse4File::from_bytes(bytes).unwrap();
        let stock_report = source.draft_deathadder_v3_pro_profile_report(0).unwrap();
        let report = source.draft_deathadder_v3_pro_profile_report(1).unwrap();
        assert_eq!(report.skipped_macro_assignments, 0);
        let bundle = report.bundle;
        let (&device, mouse) = bundle.profile.imported_mice.first_key_value().unwrap();
        assert_eq!(
            Some(mouse),
            stock_report.bundle.profile.imported_mice.values().next()
        );
        assert!(mouse.target.is_none() && bundle.profile.devices.is_empty());
        assert_eq!(
            bundle.profile.mouse_layer_triggers[&device],
            [Input::SideFront]
        );
        let [item] = bundle.macros.as_slice() else {
            panic!("expected one saved macro");
        };
        let buttons = &bundle.profile.mouse_buttons[&device];
        let links = &bundle.profile.mouse_macros[&device];
        let expected = [
            (Input::SecondaryClick, Base, Playback::Once),
            (
                Input::SecondaryClick,
                Second,
                Playback::Repeat(std::num::NonZeroU32::new(4).unwrap()),
            ),
            (Input::SideBack, Base, Playback::WhileHeld),
            (Input::SensitivityCycle, Second, top_mode),
            (Input::WheelDown, Base, Playback::Queue),
        ];
        assert_eq!(links.len(), expected.len());
        assert_eq!(buttons.len(), 9);
        for (input, layer, playback) in expected {
            assert!(links.iter().any(|row| row.input == input
                && row.layer == layer
                && row.playback == playback
                && row.macro_id == item.id));
            assert!(
                !buttons
                    .iter()
                    .any(|row| row.input == input && row.layer == layer)
            );
        }
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(bundle.clone(), ImportConflict::Reject)
            .unwrap();
        let assign = |input| WorkspaceEdit::EditMouseBindings {
            profile,
            device,
            changes: vec![MouseBindingEdit::ButtonToMacro {
                original: buttons
                    .iter()
                    .find(|row| row.input == input && row.layer == Base)
                    .unwrap()
                    .clone(),
                macro_id: item.id,
                playback: MouseMacroPlayback::Once,
            }],
        };
        assert!(matches!(
            workspace.edit(assign(Input::PrimaryClick)),
            Err(WorkspaceError::Invalid(_))
        ));
        assert_eq!(workspace.export_profile(profile).unwrap(), bundle);
        workspace.edit(assign(Input::WheelUp)).unwrap();
        let restored = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        let saved = restored.export_profile(profile).unwrap();
        assert_eq!(
            saved.profile.mouse_layer_triggers,
            bundle.profile.mouse_layer_triggers
        );
        assert!(
            saved.profile.mouse_macros[&device]
                .iter()
                .any(|row| row.input == Input::WheelUp
                    && row.layer == Base
                    && row.macro_id == item.id
                    && row.playback == Playback::Once)
        );
        assert!(
            links
                .iter()
                .all(|row| saved.profile.mouse_macros[&device].contains(row))
        );
    }
}

#[test]
fn deathadder_macro_import_reports_missing_assignments_in_the_cli() {
    for product in [182, 194] {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "tests/fixtures/deathadder-{product}-excluded-macros.synapse4"
        ));
        let output = Command::new(env!("CARGO_BIN_EXE_razinux"))
            .arg("prepare-synapse4-deathadder-v3-pro")
            .arg(fixture)
            .arg("2")
            .output()
            .unwrap();
        assert!(output.status.success());
        assert_eq!(output.stderr, b"Skipped 5 macro assignments\n");
        let draft = decode_profile(&output.stdout).unwrap();
        assert!(draft.macros.is_empty() && draft.profile.mouse_macros.is_empty());
        let (&device, rows) = draft.profile.mouse_buttons.first_key_value().unwrap();
        assert_eq!(rows.len(), 9);
        assert!(
            !rows
                .iter()
                .any(|row| row.input == MouseBindingInput::SecondaryClick)
        );
        assert_eq!(
            draft.profile.mouse_layer_triggers[&device],
            [MouseBindingInput::SideFront]
        );
    }
}

#[test]
fn deathadder_standard_macro_import_refuses_held_sensitivity_playback() {
    let mut source = Synapse4File::from_bytes(include_bytes!(
        "fixtures/deathadder-182-linked-macros.synapse4"
    ))
    .unwrap();
    let Record::Decoded { payload, .. } = &mut source.profiles[1] else {
        panic!("expected decoded macro profile");
    };
    payload["mappings"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["inputID"] == "DKM_SB_03")
        .unwrap()["macroGroup"]["macroPlaybackOption"] = "ContinuousHeld".into();
    let report = source.draft_deathadder_v3_pro_profile_report(1).unwrap();
    assert_eq!(report.skipped_macro_assignments, 1);
    let links = report.bundle.profile.mouse_macros.values().next().unwrap();
    assert_eq!(links.len(), 4);
    assert!(
        !links
            .iter()
            .any(|row| row.input == MouseBindingInput::SensitivityCycle)
    );
}

#[test]
fn deathadder_v3_pro_import_keeps_transport_rates_and_full_dpi_stages() {
    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/deathadder-v3-pro.synapse4")).unwrap();
    let mut workspace = Workspace::default();
    for index in 0..6 {
        let draft = file.draft_deathadder_v3_pro_profile(index).unwrap();
        let mouse = draft.profile.imported_mice.values().next().unwrap();
        let performance = mouse.performance.as_ref().unwrap();
        assert_eq!(mouse.model, "Razer DeathAdder V3 Pro");
        assert!(
            mouse.target.is_none()
                && mouse.brightness.is_none()
                && draft.profile.devices.is_empty()
        );
        assert_eq!(
            mouse.polling_hz.unwrap(),
            if index == 1 { 500 } else { 1000 }
        );
        assert_eq!(
            performance.wireless_polling_hz.unwrap(),
            if index == 2 { 125 } else { 1000 }
        );
        assert_eq!(performance.dpi, [800, 800]);
        assert_eq!(performance.dpi_stages_enabled, index != 5);
        assert_eq!(
            performance.visible_dpi_stages,
            [true, true, index != 4, true, true]
        );
        assert_eq!(mouse.sensitivity.as_ref().unwrap().stages.len(), 5);
        let independent = matches!(index, 3 | 4);
        assert_eq!(mouse.sensitivity.as_ref().unwrap().separate_xy, independent);
        assert_eq!(
            mouse.sensitivity.as_ref().unwrap().active,
            if independent { 4 } else { 2 }
        );
        assert_eq!(
            mouse.sensitivity.as_ref().unwrap().stages[4],
            if independent {
                [30_000, 29_950]
            } else {
                [6_400, 6_400]
            }
        );
        let profile = workspace
            .import_profile(draft.clone(), ImportConflict::KeepBoth)
            .unwrap();
        let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reloaded.export_profile(profile).unwrap(), draft);
    }
}

#[test]
fn deathadder_v3_pro_import_checks_active_stage_visibility_and_transport_scope() {
    let fixture = include_bytes!("fixtures/deathadder-v3-pro.synapse4");
    let mut file = Synapse4File::from_bytes(fixture).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[4] else {
        panic!("hidden-stage record rejected");
    };
    payload["dpiStages"]["active"] = 3.into();
    assert!(file.draft_deathadder_v3_pro_profile(4).is_err());

    let mut file = Synapse4File::from_bytes(fixture).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("stock record rejected");
    };
    payload["pollingRateWireless"] = 8_000.into();
    assert!(file.draft_deathadder_v3_pro_profile(0).is_err());
    file.product_id = 195;
    assert!(file.draft_deathadder_v3_pro_profile(1).is_err());
}

#[test]
fn deathadder_v3_pro_preserves_stock_actions_and_paired_layer_holds() {
    use MouseBindingInput::{PrimaryClick, SecondaryClick, SensitivityCycle, SideBack, SideFront};
    use MouseButtonLayer::{Base, Second};
    use razinux_core::workspace::{
        MouseBindingEdit, MouseButtonAction as Action, MouseKeyBinding, MouseKeyModifier,
        PairedLayerHoldEdit, SavedMouseAssignment,
    };

    let file = Synapse4File::from_bytes(include_bytes!(
        "fixtures/deathadder-v3-pro-buttons.synapse4"
    ))
    .unwrap();
    let stock = file.draft_deathadder_v3_pro_profile(0).unwrap();
    let edited = file.draft_deathadder_v3_pro_profile(1).unwrap();
    let device = |draft: &ProfileBundle| *draft.profile.imported_mice.first_key_value().unwrap().0;
    let stock_rows = &stock.profile.mouse_buttons[&device(&stock)];
    assert_eq!(stock_rows.len(), 16);
    for layer in [Base, Second] {
        assert_eq!(
            stock_rows.iter().filter(|row| row.layer == layer).count(),
            8
        );
        assert!(stock_rows.contains(&SideFront.standard_mouse_default_button(layer).unwrap()));
    }
    let id = device(&edited);
    let expected_key = MouseKeyBinding {
        input: SideBack,
        layer: Second,
        hid_usage: 6,
        modifiers: vec![MouseKeyModifier::LeftControl],
    };
    assert_eq!(edited.profile.mouse_keys[&id], [expected_key]);
    assert_eq!(edited.profile.mouse_layer_triggers[&id], [SideFront]);
    let expected: Vec<_> = stock_rows
        .iter()
        .filter_map(|row| match (row.input, row.layer) {
            (SideFront, _) | (SideBack, Second) => None,
            (SecondaryClick, Second) => Some(row.clone().with_action(Action::Forward)),
            (SensitivityCycle, Base) => Some(row.clone().with_action(Action::Disabled)),
            _ => Some(row.clone()),
        })
        .collect();
    assert_eq!(edited.profile.mouse_buttons[&id], expected);

    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(edited, ImportConflict::KeepBoth)
        .unwrap();
    let apply = |change| WorkspaceEdit::EditMouseBindings {
        profile,
        device: id,
        changes: vec![MouseBindingEdit::PairedLayerHold(change)],
    };
    let primary = |layer| {
        SavedMouseAssignment::Button(PrimaryClick.standard_mouse_default_button(layer).unwrap())
    };
    let before = workspace.clone();
    assert!(matches!(
        workspace.edit(apply(PairedLayerHoldEdit::Set {
            base: primary(Base),
            second: primary(Second),
        })),
        Err(WorkspaceError::Invalid(_))
    ));
    assert_eq!(workspace, before);
    workspace
        .edit(apply(PairedLayerHoldEdit::Remove {
            input: SideFront,
            base: None,
        }))
        .unwrap();
    let saved = decode_workspace(&encode_workspace(&workspace).unwrap())
        .unwrap()
        .export_profile(profile)
        .unwrap();
    assert_eq!(saved.profile.mouse_buttons[&id].len(), 15);
    assert!(!saved.profile.mouse_layer_triggers.contains_key(&id));
    assert_eq!(
        saved.profile.mouse_keys[&id],
        before.profiles[0].mouse_keys[&id]
    );
    for layer in [Base, Second] {
        assert!(
            saved.profile.mouse_buttons[&id]
                .contains(&SideFront.standard_mouse_default_button(layer).unwrap())
        );
    }
    assert!(saved.profile.imported_mice[&id].target.is_none());
}

#[test]
fn deathadder_v3_pro_import_keeps_media_sensitivity_and_repeat_edits() {
    use MouseBindingInput::{SecondaryClick, SensitivityCycle, SideFront};
    use MouseButtonLayer::{Base, Second};
    use razinux_core::{
        settings::MediaKey,
        workspace::{MouseButtonAction as Action, MouseSensitivityAction},
    };

    let file = Synapse4File::from_bytes(include_bytes!(
        "fixtures/deathadder-v3-pro-buttons.synapse4"
    ))
    .unwrap();
    let draft = file.draft_deathadder_v3_pro_profile(2).unwrap();
    let rows = draft.profile.mouse_buttons.values().next().unwrap();
    let row = |input, layer| {
        rows.iter()
            .find(|row| row.input == input && row.layer == layer)
            .unwrap()
    };
    assert_eq!(rows.len(), 16);
    assert_eq!(
        row(SideFront, Base).action,
        Action::Media {
            key: MediaKey::VolumeUp,
            use_turbo: Some(true)
        }
    );
    let Action::Sensitivity(step) = &row(SensitivityCycle, Base).action else {
        panic!("sensitivity cycle missing");
    };
    assert_eq!(step.action, MouseSensitivityAction::CycleDown);
    assert_eq!((step.x, step.y, step.independent), (800, 800, false));
    let repeated = row(SecondaryClick, Second);
    assert_eq!(repeated.action, Action::Forward);
    let turbo = repeated.turbo.unwrap();
    assert!(turbo.enabled);
    assert_eq!(turbo.keys_per_second.unwrap().get(), 10);
}

#[test]
fn deathadder_hyperpolling_import_preserves_transport_rates_and_buttons() {
    use razinux_core::workspace::MouseButtonAction;

    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/deathadder-hyperpolling.synapse4"))
            .unwrap();
    let mut workspace = Workspace::default();
    for (index, (wired, wireless)) in [
        (1000, 1000),
        (500, 2000),
        (125, 4000),
        (1000, 8000),
        (1000, 1000),
    ]
    .into_iter()
    .enumerate()
    {
        let draft = file.draft_deathadder_v3_pro_profile(index).unwrap();
        let (&id, mouse) = draft.profile.imported_mice.first_key_value().unwrap();
        assert_eq!(
            mouse.model,
            "Razer DeathAdder V3 Pro Hyperpolling Technology"
        );
        assert!(mouse.target.is_none() && draft.profile.devices.is_empty());
        let performance = mouse.performance.as_ref().unwrap();
        assert_eq!(
            (
                mouse.polling_hz.unwrap(),
                performance.wireless_polling_hz.unwrap()
            ),
            (wired, wireless)
        );
        assert_eq!(performance.dpi_stages_enabled, index != 4);
        assert_eq!(
            performance.visible_dpi_stages,
            [true, true, index != 3, true, true]
        );
        let buttons = &draft.profile.mouse_buttons[&id];
        if index == 3 {
            assert_eq!(mouse.sensitivity.as_ref().unwrap().active, 4);
            assert_eq!(
                mouse.sensitivity.as_ref().unwrap().stages[4],
                [30_000, 29_950]
            );
            assert!(mouse.sensitivity.as_ref().unwrap().separate_xy);
            assert_eq!(
                draft.profile.mouse_layer_triggers[&id],
                [MouseBindingInput::SideFront]
            );
            assert_eq!(buttons.len(), 14);
            assert!(
                buttons
                    .iter()
                    .any(|row| row.input == MouseBindingInput::SecondaryClick
                        && row.layer == MouseButtonLayer::Second
                        && row.action == MouseButtonAction::Forward)
            );
        } else {
            assert_eq!(buttons.len(), 16);
            assert!(!draft.profile.mouse_layer_triggers.contains_key(&id));
        }
        let profile = workspace
            .import_profile(draft.clone(), ImportConflict::KeepBoth)
            .unwrap();
        let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reloaded.export_profile(profile).unwrap(), draft);
    }
}

#[test]
fn deathadder_hyperpolling_import_rejects_high_wired_and_unknown_wireless_rates() {
    let fixture = include_bytes!("fixtures/deathadder-hyperpolling.synapse4");
    for (field, invalid_rate) in [("pollingRate", 2000), ("pollingRateWireless", 16000)] {
        let mut file = Synapse4File::from_bytes(fixture).unwrap();
        let Record::Decoded { payload, .. } = &mut file.profiles[3] else {
            panic!("high-rate record rejected");
        };
        payload[field] = invalid_rate.into();
        assert!(file.draft_deathadder_v3_pro_profile(3).is_err());
    }
}

#[test]
fn dual_rate_mouse_presets_match_their_reference_stock_exports() {
    let cobra = Synapse4File::from_bytes(include_bytes!("fixtures/cobra-pro.synapse4")).unwrap();
    let deathadder =
        Synapse4File::from_bytes(include_bytes!("fixtures/deathadder-v3-pro.synapse4")).unwrap();
    let hyperpolling =
        Synapse4File::from_bytes(include_bytes!("fixtures/deathadder-hyperpolling.synapse4"))
            .unwrap();
    for (stock, preset) in [
        (
            cobra.draft_cobra_pro_profile(0).unwrap(),
            ProfileBundle::cobra_pro_default_profile("Cobra preset".into()),
        ),
        (
            deathadder.draft_deathadder_v3_pro_profile(0).unwrap(),
            ProfileBundle::deathadder_v3_pro_default_profile("DeathAdder preset".into()),
        ),
        (
            hyperpolling.draft_deathadder_v3_pro_profile(0).unwrap(),
            ProfileBundle::deathadder_v3_pro_hyperpolling_default_profile(
                "HyperPolling preset".into(),
            ),
        ),
    ] {
        let (stock_entry, stock_mouse) = stock.profile.imported_mice.first_key_value().unwrap();
        let (preset_entry, preset_mouse) = preset.profile.imported_mice.first_key_value().unwrap();
        assert_ne!(preset_entry, stock_entry);
        assert_eq!(preset_mouse, stock_mouse);
        assert_eq!(
            preset.profile.mouse_buttons[preset_entry],
            stock.profile.mouse_buttons[stock_entry]
        );
        assert!(preset.profile.devices.is_empty());
        assert_eq!(
            decode_profile(&encode_profile(&preset).unwrap()).unwrap(),
            preset
        );
    }
}

#[test]
fn saved_dual_rate_polling_edits_use_each_models_exported_rates() {
    let cobra = Synapse4File::from_bytes(include_bytes!("fixtures/cobra-pro.synapse4")).unwrap();
    let deathadder =
        Synapse4File::from_bytes(include_bytes!("fixtures/deathadder-v3-pro.synapse4")).unwrap();
    let hyperpolling =
        Synapse4File::from_bytes(include_bytes!("fixtures/deathadder-hyperpolling.synapse4"))
            .unwrap();
    for (stock, reference) in [
        (
            cobra.draft_cobra_pro_profile(0).unwrap(),
            cobra.draft_cobra_pro_profile(1).unwrap(),
        ),
        (
            deathadder.draft_deathadder_v3_pro_profile(0).unwrap(),
            deathadder.draft_deathadder_v3_pro_profile(2).unwrap(),
        ),
        (
            hyperpolling.draft_deathadder_v3_pro_profile(0).unwrap(),
            hyperpolling.draft_deathadder_v3_pro_profile(2).unwrap(),
        ),
    ] {
        let (&device, mouse) = stock.profile.imported_mice.first_key_value().unwrap();
        let (limits, expected) = mouse.editable_performance().unwrap();
        let (_, edited) = reference
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap()
            .editable_performance()
            .unwrap();
        let original_mouse = mouse.clone();
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::KeepBoth)
            .unwrap();
        let mut wanted = workspace.clone();
        let create_edit = |edited| WorkspaceEdit::EditSavedMousePerformance {
            profile,
            device,
            expected: expected.clone(),
            edited,
        };
        let mut unsupported = edited.clone();
        unsupported.dual_rate.as_mut().unwrap().wireless_polling_hz = Some(8000);
        if !limits.wireless_polling_hz.contains(&8000) {
            assert!(matches!(
                workspace.edit(create_edit(unsupported)),
                Err(WorkspaceError::Invalid(_))
            ));
            assert_eq!(workspace, wanted);
        }
        workspace.edit(create_edit(edited.clone())).unwrap();
        wanted.profiles[0].imported_mice.insert(
            device,
            razinux_core::workspace::ImportedMouseProfile {
                sensitivity: Some(edited.sensitivity),
                polling_hz: Some(edited.polling_hz),
                performance: edited.dual_rate,
                ..original_mouse
            },
        );
        assert_eq!(
            decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap(),
            wanted
        );
    }
}

#[test]
fn saved_dual_rate_edits_preserve_hidden_rows_and_disabled_banks() {
    let file = Synapse4File::from_bytes(include_bytes!("fixtures/cobra-pro.synapse4")).unwrap();
    for index in [3, 4] {
        let stock = file.draft_cobra_pro_profile(index).unwrap();
        let (&device, mouse) = stock.profile.imported_mice.first_key_value().unwrap();
        let (_, expected) = mouse.editable_performance().unwrap();
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(stock, ImportConflict::KeepBoth)
            .unwrap();
        let before = workspace.clone();
        let create_edit = |edited| WorkspaceEdit::EditSavedMousePerformance {
            profile,
            device,
            expected: expected.clone(),
            edited,
        };
        let mut unsupported = expected.clone();
        unsupported.sensitivity.stages[2] = [1700; 2];
        assert!(matches!(
            workspace.edit(create_edit(unsupported)),
            Err(WorkspaceError::Invalid(_))
        ));
        assert_eq!(workspace, before);
        let mut unsupported = expected.clone();
        unsupported.dual_rate.as_mut().unwrap().dpi = [850; 2];
        assert!(matches!(
            workspace.edit(create_edit(unsupported)),
            Err(WorkspaceError::Invalid(_))
        ));
        if index == 3 {
            let mut hidden = expected.clone();
            hidden.sensitivity.active = 2;
            assert!(matches!(
                workspace.edit(create_edit(hidden)),
                Err(WorkspaceError::Invalid(_))
            ));
        }
        let mut edited = expected.clone();
        edited.dual_rate.as_mut().unwrap().wireless_polling_hz = Some(4000);
        if index == 3 {
            edited.sensitivity.stages[4][1] = 29900;
        }
        workspace.edit(create_edit(edited.clone())).unwrap();
        let saved = &workspace.profiles[0].imported_mice[&device];
        assert_eq!(saved.editable_performance().unwrap().1, edited);
        assert_eq!(
            saved.sensitivity.as_ref().unwrap().stages[2],
            expected.sensitivity.stages[2]
        );
    }
}

#[test]
fn saved_cobra_lighting_matches_the_reference_and_preserves_the_rest_of_the_profile() {
    let file = Synapse4File::from_bytes(include_bytes!("fixtures/cobra-pro.synapse4")).unwrap();
    let stock = file.draft_cobra_pro_profile(0).unwrap();
    let disabled = file.draft_cobra_pro_profile(2).unwrap();
    let (&device, mouse) = stock.profile.imported_mice.first_key_value().unwrap();
    let (_, expected) = mouse.editable_lighting().unwrap();
    let (_, edited) = disabled
        .profile
        .imported_mice
        .values()
        .next()
        .unwrap()
        .editable_lighting()
        .unwrap();
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(stock, ImportConflict::KeepBoth)
        .unwrap();
    let before = workspace.clone();
    let edit = |edited| WorkspaceEdit::EditSavedMouseLighting {
        profile,
        device,
        expected,
        edited,
    };
    let mut invalid = edited;
    invalid.smart_dimming.as_mut().unwrap().percent = 51;
    assert!(matches!(
        workspace.edit(edit(invalid)),
        Err(WorkspaceError::Invalid(_))
    ));
    assert!(matches!(
        workspace.edit(edit(razinux_core::workspace::SavedMouseLighting {
            brightness: None,
            ..edited
        })),
        Err(WorkspaceError::Invalid(_))
    ));
    assert_eq!(workspace, before);
    workspace.edit(edit(edited)).unwrap();
    let mut wanted = before;
    let mouse = wanted.profiles[0].imported_mice.get_mut(&device).unwrap();
    mouse.brightness = edited.brightness;
    mouse.smart_dimming = edited.smart_dimming;
    assert_eq!(
        decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap(),
        wanted
    );
    assert!(matches!(
        workspace.edit(edit(edited)),
        Err(WorkspaceError::Conflict)
    ));
}

#[test]
fn cobra_pro_import_preserves_measured_performance_and_light_levels() {
    use razinux_core::workspace::SavedBrightness;
    use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

    let file = Synapse4File::from_bytes(include_bytes!("fixtures/cobra-pro.synapse4")).unwrap();
    let mut workspace = Workspace::default();
    let cases = [
        ((1000, 1000), (true, 33), (true, 25)),
        ((500, 125), (true, 61), (true, 50)),
        ((1000, 4000), (false, 61), (false, 50)),
        ((1000, 8000), (true, 33), (true, 0)),
        ((1000, 1000), (true, 33), (true, 25)),
    ];
    let setting = |(enabled, percent)| Some(SavedBrightness { enabled, percent });
    for (index, (rates, brightness, dimming)) in cases.into_iter().enumerate() {
        let draft = file.draft_cobra_pro_profile(index).unwrap();
        let mouse = draft.profile.imported_mice.values().next().unwrap();
        assert_eq!(mouse.model, "Razer Cobra Pro");
        assert!(mouse.target.is_none() && draft.profile.devices.is_empty());
        assert_eq!(mouse.brightness, setting(brightness));
        assert_eq!(mouse.smart_dimming, setting(dimming));
        let performance = mouse.performance.as_ref().unwrap();
        assert_eq!(
            (
                mouse.polling_hz.unwrap(),
                performance.wireless_polling_hz.unwrap()
            ),
            rates
        );
        assert_eq!(performance.dpi, [800, 800]);
        assert_eq!(performance.dpi_stages_enabled, index != 4);
        assert_eq!(
            performance.visible_dpi_stages,
            [true, true, index != 3, true, true]
        );
        if index == 3 {
            assert_eq!(mouse.sensitivity.as_ref().unwrap().active, 4);
            assert_eq!(
                mouse.sensitivity.as_ref().unwrap().stages[4],
                [30_000, 29_950]
            );
            assert!(mouse.sensitivity.as_ref().unwrap().separate_xy);
        }
        let profile = workspace
            .import_profile(draft.clone(), ImportConflict::KeepBoth)
            .unwrap();
        let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        assert_eq!(reloaded.export_profile(profile).unwrap(), draft);
    }
}

#[test]
fn cobra_pro_import_rejects_unsupported_product_and_values() {
    let fixture = include_bytes!("fixtures/cobra-pro.synapse4");
    let mut file = Synapse4File::from_bytes(fixture).unwrap();
    file.product_id = 176;
    assert!(file.draft_cobra_pro_profile(0).is_err());
    let mut file = Synapse4File::from_bytes(fixture).unwrap();
    file.category = "KEYBOARD".into();
    assert!(file.draft_cobra_pro_profile(0).is_err());
    for (field, invalid_value) in [
        ("pollingRate", 4000.into()),
        ("pollingRateWireless", 16000.into()),
        (
            "brightness",
            serde_json::json!({"isEnabled": false, "value": 101}),
        ),
        (
            "smartDimming",
            serde_json::json!({"isEnabled": false, "value": 33}),
        ),
    ] {
        let mut file = Synapse4File::from_bytes(fixture).unwrap();
        let Record::Decoded { payload, .. } = &mut file.profiles[2] else {
            panic!("Cobra Pro writer record rejected");
        };
        payload[field] = invalid_value;
        assert!(file.draft_cobra_pro_profile(2).is_err());
    }
}

#[test]
fn cobra_pro_imports_both_button_layers_and_restores_model_defaults() {
    use MouseBindingInput::{
        ProfileCycle, SecondaryClick, SensitivityDown, SensitivityUp, SideFront,
    };
    use MouseButtonLayer::{Base, Second};
    use razinux_core::workspace::{
        MouseBindingEdit, MouseButtonAction as Action, MouseProfileNavigation as Navigate,
        MouseSensitivityAction, MouseSensitivityBinding, PairedLayerHoldEdit, SavedMouseAssignment,
    };

    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/cobra-pro-buttons.synapse4")).unwrap();
    let stock = file.draft_cobra_pro_profile(0).unwrap();
    let edited = file.draft_cobra_pro_profile(1).unwrap();
    let reference_reset = file.draft_cobra_pro_profile(2).unwrap();
    let held = file.draft_cobra_pro_profile(3).unwrap();
    let device = |draft: &ProfileBundle| *draft.profile.imported_mice.first_key_value().unwrap().0;
    let stock_rows = &stock.profile.mouse_buttons[&device(&stock)];
    let stage = |action| {
        Action::Sensitivity(MouseSensitivityBinding {
            action,
            x: 800,
            y: 800,
            independent: false,
        })
    };
    for layer in [Base, Second] {
        assert_eq!(
            stock_rows.iter().filter(|row| row.layer == layer).count(),
            10
        );
        for (input, action) in [
            (SensitivityUp, stage(MouseSensitivityAction::StageUp)),
            (SensitivityDown, stage(MouseSensitivityAction::StageDown)),
            (ProfileCycle, Action::SwitchProfile(Navigate::CycleUp)),
        ] {
            assert!(
                stock_rows
                    .iter()
                    .any(|row| row.layer == layer && row.input == input && row.action == action)
            );
        }
    }
    let edited_device = device(&edited);
    assert_eq!(
        edited.profile.mouse_layer_triggers[&edited_device],
        [SideFront]
    );
    let edited_rows = &edited.profile.mouse_buttons[&edited_device];
    assert_eq!(edited_rows.len(), 18);
    for (input, layer, action) in [
        (ProfileCycle, Base, Action::Back),
        (
            ProfileCycle,
            Second,
            Action::SwitchProfile(Navigate::CycleDown),
        ),
        (SecondaryClick, Second, Action::Forward),
    ] {
        assert!(
            edited_rows
                .iter()
                .any(|row| row.layer == layer && row.input == input && row.action == action)
        );
    }
    assert!(edited_rows.iter().all(|row| row.input != SideFront));

    let held_device = device(&held);
    assert_eq!(
        held.profile.mouse_layer_triggers[&held_device],
        [SensitivityUp, SensitivityDown, ProfileCycle]
    );
    assert_eq!(held.profile.mouse_buttons[&held_device].len(), 14);

    let mut workspace = Workspace::default();
    for (draft, inputs, reset) in [
        (edited, &[SideFront][..], &reference_reset),
        (
            held,
            &[SensitivityUp, SensitivityDown, ProfileCycle][..],
            &stock,
        ),
    ] {
        let id = device(&draft);
        let profile = workspace
            .import_profile(draft, ImportConflict::KeepBoth)
            .unwrap();
        let change = |changes| WorkspaceEdit::EditMouseBindings {
            profile,
            device: id,
            changes,
        };
        workspace
            .edit(change(
                inputs
                    .iter()
                    .map(|&input| {
                        MouseBindingEdit::PairedLayerHold(PairedLayerHoldEdit::Remove {
                            input,
                            base: None,
                        })
                    })
                    .collect(),
            ))
            .unwrap();
        let saved = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        let rows = &saved.profile.mouse_buttons[&id];
        let reference_rows = &reset.profile.mouse_buttons[&device(reset)];
        assert_eq!(rows.len(), reference_rows.len());
        assert!(reference_rows.iter().all(|row| rows.contains(row)));
        assert!(!saved.profile.mouse_layer_triggers.contains_key(&id));
        assert!(saved.profile.imported_mice[&id].target.is_none());

        if inputs.contains(&ProfileCycle) {
            let assignment = |layer| {
                SavedMouseAssignment::Button(
                    rows.iter()
                        .find(|row| row.input == ProfileCycle && row.layer == layer)
                        .unwrap()
                        .clone(),
                )
            };
            workspace
                .edit(change(vec![MouseBindingEdit::PairedLayerHold(
                    PairedLayerHoldEdit::Set {
                        base: assignment(Base),
                        second: assignment(Second),
                    },
                )]))
                .unwrap();
            let saved = workspace.export_profile(profile).unwrap();
            assert_eq!(saved.profile.mouse_layer_triggers[&id], [ProfileCycle]);
        }
    }
}

#[test]
fn cobra_pro_imports_linked_macros_and_deduplicates_shared_records() {
    use MouseBindingInput::{ProfileCycle, SensitivityUp, SideBack, SideFront, WheelClick};
    use MouseButtonLayer::{Base, Second};
    use MouseMacroPlayback::{Once, Queue, Repeat, Toggle, WhileHeld};
    use razinux_core::workspace::MouseBindingEdit;
    use std::num::NonZeroU32;

    let fixture = include_bytes!("fixtures/cobra-pro-linked-macros.synapse4");
    let file = Synapse4File::from_bytes(fixture).unwrap();
    assert_eq!(file.macros.len(), 2);
    let linked = file.draft_cobra_pro_profile_with_macros(0).unwrap();
    let (&device, mouse) = linked.profile.imported_mice.first_key_value().unwrap();
    assert!(mouse.target.is_none() && linked.profile.devices.is_empty());
    assert_eq!(linked.macros.len(), 1);
    let macro_id = linked.macros[0].id;
    let bindings = &linked.profile.mouse_macros[&device];
    assert_eq!(bindings.len(), 5);
    assert_eq!(linked.profile.mouse_buttons[&device].len(), 15);
    let expected = [
        (WheelClick, Base, Once),
        (SideFront, Second, Repeat(NonZeroU32::new(4).unwrap())),
        (SensitivityUp, Base, WhileHeld),
        (ProfileCycle, Second, Toggle),
        (SideBack, Base, Queue),
    ];
    for (input, layer, playback) in expected {
        assert!(bindings.iter().any(|entry| {
            (entry.input, entry.layer, entry.playback, entry.macro_id)
                == (input, layer, playback, macro_id)
        }));
        assert!(
            linked.profile.mouse_buttons[&device]
                .iter()
                .all(|entry| (entry.input, entry.layer) != (input, layer))
        );
    }

    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(linked.clone(), ImportConflict::KeepBoth)
        .unwrap();
    let reloaded = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reloaded.export_profile(profile).unwrap(), linked);
    let stock = linked.profile.mouse_buttons[&device]
        .iter()
        .find(|row| row.input == SideFront && row.layer == Base)
        .unwrap()
        .clone();
    workspace
        .edit(WorkspaceEdit::EditMouseBindings {
            profile,
            device,
            changes: vec![MouseBindingEdit::ButtonToMacro {
                original: stock,
                macro_id,
                playback: MouseMacroPlayback::Once,
            }],
        })
        .unwrap();
    let saved = workspace.export_profile(profile).unwrap();
    assert!(
        saved.profile.mouse_macros[&device]
            .iter()
            .any(|entry| entry.input == SideFront
                && entry.layer == Base
                && entry.macro_id == macro_id
                && entry.playback == Once)
    );

    let mut missing =
        Synapse4File::from_bytes(include_bytes!("fixtures/cobra-pro-excluded-macro.synapse4"))
            .unwrap();
    assert_eq!(missing.macros.len(), 0);
    assert!(
        missing
            .draft_cobra_pro_profile_with_macros(0)
            .unwrap_err()
            .to_string()
            .contains("No decoded macro record")
    );
    let recovered = missing.draft_cobra_pro_profile(0).unwrap();
    assert!(recovered.macros.is_empty() && recovered.profile.mouse_macros.is_empty());
    let recovered_buttons = recovered.profile.mouse_buttons.values().next().unwrap();
    assert_eq!(recovered_buttons, &linked.profile.mouse_buttons[&device]);

    missing.macros = Synapse4File::from_bytes(fixture).unwrap().macros;
    let Record::Decoded { name, .. } = &mut missing.macros[1] else {
        panic!("writer emitted an invalid duplicate");
    };
    name.push_str(" duplicate");
    assert!(
        missing
            .draft_cobra_pro_profile_with_macros(0)
            .unwrap_err()
            .to_string()
            .contains("Conflicting macro records")
    );
}

#[test]
fn modern_huntsman_saved_profiles_preserve_model_and_measured_settings() {
    use SavedKeyboardLayer::{Base, Second};
    use razinux_core::workspace::{
        AnalogKeyboardModel, ImportedKeyboardProfile, SavedKeyboardLayer,
    };

    for (fixture, expected, key_count) in [
        (
            include_bytes!("fixtures/huntsman-8khz-saved-profile.synapse4").as_slice(),
            AnalogKeyboardModel::HuntsmanV3Pro8Khz,
            102,
        ),
        (
            include_bytes!("fixtures/huntsman-signature-saved-profile.synapse4").as_slice(),
            AnalogKeyboardModel::HuntsmanSignatureEdition,
            82,
        ),
        (
            include_bytes!("fixtures/huntsman-analogue-720.synapse4").as_slice(),
            AnalogKeyboardModel::HuntsmanV3ProTenkeyless8Khz,
            82,
        ),
        (
            include_bytes!("fixtures/huntsman-analogue-721.synapse4").as_slice(),
            AnalogKeyboardModel::HuntsmanV3ProMini8Khz,
            59,
        ),
        (
            include_bytes!("fixtures/huntsman-analogue-740.synapse4").as_slice(),
            AnalogKeyboardModel::HuntsmanV3HeMagneticMini,
            66,
        ),
        (
            include_bytes!("fixtures/huntsman-analogue-741.synapse4").as_slice(),
            AnalogKeyboardModel::HuntsmanV3Tenkeyless8Khz,
            85,
        ),
        (
            include_bytes!("fixtures/huntsman-analogue-746.synapse4").as_slice(),
            AnalogKeyboardModel::HuntsmanV3HeMagneticTenkeyless,
            85,
        ),
        (
            include_bytes!("fixtures/reclusa-mini-analogue-756.synapse4").as_slice(),
            AnalogKeyboardModel::ReclusaMini65,
            65,
        ),
        (
            include_bytes!("fixtures/huntsman-v3-pro-tenkeyless-679.synapse4").as_slice(),
            AnalogKeyboardModel::HuntsmanV3ProTenkeyless,
            82,
        ),
    ] {
        let file = Synapse4File::from_bytes(fixture).unwrap();
        let report = file.draft_huntsman_profile_report(0).unwrap();
        assert_eq!(report.skipped_key_assignments, 0);
        assert_eq!(report.skipped_macro_assignments, 0);
        assert!(report.bundle.profile.devices.is_empty());
        let keyboard = report
            .bundle
            .profile
            .imported_keyboards
            .values()
            .next()
            .unwrap();
        assert_eq!(keyboard.analog_family(), Some(expected));
        assert_eq!(keyboard.name(), expected.name());
        assert_eq!(expected.input_usages().len(), key_count);
        assert!(keyboard.brightness().is_some());
        assert!(keyboard.quick_effect().is_some());
        assert!(keyboard.game_mode().is_some());
        let ImportedKeyboardProfile::HuntsmanV3Pro {
            actuation,
            snap_tap,
            ..
        } = keyboard
        else {
            panic!("expected a Huntsman profile");
        };
        assert_eq!(actuation.keys.len(), 4);
        assert_eq!(actuation.continuous_rapid_trigger, Some(true));
        let pair = snap_tap.as_ref().unwrap();
        assert!(pair.enabled);
        assert_eq!((&*pair.first_key, &*pair.second_key), ("KEY_E", "KEY_F"));
        for (layer, primary, secondary) in [(Base, 49140, 65520), (Second, 19656, 58968)] {
            let a = actuation
                .keys
                .iter()
                .find(|row| row.input_id == "KEY_A" && row.layer == layer)
                .unwrap();
            assert_eq!(a.thresholds[0].as_ref().unwrap().actuation, primary);
            assert_eq!(a.thresholds[1].as_ref().unwrap().actuation, secondary);
            assert_eq!(a.stage_assignments.iter().flatten().count(), 2);
            let e = actuation
                .keys
                .iter()
                .find(|row| row.input_id == "KEY_E" && row.layer == layer)
                .unwrap();
            assert_eq!(e.thresholds[0].as_ref().unwrap().actuation, 32760);
            assert!(e.rapid_trigger.is_some());
        }
        let serialized = serde_json::to_vec(keyboard).unwrap();
        let restored: ImportedKeyboardProfile = serde_json::from_slice(&serialized).unwrap();
        assert_eq!(&restored, keyboard);
    }
}

#[test]
fn low_profile_huntsman_preserves_measured_actuation_range() {
    use SavedKeyboardLayer::{Base, Second};
    use razinux_core::workspace::{
        AnalogKeyboardModel, ImportedKeyboardProfile, SavedKeyboardAction, SavedKeyboardLayer,
        SavedStageEdit,
    };

    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/huntsman-low-profile-742.synapse4"))
            .unwrap();
    let mut bundle = file.draft_huntsman_actuation_profile(0).unwrap();
    let keyboard = bundle
        .profile
        .imported_keyboards
        .values_mut()
        .next()
        .unwrap();
    let family = AnalogKeyboardModel::HuntsmanV3ProLowProfileTenkeyless8Khz;
    assert_eq!(keyboard.analog_family(), Some(family));
    let ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. } = keyboard else {
        panic!("expected a Huntsman profile");
    };
    let primary =
        SavedStageEdit::actuation_control_for(family, &actuation.keys, "KEY_A", Base, 0).unwrap();
    assert_eq!((primary.tenths, primary.min, primary.max), (18, 1, 28));
    let secondary =
        SavedStageEdit::actuation_control_for(family, &actuation.keys, "KEY_A", Base, 1).unwrap();
    assert_eq!(
        (secondary.tenths, secondary.min, secondary.max),
        (28, 13, 28)
    );
    assert!(
        SavedStageEdit::set_actuation_for(family, &actuation.keys, "KEY_A", Base, 0, 29).is_none()
    );
    assert!(
        SavedStageEdit::set_actuation_for(family, &actuation.keys, "KEY_A", Base, 1, 12).is_none()
    );
    let change =
        SavedStageEdit::set_actuation_for(family, &actuation.keys, "KEY_A", Base, 0, 20).unwrap();
    change.apply_for(family, &mut actuation.keys).unwrap();
    for layer in [Base, Second] {
        let row = actuation
            .keys
            .iter()
            .find(|row| row.input_id == "KEY_A" && row.layer == layer)
            .unwrap();
        assert_eq!(row.thresholds[0].as_ref().unwrap().actuation, 32760);
        assert_eq!(row.thresholds[0].as_ref().unwrap().release, 31122);
        assert_eq!(row.stage_assignments.iter().flatten().count(), 2);
        assert!(
            SavedStageEdit::actuation_control_for(family, &actuation.keys, "KEY_A", layer, 1)
                .is_none()
        );
    }
    let a = actuation
        .keys
        .iter()
        .find(|row| row.input_id == "KEY_A" && row.layer == Base)
        .unwrap();
    assert_eq!(a.thresholds[1].as_ref().unwrap().actuation, 45864);
    let mut fresh = vec![];
    let key = |usage| SavedKeyboardAction::Key {
        usage,
        modifiers: vec![],
        repeat_per_second: None,
    };
    SavedStageEdit::assign_first(&fresh, "KEY_A", Base, key(5))
        .unwrap()
        .apply_for(family, &mut fresh)
        .unwrap();
    SavedStageEdit::assign_deeper_for(family, &fresh, "KEY_A", Base, key(6))
        .unwrap()
        .apply_for(family, &mut fresh)
        .unwrap();
    assert_eq!(fresh[0].thresholds[1].as_ref().unwrap().actuation, 45864);
    assert_eq!(fresh[0].thresholds[1].as_ref().unwrap().release, 44226);
    bundle.validate().unwrap();
}

#[test]
fn huntsman_v2_analog_preserves_one_byte_stage_thresholds_and_offset() {
    use SavedKeyboardLayer::{Base, Second};
    use razinux_core::workspace::{
        AnalogKeyboardModel, ImportedKeyboardProfile, SavedKeyboardAction, SavedKeyboardLayer,
        SavedStageEdit,
    };
    let file = Synapse4File::from_bytes(include_bytes!("fixtures/huntsman-v2-analog-614.synapse4"))
        .unwrap();
    let mut bundle = file.draft_huntsman_actuation_profile(0).unwrap();
    let keyboard = bundle
        .profile
        .imported_keyboards
        .values_mut()
        .next()
        .unwrap();
    let family = AnalogKeyboardModel::HuntsmanV2Analog;
    assert_eq!(keyboard.analog_family(), Some(family));
    assert_eq!(family.input_usages().len(), 102);
    assert!(!family.supports_continuous_rapid_trigger());
    let ImportedKeyboardProfile::HuntsmanV3Pro {
        actuation,
        snap_tap,
        ..
    } = keyboard
    else {
        panic!("expected a Huntsman profile");
    };
    assert_eq!(actuation.keys.len(), 4);
    assert_eq!(actuation.continuous_rapid_trigger, None);
    assert!(snap_tap.as_ref().unwrap().enabled);
    assert_eq!(
        actuation.profile.as_ref().unwrap().actuation.as_u64(),
        Some(105)
    );
    let original_rapid = actuation
        .keys
        .iter()
        .filter(|row| row.input_id == "KEY_E")
        .cloned()
        .collect::<Vec<_>>();
    let primary =
        SavedStageEdit::actuation_control_for(family, &actuation.keys, "KEY_A", Base, 0).unwrap();
    assert_eq!((primary.tenths, primary.min, primary.max), (11, 0, 21));
    assert_eq!(family.actuation_display_tenths(primary.min), 15);
    assert_eq!(family.actuation_display_tenths(primary.max), 36);
    assert!(
        SavedStageEdit::actuation_control_for(family, &actuation.keys, "KEY_A", Base, 1).is_none()
    );
    let edit =
        SavedStageEdit::set_actuation_for(family, &actuation.keys, "KEY_A", Base, 0, 5).unwrap();
    edit.apply_for(family, &mut actuation.keys).unwrap();
    for layer in [Base, Second] {
        let row = actuation
            .keys
            .iter()
            .find(|row| row.input_id == "KEY_A" && row.layer == layer)
            .unwrap();
        assert_eq!(row.thresholds[0].as_ref().unwrap().actuation, 60);
        assert_eq!(row.thresholds[0].as_ref().unwrap().release, 48);
        assert_eq!(row.stage_assignments.iter().flatten().count(), 2);
    }
    let second =
        SavedStageEdit::actuation_control_for(family, &actuation.keys, "KEY_A", Base, 1).unwrap();
    assert_eq!((second.min, second.max), (11, 21));
    assert!(
        SavedStageEdit::set_actuation_for(family, &actuation.keys, "KEY_A", Base, 1, 10).is_none()
    );
    assert_eq!(
        actuation
            .keys
            .iter()
            .filter(|row| row.input_id == "KEY_E")
            .cloned()
            .collect::<Vec<_>>(),
        original_rapid
    );
    let mut fresh = vec![];
    let key = |usage| SavedKeyboardAction::Key {
        usage,
        modifiers: vec![],
        repeat_per_second: None,
    };
    SavedStageEdit::assign_first(&fresh, "KEY_A", Base, key(5))
        .unwrap()
        .apply_for(family, &mut fresh)
        .unwrap();
    assert_eq!(fresh[0].thresholds[0].as_ref().unwrap().actuation, 4);
    assert_eq!(fresh[0].thresholds[0].as_ref().unwrap().release, 0);
    SavedStageEdit::assign_deeper_for(family, &fresh, "KEY_A", Base, key(6))
        .unwrap()
        .apply_for(family, &mut fresh)
        .unwrap();
    assert_eq!(fresh[0].thresholds[1].as_ref().unwrap().actuation, 144);
    assert_eq!(fresh[0].thresholds[1].as_ref().unwrap().release, 132);
    bundle.validate().unwrap();
}

#[test]
fn huntsman_v2_rapid_trigger_defaults_and_model_specific_sync() {
    use SavedKeyboardLayer::{Base, Second};
    use razinux_core::workspace::{
        AnalogKeyboardModel, ImportedKeyboardProfile, SavedHuntsmanKeyEdit,
        SavedKeyRapidTriggerEdit, SavedKeyboardLayer, SavedRapidTriggerSetting,
        SavedRapidTriggerSyncEdit,
    };
    let family = AnalogKeyboardModel::HuntsmanV2Analog;
    let mut keys = vec![];
    let enable = SavedKeyRapidTriggerEdit::new_for(
        family,
        &keys,
        "KEY_A",
        Base,
        SavedRapidTriggerSetting::Enabled(true),
    )
    .unwrap();
    SavedHuntsmanKeyEdit::RapidTrigger(enable)
        .apply_for(family, &mut keys)
        .unwrap();
    assert_eq!(keys.len(), 2);
    for row in &keys {
        assert_eq!(row.thresholds[0].as_ref().unwrap().actuation, 4);
        assert_eq!(row.thresholds[0].as_ref().unwrap().release, 0);
        assert_eq!(
            row.rapid_trigger
                .as_ref()
                .unwrap()
                .make_sensitivity
                .as_u64(),
            Some(4)
        );
        assert_eq!(
            row.rapid_trigger
                .as_ref()
                .unwrap()
                .break_sensitivity
                .as_u64(),
            Some(4)
        );
    }
    let disable = SavedKeyRapidTriggerEdit::new_for(
        family,
        &keys,
        "KEY_A",
        Second,
        SavedRapidTriggerSetting::Enabled(false),
    )
    .unwrap();
    SavedHuntsmanKeyEdit::RapidTrigger(disable)
        .apply_for(family, &mut keys)
        .unwrap();
    assert!(keys.is_empty());
    let file = Synapse4File::from_bytes(include_bytes!("fixtures/huntsman-v2-analog-614.synapse4"))
        .unwrap();
    let mut bundle = file.draft_huntsman_actuation_profile(0).unwrap();
    let ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. } = bundle
        .profile
        .imported_keyboards
        .values_mut()
        .next()
        .unwrap()
    else {
        panic!("expected a Huntsman profile");
    };
    assert!(!SavedKeyRapidTriggerEdit::can_edit_for(
        family,
        &actuation.keys,
        "KEY_A",
        Base
    ));
    assert!(SavedKeyRapidTriggerEdit::can_edit_for(
        family,
        &actuation.keys,
        "KEY_INSERT",
        Base
    ));
    let selected = SavedRapidTriggerSyncEdit::selected_for(
        family,
        &actuation.keys,
        "KEY_E",
        Base,
        ["KEY_F", "KEY_INSERT"],
    )
    .unwrap();
    SavedHuntsmanKeyEdit::SyncRapidTrigger(selected)
        .apply_for(family, &mut actuation.keys)
        .unwrap();
    for input in ["KEY_F", "KEY_INSERT"] {
        let rows = actuation
            .keys
            .iter()
            .filter(|row| row.input_id == input)
            .collect::<Vec<_>>();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].layer, Base);
        assert_eq!(
            rows[0].rapid_trigger.as_ref().unwrap().continuous,
            Some(false)
        );
        assert_eq!(rows[0].thresholds[0].as_ref().unwrap().actuation, 4);
    }
    let all = SavedRapidTriggerSyncEdit::all_us_layout_for(family, &actuation.keys, "KEY_E", Base)
        .unwrap();
    SavedHuntsmanKeyEdit::SyncRapidTrigger(all)
        .apply_for(family, &mut actuation.keys)
        .unwrap();
    assert_eq!(actuation.rapid_trigger_key_count(), 101);
    assert!(
        actuation
            .keys
            .iter()
            .filter(|row| row.input_id == "KEY_A")
            .all(|row| row.rapid_trigger.is_none())
    );
    assert!(actuation.keys.iter().all(|row| {
        row.thresholds
            .iter()
            .flatten()
            .all(|pair| pair.actuation <= 255 && pair.release <= 255)
    }));
    bundle.validate().unwrap();
}

#[test]
fn legacy_analogue_game_mode_import_and_edits_follow_reference_callbacks() {
    use razinux_core::workspace::{AnalogKeyboardModel, SavedGameModeSetting, SavedGameModeState};
    for (fixture, family) in [
        (
            include_bytes!("fixtures/huntsman-v2-analog-game-mode.synapse4").as_slice(),
            AnalogKeyboardModel::HuntsmanV2Analog,
        ),
        (
            include_bytes!("fixtures/huntsman-v3-tkl-game-mode.synapse4").as_slice(),
            AnalogKeyboardModel::HuntsmanV3ProTenkeyless,
        ),
    ] {
        let file = Synapse4File::from_bytes(fixture).unwrap();
        let mut bundle = file.draft_huntsman_actuation_profile(0).unwrap();
        assert!(bundle.profile.devices.is_empty());
        let profile = bundle
            .profile
            .imported_keyboards
            .values_mut()
            .next()
            .unwrap();
        assert_eq!(profile.analog_family(), Some(family));
        assert!(profile.brightness().is_some());
        let original = profile.game_mode().unwrap();
        assert_eq!(original.state, SavedGameModeState::InGame);
        assert_eq!(original.focus_only, Some(true));
        assert_eq!(original.super_key_disabled, Some(true));
        assert_eq!(original.alt_tab_disabled, Some(true));
        assert_eq!(original.alt_f4_disabled, Some(true));
        assert!(profile.edit_game_mode(SavedGameModeSetting::Enabled(false)));
        let off = profile.game_mode().unwrap();
        assert_eq!(off.state, SavedGameModeState::Off);
        assert_eq!(off.super_key_disabled, Some(false));
        assert_eq!(off.focus_only, Some(true));
        assert!(profile.edit_game_mode(SavedGameModeSetting::Enabled(true)));
        assert_eq!(profile.game_mode(), Some(original));
        assert!(profile.edit_game_mode(SavedGameModeSetting::FocusOnly(false)));
        assert_eq!(profile.game_mode().unwrap().state, SavedGameModeState::On);
        bundle.validate().unwrap();
        assert_eq!(
            decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
            bundle
        );
    }
}

#[test]
fn modern_analogue_game_mode_import_edits_only_saved_profile_preferences() {
    use razinux_core::workspace::{
        AnalogKeyboardModel, SavedGameModeEdit, SavedGameModeSetting, SavedGameModeState,
        WorkspaceError,
    };
    for product in [719, 720, 721, 728, 740, 741, 742, 746, 756] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "tests/fixtures/keyboard-family-game-mode-{product}.synapse4"
        ));
        let file = Synapse4File::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        let bundle = file.draft_huntsman_actuation_profile(0).unwrap();
        let (&device, keyboard) = bundle.profile.imported_keyboards.first_key_value().unwrap();
        let family = AnalogKeyboardModel::from_product(product).unwrap();
        assert_eq!(keyboard.analog_family(), Some(family));
        assert!(keyboard.game_mode_is_global());
        let mode = keyboard.game_mode().unwrap();
        assert_eq!(mode.state, SavedGameModeState::InGame);
        assert!(mode.focus_only());
        assert_eq!(mode.alt_tab_disabled, Some(true));
        assert_eq!(mode.alt_f4_disabled, Some(true));
        assert_eq!(mode.alt_space_disabled, (product == 741).then_some(false));
        let mut expected = keyboard.clone();
        assert!(!expected.edit_game_mode(SavedGameModeSetting::Enabled(false)));
        assert_eq!(
            expected.edit_game_mode(SavedGameModeSetting::AltSpace(true)),
            product == 741
        );
        assert!(expected.edit_game_mode(SavedGameModeSetting::FocusOnly(false)));
        assert!(expected.edit_game_mode(SavedGameModeSetting::AltTab(false)));
        assert_eq!(expected.game_mode().unwrap().state, SavedGameModeState::On);
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(bundle, ImportConflict::Reject)
            .unwrap();
        let edit = |changes| WorkspaceEdit::EditHuntsmanSettings {
            profile,
            device,
            changes: vec![],
            continuous_rapid_trigger: None,
            snap_tap: None,
            game_mode: Some(SavedGameModeEdit {
                expected: mode.clone(),
                changes,
            }),
            brightness: None,
            quick_effect: None,
        };
        assert!(matches!(
            workspace.edit(edit(vec![SavedGameModeSetting::Enabled(false)])),
            Err(WorkspaceError::Invalid(_))
        ));
        let mut changes = vec![
            SavedGameModeSetting::FocusOnly(false),
            SavedGameModeSetting::AltTab(false),
        ];
        if product == 741 {
            changes.push(SavedGameModeSetting::AltSpace(true));
        } else {
            assert!(matches!(
                workspace.edit(edit(vec![SavedGameModeSetting::AltSpace(true)])),
                Err(WorkspaceError::Invalid(_))
            ));
        }
        workspace.edit(edit(changes)).unwrap();
        let saved = workspace.export_profile(profile).unwrap();
        assert_eq!(saved.profile.imported_keyboards[&device], expected);
        assert!(saved.profile.devices.is_empty());
        assert_eq!(
            decode_profile(&encode_profile(&saved).unwrap()).unwrap(),
            saved
        );
    }
}

#[test]
fn huntsman_741_import_matches_original_alt_space_export() {
    use razinux_core::workspace::{SavedGameModeSetting, SavedGameModeState};
    let source =
        Synapse4File::from_bytes(include_bytes!("fixtures/huntsman-741-alt-space.synapse4"))
            .unwrap();
    let mut bundle = source.draft_huntsman_actuation_profile(0).unwrap();
    let keyboard = bundle
        .profile
        .imported_keyboards
        .values_mut()
        .next()
        .unwrap();
    let initial = keyboard.game_mode().unwrap();
    assert_eq!(initial.alt_space_disabled, Some(true));
    assert_eq!(initial.state, SavedGameModeState::InGame);
    assert!(keyboard.edit_game_mode(SavedGameModeSetting::AltSpace(false)));
    let disabled = keyboard.game_mode().unwrap();
    assert_eq!(disabled.alt_space_disabled, Some(false));
    assert_eq!(
        disabled,
        razinux_core::workspace::SavedGameMode {
            alt_space_disabled: Some(false),
            ..initial.clone()
        }
    );
    assert!(keyboard.edit_game_mode(SavedGameModeSetting::AltSpace(true)));
    assert_eq!(keyboard.game_mode(), Some(initial));
    bundle.validate().unwrap();
    assert_eq!(
        decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
        bundle
    );
}

#[test]
fn huntsman_741_custom_combinations_follow_original_nested_exports_and_recording_rules() {
    use razinux_core::workspace::{
        SavedGameModeComboSetting as Combo, SavedGameModeEdit, SavedGameModeSetting as Mode,
        WorkspaceError,
    };
    let source = Synapse4File::from_bytes(include_bytes!(
        "fixtures/huntsman-741-custom-combinations.synapse4"
    ))
    .unwrap();
    let original = source.draft_huntsman_actuation_profile(0).unwrap();
    let original_mode = original
        .profile
        .imported_keyboards
        .values()
        .next()
        .unwrap()
        .game_mode()
        .unwrap();
    let expected = original_mode.custom_combinations.as_ref().unwrap();
    assert_eq!(expected[0].first_key.as_deref(), Some("KEY_E"));
    assert_eq!(expected[0].second_key.as_deref(), Some("KEY_F"));
    assert!(expected[0].enabled && !expected[1].enabled && expected[2].enabled);
    assert_eq!(expected[1].first_key.as_deref(), Some("KEY_LEFT_ALT"));
    assert_eq!(expected[1].second_key.as_deref(), Some("KEY_G"));
    assert_eq!(expected[2].first_key.as_deref(), Some("KEY_LEFT_GUI"));
    assert_eq!(expected[2].second_key.as_deref(), Some("KEY_H"));
    let stock = Synapse4File::from_bytes(include_bytes!(
        "fixtures/keyboard-family-game-mode-741.synapse4"
    ))
    .unwrap();
    let bundle = stock.draft_huntsman_actuation_profile(0).unwrap();
    let (&device, keyboard) = bundle.profile.imported_keyboards.first_key_value().unwrap();
    let initial_mode = keyboard.game_mode().unwrap();
    assert!(
        initial_mode
            .custom_combinations
            .as_ref()
            .unwrap()
            .iter()
            .all(|row| !row.enabled && row.first_key.is_none() && row.second_key.is_none())
    );
    let mut desired = keyboard.clone();
    let combo = |index, change| Mode::Combo { index, change };
    let first = |key: &str| Combo::FirstKey(key.to_owned());
    let second = |key: &str| Combo::SecondKey(key.to_owned());
    let changes = vec![
        combo(0, Combo::Enabled(true)),
        combo(0, first("KEY_E")),
        combo(0, second("KEY_F")),
        combo(1, Combo::Enabled(true)),
        combo(1, first("KEY_F")),
        combo(1, first("KEY_LEFT_ALT")),
        combo(1, second("KEY_G")),
        combo(2, Combo::Enabled(true)),
        combo(2, first("KEY_LEFT_GUI")),
        combo(2, second("KEY_H")),
        combo(1, Combo::Enabled(false)),
    ];
    for (index, change) in changes.iter().cloned().enumerate() {
        assert!(desired.edit_game_mode(change));
        if index == 4 {
            assert!(!desired.edit_game_mode(combo(1, second("KEY_E"))));
        }
        if index == 5 {
            assert!(!desired.edit_game_mode(combo(1, second("KEY_TAB"))));
        }
        if index == 7 {
            assert!(!desired.edit_game_mode(combo(2, first("KEY_APPLICATION"))));
        }
    }
    assert_eq!(
        desired.game_mode().unwrap().custom_combinations.as_ref(),
        Some(expected)
    );
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle, ImportConflict::Reject)
        .unwrap();
    let edit = |expected, changes| WorkspaceEdit::EditHuntsmanSettings {
        profile,
        device,
        changes: vec![],
        continuous_rapid_trigger: None,
        snap_tap: None,
        game_mode: Some(SavedGameModeEdit { expected, changes }),
        brightness: None,
        quick_effect: None,
    };
    workspace.edit(edit(initial_mode.clone(), changes)).unwrap();
    assert_eq!(
        workspace
            .export_profile(profile)
            .unwrap()
            .profile
            .imported_keyboards[&device],
        desired
    );
    assert!(matches!(
        workspace.edit(edit(initial_mode, vec![combo(0, Combo::Clear)])),
        Err(WorkspaceError::Conflict)
    ));
    let saved = desired.game_mode().unwrap();
    assert!(desired.edit_game_mode(combo(1, Combo::Clear)));
    workspace
        .edit(edit(saved, vec![combo(1, Combo::Clear)]))
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    assert_eq!(reopened.profiles[0].imported_keyboards[&device], desired);
    assert!(desired.edit_game_mode(Mode::FocusOnly(false)));
    assert!(desired.edit_game_mode(combo(1, Combo::Enabled(true))));
    assert!(!desired.edit_game_mode(combo(1, first("KEY_LEFT_GUI"))));
}
