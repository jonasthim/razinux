use razinux_core::{
    synapse4::Synapse4File,
    workspace::{
        ImportConflict, MouseAiPromptKind, MouseBindingEdit,
        MouseBindingInput::*,
        MouseButtonAction as Action,
        MouseButtonLayer::{Base, Second},
        MouseKeyModifier, MouseMacroPlayback, PairedLayerHoldLayout, Workspace, WorkspaceEdit,
    },
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

fn reference(kind: &str, product: u32) -> Synapse4File {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "tests/fixtures/pro-click-app-{kind}-{product}.synapse4"
    ));
    Synapse4File::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn application_profiles_preserve_buttons_without_inventing_device_settings() {
    for (product, slots, hold, rate) in [(199, 9, WheelClick, 500), (208, 11, SideFront, 1000)] {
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
        assert!(mouse.sensitivity.is_none() && mouse.polling_hz.is_none());
        assert!(mouse.editable_performance().is_none() && mouse.editable_lighting().is_none());
        let application = mouse.application_profile.as_ref().unwrap();
        assert_eq!(application.short_name, "Default");
        assert_eq!(application.wireless_polling_hz, None);
        let layout = bundle.profile.paired_layer_hold_layout(device).unwrap();
        assert_eq!(layout, PairedLayerHoldLayout::LegacyWired(product));
        assert!(layout.profile_navigation_choices(SecondaryClick).is_empty());
        assert!(layout.supports_key_assignment(AiPromptButton));
        assert!(!layout.supports(AiPromptButton));
        assert!(layout.supports_ai_prompt(AiPromptButton));
        assert!(!layout.supports_ai_prompt(WheelUp));
        assert_eq!(layout.supports(WheelClick), product == 199);
        assert_eq!(layout.supports_mouse_turbo(WheelClick), product == 199);
        assert_eq!(layout.fixed_wheel_mode(WheelModeToggle), product == 208);
        let macros = &bundle.profile.mouse_macros[&device];
        let keys = &bundle.profile.mouse_keys[&device];
        let buttons = &bundle.profile.mouse_buttons[&device];
        let holds = &bundle.profile.mouse_layer_triggers[&device];
        assert_eq!(holds, &[hold]);
        assert_eq!(
            buttons.len() + keys.len() + macros.len() + 2 * holds.len(),
            slots * 2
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
        assert_eq!(button(PrimaryClick, Base).action, Action::LeftClick);
        assert!(keys.iter().any(|key| key.input == WheelUp
            && key.layer == Second
            && key.hid_usage == 6
            && key.modifiers == [MouseKeyModifier::LeftControl]));
        assert!(matches!(macros[0].playback, MouseMacroPlayback::Repeat(count) if count.get()==3));
        if product == 208 {
            assert_eq!(
                button(WheelModeToggle, Base).action,
                Action::ToggleWheelMode
            );
        }
        let chord = reference("chord", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap();
        assert_eq!(
            (
                chord.skipped_button_assignments,
                chord.skipped_macro_assignments
            ),
            (0, 0)
        );
        assert!(
            chord
                .bundle
                .profile
                .mouse_keys
                .values()
                .flatten()
                .any(|key| key.input == PrimaryClick && key.layer == Second && key.hid_usage == 6)
        );
        let with_rates = reference("polling", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap();
        let rate_mouse = with_rates
            .bundle
            .profile
            .imported_mice
            .values()
            .next()
            .unwrap();
        assert_eq!(rate_mouse.polling_hz, Some(rate));
        assert_eq!(
            rate_mouse
                .application_profile
                .as_ref()
                .unwrap()
                .wireless_polling_hz,
            Some(125)
        );
        assert!(rate_mouse.sensitivity.is_none() && rate_mouse.editable_performance().is_none());
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(bundle.clone(), ImportConflict::Reject)
            .unwrap();
        workspace
            .edit(WorkspaceEdit::EditMouseBindings {
                profile,
                device,
                changes: vec![MouseBindingEdit::Button {
                    original: button(SecondaryClick, Second).clone(),
                    action: Action::Back,
                    turbo: None,
                }],
            })
            .unwrap();
        let saved = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        assert_eq!(saved.profile.imported_mice, bundle.profile.imported_mice);
        assert_eq!(saved.profile.mouse_keys, bundle.profile.mouse_keys);
        assert_eq!(saved.profile.mouse_macros, bundle.profile.mouse_macros);
        assert_eq!(
            saved.profile.mouse_layer_triggers,
            bundle.profile.mouse_layer_triggers
        );
        assert!(
            saved.profile.mouse_buttons[&device]
                .iter()
                .any(|row| row.input == SecondaryClick
                    && row.layer == Second
                    && row.action == Action::Back)
        );
    }
}

#[test]
fn combined_keyboard_editors_export_standard_chords_on_dedicated_inputs() {
    for (product, bytes) in [
        (
            218,
            include_bytes!("fixtures/combined-keyboard-218.synapse4").as_slice(),
        ),
        (
            231,
            include_bytes!("fixtures/combined-keyboard-231.synapse4").as_slice(),
        ),
    ] {
        let import = Synapse4File::from_bytes(bytes)
            .unwrap()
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
        let keys = import.bundle.profile.mouse_keys.values().next().unwrap();
        let chord = keys
            .iter()
            .find(|row| row.input == AiPromptButton && row.layer == Base)
            .unwrap();
        assert_eq!(chord.hid_usage, 6);
        assert_eq!(chord.modifiers, [MouseKeyModifier::LeftControl]);
        if product == 218 {
            let sensitivity_chord = keys
                .iter()
                .find(|row| row.input == SensitivityCycle && row.layer == Second)
                .unwrap();
            assert_eq!(sensitivity_chord.hid_usage, 6);
            assert_eq!(sensitivity_chord.modifiers, [MouseKeyModifier::LeftControl]);
        }
    }
}
