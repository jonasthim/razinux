use razinux_core::{
    settings::MediaKey,
    synapse4::Synapse4File,
    workspace::{
        ImportConflict, MouseBindingEdit,
        MouseBindingInput::*,
        MouseButtonAction as Action,
        MouseButtonLayer::{Base, Second},
        MouseKeyModifier, MouseMacroPlayback, MouseProfileNavigation, MouseSensitivityAction,
        MouseSideplate, PairedLayerHoldEdit, PairedLayerHoldLayout, SavedMouseAssignment,
        Workspace, WorkspaceEdit,
    },
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

fn reference(kind: &str, product: u32) -> Synapse4File {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "tests/fixtures/legacy-wired-{kind}-{product}.synapse4"
    ));
    Synapse4File::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn measured_legacy_assignments_keep_all_slots_and_restore_paired_holds() {
    for (product, inputs) in [
        (70, 11),
        (92, 9),
        (96, 11),
        (100, 10),
        (101, 9),
        (140, 8),
        (108, 12),
        (110, 7),
        (113, 7),
        (120, 10),
        (132, 10),
        (133, 13),
        (150, 18),
        (152, 7),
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
            product != 70
        );
        assert!(!macro_layout.supports(WheelUp, MouseMacroPlayback::WhileHeld));
        assert!(!layout.supports_mouse_turbo(SensitivityCycle));
        let (side, hold) = if product == 150 {
            (
                Side {
                    plate: MouseSideplate::TwelveButtons,
                    position: 1,
                },
                Side {
                    plate: MouseSideplate::TwelveButtons,
                    position: 2,
                },
            )
        } else {
            (SideBack, SideFront)
        };
        let holds = &bundle.profile.mouse_layer_triggers[&device];
        let buttons = &bundle.profile.mouse_buttons[&device];
        let keys = &bundle.profile.mouse_keys[&device];
        let macros = &bundle.profile.mouse_macros[&device];
        assert_eq!(holds, &[hold]);
        assert_eq!(
            buttons.len() + keys.len() + macros.len() + 2 * holds.len(),
            inputs * 2,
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
        assert_eq!(button(WheelUp, Base).action, Action::Disabled);
        assert!(
            matches!(button(PrimaryClick,Second).action,Action::Sensitivity(settings) if settings.action==MouseSensitivityAction::CycleDown && settings.x==800 && settings.y==800)
        );
        assert_eq!(
            button(WheelClick, Base).action,
            Action::Media {
                key: MediaKey::VolumeUp,
                use_turbo: Some(true)
            }
        );
        assert_eq!(
            button(WheelClick, Second).action,
            Action::SwitchProfile(MouseProfileNavigation::CycleDown)
        );
        let chord = keys
            .iter()
            .find(|row| row.input == side && row.layer == Second)
            .unwrap();
        assert_eq!(chord.hid_usage, 6);
        assert_eq!(chord.modifiers, [MouseKeyModifier::LeftControl]);
        assert_eq!((macros[0].input, macros[0].layer), (side, Base));
        assert!(matches!(macros[0].playback,MouseMacroPlayback::Repeat(count) if count.get()==3));
        assert_eq!(macros[0].macro_id, bundle.macros[0].id);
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
                        input: hold,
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
        assert_eq!(reopened.profile.imported_mice, bundle.profile.imported_mice);
        for layer in [Base, Second] {
            match layout.default_assignment(hold, layer).unwrap() {
                SavedMouseAssignment::Button(binding) => {
                    assert!(reopened.profile.mouse_buttons[&device].contains(&binding))
                }
                SavedMouseAssignment::Key(binding) => {
                    assert!(reopened.profile.mouse_keys[&device].contains(&binding))
                }
            }
        }
        assert!(
            reopened.profile.mouse_buttons[&device]
                .iter()
                .any(|row| row.input == SecondaryClick
                    && row.layer == Second
                    && row.action == Action::Back
                    && row.turbo == secondary.turbo)
        );
        let stock = reference("stock", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap()
            .bundle;
        let (&stock_device, _) = stock.profile.imported_mice.first_key_value().unwrap();
        let buttons = stock
            .profile
            .mouse_buttons
            .get(&stock_device)
            .map_or(0, Vec::len);
        let keys = stock
            .profile
            .mouse_keys
            .get(&stock_device)
            .map_or(0, Vec::len);
        assert_eq!(buttons + keys, inputs * 2, "stock {product}");
    }
}

#[test]
fn jugan_uses_only_its_five_measured_inputs_and_preserves_saved_assignments() {
    let bundle = reference("buttons", 99)
        .draft_legacy_pro_mouse_profile(0)
        .unwrap();
    assert_eq!(bundle.skipped_button_assignments, 0);
    assert_eq!(bundle.skipped_macro_assignments, 0);
    let bundle = bundle.bundle;
    let (&device, mouse) = bundle.profile.imported_mice.first_key_value().unwrap();
    assert!(mouse.editable_lighting().is_none());
    let layout = bundle.profile.paired_layer_hold_layout(device).unwrap();
    let macros = bundle.profile.standard_mouse_macro_layout(device).unwrap();
    assert!(!layout.supports(SideBack));
    assert!(!macros.supports(SideBack, MouseMacroPlayback::Once));
    assert!(macros.supports(
        WheelDown,
        MouseMacroPlayback::Repeat(std::num::NonZeroU32::new(3).unwrap())
    ));
    let triggers = &bundle.profile.mouse_layer_triggers[&device];
    assert_eq!(triggers, &[SecondaryClick]);
    let buttons = &bundle.profile.mouse_buttons[&device];
    let keys = &bundle.profile.mouse_keys[&device];
    let bindings = &bundle.profile.mouse_macros[&device];
    assert_eq!(
        buttons.len() + keys.len() + bindings.len() + triggers.len() * 2,
        10
    );
    assert_eq!(keys[0].input, WheelDown);
    assert_eq!(keys[0].layer, Second);
    assert_eq!(bindings[0].input, WheelDown);
    assert_eq!(bindings[0].layer, Base);
    let mut workspace = Workspace::default();
    let profile = workspace
        .import_profile(bundle, ImportConflict::Reject)
        .unwrap();
    workspace
        .edit(WorkspaceEdit::EditMouseBindings {
            profile,
            device,
            changes: vec![MouseBindingEdit::PairedLayerHold(
                PairedLayerHoldEdit::Remove {
                    input: SecondaryClick,
                    base: None,
                },
            )],
        })
        .unwrap();
    let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
        .unwrap()
        .export_profile(profile)
        .unwrap();
    assert!(!reopened.profile.mouse_layer_triggers.contains_key(&device));
    for layer in [Base, Second] {
        assert!(
            reopened.profile.mouse_buttons[&device]
                .iter()
                .any(|binding| binding.input == SecondaryClick
                    && binding.layer == layer
                    && binding.action == Action::RightClick)
        );
    }
}

#[test]
fn older_naga_profiles_keep_measured_sideplate_slots_independent() {
    use MouseSideplate::{SevenButtons, TwelveButtons, TwoButtons};
    let models: &[(u32, usize, &[MouseSideplate])] = &[
        (80, 16, &[SevenButtons]),
        (83, 21, &[TwelveButtons]),
        (141, 22, &[TwelveButtons]),
        (147, 30, &[TwoButtons, SevenButtons, TwelveButtons]),
    ];
    for &(product, inputs, plates) in models {
        let imported = reference("buttons", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap();
        assert_eq!(imported.skipped_button_assignments, 0, "{product}");
        assert_eq!(imported.skipped_macro_assignments, 0, "{product}");
        let bundle = imported.bundle;
        let (&device, mouse) = bundle.profile.imported_mice.first_key_value().unwrap();
        assert!(mouse.editable_lighting().is_none());
        let layout = bundle.profile.paired_layer_hold_layout(device).unwrap();
        assert_eq!(layout, PairedLayerHoldLayout::LegacyWired(product));
        let holds = &bundle.profile.mouse_layer_triggers[&device];
        let buttons = &bundle.profile.mouse_buttons[&device];
        let keys = &bundle.profile.mouse_keys[&device];
        let macros = &bundle.profile.mouse_macros[&device];
        assert_eq!(
            buttons.len() + keys.len() + macros.len() + 2 * holds.len(),
            inputs * 2,
            "{product}"
        );
        assert_eq!(holds.len(), plates.len());
        assert_eq!(macros.len(), plates.len());
        for &plate in plates {
            let (side, hold) = if plate == TwoButtons { (2, 1) } else { (1, 2) };
            let side = Side {
                plate,
                position: side,
            };
            let hold = Side {
                plate,
                position: hold,
            };
            assert!(holds.contains(&hold));
            assert!(keys.iter().any(|binding| binding.input == side
                && binding.layer == Second
                && binding.hid_usage == 6
                && binding.modifiers == [MouseKeyModifier::LeftControl]));
            assert!(macros.iter().any(|mapping| mapping.input == side && mapping.layer == Base && matches!(mapping.playback, MouseMacroPlayback::Repeat(count) if count.get() == 3)));
        }
        assert_eq!(layout.supports(ProfileCycle), product == 141);
        for plate in [TwoButtons, SevenButtons, TwelveButtons] {
            assert_eq!(
                layout.supports(Side { plate, position: 1 }),
                plates.contains(&plate),
                "{product} {plate:?}"
            );
        }
        let hold = holds[0];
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
                        input: hold,
                        base: None,
                    },
                )],
            })
            .unwrap();
        let reopened = decode_workspace(&encode_workspace(&workspace).unwrap())
            .unwrap()
            .export_profile(profile)
            .unwrap();
        let remaining = reopened
            .profile
            .mouse_layer_triggers
            .get(&device)
            .map_or(&[][..], Vec::as_slice);
        assert_eq!(remaining, &holds[1..]);
        assert_eq!(reopened.profile.mouse_macros, bundle.profile.mouse_macros);
        for layer in [Base, Second] {
            match layout.default_assignment(hold, layer).unwrap() {
                SavedMouseAssignment::Button(binding) => {
                    assert!(reopened.profile.mouse_buttons[&device].contains(&binding))
                }
                SavedMouseAssignment::Key(binding) => {
                    assert!(reopened.profile.mouse_keys[&device].contains(&binding))
                }
            }
        }
        let stock = reference("stock", product)
            .draft_legacy_pro_mouse_profile(0)
            .unwrap()
            .bundle;
        let (&stock_device, _) = stock.profile.imported_mice.first_key_value().unwrap();
        let buttons = stock
            .profile
            .mouse_buttons
            .get(&stock_device)
            .map_or(0, Vec::len);
        let keys = stock
            .profile
            .mouse_keys
            .get(&stock_device)
            .map_or(0, Vec::len);
        assert_eq!(buttons + keys, inputs * 2);
    }
}
