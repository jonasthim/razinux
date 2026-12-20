use razinux_core::{
    settings::MediaKey,
    synapse4::{Record, Synapse4File},
    workspace::{
        ImportConflict, MouseBindingEdit,
        MouseBindingInput::*,
        MouseButtonAction as Action,
        MouseButtonLayer::{Base, Second},
        MouseMacroPlayback, MouseSensitivityAction, Workspace, WorkspaceEdit,
    },
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

#[test]
fn vendor_profiles_import_both_layers_with_macro_and_hold() {
    for fixture in [
        include_bytes!("fixtures/orochi-v2-buttons-148.synapse4").as_slice(),
        include_bytes!("fixtures/orochi-v2-buttons-224.synapse4").as_slice(),
    ] {
        let file = Synapse4File::from_bytes(fixture).unwrap();
        let import = file.draft_hyperspeed_mouse_profile(0).unwrap();
        assert_eq!(
            (
                import.skipped_button_assignments,
                import.skipped_macro_assignments
            ),
            (0, 0)
        );
        let bundle = import.bundle;
        let (&device, mouse) = bundle.profile.imported_mice.first_key_value().unwrap();
        assert_eq!(mouse.model, "Razer Orochi V2");
        assert!(mouse.target.is_none() && bundle.profile.devices.is_empty());
        let layout = bundle.profile.paired_layer_hold_layout(device).unwrap();
        assert!(layout.supports(SensitivityCycle));
        assert!(!layout.supports(WheelUp));
        assert!(!layout.supports_mouse_turbo(SensitivityCycle));
        assert!(!layout.supports_sensitivity(WheelDown));
        assert!(
            bundle
                .profile
                .standard_mouse_macro_layout(device)
                .unwrap()
                .supports(SensitivityCycle, MouseMacroPlayback::WhileHeld)
        );
        assert_eq!(bundle.profile.mouse_layer_triggers[&device], [SideFront]);
        let buttons = &bundle.profile.mouse_buttons[&device];
        let button = |input, layer| {
            buttons
                .iter()
                .find(|row| row.input == input && row.layer == layer)
                .unwrap()
        };
        assert_eq!(button(SecondaryClick, Base).action, Action::RightClick);
        let secondary = button(SecondaryClick, Second);
        assert_eq!(secondary.action, Action::Forward);
        assert_eq!(secondary.turbo.unwrap().keys_per_second.unwrap().get(), 10);
        assert_eq!(button(SensitivityCycle, Base).action, Action::Disabled);
        assert!(
            matches!(button(SensitivityCycle, Second).action, Action::Sensitivity(settings) if settings.action == MouseSensitivityAction::CycleDown && settings.x == 800 && settings.y == 800 && !settings.independent)
        );
        assert_eq!(
            button(WheelClick, Base).action,
            Action::Media {
                key: MediaKey::VolumeUp,
                use_turbo: Some(true)
            }
        );
        let key = &bundle.profile.mouse_keys[&device][0];
        assert_eq!((key.input, key.layer, key.hid_usage), (SideBack, Second, 6));
        assert_eq!(
            key.modifiers,
            [razinux_core::workspace::MouseKeyModifier::LeftControl]
        );
        let linked = &bundle.profile.mouse_macros[&device][0];
        assert_eq!((linked.input, linked.layer), (WheelUp, Base));
        assert!(matches!(linked.playback, MouseMacroPlayback::Repeat(count) if count.get()==3));
        assert_eq!(linked.macro_id, bundle.macros[0].id);
        let mut workspace = Workspace::default();
        let profile = workspace
            .import_profile(bundle.clone(), ImportConflict::Reject)
            .unwrap();
        workspace
            .edit(WorkspaceEdit::EditMouseBindings {
                profile,
                device,
                changes: vec![MouseBindingEdit::Button {
                    original: secondary.clone(),
                    action: Action::Back,
                    turbo: None,
                }],
            })
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        let mut expected = bundle.clone();
        let row = expected
            .profile
            .mouse_buttons
            .get_mut(&device)
            .unwrap()
            .iter_mut()
            .find(|row| row.input == SecondaryClick && row.layer == Second)
            .unwrap();
        row.action = Action::Back;
        row.turbo = None;
        assert_eq!(reopened, expected);
    }
}

#[test]
fn orochi_skips_unavailable_axis_and_wheel_repeat() {
    let mut file =
        Synapse4File::from_bytes(include_bytes!("fixtures/orochi-v2-buttons-148.synapse4"))
            .unwrap();
    let Record::Decoded { payload, .. } = &mut file.profiles[0] else {
        panic!("expected decoded reference")
    };
    let rows = payload["mappings"].as_array_mut().unwrap();
    let sensitivity = rows
        .iter_mut()
        .find(|row| row["outputType"] == "sensitivityGroup")
        .unwrap();
    sensitivity["sensitivityGroup"]["independent"] = true.into();
    rows.push(serde_json::json!({"inputID":"ScrollDown","inputType":"MouseInput","isHyperShift":false,"outputType":"mouseGroup","mouseGroup":{"mouseAssignment":"Next","turboMode":{"isTurbo":true,"keysPerSecond":10}}}));
    let draft = file.draft_hyperspeed_mouse_profile(0).unwrap();
    assert_eq!(draft.skipped_button_assignments, 2);
}
