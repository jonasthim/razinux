use razinux_core::{
    settings::MediaKey,
    synapse4::Synapse4File,
    workspace::{
        ImportConflict, MouseBindingEdit,
        MouseBindingInput::*,
        MouseButtonAction as Action,
        MouseButtonLayer::{Base, Second},
        MouseKeyModifier, MouseMacroPlayback, MouseProfileNavigation, MouseSensitivityAction,
        PairedLayerHoldEdit, Workspace, WorkspaceEdit,
    },
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

fn reference(kind: &str, product: u32) -> Synapse4File {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "tests/fixtures/modern-mouse-{kind}-{product}.synapse4"
    ));
    Synapse4File::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn original_assignments_round_trip_on_both_layers() {
    for product in [145, 163, 178, 184, 190, 229] {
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
        assert!(mouse.target.is_none() && bundle.profile.devices.is_empty());
        let layout = bundle.profile.paired_layer_hold_layout(device).unwrap();
        let macro_layout = bundle.profile.standard_mouse_macro_layout(device).unwrap();
        assert!(layout.supports(SensitivityCycle) && !layout.supports(WheelUp));
        assert!(
            layout.supports_mouse_turbo(SecondaryClick)
                && !layout.supports_mouse_turbo(SensitivityCycle)
        );
        assert!(!layout.supports_sensitivity(WheelDown));
        assert!(
            layout
                .profile_navigation_choices(SideBack)
                .contains(&MouseProfileNavigation::CycleDown)
        );
        assert!(layout.profile_navigation_choices(WheelUp).is_empty());
        assert_eq!(layout.supports(RightSideBack), product == 145);
        assert_eq!(layout.supports_mouse_turbo(RightSideFront), product == 145);
        assert_eq!(
            macro_layout.supports(SensitivityCycle, MouseMacroPlayback::WhileHeld),
            !matches!(product, 190 | 229)
        );
        assert!(!macro_layout.supports(WheelUp, MouseMacroPlayback::WhileHeld));
        let holds = &bundle.profile.mouse_layer_triggers[&device];
        let buttons = &bundle.profile.mouse_buttons[&device];
        let keys = &bundle.profile.mouse_keys[&device];
        let macros = &bundle.profile.mouse_macros[&device];
        assert_eq!(holds, &[SideFront]);
        assert_eq!(
            buttons.len() + keys.len() + macros.len() + 2 * holds.len(),
            if product == 145 { 20 } else { 16 }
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
        assert_eq!(
            button(SideBack, Base).action,
            Action::SwitchProfile(MouseProfileNavigation::CycleDown)
        );
        let chord = keys
            .iter()
            .find(|row| row.input == SideBack && row.layer == Second)
            .unwrap();
        assert_eq!(chord.hid_usage, 6);
        assert_eq!(chord.modifiers, [MouseKeyModifier::LeftControl]);
        if product == 145 {
            assert!(
                keys.iter().any(|row| row.input == RightSideFront
                    && row.layer == Base
                    && row.hid_usage == 4)
            );
            assert_eq!(button(RightSideBack, Base).action, Action::Back);
        }
        let linked = &macros[0];
        assert_eq!((linked.input, linked.layer), (WheelUp, Base));
        assert!(matches!(linked.playback, MouseMacroPlayback::Repeat(count) if count.get() == 3));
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
                        turbo: secondary.turbo,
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
        assert_eq!(reopened.profile.imported_mice, bundle.profile.imported_mice);
        assert_eq!(reopened.macros, bundle.macros);
        let edited = &reopened.profile.mouse_buttons[&device];
        assert_eq!(edited.len(), buttons.len() + 2);
        for layer in [Base, Second] {
            assert!(edited.contains(&layout.default_button(SideFront, layer).unwrap()));
        }
        assert!(edited.iter().any(|row| row.input == SecondaryClick
            && row.layer == Second
            && row.action == Action::Back
            && row.turbo == secondary.turbo));
        for original in buttons
            .iter()
            .filter(|row| row.input != SecondaryClick || row.layer != Second)
        {
            assert!(edited.contains(original));
        }
    }
}

#[test]
fn all_stock_slots_have_defaults() {
    for product in [145, 163, 178, 184, 190, 229] {
        let import = reference("stock", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap();
        assert_eq!(import.skipped_button_assignments, 0);
        let bundle = import.bundle;
        let (&device, _) = bundle.profile.imported_mice.first_key_value().unwrap();
        let rows = &bundle.profile.mouse_buttons[&device];
        assert_eq!(rows.len(), if product == 145 { 20 } else { 16 });
        assert!(rows.iter().any(|row| row.input == PrimaryClick
            && row.layer == Base
            && row.action == Action::LeftClick));
    }
}
