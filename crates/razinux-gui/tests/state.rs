use razinux_core::{
    backend::*,
    device::*,
    mock::{HEADSET_ID, MOUSE_ID, MockBackend},
    settings::*,
};
use razinux_gui::ui::state::*;
#[test]
fn dock_distinguishes_draft_applied_saved_and_disconnected_states() {
    let mut b = MockBackend::new();
    let mut d = Draft::new(b.read(MOUSE_ID).unwrap());
    assert_eq!(d.dock(true), DockState::Hidden);
    let DeviceSettings::Mouse(s) = &mut d.edited else {
        panic!()
    };
    s.polling_hz = 4000;
    assert_eq!(
        d.dock(false),
        DockState::Unsaved {
            changes: 1,
            can_apply: false
        }
    );
    d.apply(MOUSE_ID, &mut b).unwrap();
    assert_eq!(d.dock(true), DockState::AppliedNotSaved);
    assert_eq!(
        d.dock(false),
        DockState::Unsaved {
            changes: 1,
            can_apply: false
        }
    );
    let DeviceSettings::Mouse(s) = &mut d.edited else {
        panic!()
    };
    s.polling_hz = 8000;
    assert_eq!(
        d.dock(true),
        DockState::Unsaved {
            changes: 1,
            can_apply: true
        }
    );
    let mut profile = b.profiles()[0].clone();
    d.save(MOUSE_ID, &mut profile, &mut b).unwrap();
    assert_eq!(d.dock(true), DockState::Hidden);
    assert_eq!(profile.devices[&MOUSE_ID], d.edited);
    assert_eq!(b.read(MOUSE_ID).unwrap(), d.edited);
}
#[test]
fn saving_disconnected_intent_preserves_the_profile_without_claiming_application() {
    let mut b = MockBackend::new();
    let mut d = Draft::new(b.read(MOUSE_ID).unwrap());
    let mut profile = b.profiles()[0].clone();
    let DeviceSettings::Mouse(s) = &mut d.edited else {
        panic!()
    };
    s.polling_hz = 4000;
    b.set_connected(MOUSE_ID, false).unwrap();
    assert_eq!(
        d.save(MOUSE_ID, &mut profile, &mut b),
        Err(BackendError::Disconnected)
    );
    assert_eq!(profile.devices[&MOUSE_ID], d.edited);
    assert_eq!(d.dock(false), DockState::Hidden);
    b.set_connected(MOUSE_ID, true).unwrap();
    let DeviceSettings::Mouse(s) = b.read(MOUSE_ID).unwrap() else {
        panic!()
    };
    assert_eq!(s.polling_hz, 1000);
}
#[test]
fn discard_restores_the_original_preview_and_draft() {
    let mut b = MockBackend::new();
    let saved = b.read(MOUSE_ID).unwrap();
    let mut d = Draft::new(saved.clone());
    d.edited.lighting_mut().zones[0].color = [1, 2, 3];
    b.preview_lighting(MOUSE_ID, d.edited.lighting()).unwrap();
    d.discard(MOUSE_ID, &mut b).unwrap();
    assert_eq!(d.edited, saved);
    assert_eq!(b.read(MOUSE_ID).unwrap(), saved);
    assert_eq!(d.dock(true), DockState::Hidden);
}
#[test]
fn partial_apply_does_not_promote_the_entire_draft_to_applied() {
    let mut b = MockBackend::new();
    let mut d = Draft::new(b.read(HEADSET_ID).unwrap());
    let DeviceSettings::Headset(s) = &mut d.edited else {
        panic!()
    };
    s.audio = Some(AudioSettings {
        equalizer: vec![0; 10],
        haptics_pct: 5,
        sidetone_pct: 0,
    });
    s.lighting.zones[0].brightness_pct = 30;
    d.apply(HEADSET_ID, &mut b).unwrap();
    assert_eq!(
        d.dock(true),
        DockState::Unsaved {
            changes: 2,
            can_apply: true
        }
    );
}
#[test]
fn device_sections_follow_kind_and_reported_capabilities_including_unmapped_audio() {
    let b = MockBackend::new();
    let headset = b
        .devices()
        .into_iter()
        .find(|d| d.id == HEADSET_ID)
        .unwrap();
    assert_eq!(
        sections(&headset),
        vec![
            DeviceSection::Overview,
            DeviceSection::Lighting,
            DeviceSection::Audio,
            DeviceSection::Device
        ]
    );
    let mut mouse = b.devices().into_iter().find(|d| d.id == MOUSE_ID).unwrap();
    mouse
        .capabilities
        .insert(Capability::Lighting, CapLevel::Absent);
    assert!(!sections(&mouse).contains(&DeviceSection::Lighting));
    assert!(sections(&mouse).contains(&DeviceSection::Performance));
    mouse.kind = DeviceKind::Other;
    assert_eq!(
        sections(&mouse),
        vec![DeviceSection::Overview, DeviceSection::Device]
    );
}
#[test]
fn failure_notices_survive_timeout_until_dismissed() {
    let mut notices = Notices::default();
    notices.push(NoticeKind::Success, "Applied".into(), "".into(), 100);
    let failure = notices.push(NoticeKind::Failure, "Failed".into(), "".into(), 100);
    notices.expire(10000);
    assert_eq!(notices.items.len(), 1);
    assert_eq!(notices.items[0].id, failure);
    notices.dismiss(failure);
    assert!(notices.items.is_empty());
}

#[test]
fn invalid_drafts_are_visible_and_cannot_replace_saved_intent() {
    let mut b = MockBackend::new();
    let mut profile = b.profiles()[0].clone();
    let original = profile.clone();
    let mut draft = Draft::new(b.read(MOUSE_ID).unwrap());
    let DeviceSettings::Mouse(s) = &mut draft.edited else {
        panic!()
    };
    s.sensitivity.stages.clear();
    assert!(draft.save(MOUSE_ID, &mut profile, &mut b).is_err());
    assert_eq!(profile, original);
}
#[test]
fn a_wrong_kind_draft_remains_visible_instead_of_looking_saved() {
    let b = MockBackend::new();
    let mut draft = Draft::new(b.read(MOUSE_ID).unwrap());
    draft.edited = b.read(HEADSET_ID).unwrap();
    assert_eq!(
        draft.dock(true),
        DockState::Unsaved {
            changes: 1,
            can_apply: true
        }
    );
}
#[test]
fn profile_switch_applies_the_selected_intent_and_refuses_unknown_or_unsaved_switches() {
    use razinux_gui::app::{CommitStatus, DesktopApp, WorkspaceActionError};
    let mut app = DesktopApp::demo();
    let desktop = app.workspace.active_profile.unwrap();
    let shooter = app.workspace.profiles[1].id;
    assert_eq!(
        app.activate_profile(Default::default()),
        Err(WorkspaceActionError::Invalid(
            razinux_core::workspace::WorkspaceError::Missing
        ))
    );
    assert_eq!(app.workspace.active_profile, Some(desktop));
    let result = app.activate_profile(shooter).unwrap();
    assert_eq!(result, CommitStatus::Complete);
    assert_eq!(app.workspace.active_profile, Some(shooter));
    let DeviceSettings::Mouse(s) = app.backend.read(MOUSE_ID).unwrap() else {
        panic!()
    };
    assert_eq!(s.polling_hz, 4000);
    assert_eq!(s.sensitivity.stages[s.sensitivity.active], [800, 800]);
    let mut draft = Draft::new(app.backend.read(MOUSE_ID).unwrap());
    let DeviceSettings::Mouse(s) = &mut draft.edited else {
        panic!()
    };
    s.polling_hz = 8000;
    app.drafts.insert(MOUSE_ID, draft);
    assert_eq!(
        app.activate_profile(desktop),
        Err(WorkspaceActionError::UnsavedChanges)
    );
    assert_eq!(app.workspace.active_profile, Some(shooter));
}
#[test]
fn discard_undoes_all_temporary_applies_including_partial_applies() {
    let mut b = MockBackend::new();
    let original = b.read(MOUSE_ID).unwrap();
    let mut draft = Draft::new(original.clone());
    let DeviceSettings::Mouse(s) = &mut draft.edited else {
        panic!()
    };
    s.polling_hz = 4000;
    draft.apply(MOUSE_ID, &mut b).unwrap();
    let DeviceSettings::Mouse(s) = &mut draft.edited else {
        panic!()
    };
    s.polling_hz = 8000;
    draft.apply(MOUSE_ID, &mut b).unwrap();
    draft.discard(MOUSE_ID, &mut b).unwrap();
    assert_eq!(b.read(MOUSE_ID).unwrap(), original);
    let DeviceSettings::Mouse(s) = &mut draft.edited else {
        panic!()
    };
    s.polling_hz = 4000;
    s.sensitivity.stages.clear();
    draft.apply(MOUSE_ID, &mut b).unwrap();
    draft.discard(MOUSE_ID, &mut b).unwrap();
    assert_eq!(b.read(MOUSE_ID).unwrap(), original);
}
#[test]
fn a_failed_capability_is_a_persistent_failure_even_if_another_setting_applied() {
    let mut b = MockBackend::new();
    let mut draft = b.read(MOUSE_ID).unwrap();
    let DeviceSettings::Mouse(s) = &mut draft else {
        panic!()
    };
    s.sensitivity.stages.clear();
    s.polling_hz = 4000;
    let result = b.apply(MOUSE_ID, &draft);
    assert_eq!(report_kind(&result), NoticeKind::Failure);
    let result = b.apply(HEADSET_ID, &b.read(HEADSET_ID).unwrap());
    assert_eq!(report_kind(&result), NoticeKind::Success);
    assert_eq!(
        report_kind(&Err(BackendError::Disconnected)),
        NoticeKind::Failure
    );
}
#[test]
fn returning_edits_to_saved_values_keeps_the_dock_until_the_temporary_apply_is_reverted() {
    let mut b = MockBackend::new();
    let saved = b.read(MOUSE_ID).unwrap();
    let mut draft = Draft::new(saved.clone());
    let DeviceSettings::Mouse(s) = &mut draft.edited else {
        panic!()
    };
    s.polling_hz = 4000;
    draft.apply(MOUSE_ID, &mut b).unwrap();
    draft.edited = saved;
    assert_eq!(
        draft.dock(true),
        DockState::Unsaved {
            changes: 1,
            can_apply: true
        }
    );
    draft.discard(MOUSE_ID, &mut b).unwrap();
    let DeviceSettings::Mouse(s) = b.read(MOUSE_ID).unwrap() else {
        panic!()
    };
    assert_eq!(s.polling_hz, 1000);
    assert_eq!(draft.dock(true), DockState::Hidden);
}
#[test]
fn a_never_applied_offline_draft_can_be_discarded_locally() {
    let mut b = MockBackend::new();
    let saved = b.read(MOUSE_ID).unwrap();
    let mut draft = Draft::new(saved.clone());
    let DeviceSettings::Mouse(s) = &mut draft.edited else {
        panic!()
    };
    s.polling_hz = 4000;
    b.set_connected(MOUSE_ID, false).unwrap();
    draft.discard(MOUSE_ID, &mut b).unwrap();
    assert_eq!(draft.edited, saved);
    assert_eq!(draft.dock(false), DockState::Hidden);
}
