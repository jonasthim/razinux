use razinux_core::{
    settings::MediaKey,
    synapse4::Synapse4File,
    workspace::{
        ImportConflict, MouseAiPromptKind, MouseBindingEdit,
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
        "tests/fixtures/complex-mouse-{kind}-{product}.synapse4"
    ));
    Synapse4File::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn complex_mouse_button_profiles_retain_original_prompt_settings_and_restrictions() {
    for (product, input_count) in [(211, 11), (218, 10), (226, 14), (235, 13)] {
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
        assert!(macro_layout.supports(WheelUp, MouseMacroPlayback::Once));
        assert!(!macro_layout.supports(WheelUp, MouseMacroPlayback::WhileHeld));
        assert_eq!(
            layout.supports_mouse_turbo(SensitivityCycle),
            product == 226
        );
        assert_eq!(layout.supports(SensitivityCycle), product == 226);
        assert_eq!(
            macro_layout.supports(SensitivityCycle, MouseMacroPlayback::WhileHeld),
            product == 226
        );
        assert_eq!(layout.supports_wheel_mode(SecondaryClick), product == 226);
        assert_eq!(
            layout.fixed_wheel_mode(WheelModeToggle),
            matches!(product, 211 | 235)
        );
        assert_eq!(
            macro_layout.supports(WheelModeToggle, MouseMacroPlayback::Once),
            product == 226
        );
        assert_eq!(
            layout.supports(AiPromptButton),
            matches!(product, 211 | 226)
        );
        assert!(layout.supports_mouse_turbo(AiPromptButton));
        assert!(layout.supports_ai_prompt(AiPromptButton));
        assert_eq!(
            layout.supports_ai_prompt(WheelUp),
            matches!(product, 218 | 235)
        );
        assert_eq!(
            layout.supports_key_assignment(AiPromptButton),
            product != 218
        );
        assert_eq!(
            layout.supports_sensitivity(AiPromptButton),
            matches!(product, 211 | 226)
        );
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
        assert_eq!(
            button(AiPromptButton, Base).action,
            Action::AiPromptComposer {
                kind: MouseAiPromptKind::Image,
                use_voice_input: true
            }
        );
        assert_eq!(
            button(AiPromptButton, Second).action,
            Action::AiPromptComposer {
                kind: MouseAiPromptKind::Text,
                use_voice_input: false
            }
        );
        if product != 218 {
            assert_eq!(
                button(WheelModeToggle, Base).action,
                Action::ToggleWheelMode
            );
            assert_eq!(
                button(WheelModeToggle, Second).action,
                Action::ToggleWheelMode
            );
        }
        if matches!(product, 226 | 235) {
            assert_eq!(button(FunctionButton, Base).action, Action::Forward);
            assert_eq!(button(FunctionButton, Second).action, Action::Forward);
            assert_eq!(
                layout.default_button(FunctionButton, Base).unwrap().action,
                Action::DefaultLayerHold
            );
            assert_eq!(
                layout
                    .default_button(FunctionButton, Second)
                    .unwrap()
                    .action,
                Action::DefaultLayerHold
            );
        }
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
        if layout.fixed_wheel_mode(WheelModeToggle) {
            let before = encode_workspace(&workspace).unwrap();
            let fixed = button(WheelModeToggle, Base).clone();
            let invalid = WorkspaceEdit::EditMouseBindings {
                profile,
                device,
                changes: vec![MouseBindingEdit::Button {
                    original: fixed,
                    action: Action::Back,
                    turbo: None,
                }],
            };
            assert!(workspace.edit(invalid).is_err());
            assert_eq!(encode_workspace(&workspace).unwrap(), before);
        }
        workspace
            .edit(WorkspaceEdit::EditMouseBindings {
                profile,
                device,
                changes: vec![
                    MouseBindingEdit::Button {
                        original: secondary.clone(),
                        action: Action::AiPromptComposer {
                            kind: MouseAiPromptKind::Image,
                            use_voice_input: false,
                        },
                        turbo: None,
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
            Action::AiPromptComposer {
                kind: MouseAiPromptKind::Image,
                use_voice_input: false,
            }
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
