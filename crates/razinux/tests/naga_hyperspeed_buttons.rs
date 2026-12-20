use razinux_core::{
    synapse4::Synapse4File,
    workspace::{
        ImportConflict, MouseBindingEdit, MouseBindingInput, MouseButtonAction,
        MouseButtonLayer::{Base, Second},
        MouseKeyModifier, MouseMacroPlayback, MouseScrollDirection, MouseSideplate,
        PairedLayerHoldEdit, Workspace, WorkspaceEdit,
    },
};
use razinux_service::workspace_repository::{decode_workspace, encode_workspace};

fn side(position: u8) -> MouseBindingInput {
    MouseBindingInput::Side {
        plate: MouseSideplate::TwelveButtons,
        position,
    }
}

#[test]
fn fixed_twelve_button_profile_reopens_with_both_layers_and_macro_links() {
    let file = Synapse4File::from_bytes(include_bytes!(
        "fixtures/naga-v2-hyperspeed-buttons.synapse4"
    ))
    .unwrap();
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
    assert_eq!(mouse.model, "Razer Naga V2 HyperSpeed");
    assert!(mouse.target.is_none() && bundle.profile.devices.is_empty());
    let layout = bundle.profile.paired_layer_hold_layout(device).unwrap();
    assert!(layout.supports(side(5)));
    assert!(layout.supports(MouseBindingInput::SensitivityUp));
    assert!(layout.supports(MouseBindingInput::WheelLeft));
    assert!(!layout.supports(MouseBindingInput::WheelUp));
    assert!(!layout.supports(MouseBindingInput::Side {
        plate: MouseSideplate::SixButtons,
        position: 1
    }));
    assert_eq!(bundle.profile.mouse_layer_triggers[&device], [side(5)]);
    let keys = &bundle.profile.mouse_keys[&device];
    let chord = keys
        .iter()
        .find(|row| row.input == side(6) && row.layer == Second)
        .unwrap();
    assert_eq!(
        (chord.hid_usage, chord.modifiers.as_slice()),
        (6, [MouseKeyModifier::LeftControl].as_slice())
    );
    assert_eq!(
        keys.iter()
            .find(|row| row.input == side(6) && row.layer == Base)
            .unwrap()
            .hid_usage,
        35
    );
    let buttons = &bundle.profile.mouse_buttons[&device];
    assert!(
        buttons
            .iter()
            .any(|row| row.input == MouseBindingInput::WheelLeft
                && row.action == MouseButtonAction::RepeatScroll(MouseScrollDirection::Left))
    );
    assert!(
        buttons
            .iter()
            .any(|row| row.input == MouseBindingInput::WheelRight
                && row.action == MouseButtonAction::RepeatScroll(MouseScrollDirection::Right))
    );
    let links = &bundle.profile.mouse_macros[&device];
    assert_eq!(links.len(), 2);
    assert!(links.iter().all(|row| row.macro_id == bundle.macros[0].id
        && matches!(row.playback,MouseMacroPlayback::Repeat(count) if count.get()==3)));
    assert!(
        links
            .iter()
            .any(|row| row.input == side(2) && row.layer == Base)
    );
    for layer in [Base, Second] {
        let count = keys.iter().filter(|row| row.layer == layer).count()
            + buttons.iter().filter(|row| row.layer == layer).count()
            + links.iter().filter(|row| row.layer == layer).count()
            + bundle.profile.mouse_layer_triggers[&device].len();
        assert_eq!(count, 21);
    }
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
                    input: side(5),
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
    let restored: Vec<_> = reopened.profile.mouse_keys[&device]
        .iter()
        .filter(|row| row.input == side(5))
        .collect();
    assert_eq!(restored.len(), 2);
    assert!(
        restored
            .iter()
            .all(|row| row.hid_usage == 34 && row.modifiers.is_empty())
    );
    assert!(
        reopened.profile.mouse_macros[&device]
            .iter()
            .any(|row| row.input == side(2))
    );
    let side_key = reopened.profile.mouse_keys[&device]
        .iter()
        .find(|row| row.input == side(5) && row.layer == Base)
        .unwrap()
        .clone();
    let primary = reopened.profile.mouse_buttons[&device]
        .iter()
        .find(|row| row.input == MouseBindingInput::PrimaryClick && row.layer == Base)
        .unwrap()
        .clone();
    workspace
        .edit(WorkspaceEdit::EditMouseBindings {
            profile,
            device,
            changes: vec![
                MouseBindingEdit::KeyToButton {
                    original: side_key,
                    action: MouseButtonAction::LeftClick,
                    turbo: None,
                },
                MouseBindingEdit::Button {
                    original: primary,
                    action: MouseButtonAction::Back,
                    turbo: None,
                },
            ],
        })
        .unwrap();
    let reassigned = workspace.export_profile(profile).unwrap();
    assert!(
        reassigned.profile.mouse_buttons[&device]
            .iter()
            .any(|row| row.input == side(5)
                && row.layer == Base
                && row.action == MouseButtonAction::LeftClick)
    );
}
