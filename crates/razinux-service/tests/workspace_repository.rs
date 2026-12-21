use razinux_core::{mock::MockBackend, workspace::*};
use razinux_service::workspace_repository::{
    Error, MAX_DOCUMENT, Repository, decode_profile, encode_profile,
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "razinux-workspace-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn path(&self) -> PathBuf {
        self.0.join("workspace.sqlite3")
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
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
#[test]
fn full_workspace_commit_survives_reopen_and_stale_writers_cannot_clobber_it() {
    let t = Temp::new();
    let mut a = Repository::open(&t.path()).unwrap();
    assert_eq!(a.load().unwrap(), None);
    let mut b = Repository::open(&t.path()).unwrap();
    let w = sample();
    let saved = a.save(None, &w).unwrap();
    assert_eq!(saved.generation, 1);
    assert!(matches!(b.save(None, &w), Err(Error::Conflict)));
    let mut edit = w.clone();
    edit.edit(WorkspaceEdit::RenameProfile {
        id: w.profiles[0].id,
        name: "Work".into(),
        description: String::new(),
    })
    .unwrap();
    let updated = a.save(Some(saved.generation), &edit).unwrap();
    assert_eq!(updated.generation, 2);
    assert!(matches!(
        b.save(Some(saved.generation), &w),
        Err(Error::Conflict)
    ));
    drop(a);
    drop(b);
    assert_eq!(
        Repository::open(&t.path())
            .unwrap()
            .load()
            .unwrap()
            .unwrap()
            .workspace,
        edit
    );
}
#[test]
fn invalid_edits_and_corrupt_documents_leave_previous_files_unchanged() {
    let t = Temp::new();
    let mut repo = Repository::open(&t.path()).unwrap();
    let w = sample();
    repo.save(None, &w).unwrap();
    let original = fs::read(t.path()).unwrap();
    let mut bad = w.clone();
    bad.active_profile = None;
    assert!(repo.save(Some(1), &bad).is_err());
    assert_eq!(fs::read(t.path()).unwrap(), original);
    drop(repo);
    let db = rusqlite::Connection::open(t.path()).unwrap();
    db.execute("UPDATE workspace_snapshot SET document='not json'", [])
        .unwrap();
    drop(db);
    let corrupted = fs::read(t.path()).unwrap();
    let mut repo = Repository::open(&t.path()).unwrap();
    assert!(repo.load().is_err());
    assert!(repo.save(Some(1), &w).is_err());
    drop(repo);
    assert_eq!(fs::read(t.path()).unwrap(), corrupted);
}
#[test]
fn legacy_and_unrelated_databases_are_refused_without_adoption_or_migration() {
    for version in [0, 1, 2, 3, 4, 7] {
        let t = Temp::new();
        let db = rusqlite::Connection::open(t.path()).unwrap();
        db.execute_batch(&format!("CREATE TABLE user_data(secret TEXT);INSERT INTO user_data VALUES('preserve');PRAGMA user_version={version};")).unwrap();
        drop(db);
        let before = fs::read(t.path()).unwrap();
        assert!(Repository::open(&t.path()).is_err());
        assert_eq!(fs::read(t.path()).unwrap(), before);
    }
}
#[test]
fn prior_private_schema_is_preserved_and_tagged_key_documents_roundtrip() {
    let t = Temp::new();
    let mut workspace = sample();
    workspace.macros[0].steps = vec![
        MacroStep {
            at_us: 0,
            action: StepAction::KeyDown(MacroKey::LinuxEvdev(28)),
        },
        MacroStep {
            at_us: 10_166,
            action: StepAction::KeyUp(MacroKey::LinuxEvdev(28)),
        },
    ];
    let mut repo = Repository::open(&t.path()).unwrap();
    repo.save(None, &workspace).unwrap();
    drop(repo);
    let raw = rusqlite::Connection::open(t.path()).unwrap();
    assert_eq!(
        raw.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
            .unwrap(),
        5
    );
    drop(raw);
    let repo = Repository::open(&t.path()).unwrap();
    assert_eq!(repo.load().unwrap().unwrap().workspace, workspace);
    drop(repo);
    for previous in [2, 3, 4] {
        let raw = rusqlite::Connection::open(t.path()).unwrap();
        raw.execute_batch(&format!("PRAGMA user_version={previous}"))
            .unwrap();
        drop(raw);
        let before = fs::read(t.path()).unwrap();
        assert!(
            matches!(Repository::open(&t.path()), Err(Error::UnsupportedSchema(v)) if v == previous)
        );
        assert_eq!(fs::read(t.path()).unwrap(), before);
    }
    let encoded = razinux_service::workspace_repository::encode_workspace(&workspace).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(value["version"], 5);
    assert_eq!(
        razinux_service::workspace_repository::decode_workspace(&encoded).unwrap(),
        workspace
    );
}
#[test]
fn native_frames_survive_durable_reopen_and_profile_export_without_losing_samples() {
    let t = Temp::new();
    let mut workspace = sample();
    let mut samples = vec![
        LinuxInputSample {
            at_us: 0,
            event: LinuxInputEvent::Key {
                code: 28,
                down: true,
            },
        },
        LinuxInputSample {
            at_us: 3,
            event: LinuxInputEvent::Key {
                code: 272,
                down: true,
            },
        },
    ];
    let raw_axes = [
        (LinuxRelativeAxis::X, i32::MIN),
        (LinuxRelativeAxis::Y, i32::MAX),
        (LinuxRelativeAxis::Wheel, -1),
        (LinuxRelativeAxis::HWheel, 2),
        (LinuxRelativeAxis::WheelHighResolution, -17),
        (LinuxRelativeAxis::HWheelHighResolution, 29),
    ];
    // Wide synthetic storage-policy input, after reading the measured Linux
    // transport evidence. Repeated raw deltas must survive without combining.
    for index in 0..4094 {
        let (axis, value) = raw_axes[index % raw_axes.len()];
        samples.push(LinuxInputSample {
            at_us: 7 + index as u64 * 11,
            event: LinuxInputEvent::Relative { axis, value },
        });
    }
    workspace.macros[0].steps = vec![
        MacroStep {
            at_us: 50_000,
            action: StepAction::LinuxInputFrame(LinuxInputFrame { samples }),
        },
        MacroStep {
            at_us: 50_007,
            action: StepAction::LinuxInputFrame(LinuxInputFrame {
                samples: vec![
                    LinuxInputSample {
                        at_us: 50_001,
                        event: LinuxInputEvent::Key {
                            code: 28,
                            down: false,
                        },
                    },
                    LinuxInputSample {
                        at_us: 50_003,
                        event: LinuxInputEvent::Key {
                            code: 272,
                            down: false,
                        },
                    },
                ],
            }),
        },
    ];
    let mut repo = Repository::open(&t.path()).unwrap();
    repo.save(None, &workspace).unwrap();
    drop(repo);
    let raw = rusqlite::Connection::open(t.path()).unwrap();
    assert_eq!(
        raw.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
            .unwrap(),
        5
    );
    let document: String = raw
        .query_row("SELECT document FROM workspace_snapshot", [], |r| r.get(0))
        .unwrap();
    assert!(document.len() > 65_536);
    let stored: serde_json::Value = serde_json::from_str(&document).unwrap();
    assert_eq!(stored["version"], 5);
    drop(raw);
    let reopened = Repository::open(&t.path())
        .unwrap()
        .load()
        .unwrap()
        .unwrap();
    assert_eq!(reopened.generation, 1);
    assert_eq!(reopened.workspace, workspace);
    let bundle = reopened
        .workspace
        .export_profile(workspace.profiles[0].id)
        .unwrap();
    assert!(
        bundle
            .macros
            .iter()
            .any(|m| m.steps == workspace.macros[0].steps)
    );
    assert_eq!(
        decode_profile(&encode_profile(&bundle).unwrap()).unwrap(),
        bundle
    );
}
#[test]
fn prior_workspace_and_profile_documents_are_refused_without_adapters() {
    let workspace = sample();
    let bundle = workspace.export_profile(workspace.profiles[0].id).unwrap();
    let workspace_bytes =
        razinux_service::workspace_repository::encode_workspace(&workspace).unwrap();
    let profile_bytes = encode_profile(&bundle).unwrap();
    for previous in [2, 3, 4] {
        for (original, profile) in [(&workspace_bytes, false), (&profile_bytes, true)] {
            let mut document: serde_json::Value = serde_json::from_slice(original).unwrap();
            document["version"] = previous.into();
            let bytes = serde_json::to_vec(&document).unwrap();
            let result = if profile {
                decode_profile(&bytes).map(|_| ())
            } else {
                razinux_service::workspace_repository::decode_workspace(&bytes).map(|_| ())
            };
            assert!(
                matches!(result, Err(Error::Format)),
                "schema {previous}, profile {profile}"
            );
        }
    }
}
#[test]
fn saved_key_decoding_requires_tagged_objects_and_scalar_modifier_codes() {
    let mut workspace = sample();
    workspace.macros[0].steps = vec![MacroStep {
        at_us: 0,
        action: StepAction::KeyDown(MacroKey::DesktopModifier(ModifierKey::Control)),
    }];
    let bytes = razinux_service::workspace_repository::encode_workspace(&workspace).unwrap();
    assert_eq!(
        razinux_service::workspace_repository::decode_workspace(&bytes).unwrap(),
        workspace
    );
    let original: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let accepted: Vec<_> = [
        serde_json::json!(["linux_evdev", 28]),
        serde_json::json!({"namespace":"desktop_modifier","code":{"Control":null}}),
    ]
    .into_iter()
    .map(|key| {
        let mut document = original.clone();
        document["data"]["macros"][0]["steps"][0]["action"]["KeyDown"] = key;
        razinux_service::workspace_repository::decode_workspace(
            &serde_json::to_vec(&document).unwrap(),
        )
        .is_ok()
    })
    .collect();
    assert_eq!(accepted, vec![false, false]);
}
#[test]
fn an_existing_empty_or_truncated_database_is_not_initialised_or_seeded() {
    for contents in [b"".as_slice(), b"SQLite format 3\0".as_slice()] {
        let t = Temp::new();
        fs::write(t.path(), contents).unwrap();
        assert!(Repository::open(&t.path()).is_err());
        assert_eq!(fs::read(t.path()).unwrap(), contents);
    }
    let t = Temp::new();
    let db = rusqlite::Connection::open(t.path()).unwrap();
    db.execute_batch("PRAGMA user_version=0; VACUUM;").unwrap();
    drop(db);
    let before = fs::read(t.path()).unwrap();
    assert!(Repository::open(&t.path()).is_err());
    assert_eq!(fs::read(t.path()).unwrap(), before);
}
#[test]
fn uuid_aliases_cannot_silently_overwrite_imported_device_settings_or_names() {
    let w = sample();
    let bundle = w.export_profile(w.profiles[0].id).unwrap();
    let original = encode_profile(&bundle).unwrap();
    let id = *bundle.profile.devices.keys().next().unwrap();
    for field in ["devices", "device_names"] {
        for alias in [
            id.simple().to_string(),
            id.hyphenated().to_string().to_uppercase(),
            format!("urn:uuid:{id}"),
        ] {
            let mut value: serde_json::Value = serde_json::from_slice(&original).unwrap();
            let map = value["data"]["profile"][field].as_object_mut().unwrap();
            let data = map[&id.to_string()].clone();
            map.insert(alias, data);
            // Some fixture identifiers contain only digits; uppercase then adds no alias.
            if map.len() == bundle.profile.devices.len() {
                continue;
            }
            let bytes = serde_json::to_vec(&value).unwrap();
            assert!(decode_profile(&bytes).is_err(), "{field}");
        }
    }
}
#[test]
fn profile_files_round_trip_and_reject_unknown_fields_duplicates_and_oversized_input() {
    let w = sample();
    let bundle = w.export_profile(w.profiles[0].id).unwrap();
    let bytes = encode_profile(&bundle).unwrap();
    assert_eq!(decode_profile(&bytes).unwrap(), bundle);
    let mut v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    v["future"] = true.into();
    assert!(decode_profile(&serde_json::to_vec(&v).unwrap()).is_err());
    v.as_object_mut().unwrap().remove("future");
    v["data"]["profile"]["devices"][w.profiles[0].devices.keys().next().unwrap().to_string()]["Mouse"]
        ["unknown"] = true.into();
    assert!(decode_profile(&serde_json::to_vec(&v).unwrap()).is_err());
    let text = String::from_utf8(bytes).unwrap();
    let device = w.profiles[0].devices.keys().next().unwrap();
    let key = serde_json::to_string(&device.to_string()).unwrap();
    let value = serde_json::to_string(&w.profiles[0].devices[device]).unwrap();
    let duplicate = text.replacen("\"devices\":{", &format!("\"devices\":{{{key}:{value},"), 1);
    assert!(decode_profile(duplicate.as_bytes()).is_err());
    assert!(decode_profile(&vec![b' '; MAX_DOCUMENT + 1]).is_err());
}
#[test]
fn symlink_database_is_not_opened_for_writes() {
    use std::os::unix::fs::symlink;
    let t = Temp::new();
    let target = t.0.join("other");
    fs::write(&target, b"keep").unwrap();
    symlink(&target, t.path()).unwrap();
    assert!(Repository::open(&t.path()).is_err());
    assert_eq!(fs::read(&target).unwrap(), b"keep");
}

#[test]
fn a_database_write_failure_rolls_back_without_publishing_new_intent() {
    let t = Temp::new();
    let mut repo = Repository::open(&t.path()).unwrap();
    let w = sample();
    repo.save(None, &w).unwrap();
    let external = rusqlite::Connection::open(t.path()).unwrap();
    external.execute_batch("CREATE TRIGGER reject_update BEFORE UPDATE ON workspace_snapshot BEGIN SELECT RAISE(ABORT,'simulated write failure'); END;").unwrap();
    drop(external);
    let before = fs::read(t.path()).unwrap();
    let mut changed = w.clone();
    changed
        .edit(WorkspaceEdit::RenameProfile {
            id: w.profiles[0].id,
            name: "Changed".into(),
            description: String::new(),
        })
        .unwrap();
    assert!(repo.save(Some(1), &changed).is_err());
    assert_eq!(repo.load().unwrap().unwrap().workspace, w);
    drop(repo);
    assert_eq!(fs::read(t.path()).unwrap(), before);
}
