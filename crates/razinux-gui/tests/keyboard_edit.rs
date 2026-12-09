use razinux_core::{
    backend::DeviceBackend,
    device::*,
    mock::{KEYBOARD_ID, MockBackend},
    settings::*,
};
use razinux_gui::ui::screens::keyboard_edit::*;
fn sample() -> (Device, DeviceSettings) {
    let b = MockBackend::new();
    (
        b.devices()
            .into_iter()
            .find(|d| d.id == KEYBOARD_ID)
            .unwrap(),
        b.read(KEYBOARD_ID).unwrap(),
    )
}
fn keyboard(s: &DeviceSettings) -> &KeyboardSettings {
    let DeviceSettings::Keyboard(s) = s else {
        panic!()
    };
    s
}
#[test]
fn remapping_and_reset_affect_only_the_requested_layer_and_reset_is_pass_through() {
    let (d, mut s) = sample();
    let original = s.clone();
    edit_keyboard(
        &d,
        &mut s,
        KeyboardEdit::Remap {
            layer: 1,
            key: "KeyA".into(),
            tap: Assignment::Key("Escape".into()),
            hold: Some(Assignment::HoldLayer),
        },
    )
    .unwrap();
    assert_eq!(keyboard(&s).keymap[0], keyboard(&original).keymap[0]);
    assert_eq!(keyboard(&s).keymap[1].len(), 1);
    edit_keyboard(
        &d,
        &mut s,
        KeyboardEdit::Reset {
            layer: 1,
            key: "KeyA".into(),
        },
    )
    .unwrap();
    assert_eq!(s, original);
    edit_keyboard(
        &d,
        &mut s,
        KeyboardEdit::Remap {
            layer: 0,
            key: "CapsLock".into(),
            tap: Assignment::Key("CapsLock".into()),
            hold: None,
        },
    )
    .unwrap();
    assert!(!keyboard(&s).keymap[0].iter().any(|r| r.key == "CapsLock"));
}
#[test]
fn invalid_keys_assignments_and_unmapped_fn_cannot_change_existing_drafts() {
    let (mut d, mut s) = sample();
    for edit in [
        KeyboardEdit::Remap {
            layer: 0,
            key: "unknown".into(),
            tap: Assignment::Disabled,
            hold: None,
        },
        KeyboardEdit::Remap {
            layer: 0,
            key: "KeyA".into(),
            tap: Assignment::Key("\n".into()),
            hold: None,
        },
        KeyboardEdit::Reset {
            layer: 9,
            key: "KeyA".into(),
        },
        KeyboardEdit::Polling(333),
        KeyboardEdit::Layout("Unknown".into()),
    ] {
        let before = s.clone();
        assert!(edit_keyboard(&d, &mut s, edit).is_err());
        assert_eq!(s, before);
    }
    d.capabilities.insert(Capability::FnLayer, CapLevel::NotYet);
    let before = s.clone();
    assert!(
        edit_keyboard(
            &d,
            &mut s,
            KeyboardEdit::Remap {
                layer: 1,
                key: "KeyA".into(),
                tap: Assignment::Disabled,
                hold: None
            }
        )
        .is_err()
    );
    assert_eq!(s, before);
    edit_keyboard(&d, &mut s, KeyboardEdit::GameMode(true)).unwrap();
    assert!(keyboard(&s).game_mode);
    edit_keyboard(&d, &mut s, KeyboardEdit::Polling(500)).unwrap();
    assert_eq!(keyboard(&s).polling_hz, 500);
}
#[test]
fn layers_add_duplicate_move_and_remove_without_changing_nonlighting_settings() {
    let (d, mut s) = sample();
    let original = s.clone();
    let first = s.lighting().layers[0].id;
    edit_layer(&d, &mut s, LayerEdit::Duplicate(first)).unwrap();
    assert_eq!(s.lighting().layers.len(), 4);
    let copy = s.lighting().layers.last().unwrap().id;
    assert_ne!(copy, first);
    assert_eq!(s.lighting().layers[0].keys, s.lighting().layers[3].keys);
    edit_layer(&d, &mut s, LayerEdit::Move { id: copy, to: 0 }).unwrap();
    assert_eq!(s.lighting().layers[0].id, copy);
    edit_layer(&d, &mut s, LayerEdit::Remove(copy)).unwrap();
    assert_eq!(s, original);
    edit_layer(&d, &mut s, LayerEdit::Add).unwrap();
    let new = s.lighting().layers.last().unwrap();
    assert_eq!(new.keys.len(), d.limits.keys.len());
    assert!(new.enabled);
    assert_eq!(keyboard(&s).keymap, keyboard(&original).keymap);
    assert_eq!(keyboard(&s).polling_hz, keyboard(&original).polling_hz);
}
#[test]
fn layer_values_and_selection_are_atomic_and_obey_advertised_limits() {
    let (mut d, mut s) = sample();
    let id = s.lighting().layers[0].id;
    edit_layer(
        &d,
        &mut s,
        LayerEdit::Name {
            id,
            value: "Desk lighting".into(),
        },
    )
    .unwrap();
    assert_eq!(s.lighting().layers[0].name, "Desk lighting");
    for edit in [
        LayerEdit::Name {
            id,
            value: "".into(),
        },
        LayerEdit::Name {
            id,
            value: "bad\nname".into(),
        },
        LayerEdit::Speed { id, value: 101 },
        LayerEdit::Brightness { id, value: 255 },
        LayerEdit::Keys {
            id,
            value: ["not a key".into()].into(),
        },
        LayerEdit::Move { id, to: 99 },
    ] {
        let before = s.clone();
        assert!(edit_layer(&d, &mut s, edit).is_err());
        assert_eq!(s, before);
    }
    d.limits.max_light_layers = 3;
    let before = s.clone();
    assert!(edit_layer(&d, &mut s, LayerEdit::Add).is_err());
    assert_eq!(s, before);
    d.limits.per_key_effects = vec![Effect::Static];
    let mut only_static = s.clone();
    for layer in &mut only_static.lighting_mut().layers {
        layer.effect = Effect::Static;
    }
    assert!(
        edit_layer(
            &d,
            &mut only_static,
            LayerEdit::Effect {
                id,
                value: Effect::Wave
            }
        )
        .is_err()
    );
}
#[test]
fn configured_colours_use_last_enabled_covering_layer_and_opaque_off() {
    let (d, s) = sample();
    let mut layers = s.lighting().layers.clone();
    let keys = &d.limits.keys;
    for layer in &mut layers {
        layer.enabled = false;
    }
    layers[0].enabled = true;
    layers[0].effect = Effect::Static;
    layers[0].keys = [keys[0].code.clone(), keys[1].code.clone()].into();
    layers[0].color = [200, 100, 50];
    layers[0].brightness_pct = 50;
    layers[1].enabled = true;
    layers[1].keys = [keys[0].code.clone()].into();
    layers[1].color = [20, 40, 60];
    layers[1].brightness_pct = 100;
    let colours = configured_colours(&d, &layers);
    assert_eq!(colours[&keys[0].code], [20, 40, 60]);
    assert_eq!(colours[&keys[1].code], [100, 50, 25]);
    assert_eq!(colours[&keys[2].code], [0, 0, 0]);
    layers[1].effect = Effect::Off;
    assert_eq!(configured_colours(&d, &layers)[&keys[0].code], [0, 0, 0]);
}

#[test]
fn shared_art_colour_follows_enabled_layers_and_turns_dark_for_off() {
    let (_, mut s) = sample();
    let top = s.lighting_mut().layers.last_mut().unwrap();
    top.color = [10, 20, 30];
    assert_eq!(
        razinux_gui::ui::screens::common::colour(&s),
        eframe::egui::Color32::from_rgb(10, 20, 30)
    );
    s.lighting_mut().layers.last_mut().unwrap().effect = Effect::Off;
    assert_eq!(
        razinux_gui::ui::screens::common::colour(&s),
        eframe::egui::Color32::BLACK
    );
    s.lighting_mut().layers.last_mut().unwrap().enabled = false;
    let expected = s.lighting().layers[1].color;
    assert_eq!(
        razinux_gui::ui::screens::common::colour(&s),
        eframe::egui::Color32::from_rgb(expected[0], expected[1], expected[2])
    );
}

#[test]
fn off_zone_art_is_dark_instead_of_showing_its_stored_colour() {
    let b = MockBackend::new();
    let mut s = b.read(razinux_core::mock::MOUSE_ID).unwrap();
    s.lighting_mut().zones[0].effect = Effect::Off;
    assert_eq!(
        razinux_gui::ui::screens::common::colour(&s),
        eframe::egui::Color32::BLACK
    );
}

#[test]
fn changing_to_wave_chooses_a_direction_the_device_advertises() {
    let (mut d, mut s) = sample();
    d.limits.layer_directions = vec![Direction::Right];
    let id = s.lighting().layers[0].id;
    edit_layer(
        &d,
        &mut s,
        LayerEdit::Effect {
            id,
            value: Effect::Wave,
        },
    )
    .unwrap();
    assert_eq!(s.lighting().layers[0].direction, Direction::Right);
}
