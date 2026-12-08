use razinux_core::{
    backend::DeviceBackend,
    device::*,
    mock::{MOUSE_ID, MockBackend},
    settings::*,
};
use razinux_gui::ui::screens::mouse_edit::*;
fn sample() -> (Device, DeviceSettings) {
    let b = MockBackend::new();
    (
        b.devices().into_iter().find(|d| d.id == MOUSE_ID).unwrap(),
        b.read(MOUSE_ID).unwrap(),
    )
}
fn mouse(s: &DeviceSettings) -> &MouseSettings {
    let DeviceSettings::Mouse(s) = s else {
        panic!()
    };
    s
}
#[test]
fn sensitivity_edits_keep_axes_linked_until_separated_and_relink_every_stage() {
    let (d, mut s) = sample();
    assert!(
        edit_mouse(
            &d,
            &mut s,
            MouseEdit::Dpi {
                axis: 0,
                value: 2000
            }
        )
        .unwrap()
    );
    assert_eq!(mouse(&s).sensitivity.stages[2], [2000, 2000]);
    edit_mouse(&d, &mut s, MouseEdit::SeparateXY(true)).unwrap();
    edit_mouse(
        &d,
        &mut s,
        MouseEdit::Dpi {
            axis: 1,
            value: 1500,
        },
    )
    .unwrap();
    edit_mouse(&d, &mut s, MouseEdit::SelectStage(1)).unwrap();
    edit_mouse(
        &d,
        &mut s,
        MouseEdit::Dpi {
            axis: 1,
            value: 900,
        },
    )
    .unwrap();
    edit_mouse(&d, &mut s, MouseEdit::SeparateXY(false)).unwrap();
    assert!(mouse(&s).sensitivity.stages.iter().all(|v| v[0] == v[1]));
    assert_eq!(mouse(&s).sensitivity.stages[2], [2000, 2000]);
}
#[test]
fn stage_add_remove_uses_advertised_limit_and_never_removes_last_stage() {
    let (mut d, mut s) = sample();
    assert!(edit_mouse(&d, &mut s, MouseEdit::AddStage).is_err());
    edit_mouse(&d, &mut s, MouseEdit::RemoveStage(0)).unwrap();
    assert_eq!(mouse(&s).sensitivity.active, 1);
    edit_mouse(&d, &mut s, MouseEdit::AddStage).unwrap();
    assert_eq!(mouse(&s).sensitivity.stages.len(), 5);
    assert_eq!(mouse(&s).sensitivity.active, 4);
    while mouse(&s).sensitivity.stages.len() > 1 {
        edit_mouse(&d, &mut s, MouseEdit::RemoveStage(0)).unwrap();
    }
    let before = s.clone();
    assert!(edit_mouse(&d, &mut s, MouseEdit::RemoveStage(0)).is_err());
    assert_eq!(s, before);
    d.limits.max_stages = 2;
    edit_mouse(&d, &mut s, MouseEdit::AddStage).unwrap();
    assert!(edit_mouse(&d, &mut s, MouseEdit::AddStage).is_err());
}
#[test]
fn invalid_or_unmapped_edits_are_atomic_and_choices_come_from_metadata() {
    let (mut d, mut s) = sample();
    for edit in [
        MouseEdit::Dpi {
            axis: 0,
            value: 1601,
        },
        MouseEdit::Dpi {
            axis: 2,
            value: 1600,
        },
        MouseEdit::SelectStage(99),
        MouseEdit::Polling(333),
        MouseEdit::Sleep(0),
        MouseEdit::LowBattery(99),
    ] {
        let before = s.clone();
        assert!(edit_mouse(&d, &mut s, edit).is_err());
        assert_eq!(s, before);
    }
    d.limits.polling_hz = vec![250, 750];
    edit_mouse(&d, &mut s, MouseEdit::Polling(750)).unwrap();
    assert_eq!(mouse(&s).polling_hz, 750);
    d.capabilities
        .insert(Capability::PollingRate, CapLevel::Partial);
    let before = s.clone();
    assert!(edit_mouse(&d, &mut s, MouseEdit::Polling(250)).is_err());
    assert_eq!(s, before);
}
#[test]
fn both_button_layers_preserve_left_click_and_reject_invalid_keys() {
    let (d, mut s) = sample();
    let before = s.clone();
    assert!(
        edit_mouse(
            &d,
            &mut s,
            MouseEdit::Assign {
                layer: 0,
                button: 0,
                value: Assignment::Disabled
            }
        )
        .is_err()
    );
    assert_eq!(s, before);
    edit_mouse(
        &d,
        &mut s,
        MouseEdit::Assign {
            layer: 1,
            button: 5,
            value: Assignment::Mouse(MouseAction::LeftClick),
        },
    )
    .unwrap();
    edit_mouse(
        &d,
        &mut s,
        MouseEdit::Assign {
            layer: 1,
            button: 0,
            value: Assignment::Key("KEY_A".into()),
        },
    )
    .unwrap();
    assert_eq!(
        mouse(&s).buttons[0][0],
        Assignment::Mouse(MouseAction::LeftClick)
    );
    let before = s.clone();
    for value in [Assignment::Key("".into()), Assignment::Key("A\nB".into())] {
        assert!(
            edit_mouse(
                &d,
                &mut s,
                MouseEdit::Assign {
                    layer: 1,
                    button: 0,
                    value
                }
            )
            .is_err()
        );
        assert_eq!(s, before);
    }
}
#[test]
fn zone_edits_preserve_unselected_zones_and_other_draft_fields() {
    let (mut d, mut s) = sample();
    let before = s.clone();
    edit_lighting(
        &d,
        &mut s,
        &["logo".into()],
        LightingEdit::Colour([12, 34, 56]),
    )
    .unwrap();
    assert_eq!(s.lighting().zones[0].color, [12, 34, 56]);
    assert_eq!(s.lighting().zones[1], before.lighting().zones[1]);
    assert_eq!(mouse(&s).sensitivity, mouse(&before).sensitivity);
    d.limits.zones[1].effects = vec![Effect::Static, Effect::Off];
    let all = vec!["logo".into(), "wheel".into()];
    assert_eq!(zone_effects(&d, &all), vec![Effect::Static, Effect::Off]);
    let before = s.clone();
    assert!(edit_lighting(&d, &mut s, &all, LightingEdit::Effect(Effect::Breathing)).is_err());
    assert_eq!(s, before);
    edit_lighting(&d, &mut s, &all, LightingEdit::Effect(Effect::Off)).unwrap();
    assert!(s.lighting().zones.iter().all(|z| z.effect == Effect::Off));
}
#[test]
fn invalid_lighting_targets_and_values_never_partially_mutate() {
    let (d, mut s) = sample();
    for targets in [
        vec![],
        vec!["logo".into(), "unknown".into()],
        vec!["logo".into(), "logo".into()],
    ] {
        let before = s.clone();
        assert!(edit_lighting(&d, &mut s, &targets, LightingEdit::Brightness(50)).is_err());
        assert_eq!(s, before);
    }
    for edit in [LightingEdit::Brightness(101), LightingEdit::Period(101)] {
        let before = s.clone();
        assert!(edit_lighting(&d, &mut s, &["logo".into()], edit).is_err());
        assert_eq!(s, before);
    }
    assert!(effect_fields(Effect::Static).colour);
    assert!(!effect_fields(Effect::Static).period);
    assert!(!effect_fields(Effect::Off).colour);
    assert!(effect_fields(Effect::Breathing).period);
}
