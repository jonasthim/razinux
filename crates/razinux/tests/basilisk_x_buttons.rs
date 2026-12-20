use razinux_core::{
    synapse4::{Record, Synapse4File},
    workspace::{
        ImportConflict, MouseBindingEdit,
        MouseBindingInput::*,
        MouseButtonAction as Action,
        MouseButtonLayer::{Base, Second},
        MouseMacroPlayback, Workspace, WorkspaceEdit,
    },
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

#[test]
fn actual_basilisk_x_exports_keep_the_base_only_function_button() {
    let edited =
        Synapse4File::from_bytes(include_bytes!("fixtures/basilisk-x-buttons-185.synapse4"))
            .unwrap();
    let reset = Synapse4File::from_bytes(include_bytes!(
        "fixtures/basilisk-x-default-fn-185.synapse4"
    ))
    .unwrap();
    let import = edited.draft_legacy_pro_mouse_profile(0).unwrap();
    assert_eq!(
        (
            import.skipped_button_assignments,
            import.skipped_macro_assignments
        ),
        (0, 0)
    );
    let bundle = import.bundle;
    let (&device, mouse) = bundle.profile.imported_mice.first_key_value().unwrap();
    assert_eq!(mouse.model, "Razer Basilisk V3 X HyperSpeed");
    assert!(mouse.target.is_none());
    let layout = bundle.profile.paired_layer_hold_layout(device).unwrap();
    assert!(layout.supports_mouse_turbo(FunctionButton));
    assert!(!layout.supports(FunctionButton));
    assert!(layout.default_assignment(FunctionButton, Second).is_none());
    assert!(layout.profile_navigation_choices(FunctionButton).len() == 4);
    let buttons = &bundle.profile.mouse_buttons[&device];
    let keys = &bundle.profile.mouse_keys[&device];
    let macros = &bundle.profile.mouse_macros[&device];
    let holds = &bundle.profile.mouse_layer_triggers[&device];
    assert_eq!(holds, &[SideFront]);
    assert_eq!(
        buttons.len() + keys.len() + macros.len() + 2 * holds.len(),
        17
    );
    assert!(matches!(macros[0].playback, MouseMacroPlayback::Repeat(count) if count.get()==3));
    let function = keys.iter().find(|row| row.input == FunctionButton).unwrap();
    assert_eq!((function.layer, function.hid_usage), (Base, 4));
    assert!(!buttons.iter().any(|row| row.input == FunctionButton));
    assert_eq!(
        reset
            .draft_legacy_pro_mouse_profile(0)
            .unwrap()
            .bundle
            .profile
            .mouse_buttons
            .values()
            .flatten()
            .find(|row| row.input == FunctionButton)
            .unwrap()
            .action,
        Action::DefaultLayerHold
    );
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle.clone(), ImportConflict::Reject)
        .unwrap();
    workspace
        .edit(WorkspaceEdit::EditMouseBindings {
            profile,
            device,
            changes: vec![MouseBindingEdit::KeyToButton {
                original: function.clone(),
                action: Action::DefaultLayerHold,
                turbo: None,
            }],
        })
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    let copy = reopened.export_profile(profile).unwrap();
    assert_eq!(
        copy.profile.mouse_buttons[&device]
            .iter()
            .find(|row| row.input == FunctionButton)
            .unwrap(),
        &layout.default_button(FunctionButton, Base).unwrap()
    );
    assert_eq!(copy.profile.mouse_macros, bundle.profile.mouse_macros);
    assert_eq!(
        copy.profile.mouse_layer_triggers,
        bundle.profile.mouse_layer_triggers
    );
}

#[test]
fn stock_basilisk_x_keeps_the_function_default_and_reports_unmapped_boss_key() {
    let original =
        Synapse4File::from_bytes(include_bytes!("fixtures/legacy-pro-stock-185.synapse4")).unwrap();
    let import = original.draft_legacy_pro_mouse_profile(0).unwrap();
    assert_eq!(import.skipped_button_assignments, 2);
    let (&device, _) = import
        .bundle
        .profile
        .imported_mice
        .first_key_value()
        .unwrap();
    let buttons = &import.bundle.profile.mouse_buttons[&device];
    assert!(buttons.iter().any(|row| row.input == FunctionButton
        && row.layer == Base
        && row.action == Action::DefaultLayerHold));
    assert!(
        !buttons
            .iter()
            .any(|row| row.input == FunctionButton && row.layer == Second)
    );
    assert!(
        !buttons
            .iter()
            .any(|row| matches!(row.input, SideFront | SideBack) && row.layer == Second)
    );
    let mut edited =
        Synapse4File::from_bytes(include_bytes!("fixtures/basilisk-x-buttons-185.synapse4"))
            .unwrap();
    let Record::Decoded { payload, .. } = &mut edited.profiles[0] else {
        panic!("expected a decoded device profile")
    };
    payload["mappings"].as_array_mut().unwrap().push(serde_json::json!({"inputID":"DKM_FN","inputType":"DKMInput","isHyperShift":true,"outputType":"keyboardGroup","keyboardGroup":{"keyGroup":0,"key":"KEY_B","modifiers":[]}}));
    let import = edited.draft_legacy_pro_mouse_profile(0).unwrap();
    assert_eq!(import.skipped_button_assignments, 1);
    assert!(
        !import
            .bundle
            .profile
            .mouse_keys
            .values()
            .flatten()
            .any(|row| row.input == FunctionButton && row.layer == Second)
    );
}
