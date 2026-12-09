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
    for version in [0, 1, 7] {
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
