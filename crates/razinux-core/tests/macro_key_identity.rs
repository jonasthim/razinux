use razinux_core::{
    macro_runtime::Recorder,
    workspace::{MacroKey, ModifierKey, StepAction},
};

#[test]
fn namespaces_and_distinct_enter_codes_never_alias() {
    let keys = [
        MacroKey::LinuxEvdev(28),
        MacroKey::LinuxEvdev(96),
        MacroKey::DesktopPhysical("Enter".into()),
        MacroKey::DesktopLogical("Enter".into()),
        MacroKey::DesktopModifier(ModifierKey::Control),
    ];
    let unique: std::collections::BTreeSet<_> = keys.iter().cloned().collect();
    assert_eq!(unique.len(), 5);
    for key in keys {
        key.validate().unwrap();
        let value = serde_json::to_value(&key).unwrap();
        assert!(value.get("namespace").is_some());
        assert_eq!(serde_json::from_value::<MacroKey>(value).unwrap(), key);
    }
}
#[test]
fn invalid_linux_codes_labels_and_ambiguous_documents_are_rejected() {
    for key in [
        MacroKey::LinuxEvdev(0),
        MacroKey::LinuxEvdev(0x300),
        MacroKey::DesktopPhysical("".into()),
        MacroKey::DesktopLogical("x".repeat(65)),
        MacroKey::DesktopPhysical("\n".into()),
    ] {
        assert!(key.validate().is_err());
    }
    for value in [
        serde_json::json!("KeyA"),
        serde_json::json!({"namespace":"linux_evdev","code":0,"extra":true}),
        serde_json::json!({"namespace":"windows_scan","code":28}),
        serde_json::json!({"namespace":"linux_evdev","code":"28"}),
    ] {
        assert!(serde_json::from_value::<MacroKey>(value).is_err());
    }
}
#[test]
fn stopping_a_recording_releases_each_exact_identity() {
    let keys = [
        MacroKey::LinuxEvdev(28),
        MacroKey::LinuxEvdev(96),
        MacroKey::DesktopPhysical("Enter".into()),
        MacroKey::DesktopLogical("Enter".into()),
    ];
    let mut r = Recorder::new(1);
    for key in &keys {
        assert!(r.push(StepAction::KeyDown(key.clone()), 2).unwrap());
    }
    assert!(!r.push(StepAction::KeyDown(keys[0].clone()), 3).unwrap());
    let rows = r.finish(4).unwrap();
    assert_eq!(rows.len(), 8);
    assert_eq!(
        rows[4..]
            .iter()
            .map(|s| s.action.clone())
            .collect::<Vec<_>>(),
        keys.into_iter().map(StepAction::KeyUp).collect::<Vec<_>>()
    );
}
