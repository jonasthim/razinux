use razinux_core::{
    synapse4::{Record, Synapse4File},
    workspace::{
        ImportConflict, MouseBindingEdit,
        MouseBindingInput::{self, *},
        MouseButtonAction as Action,
        MouseButtonLayer::{Base, Second},
        MouseMacroPlayback, MouseProfileNavigation, MouseScrollDirection,
        MouseSideplate::{SevenButtons, TwelveButtons, TwoButtons},
        PairedLayerHoldEdit, SavedMouseAssignment, Workspace, WorkspaceEdit,
    },
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

#[test]
fn actual_trinity_export_preserves_three_separate_sideplates() {
    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/trinity-buttons-103.synapse4")).unwrap();
    let import = file.draft_legacy_pro_mouse_profile(0).unwrap();
    assert_eq!(
        (
            import.skipped_button_assignments,
            import.skipped_macro_assignments
        ),
        (0, 0)
    );
    let bundle = import.bundle;
    let (&device, mouse) = bundle.profile.imported_mice.first_key_value().unwrap();
    assert_eq!(mouse.model, "Razer Naga Trinity");
    assert!(mouse.target.is_none());
    let layout = bundle.profile.paired_layer_hold_layout(device).unwrap();
    let buttons = &bundle.profile.mouse_buttons[&device];
    let keys = &bundle.profile.mouse_keys[&device];
    let macros = &bundle.profile.mouse_macros[&device];
    let holds = &bundle.profile.mouse_layer_triggers[&device];
    let side = |plate, position| Side { plate, position };
    assert_eq!(
        buttons.len() + keys.len() + macros.len() + 2 * holds.len(),
        60
    );
    assert!(holds.contains(&side(TwoButtons, 1)) && holds.contains(&side(SevenButtons, 6)));
    assert!(!holds.contains(&side(TwelveButtons, 6)));
    let key = |input, layer| {
        keys.iter()
            .find(|row| row.input == input && row.layer == layer)
            .unwrap()
    };
    assert_eq!(key(side(SevenButtons, 7), Base).hid_usage, 4);
    assert_eq!(key(side(TwelveButtons, 7), Base).hid_usage, 5);
    assert_eq!(key(side(TwelveButtons, 7), Second).hid_usage, 36);
    for input in [WheelUp, side(SevenButtons, 4), side(TwelveButtons, 4)] {
        let binding = macros
            .iter()
            .find(|row| row.input == input && row.layer == Base)
            .unwrap();
        assert_eq!(binding.macro_id, bundle.macros[0].id);
        assert!(matches!(binding.playback,MouseMacroPlayback::Repeat(count) if count.get()==3));
    }
    let button = |input, layer| {
        buttons
            .iter()
            .find(|row| row.input == input && row.layer == layer)
            .unwrap()
    };
    assert_eq!(
        button(side(TwoButtons, 2), Base).action,
        Action::SwitchProfile(MouseProfileNavigation::CycleDown)
    );
    assert_eq!(
        button(WheelLeft, Base).action,
        Action::RepeatScroll(MouseScrollDirection::Up)
    );
    assert!(layout.supports_mouse_turbo(side(SevenButtons, 7)));
    assert!(!layout.supports_mouse_turbo(WheelUp));
    assert!(
        layout
            .default_assignment(side(SevenButtons, 8), Base)
            .is_none()
    );
    assert!(!layout.supports(ProfileCycle));
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle.clone(), ImportConflict::Reject)
        .unwrap();
    workspace
        .edit(WorkspaceEdit::EditMouseBindings {
            profile,
            device,
            changes: vec![MouseBindingEdit::PairedLayerHold(
                PairedLayerHoldEdit::Remove {
                    input: side(SevenButtons, 6),
                    base: None,
                },
            )],
        })
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap()).unwrap();
    let copy = reopened.export_profile(profile).unwrap();
    assert_eq!(
        copy.profile.mouse_layer_triggers[&device],
        vec![side(TwoButtons, 1)]
    );
    for layer in [Base, Second] {
        let Some(SavedMouseAssignment::Key(expected)) =
            layout.default_assignment(side(SevenButtons, 6), layer)
        else {
            panic!("expected a numbered side key")
        };
        assert!(copy.profile.mouse_keys[&device].contains(&expected));
    }
    assert_eq!(copy.profile.mouse_macros, bundle.profile.mouse_macros);
    assert_eq!(copy.profile.mouse_buttons, bundle.profile.mouse_buttons);
}

#[test]
fn trinity_does_not_accept_other_sideplate_sizes_or_invent_underside_control() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/trinity-buttons-103.synapse4")).unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("expected reference profile")
    };
    payload["sidePanelMappings"]["7ButtonSide"].as_array_mut().unwrap().push(serde_json::json!({"inputID":"KEY_8","inputType":"KeyInput","isHyperShift":false,"outputType":"disableGroup"}));
    let draft = file.draft_legacy_pro_mouse_profile(0).unwrap();
    assert_eq!(draft.skipped_button_assignments, 1);
    assert!(
        !draft
            .bundle
            .profile
            .mouse_buttons
            .values()
            .flatten()
            .any(|row| row.input == MouseBindingInput::ProfileCycle)
    );
}
