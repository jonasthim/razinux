use razinux_core::{NagaSettings, ProfileId};
use razinux_service::repository::{Error, Repository};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Database(PathBuf);
impl Database {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "razinux-db-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn path(&self) -> PathBuf {
        self.0.join("profiles.sqlite3")
    }
    fn open(&self) -> Repository {
        Repository::open(&self.path()).unwrap()
    }
}
impl Drop for Database {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[test]
fn fresh_install_starts_empty_and_creation_survives_reopen() {
    let db = Database::new();
    let mut repo = db.open();
    assert!(repo.list().unwrap().is_empty());
    let p = repo
        .create("Default".into(), NagaSettings::default())
        .unwrap();
    assert_eq!(p.revision, 1);
    assert_eq!(repo.list().unwrap(), vec![p.clone()]);
    drop(repo);
    assert_eq!(db.open().get(p.id).unwrap(), p);
}

#[test]
fn bounded_pages_visit_each_profile_once_without_overflowing_ipc() {
    let db = Database::new();
    let mut repo = db.open();
    let mut expected = std::collections::BTreeSet::new();
    for i in 0..11 {
        expected.insert(
            repo.create(format!("Profile {i}"), NagaSettings::default())
                .unwrap()
                .id,
        );
    }
    let mut after = None;
    let mut found = std::collections::BTreeSet::new();
    let mut sizes = vec![];
    loop {
        let (profiles, next) = repo.list_page(after, 4).unwrap();
        sizes.push(profiles.len());
        for profile in profiles {
            assert!(found.insert(profile.id));
        }
        if next.is_none() {
            break;
        }
        after = next;
    }
    assert_eq!(found, expected);
    assert_eq!(sizes, vec![4, 4, 3]);
    assert!(matches!(repo.list_page(None, 0), Err(Error::InvalidPage)));
    assert!(matches!(repo.list_page(None, 51), Err(Error::InvalidPage)));
}
#[test]
fn optimistic_update_rejects_stale_clients_without_losing_saved_intent() {
    let db = Database::new();
    let mut first = db.open();
    let mut second = db.open();
    let p = first
        .create("First".into(), NagaSettings::default())
        .unwrap();
    let changed = NagaSettings {
        dpi_x: 1800,
        dpi_y: 1800,
        polling_hz: 500,
    };
    let saved = first
        .update(p.id, 1, "Renamed".into(), changed.clone())
        .unwrap();
    assert_eq!(saved.revision, 2);
    assert!(matches!(
        second.update(p.id, 1, "Stale".into(), NagaSettings::default()),
        Err(Error::Conflict)
    ));
    assert_eq!(second.get(p.id).unwrap(), saved);
    assert_eq!(saved.settings, changed);
}
#[test]
fn duplicate_copies_intent_into_an_independent_identity() {
    let db = Database::new();
    let mut repo = db.open();
    let original = repo
        .create("Original".into(), NagaSettings::default())
        .unwrap();
    let duplicate = repo.duplicate(original.id, "Copy".into()).unwrap();
    assert_ne!(original.id, duplicate.id);
    assert_eq!(duplicate.revision, 1);
    assert_eq!(original.settings, duplicate.settings);
    repo.update(
        duplicate.id,
        1,
        "Edited Copy".into(),
        NagaSettings {
            dpi_x: 2000,
            dpi_y: 2000,
            polling_hz: 125,
        },
    )
    .unwrap();
    assert_eq!(repo.get(original.id).unwrap(), original);
}
#[test]
fn duplicate_display_names_do_not_overwrite_profiles() {
    let db = Database::new();
    let mut repo = db.open();
    let a = repo.create("Same".into(), NagaSettings::default()).unwrap();
    let b = repo.create("Same".into(), NagaSettings::default()).unwrap();
    assert_ne!(a.id, b.id);
    assert_eq!(repo.list().unwrap().len(), 2);
}
#[test]
fn deletion_checks_revision_and_missing_records_are_explicit() {
    let db = Database::new();
    let mut repo = db.open();
    let p = repo
        .create("Delete".into(), NagaSettings::default())
        .unwrap();
    assert!(matches!(repo.delete(p.id, 2), Err(Error::Conflict)));
    assert_eq!(repo.get(p.id).unwrap(), p);
    repo.delete(p.id, 1).unwrap();
    assert!(repo.list().unwrap().is_empty());
    assert!(matches!(repo.get(p.id), Err(Error::Missing)));
    assert!(matches!(repo.delete(p.id, 1), Err(Error::Missing)));
    assert!(matches!(
        repo.duplicate(ProfileId::new_v4(), "Copy".into()),
        Err(Error::Missing)
    ));
}
#[test]
fn invalid_updates_leave_the_prior_record_intact() {
    let db = Database::new();
    let mut repo = db.open();
    let p = repo
        .create("Valid".into(), NagaSettings::default())
        .unwrap();
    assert!(matches!(
        repo.update(p.id, 1, "".into(), NagaSettings::default()),
        Err(Error::Invalid(_))
    ));
    assert!(matches!(
        repo.create(
            "Bad".into(),
            NagaSettings {
                dpi_x: 0,
                ..Default::default()
            }
        ),
        Err(Error::Invalid(_))
    ));
    assert_eq!(repo.list().unwrap(), vec![p]);
}
#[test]
fn refuses_newer_schema_without_rewriting_the_database() {
    let db = Database::new();
    let connection = rusqlite::Connection::open(db.path()).unwrap();
    connection.execute_batch("PRAGMA user_version=99; CREATE TABLE future_data(value TEXT); INSERT INTO future_data VALUES('preserved');").unwrap();
    drop(connection);
    assert!(matches!(
        Repository::open(&db.path()),
        Err(Error::UnsupportedSchema(99))
    ));
    let connection = rusqlite::Connection::open(db.path()).unwrap();
    assert_eq!(
        connection
            .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
            .unwrap(),
        99
    );
    assert_eq!(
        connection
            .query_row("SELECT value FROM future_data", [], |r| r
                .get::<_, String>(0))
            .unwrap(),
        "preserved"
    );
}
#[test]
fn refuses_an_unrecognized_nonempty_database_instead_of_adopting_it() {
    let db = Database::new();
    let connection = rusqlite::Connection::open(db.path()).unwrap();
    connection
        .execute_batch("CREATE TABLE unrelated(value TEXT); INSERT INTO unrelated VALUES('kept');")
        .unwrap();
    drop(connection);
    assert!(matches!(
        Repository::open(&db.path()),
        Err(Error::UnrecognizedSchema)
    ));
    let connection = rusqlite::Connection::open(db.path()).unwrap();
    assert_eq!(
        connection
            .query_row("SELECT value FROM unrelated", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "kept"
    );
}
