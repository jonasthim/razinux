use razinux_core::{
    mock::{MOUSE_ID, MockBackend},
    settings::*,
    workspace::*,
};
use std::collections::BTreeMap;
use uuid::Uuid;
fn sample() -> Workspace {
    let b = MockBackend::new();
    Workspace {
        profiles: b.profiles().to_vec(),
        macros: b.macros().to_vec(),
        rules: b.app_rules().to_vec(),
        active_profile: Some(b.active_profile),
        fallback_profile: Some(b.active_profile),
        app_switching: true,
        mouse_device_defaults: Default::default(),
    }
}
fn quick_buy() -> Uuid {
    sample().macros[0].id
}
#[test]
fn empty_and_sample_workspaces_validate_without_connected_device_metadata() {
    Workspace::default().validate().unwrap();
    let mut w = sample();
    w.validate().unwrap();
    let settings = w.profiles[0].devices[&MOUSE_ID].clone();
    w.profiles[0].devices.insert(Uuid::new_v4(), settings);
    w.validate().unwrap();
}
#[test]
fn profile_creation_duplication_and_invalid_edits_are_atomic() {
    let mut w = Workspace::default();
    let id = w
        .edit(WorkspaceEdit::CreateProfile {
            name: " Work ".into(),
            description: String::new(),
            devices: BTreeMap::new(),
            device_names: BTreeMap::new(),
            imported_mice: BTreeMap::new(),
            imported_keyboards: BTreeMap::new(),
            imported_headsets: BTreeMap::new(),
            imported_mats: BTreeMap::new(),
            mouse_macros: BTreeMap::new(),
            mouse_keys: BTreeMap::new(),
            mouse_buttons: BTreeMap::new(),
            mouse_layer_triggers: BTreeMap::new(),
        })
        .unwrap()
        .profile
        .unwrap();
    assert_eq!(w.active_profile, Some(id));
    assert_eq!(w.fallback_profile, Some(id));
    assert_eq!(w.profiles[0].name, "Work");
    let copy = w
        .edit(WorkspaceEdit::DuplicateProfile {
            id,
            name: "Other".into(),
        })
        .unwrap()
        .profile
        .unwrap();
    assert_ne!(copy, id);
    let before = w.clone();
    assert!(
        w.edit(WorkspaceEdit::RenameProfile {
            id: copy,
            name: "work".into(),
            description: "rejected".into()
        })
        .is_err()
    );
    assert_eq!(w, before);
    assert!(
        w.edit(WorkspaceEdit::SaveDevice {
            profile: id,
            device: Uuid::nil(),
            settings: DeviceSettings::Lighting(Default::default()),
            model: None,
        })
        .is_err()
    );
    assert_eq!(w, before);
}
#[test]
fn profile_delete_redirects_rules_and_empty_state_is_consistent() {
    let mut w = sample();
    let fallback = w.fallback_profile.unwrap();
    let shooter = w.profiles[1].id;
    w.edit(WorkspaceEdit::ActivateProfile(shooter)).unwrap();
    w.edit(WorkspaceEdit::DeleteProfile(shooter)).unwrap();
    assert_eq!(w.active_profile, Some(fallback));
    assert_eq!(w.rules[0].profile, fallback);
    w.edit(WorkspaceEdit::DeleteProfile(fallback)).unwrap();
    assert_eq!(w.fallback_profile, Some(w.profiles[0].id));
    assert!(
        w.rules
            .iter()
            .all(|r| Some(r.profile) == w.fallback_profile)
    );
    let last = w.profiles[0].id;
    w.edit(WorkspaceEdit::DeleteProfile(last)).unwrap();
    assert!(w.profiles.is_empty());
    assert!(w.rules.is_empty());
    assert_eq!(w.active_profile, None);
    assert_eq!(w.fallback_profile, None);
    w.validate().unwrap();
}
#[test]
fn window_rules_use_first_enabled_match_including_wildcards_and_fixed_fallback() {
    let mut w = sample();
    let desktop = w.profiles[0].id;
    let shooter = w.profiles[1].id;
    assert_eq!(
        w.profile_for_window("steam_app_123").unwrap(),
        Some(shooter)
    );
    assert_eq!(w.profile_for_window("anything").unwrap(), Some(desktop));
    let first = AppRule {
        id: Uuid::new_v4(),
        label: "Override".into(),
        window_class: "steam_?pp_*".into(),
        profile: desktop,
        enabled: true,
    };
    let id = first.id;
    w.edit(WorkspaceEdit::PutRule(first)).unwrap();
    w.edit(WorkspaceEdit::MoveRule { id, index: 0 }).unwrap();
    assert_eq!(
        w.profile_for_window("steam_app_123").unwrap(),
        Some(desktop)
    );
    w.edit(WorkspaceEdit::SetAppSwitching(false)).unwrap();
    assert_eq!(w.profile_for_window("steam_app_123").unwrap(), None);
}

#[test]
fn temporary_foreground_selection_preserves_the_saved_profile_and_uses_the_configured_fallback() {
    let mut workspace = sample();
    let base = workspace.active_profile;
    let fallback = Some(workspace.profiles[2].id);
    workspace.fallback_profile = fallback;
    let mut blanket = workspace.rules[0].clone();
    blanket.window_class = "*".into();
    let rule_profile = Some(blanket.profile);
    workspace.rules = vec![blanket];
    let saved = workspace.clone();
    assert_eq!(
        workspace.profile_for_foreground(Some("AnyApp")),
        Ok(rule_profile)
    );
    assert_eq!(workspace.profile_for_foreground(None), Ok(fallback));
    assert_eq!(workspace, saved);

    workspace.app_switching = false;
    assert_eq!(workspace.profile_for_foreground(Some("AnyApp")), Ok(base));
    assert_eq!(workspace.profile_for_foreground(None), Ok(base));
}
#[test]
fn duplicate_ids_dangling_macro_references_and_invalid_stored_shapes_are_rejected() {
    let good = sample();
    let mut w = good.clone();
    w.profiles.push(w.profiles[0].clone());
    assert!(w.validate().is_err());
    let mut w = good.clone();
    w.macros.retain(|m| m.id != quick_buy());
    assert!(w.validate().is_err());
    let mut w = good.clone();
    let DeviceSettings::Mouse(s) = w.profiles[0].devices.get_mut(&MOUSE_ID).unwrap() else {
        panic!()
    };
    s.sensitivity.active = usize::MAX;
    assert!(w.validate().is_err());
    let mut w = good;
    w.rules[0].profile = Uuid::new_v4();
    assert!(w.validate().is_err());
}
#[test]
fn macro_removal_requires_explicit_unassignment_and_rejects_bad_options() {
    let mut w = sample();
    let before = w.clone();
    assert_eq!(
        w.edit(WorkspaceEdit::DeleteMacro {
            id: quick_buy(),
            unassign: false
        }),
        Err(WorkspaceError::InUse)
    );
    assert_eq!(w, before);
    let mut m = w.macros[0].clone();
    m.speed_pct = 0;
    assert!(w.edit(WorkspaceEdit::PutMacro(m)).is_err());
    assert_eq!(w, before);
    w.edit(WorkspaceEdit::DeleteMacro {
        id: quick_buy(),
        unassign: true,
    })
    .unwrap();
    w.validate().unwrap();
    for p in &w.profiles {
        let DeviceSettings::Mouse(s) = &p.devices[&MOUSE_ID] else {
            panic!()
        };
        assert!(
            s.buttons
                .iter()
                .flatten()
                .all(|a| a != &Assignment::Macro(quick_buy()))
        );
    }
}

#[test]
fn profile_import_preserves_unknown_device_intent_and_handles_name_conflicts_atomically() {
    let mut w = sample();
    let profile = w.profiles[1].id;
    let mut bundle = w.export_profile(profile).unwrap();
    let unknown = Uuid::new_v4();
    bundle
        .profile
        .devices
        .insert(unknown, bundle.profile.devices[&MOUSE_ID].clone());
    bundle
        .profile
        .device_names
        .insert(unknown, "Offline mouse".into());
    let before = w.clone();
    assert!(
        w.import_profile(bundle.clone(), ImportConflict::Reject)
            .is_err()
    );
    assert_eq!(w, before);
    let copy = w
        .import_profile(bundle.clone(), ImportConflict::KeepBoth)
        .unwrap();
    assert_ne!(copy, profile);
    let p = w.profiles.iter().find(|p| p.id == copy).unwrap();
    assert_eq!(p.name, "Shooter (2)");
    assert_eq!(p.devices[&unknown], bundle.profile.devices[&unknown]);
    assert_eq!(p.device_names[&unknown], "Offline mouse");
    let replaced = w.import_profile(bundle, ImportConflict::Replace).unwrap();
    assert_eq!(replaced, profile);
    assert_eq!(w.rules[0].profile, profile);
    w.validate().unwrap();
}
#[test]
fn import_remaps_colliding_macro_ids_without_changing_existing_assignments() {
    let mut w = sample();
    let original = w.clone();
    let mut bundle = w.export_profile(w.profiles[0].id).unwrap();
    let old_id = bundle.macros[0].id;
    bundle.macros[0].steps.clear();
    let id = w.import_profile(bundle, ImportConflict::KeepBoth).unwrap();
    let imported = &w.profiles.iter().find(|p| p.id == id).unwrap().devices[&MOUSE_ID];
    let DeviceSettings::Mouse(imported) = imported else {
        panic!()
    };
    let new_id = imported
        .buttons
        .iter()
        .flatten()
        .find_map(|a| {
            if let Assignment::Macro(id) = a {
                Some(*id)
            } else {
                None
            }
        })
        .unwrap();
    assert_ne!(old_id, new_id);
    assert_eq!(w.profiles[0], original.profiles[0]);
    assert_eq!(
        w.macros.iter().find(|m| m.id == old_id),
        original.macros.iter().find(|m| m.id == old_id)
    );
    w.validate().unwrap();
}

#[test]
fn invalid_macro_timing_options_and_delays_never_replace_a_saved_macro() {
    let mut w = sample();
    let before = w.clone();
    let mut bad = w.macros[0].clone();
    bad.steps[3].at_us = 159_000;
    assert!(w.edit(WorkspaceEdit::PutMacro(bad)).is_err());
    assert_eq!(w, before);
    for speed in [MIN_SPEED - 1, MAX_SPEED + 1] {
        let mut bad = w.macros[0].clone();
        bad.speed_pct = speed;
        assert!(w.edit(WorkspaceEdit::PutMacro(bad)).is_err());
        assert_eq!(w, before);
    }
    let mut bad = w.macros[0].clone();
    bad.steps = vec![MacroStep {
        at_us: MAX_DURATION_US,
        action: StepAction::DelayUs(1),
    }];
    assert!(w.edit(WorkspaceEdit::PutMacro(bad)).is_err());
    assert_eq!(w, before);
}
