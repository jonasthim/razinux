//! These exercise the demo backend as a real in-memory state machine, not a test double.
use razinux_core::{backend::*, device::*, mock::MockBackend, settings::*};
fn mouse(backend: &MockBackend) -> Device {
    backend
        .devices()
        .into_iter()
        .find(|d| d.kind == DeviceKind::Mouse)
        .unwrap()
}
#[test]
fn ranges_anchor_steps_at_the_minimum_and_refuse_invalid_descriptors() {
    let r = Range {
        min: 125,
        max: 1125,
        step: 250,
    };
    for n in [125, 375, 1125] {
        assert!(r.contains(n));
    }
    for n in [0, 124, 250, 1126] {
        assert!(!r.contains(n));
    }
    assert!(
        !Range {
            min: 100,
            max: 50,
            step: 1
        }
        .contains(75)
    );
    assert!(
        !Range {
            min: 0,
            max: 100,
            step: 0
        }
        .contains(50)
    );
}
#[test]
fn support_is_derived_instead_of_trusting_a_sample_badge() {
    let backend = MockBackend::new();
    let mut d = mouse(&backend);
    assert_eq!(d.support(), Support::PartlyMapped);
    d.capabilities
        .insert(Capability::OnboardProfiles, CapLevel::Full);
    assert_eq!(d.support(), Support::FullyMapped);
    for level in d.capabilities.values_mut() {
        *level = CapLevel::NotYet;
    }
    assert_eq!(d.support(), Support::RecognisedOnly);
    d.capabilities.clear();
    assert_eq!(d.support(), Support::RecognisedOnly);
}
#[test]
fn apply_rejects_bad_sensitivity_but_commits_a_valid_independent_rate() {
    let mut b = MockBackend::new();
    let d = mouse(&b);
    let mut draft = b.read(d.id).unwrap();
    let DeviceSettings::Mouse(s) = &mut draft else {
        panic!()
    };
    s.sensitivity.stages[0] = [101, 101];
    s.polling_hz = 4000;
    let r = b.apply(d.id, &draft).unwrap();
    assert_eq!(r.capabilities.len(), 2);
    assert!(
        r.capabilities
            .iter()
            .any(|r| r.capability == Capability::Sensitivity
                && matches!(r.outcome, ApplyOutcome::Failed(_)))
    );
    assert!(
        r.capabilities
            .iter()
            .any(|r| r.capability == Capability::PollingRate && r.outcome == ApplyOutcome::Applied)
    );
    let DeviceSettings::Mouse(s) = b.read(d.id).unwrap() else {
        panic!()
    };
    assert_eq!(s.sensitivity.stages[0], [400, 400]);
    assert_eq!(s.polling_hz, 4000);
}
#[test]
fn remapping_cannot_remove_the_last_left_click_or_change_button_count() {
    let mut b = MockBackend::new();
    let d = mouse(&b);
    let original = b.read(d.id).unwrap();
    let mut draft = original.clone();
    let DeviceSettings::Mouse(s) = &mut draft else {
        panic!()
    };
    s.buttons[0][0] = Assignment::Disabled;
    let r = b.apply(d.id, &draft).unwrap();
    assert!(matches!(r.capabilities[0].outcome, ApplyOutcome::Failed(_)));
    assert_eq!(b.read(d.id).unwrap(), original);
    let DeviceSettings::Mouse(s) = &mut draft else {
        panic!()
    };
    s.buttons[0][1] = Assignment::Mouse(MouseAction::LeftClick);
    assert_eq!(
        b.apply(d.id, &draft).unwrap().capabilities[0].outcome,
        ApplyOutcome::Applied
    );
    let DeviceSettings::Mouse(s) = &mut draft else {
        panic!()
    };
    s.buttons[0].pop();
    assert!(matches!(
        b.apply(d.id, &draft).unwrap().capabilities[0].outcome,
        ApplyOutcome::Failed(_)
    ));
}
#[test]
fn previews_are_temporary_and_applying_a_preview_makes_it_the_new_baseline() {
    let mut b = MockBackend::new();
    let d = mouse(&b);
    let original = b.read(d.id).unwrap();
    let mut draft = original.clone();
    draft.lighting_mut().zones[0].color = [255, 0, 0];
    b.preview_lighting(d.id, draft.lighting()).unwrap();
    draft.lighting_mut().zones[0].color = [0, 255, 0];
    b.preview_lighting(d.id, draft.lighting()).unwrap();
    assert_eq!(b.read(d.id).unwrap().lighting().zones[0].color, [0, 255, 0]);
    b.restore_lighting(d.id).unwrap();
    assert_eq!(b.read(d.id).unwrap(), original);
    b.preview_lighting(d.id, draft.lighting()).unwrap();
    let report = b.apply(d.id, &draft).unwrap();
    assert_eq!(report.capabilities[0].outcome, ApplyOutcome::Applied);
    b.restore_lighting(d.id).unwrap();
    assert_eq!(b.read(d.id).unwrap(), draft);
}
#[test]
fn unknown_or_duplicate_zones_do_not_replace_the_current_preview() {
    let mut b = MockBackend::new();
    let d = mouse(&b);
    let original = b.read(d.id).unwrap();
    let mut light = original.lighting().clone();
    light.zones[0].zone = "nonexistent".into();
    assert!(b.preview_lighting(d.id, &light).is_err());
    assert_eq!(b.read(d.id).unwrap(), original);
    light = original.lighting().clone();
    light.zones[1].zone = light.zones[0].zone.clone();
    assert!(b.preview_lighting(d.id, &light).is_err());
}
#[test]
fn unmapped_audio_reports_partial_apply_without_inventing_headset_support() {
    let mut b = MockBackend::new();
    let d = b
        .devices()
        .into_iter()
        .find(|d| d.kind == DeviceKind::Headset)
        .unwrap();
    let mut draft = b.read(d.id).unwrap();
    let DeviceSettings::Headset(s) = &mut draft else {
        panic!()
    };
    s.audio = Some(AudioSettings {
        equalizer: vec![0; 10],
        haptics_pct: 50,
        sidetone_pct: 20,
    });
    s.lighting.zones[0].brightness_pct = 30;
    let r = b.apply(d.id, &draft).unwrap();
    assert_eq!(r.capabilities.len(), 2);
    assert!(
        r.capabilities
            .iter()
            .any(|r| r.capability == Capability::Audio && r.outcome == ApplyOutcome::NotMapped)
    );
    assert!(
        r.capabilities
            .iter()
            .any(|r| r.capability == Capability::Lighting && r.outcome == ApplyOutcome::Applied)
    );
    let DeviceSettings::Headset(s) = b.read(d.id).unwrap() else {
        panic!()
    };
    assert!(s.audio.is_none());
    assert_eq!(s.lighting.zones[0].brightness_pct, 30);
}
#[test]
fn keyboard_remaps_and_lighting_reject_keys_outside_the_advertised_layout() {
    let mut b = MockBackend::new();
    let d = b
        .devices()
        .into_iter()
        .find(|d| d.kind == DeviceKind::Keyboard)
        .unwrap();
    let original = b.read(d.id).unwrap();
    let mut draft = original.clone();
    let DeviceSettings::Keyboard(s) = &mut draft else {
        panic!()
    };
    s.keymap[0].push(KeyRemap {
        key: "MissingKey".into(),
        on_tap: Assignment::Disabled,
        on_hold: None,
    });
    s.lighting.layers[0].keys.insert("MissingKey".into());
    let r = b.apply(d.id, &draft).unwrap();
    assert_eq!(r.capabilities.len(), 2);
    assert!(
        r.capabilities
            .iter()
            .all(|r| matches!(r.outcome, ApplyOutcome::Failed(_)))
    );
    assert_eq!(b.read(d.id).unwrap(), original);
}
#[test]
fn disconnect_cancels_previews_and_refuses_operations_without_touching_other_devices() {
    let mut b = MockBackend::new();
    let d = mouse(&b);
    let original = b.read(d.id).unwrap();
    let mut draft = original.clone();
    draft.lighting_mut().zones[0].color = [9, 8, 7];
    b.preview_lighting(d.id, draft.lighting()).unwrap();
    b.set_connected(d.id, false).unwrap();
    assert_eq!(b.read(d.id), Err(BackendError::Disconnected));
    assert_eq!(b.apply(d.id, &draft), Err(BackendError::Disconnected));
    b.set_connected(d.id, true).unwrap();
    assert_eq!(b.read(d.id).unwrap(), original);
    let other = b
        .devices()
        .into_iter()
        .find(|d| d.kind == DeviceKind::Keyboard)
        .unwrap();
    assert_eq!(
        b.apply(d.id, &b.read(other.id).unwrap()),
        Err(BackendError::WrongKind)
    );
    assert_eq!(b.read(uuid::Uuid::nil()), Err(BackendError::NotFound));
    assert_eq!(MockBackend::new().read(d.id).unwrap(), original);
}

#[test]
fn unadvertised_asymmetric_cutoff_is_rejected_even_when_lift_off_is_mapped() {
    let b = MockBackend::new();
    let mut d = mouse(&b);
    d.limits.asymmetric_cutoff = false;
    let mut s = b.read(d.id).unwrap();
    let DeviceSettings::Mouse(v) = &mut s else {
        panic!()
    };
    v.sensor.asymmetric_cutoff = true;
    assert!(s.validate_capability(&d, Capability::LiftOff).is_err());
}

#[test]
fn keyboard_base_and_fn_layers_are_classified_and_copied_independently() {
    let b = MockBackend::new();
    let d = b
        .devices()
        .into_iter()
        .find(|d| d.kind == DeviceKind::Keyboard)
        .unwrap();
    let original = b.read(d.id).unwrap();
    let mut changed = original.clone();
    let DeviceSettings::Keyboard(s) = &mut changed else {
        panic!()
    };
    s.keymap[0].clear();
    s.keymap[1].push(KeyRemap {
        key: "KeyA".into(),
        on_tap: Assignment::Disabled,
        on_hold: None,
    });
    assert_eq!(
        original.changed_capabilities(&changed).unwrap(),
        vec![Capability::Keys, Capability::FnLayer]
    );
    let mut copied = original.clone();
    copied
        .copy_capability_from(&changed, Capability::Keys)
        .unwrap();
    let DeviceSettings::Keyboard(s) = &copied else {
        panic!()
    };
    assert!(s.keymap[0].is_empty());
    assert!(s.keymap[1].is_empty());
    copied
        .copy_capability_from(&changed, Capability::FnLayer)
        .unwrap();
    let DeviceSettings::Keyboard(s) = &copied else {
        panic!()
    };
    assert_eq!(s.keymap[1].len(), 1);
}
#[test]
fn fn_layer_validation_checks_its_own_keys_and_does_not_validate_the_base_layer() {
    let b = MockBackend::new();
    let d = b
        .devices()
        .into_iter()
        .find(|d| d.kind == DeviceKind::Keyboard)
        .unwrap();
    let mut settings = b.read(d.id).unwrap();
    let DeviceSettings::Keyboard(s) = &mut settings else {
        panic!()
    };
    s.keymap[1].push(KeyRemap {
        key: "No such key".into(),
        on_tap: Assignment::Disabled,
        on_hold: None,
    });
    assert!(
        settings
            .validate_capability(&d, Capability::FnLayer)
            .is_err()
    );
    assert!(settings.validate_capability(&d, Capability::Keys).is_ok());
}

#[test]
fn lighting_layer_count_obeys_the_advertised_limit() {
    let b = MockBackend::new();
    let mut d = b
        .devices()
        .into_iter()
        .find(|d| d.kind == DeviceKind::Keyboard)
        .unwrap();
    let s = b.read(d.id).unwrap();
    d.limits.max_light_layers = 2;
    assert!(s.validate_capability(&d, Capability::Lighting).is_err());
}

#[test]
fn wave_direction_must_be_advertised_by_the_keyboard() {
    let b = MockBackend::new();
    let d = b
        .devices()
        .into_iter()
        .find(|d| d.kind == DeviceKind::Keyboard)
        .unwrap();
    let mut settings = b.read(d.id).unwrap();
    let layer = settings
        .lighting_mut()
        .layers
        .iter_mut()
        .find(|l| l.effect == Effect::Wave)
        .unwrap();
    layer.direction = Direction::Up;
    assert!(
        settings
            .validate_capability(&d, Capability::Lighting)
            .is_err()
    );
}
