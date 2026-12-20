use razinux_core::{
    synapse4::Synapse4File,
    workspace::{
        ImportConflict, MouseAiPromptKind, MouseBindingEdit, MouseBindingInput, MouseButtonAction,
        MouseButtonLayer::{Base, Second},
        MouseKeyModifier, MouseMacroPlayback, MouseScrollDirection, MouseSideplate,
        PairedLayerHoldLayout, Workspace, WorkspaceEdit,
    },
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

#[test]
fn naga_v3_preserves_independent_sideplate_assignments_and_both_top_layers() {
    let source =
        Synapse4File::from_bytes(include_bytes!("fixtures/naga-v3-buttons-231.synapse4")).unwrap();
    let imported = source.draft_legacy_pro_mouse_profile(0).unwrap();
    assert_eq!(
        (
            imported.skipped_button_assignments,
            imported.skipped_macro_assignments
        ),
        (0, 0)
    );
    let bundle = imported.bundle;
    let (&device, mouse) = bundle.profile.imported_mice.first_key_value().unwrap();
    assert_eq!(mouse.source_product_id, Some(231));
    assert!(mouse.target.is_none() && bundle.profile.devices.is_empty());
    let layout = bundle.profile.paired_layer_hold_layout(device).unwrap();
    assert_eq!(layout, PairedLayerHoldLayout::LegacyWired(231));
    let buttons = &bundle.profile.mouse_buttons[&device];
    let keys = &bundle.profile.mouse_keys[&device];
    let macros = &bundle.profile.mouse_macros[&device];
    let holds = &bundle.profile.mouse_layer_triggers[&device];
    assert_eq!(holds, &[MouseBindingInput::WheelClick]);
    assert_eq!(
        buttons.len() + keys.len() + macros.len() + 2 * holds.len(),
        66
    );
    let six = MouseBindingInput::Side {
        plate: MouseSideplate::SixButtons,
        position: 1,
    };
    let twelve = MouseBindingInput::Side {
        plate: MouseSideplate::TwelveButtons,
        position: 1,
    };
    let two_first = MouseBindingInput::Side {
        plate: MouseSideplate::TwoButtons,
        position: 1,
    };
    let two_second = MouseBindingInput::Side {
        plate: MouseSideplate::TwoButtons,
        position: 2,
    };
    let button = |input, layer| {
        buttons
            .iter()
            .find(|row| row.input == input && row.layer == layer)
            .unwrap()
    };
    assert_eq!(button(six, Base).action, MouseButtonAction::Forward);
    assert_eq!(button(twelve, Base).action, MouseButtonAction::Disabled);
    assert_eq!(
        button(MouseBindingInput::WheelLeft, Base).action,
        MouseButtonAction::RepeatScroll(MouseScrollDirection::Left)
    );
    assert_eq!(
        button(MouseBindingInput::WheelModeToggle, Base).action,
        MouseButtonAction::ToggleWheelMode
    );
    assert_eq!(
        button(MouseBindingInput::AiPromptButton, Base).action,
        MouseButtonAction::AiPromptComposer {
            kind: MouseAiPromptKind::Image,
            use_voice_input: true
        }
    );
    assert_eq!(
        layout
            .default_button(MouseBindingInput::FunctionButton, Second)
            .unwrap()
            .action,
        MouseButtonAction::DefaultLayerHold
    );
    assert!(!layout.supports(MouseBindingInput::AiPromptButton));
    assert!(layout.supports_ai_prompt(MouseBindingInput::AiPromptButton));
    assert!(layout.supports_wheel_mode(MouseBindingInput::AiPromptButton));
    for (input, layer) in [(six, Second), (two_first, Base)] {
        let chord = keys
            .iter()
            .find(|row| row.input == input && row.layer == layer)
            .unwrap();
        assert_eq!(chord.hid_usage, 6);
        assert_eq!(chord.modifiers, [MouseKeyModifier::LeftControl]);
    }
    for input in [two_second, twelve] {
        let binding = macros
            .iter()
            .find(|row| row.input == input && row.layer == Second)
            .unwrap();
        assert_eq!(binding.playback, MouseMacroPlayback::Once);
        assert_eq!(binding.macro_id, bundle.macros[0].id);
    }
    let nav = Synapse4File::from_bytes(include_bytes!(
        "fixtures/naga-v3-buttons-navigation-231.synapse4"
    ))
    .unwrap()
    .draft_legacy_pro_mouse_profile(0)
    .unwrap();
    assert_eq!(
        (
            nav.skipped_button_assignments,
            nav.skipped_macro_assignments
        ),
        (0, 0)
    );
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle.clone(), ImportConflict::Reject)
        .unwrap();
    workspace
        .edit(WorkspaceEdit::EditMouseBindings {
            profile,
            device,
            changes: vec![MouseBindingEdit::Button {
                original: button(six, Base).clone(),
                action: MouseButtonAction::Back,
                turbo: None,
            }],
        })
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
        .unwrap()
        .export_profile(profile)
        .unwrap();
    assert_eq!(reopened.profile.mouse_keys, bundle.profile.mouse_keys);
    assert_eq!(reopened.profile.mouse_macros, bundle.profile.mouse_macros);
    assert_eq!(
        reopened.profile.mouse_layer_triggers,
        bundle.profile.mouse_layer_triggers
    );
    let changed = &reopened.profile.mouse_buttons[&device];
    assert_eq!(
        changed
            .iter()
            .find(|row| row.input == six && row.layer == Base)
            .unwrap()
            .action,
        MouseButtonAction::Back
    );
    assert_eq!(
        changed
            .iter()
            .find(|row| row.input == twelve && row.layer == Base)
            .unwrap()
            .action,
        MouseButtonAction::Disabled
    );
    assert_eq!(changed.len(), buttons.len());
}
