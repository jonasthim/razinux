use razinux_core::{
    synapse4::{Record, Synapse4File},
    workspace::{
        DigitalKeyboardModel, ImportConflict, MacroBindingPlayback, SavedGameModeEdit,
        SavedGameModeSetting, SavedGameModeState, SavedKeyboardAction, SavedKeyboardLayer,
        Workspace, WorkspaceEdit,
    },
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

#[test]
fn original_keyboard_exports_reopen_with_the_correct_family_and_assignments() {
    for (product, model, input_count, stock, edited) in [
        (
            590,
            DigitalKeyboardModel::BlackWidowV3,
            102,
            include_bytes!("fixtures/keyboard-family-stock-590.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-590.synapse4").as_slice(),
        ),
        (
            600,
            DigitalKeyboardModel::BlackWidowV3MiniHyperSpeed,
            66,
            include_bytes!("fixtures/keyboard-family-stock-600.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-600.synapse4").as_slice(),
        ),
        (
            602,
            DigitalKeyboardModel::BlackWidowV3Pro,
            102,
            include_bytes!("fixtures/keyboard-family-stock-602.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-602.synapse4").as_slice(),
        ),
        (
            659,
            DigitalKeyboardModel::BlackWidowV4X,
            102,
            include_bytes!("fixtures/keyboard-family-stock-659.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-659.synapse4").as_slice(),
        ),
        (
            661,
            DigitalKeyboardModel::DeathStalkerV2,
            102,
            include_bytes!("fixtures/keyboard-family-stock-661.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-661.synapse4").as_slice(),
        ),
        (
            677,
            DigitalKeyboardModel::BlackWidowV475,
            79,
            include_bytes!("fixtures/keyboard-family-stock-677.synapse4").as_slice(),
            include_bytes!("fixtures/keyboard-family-edited-677.synapse4").as_slice(),
        ),
    ] {
        for (is_edited, bytes) in [(false, stock), (true, edited)] {
            let file = Synapse4File::from_bytes(bytes).unwrap();
            assert_eq!(file.product_id, product);
            let import = file.draft_digital_keyboard_family_profile(0).unwrap();
            assert_eq!(import.skipped_assignments, 0);
            let bundle = import.bundle;
            let (&device, keyboard) = bundle.profile.imported_keyboards.first_key_value().unwrap();
            assert_eq!(keyboard.digital_family(), Some(model));
            assert_eq!(model.input_usages().len(), input_count);
            assert!(bundle.profile.devices.is_empty());
            let mode = keyboard.game_mode().unwrap();
            assert_eq!(
                mode.state,
                if is_edited {
                    SavedGameModeState::InGame
                } else {
                    SavedGameModeState::Off
                }
            );
            assert_eq!(mode.alt_tab_disabled, Some(is_edited));
            assert_eq!(mode.alt_f4_disabled, Some(is_edited));
            if !is_edited {
                assert!(keyboard.assignments().is_empty());
                continue;
            }
            assert_eq!(keyboard.assignments().len(), 4);
            let macro_id = bundle.macros[0].id;
            let original = keyboard.assignments().to_vec();
            assert!(original.iter().any(|row| row.input_id == "KEY_A"
                && row.layer == SavedKeyboardLayer::Second
                && row.action
                    == SavedKeyboardAction::Key {
                        usage: 6,
                        modifiers: vec![224],
                        repeat_per_second: Some(7)
                    }));
            assert!(original.iter().any(|row| row.input_id == "KEY_D"
                && row.action
                    == SavedKeyboardAction::Macro {
                        macro_id,
                        playback: MacroBindingPlayback::Once
                    }));
            let mut changed = original.clone();
            changed
                .iter_mut()
                .find(|row| row.input_id == "KEY_A" && row.layer == SavedKeyboardLayer::Base)
                .unwrap()
                .action = SavedKeyboardAction::Disabled;
            let mut workspace = Workspace::default();
            let profile = workspace
                .import_profile(bundle, ImportConflict::Reject)
                .unwrap();
            workspace
                .edit(WorkspaceEdit::EditBlackWidowSettings {
                    profile,
                    device,
                    expected: original,
                    assignments: changed.clone(),
                    game_mode: Some(SavedGameModeEdit {
                        expected: mode,
                        changes: vec![SavedGameModeSetting::Enabled(false)],
                    }),
                    brightness: None,
                })
                .unwrap();
            let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
            assert_eq!(reopened, workspace);
            let keyboard = &reopened.profiles[0].imported_keyboards[&device];
            assert_eq!(keyboard.assignments(), changed);
            assert_eq!(keyboard.game_mode().unwrap().state, SavedGameModeState::Off);
        }
    }
}

#[test]
fn mini_import_reports_unavailable_physical_inputs() {
    let mut file = Synapse4File::from_bytes(include_bytes!(
        "fixtures/keyboard-family-edited-600.synapse4"
    ))
    .unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("expected decoded reference")
    };
    let mut absent = payload["mappings"][0].clone();
    absent["inputID"] = "KEY_F1".into();
    absent["keyInput"]["HID"] = "58".into();
    payload["mappings"].as_array_mut().unwrap().push(absent);
    let imported = file.draft_digital_keyboard_family_profile(0).unwrap();
    assert_eq!(imported.skipped_assignments, 1);
    assert_eq!(
        imported
            .bundle
            .profile
            .imported_keyboards
            .values()
            .next()
            .unwrap()
            .assignments()
            .len(),
        4
    );
}

#[test]
fn saved_keyboard_brightness_preserves_other_saved_settings_and_rejects_stale_edits() {
    use razinux_core::workspace::{
        SavedBrightness, SavedBrightnessEdit, SavedBrightnessSlider, WorkspaceError,
    };
    for product in [590, 600, 602, 659, 661, 677] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "tests/fixtures/keyboard-family-brightness-{product}.synapse4"
        ));
        let file = Synapse4File::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        let bundle = file
            .draft_digital_keyboard_family_profile(0)
            .unwrap()
            .bundle;
        let (&device, keyboard) = bundle.profile.imported_keyboards.first_key_value().unwrap();
        let baseline = SavedBrightness {
            enabled: false,
            percent: 100,
        };
        assert_eq!(keyboard.brightness(), Some(baseline));
        let original = keyboard.clone();
        let assignments = keyboard.assignments().to_vec();
        let mut next = baseline;
        SavedBrightnessSlider::SetSwitchFromLevel.set_level(&mut next, 25);
        assert_eq!(
            next,
            SavedBrightness {
                enabled: true,
                percent: 25
            }
        );
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(bundle, ImportConflict::Reject)
            .unwrap();
        let edit = |expected, edited| WorkspaceEdit::EditBlackWidowSettings {
            profile,
            device,
            expected: assignments.clone(),
            assignments: assignments.clone(),
            game_mode: None,
            brightness: Some(SavedBrightnessEdit { expected, edited }),
        };
        workspace.edit(edit(baseline, next)).unwrap();
        let before = workspace.clone();
        assert!(matches!(
            workspace.edit(edit(baseline, next)),
            Err(WorkspaceError::Conflict)
        ));
        assert!(
            workspace
                .edit(edit(
                    next,
                    SavedBrightness {
                        enabled: true,
                        percent: 101
                    }
                ))
                .is_err()
        );
        assert_eq!(workspace, before);
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
        let mut expected = original;
        *expected.brightness_mut().unwrap() = next;
        assert_eq!(reopened.profiles[0].imported_keyboards[&device], expected);
    }
}
