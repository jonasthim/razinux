use razinux_core::{
    settings::MediaKey,
    synapse4::Synapse4File,
    workspace::{
        ImportConflict, MouseBindingEdit,
        MouseBindingInput::*,
        MouseButtonAction as Action,
        MouseButtonLayer::{Base, Second},
        MouseKeyModifier, MouseMacroPlayback, MouseProfileNavigation, MouseScrollDirection,
        MouseSensitivityAction, PairedLayerHoldEdit, Workspace, WorkspaceEdit,
    },
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

#[test]
fn actual_basilisk_pro_export_keeps_both_layers_and_physical_input_set() {
    let product = 170;
    let model = "Razer Basilisk V3 Pro";
    let input_count = 13;
    let sensitivity = SensitivityCycle;
    let fixture = include_bytes!("fixtures/basilisk-pro-buttons-170.synapse4").as_slice();
    let file = Synapse4File::from_bytes(fixture).unwrap();
    assert_eq!(file.product_id, product);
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
    assert_eq!(mouse.model, model);
    assert!(mouse.target.is_none() && bundle.profile.devices.is_empty());
    let layout = bundle.profile.paired_layer_hold_layout(device).unwrap();
    assert!(layout.supports(sensitivity) && !layout.supports(WheelUp));
    assert!(!layout.supports_mouse_turbo(sensitivity));
    assert!(layout.supports_mouse_turbo(WheelModeToggle));
    assert!(layout.supports_mouse_turbo(WheelLeft));
    assert!(!layout.supports_sensitivity(WheelDown));
    assert!(
        layout
            .profile_navigation_choices(SideBack)
            .contains(&MouseProfileNavigation::CycleDown)
    );
    assert!(layout.profile_navigation_choices(WheelUp).is_empty());
    assert!(!layout.supports(RightSideBack));
    assert!(layout.supports(ProfileCycle));
    let macro_layout = bundle.profile.standard_mouse_macro_layout(device).unwrap();
    assert!(macro_layout.supports(sensitivity, MouseMacroPlayback::WhileHeld));
    assert!(!macro_layout.supports(WheelUp, MouseMacroPlayback::WhileHeld));
    let holds = &bundle.profile.mouse_layer_triggers[&device];
    assert_eq!(holds, &[SideFront]);
    let buttons = &bundle.profile.mouse_buttons[&device];
    let keys = &bundle.profile.mouse_keys[&device];
    let macros = &bundle.profile.mouse_macros[&device];
    assert_eq!(
        buttons.len() + keys.len() + macros.len() + 2 * holds.len(),
        2 * input_count
    );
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
    assert_eq!(button(sensitivity, Base).action, Action::Disabled);
    assert!(
        matches!(button(sensitivity,Second).action, Action::Sensitivity(settings) if settings.action==MouseSensitivityAction::CycleDown && settings.x==800 && settings.y==800 && !settings.independent)
    );
    assert_eq!(
        button(WheelClick, Base).action,
        Action::Media {
            key: MediaKey::VolumeUp,
            use_turbo: Some(true)
        }
    );
    assert_eq!(
        button(SideBack, Base).action,
        Action::SwitchProfile(MouseProfileNavigation::CycleDown)
    );
    let key = keys
        .iter()
        .find(|row| row.input == SideBack && row.layer == Second)
        .unwrap();
    assert_eq!(key.hid_usage, 6);
    assert_eq!(key.modifiers, [MouseKeyModifier::LeftControl]);
    let clutch = keys
        .iter()
        .find(|row| row.input == SensitivityClutch && row.layer == Base)
        .unwrap();
    assert_eq!(clutch.hid_usage, 4);
    assert_eq!(button(WheelModeToggle, Base).action, Action::Disabled);
    assert_eq!(
        button(WheelModeToggle, Second).action,
        Action::ToggleWheelMode
    );
    assert_eq!(
        button(ProfileCycle, Base).action,
        Action::SwitchProfile(MouseProfileNavigation::CycleUp)
    );
    let linked = &macros[0];
    assert_eq!((linked.input, linked.layer), (WheelUp, Base));
    assert!(matches!(linked.playback,MouseMacroPlayback::Repeat(count) if count.get()==3));
    assert_eq!(linked.macro_id, bundle.macros[0].id);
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
                    turbo: None,
                },
                MouseBindingEdit::PairedLayerHold(PairedLayerHoldEdit::Remove {
                    input: SideFront,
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
    assert_eq!(reopened.profile.mouse_keys, bundle.profile.mouse_keys);
    assert_eq!(reopened.profile.mouse_macros, bundle.profile.mouse_macros);
    assert_eq!(reopened.macros, bundle.macros);
    let changed = &reopened.profile.mouse_buttons[&device];
    assert_eq!(changed.len(), buttons.len() + 2);
    for layer in [Base, Second] {
        assert!(changed.contains(&layout.default_button(SideFront, layer).unwrap()));
    }
    assert!(changed.iter().any(|row| row.input == SecondaryClick
        && row.layer == Second
        && row.action == Action::Back
        && row.turbo.is_none()));
    for old in buttons
        .iter()
        .filter(|row| row.input != SecondaryClick || row.layer != Second)
    {
        assert!(changed.contains(old));
    }
}

#[test]
fn actual_basilisk_pro_stock_keeps_second_layer_scroll_rate() {
    let file =
        Synapse4File::from_bytes(include_bytes!("fixtures/legacy-pro-stock-170.synapse4")).unwrap();
    let import = file.draft_legacy_pro_mouse_profile(0).unwrap();
    assert_eq!(import.skipped_button_assignments, 0);
    let (&device, _) = import
        .bundle
        .profile
        .imported_mice
        .first_key_value()
        .unwrap();
    let layout = import
        .bundle
        .profile
        .paired_layer_hold_layout(device)
        .unwrap();
    let rows = &import.bundle.profile.mouse_buttons[&device];
    for (input, direction) in [
        (WheelLeft, MouseScrollDirection::Left),
        (WheelRight, MouseScrollDirection::Right),
    ] {
        let binding = rows
            .iter()
            .find(|row| row.input == input && row.layer == Second)
            .unwrap();
        assert_eq!(binding.action, Action::Scroll(direction));
        assert_eq!(binding.turbo.unwrap().keys_per_second.unwrap().get(), 7);
        assert_eq!(layout.default_button(input, Second).unwrap(), *binding);
    }
}
