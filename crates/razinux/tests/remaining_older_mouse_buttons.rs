use razinux_core::{
    settings::MediaKey,
    synapse4::Synapse4File,
    workspace::{
        ImportConflict, MouseBindingEdit,
        MouseBindingInput::*,
        MouseButtonAction as Action,
        MouseButtonLayer::{Base, Second},
        MouseKeyModifier, MouseMacroPlayback, MouseProfileNavigation, MouseSensitivityAction,
        PairedLayerHoldEdit, PairedLayerHoldLayout, Workspace, WorkspaceEdit,
    },
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

fn reference(kind: &str, product: u32) -> Synapse4File {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "tests/fixtures/older-mouse-{kind}-{product}.synapse4"
    ));
    Synapse4File::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn older_mouse_button_profiles_retain_the_original_editable_rows_and_capabilities() {
    for (product, input_count) in [
        (89, 11),
        (98, 8),
        (106, 5),
        (107, 5),
        (112, 11),
        (115, 9),
        (116, 5),
        (117, 9),
        (128, 10),
        (131, 8),
        (134, 13),
        (154, 9),
        (156, 9),
        (158, 8),
        (161, 8),
        (2594, 9),
    ] {
        let import = reference("buttons", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap();
        assert_eq!(
            (
                import.skipped_button_assignments,
                import.skipped_macro_assignments
            ),
            (0, 0),
            "{product}"
        );
        let bundle = import.bundle;
        let (&device, mouse) = bundle.profile.imported_mice.first_key_value().unwrap();
        assert_eq!(mouse.source_product_id, Some(product));
        assert!(mouse.target.is_none() && bundle.profile.devices.is_empty());
        let layout = bundle.profile.paired_layer_hold_layout(device).unwrap();
        assert_eq!(layout, PairedLayerHoldLayout::LegacyWired(product));
        let macro_layout = bundle.profile.standard_mouse_macro_layout(device).unwrap();
        assert!(!layout.supports(WheelUp));
        assert!(!layout.supports_mouse_turbo(WheelDown));
        assert_eq!(
            macro_layout.supports(WheelUp, MouseMacroPlayback::Once),
            product != 107
        );
        assert!(!macro_layout.supports(WheelUp, MouseMacroPlayback::WhileHeld));
        if matches!(product, 98 | 128 | 131 | 158 | 161) {
            assert!(!layout.supports_mouse_turbo(SensitivityCycle));
        }
        if product == 158 {
            assert!(!layout.supports(SensitivityCycle));
            assert!(!macro_layout.supports(SensitivityCycle, MouseMacroPlayback::WhileHeld));
            assert!(
                layout
                    .profile_navigation_choices(SensitivityCycle)
                    .contains(&MouseProfileNavigation::CycleDown)
            );
        }
        let holds = &bundle.profile.mouse_layer_triggers[&device];
        let buttons = &bundle.profile.mouse_buttons[&device];
        let keys = &bundle.profile.mouse_keys[&device];
        let macros = &bundle.profile.mouse_macros[&device];
        assert_eq!(holds, &[WheelClick]);
        assert_eq!(
            buttons.len() + keys.len() + macros.len() + 2 * holds.len(),
            input_count * 2,
            "{product}"
        );
        let button = |input, layer| {
            buttons
                .iter()
                .find(|row| row.input == input && row.layer == layer)
                .unwrap()
        };
        let secondary = button(SecondaryClick, Second);
        assert_eq!(secondary.action, Action::Forward);
        assert_eq!(secondary.turbo.unwrap().keys_per_second.unwrap().get(), 10);
        assert_eq!(button(PrimaryClick, Base).action, Action::LeftClick);
        assert_eq!(button(WheelUp, Base).action, Action::Disabled);
        assert!(
            matches!(button(PrimaryClick,Second).action,Action::Sensitivity(settings) if settings.action==MouseSensitivityAction::CycleDown && settings.x==800 && settings.y==800)
        );
        assert_eq!(
            button(WheelDown, Base).action,
            Action::Media {
                key: MediaKey::VolumeUp,
                use_turbo: Some(true)
            }
        );
        assert_eq!(button(WheelDown, Second).action, Action::Forward);
        let chord = keys
            .iter()
            .find(|row| row.input == WheelUp && row.layer == Second)
            .unwrap();
        assert_eq!(chord.hid_usage, 6);
        assert_eq!(chord.modifiers, [MouseKeyModifier::LeftControl]);
        assert_eq!((macros[0].input, macros[0].layer), (SecondaryClick, Base));
        assert!(matches!(macros[0].playback,MouseMacroPlayback::Repeat(count) if count.get()==3));
        assert_eq!(macros[0].macro_id, bundle.macros[0].id);
        let navigation = reference("buttons-navigation", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap();
        assert_eq!(
            (
                navigation.skipped_button_assignments,
                navigation.skipped_macro_assignments
            ),
            (0, 0)
        );
        let nav_buttons = navigation
            .bundle
            .profile
            .mouse_buttons
            .values()
            .next()
            .unwrap();
        assert_eq!(
            nav_buttons
                .iter()
                .find(|row| row.input == PrimaryClick && row.layer == Second)
                .unwrap()
                .action,
            Action::SwitchProfile(MouseProfileNavigation::CycleDown)
        );
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(bundle.clone(), ImportConflict::Reject)
            .unwrap();
        workspace
            .edit(WorkspaceEdit::EditMouseBindings {
                profile,
                device,
                changes: vec![
                    MouseBindingEdit::Button {
                        original: secondary.clone(),
                        action: Action::Back,
                        turbo: secondary.turbo,
                    },
                    MouseBindingEdit::PairedLayerHold(PairedLayerHoldEdit::Remove {
                        input: WheelClick,
                        base: None,
                    }),
                ],
            })
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        assert!(!reopened.profile.mouse_layer_triggers.contains_key(&device));
        assert_eq!(reopened.profile.mouse_macros, bundle.profile.mouse_macros);
        let buttons = &reopened.profile.mouse_buttons[&device];
        assert_eq!(
            buttons
                .iter()
                .find(|row| row.input == SecondaryClick && row.layer == Second)
                .unwrap()
                .action,
            Action::Back
        );
        for layer in [Base, Second] {
            assert_eq!(
                buttons
                    .iter()
                    .find(|row| row.input == WheelClick && row.layer == layer)
                    .unwrap()
                    .action,
                Action::MiddleClick
            );
        }
    }
}
