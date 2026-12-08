//! Transactional internal profile intent; never a record of applied hardware state.
use razinux_core::{NagaSettings, Profile, ProfileId, ValidationError};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use std::{path::Path, time::Duration};
const MAX_DOCUMENT: usize = 65_536;
#[derive(Debug)]
pub enum Error {
    Sql(rusqlite::Error),
    Json(serde_json::Error),
    Invalid(ValidationError),
    Missing,
    Conflict,
    UnsupportedSchema(i64),
    UnrecognizedSchema,
    Corrupt,
    InvalidPage,
}
impl From<rusqlite::Error> for Error {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sql(value)
    }
}
impl From<serde_json::Error> for Error {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}
impl From<ValidationError> for Error {
    fn from(value: ValidationError) -> Self {
        Self::Invalid(value)
    }
}
pub struct Repository {
    db: Connection,
}
fn decode(id: String, name: String, revision: i64, document: String) -> Result<Profile, Error> {
    if document.len() > MAX_DOCUMENT {
        return Err(Error::Corrupt);
    }
    let profile: Profile = serde_json::from_str(&document)?;
    if profile.validate().is_err()
        || profile.id.to_string() != id
        || profile.name != name
        || revision < 1
        || profile.revision != revision as u64
    {
        return Err(Error::Corrupt);
    }
    Ok(profile)
}
fn document(profile: &Profile) -> Result<String, Error> {
    profile.validate()?;
    let data = serde_json::to_string(profile)?;
    if data.len() > MAX_DOCUMENT {
        return Err(Error::Corrupt);
    }
    Ok(data)
}
impl Repository {
    pub fn list_page(
        &self,
        after: Option<ProfileId>,
        limit: u16,
    ) -> Result<(Vec<Profile>, Option<ProfileId>), Error> {
        if !(1..=50).contains(&limit) {
            return Err(Error::InvalidPage);
        }
        let mut statement = self.db.prepare(
            "SELECT id,name,revision,document FROM profiles WHERE id>?1 ORDER BY id LIMIT ?2",
        )?;
        let rows = statement.query_map(
            params![
                after.map(|id| id.to_string()).unwrap_or_default(),
                i64::from(limit) + 1
            ],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                ))
            },
        )?;
        let mut profiles: Vec<Profile> = rows
            .map(|row| {
                let (id, name, revision, data) = row?;
                decode(id, name, revision, data)
            })
            .collect::<Result<_, Error>>()?;
        let next = if profiles.len() > usize::from(limit) {
            profiles.pop();
            profiles.last().map(|p| p.id)
        } else {
            None
        };
        Ok((profiles, next))
    }
    /// Callers must place this database inside the user's private state tree.
    /// Schema migration is atomic; unknown databases are never adopted silently.
    pub fn open(path: &Path) -> Result<Self, Error> {
        let mut db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(2))?;
        {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let version = tx.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))?;
            match version {
                0 => {
                    let objects: i64 = tx.query_row(
                        "SELECT count(*) FROM sqlite_master WHERE name NOT LIKE 'sqlite_%'",
                        [],
                        |r| r.get(0),
                    )?;
                    if objects != 0 {
                        return Err(Error::UnrecognizedSchema);
                    }
                    tx.execute_batch("CREATE TABLE profiles(id TEXT PRIMARY KEY NOT NULL,name TEXT NOT NULL,revision INTEGER NOT NULL CHECK(revision>=1),document TEXT NOT NULL CHECK(length(CAST(document AS BLOB))<=65536)); PRAGMA user_version=1;")?;
                }
                1 => {}
                version => return Err(Error::UnsupportedSchema(version)),
            }
            tx.commit()?;
        }
        Ok(Self { db })
    }
    pub fn list(&self) -> Result<Vec<Profile>, Error> {
        let mut statement = self.db.prepare(
            "SELECT id,name,revision,document FROM profiles ORDER BY name COLLATE NOCASE,id",
        )?;
        let rows = statement.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?;
        rows.map(|row| {
            let (id, name, revision, data) = row?;
            decode(id, name, revision, data)
        })
        .collect()
    }
    pub fn get(&self, id: ProfileId) -> Result<Profile, Error> {
        let row = self
            .db
            .query_row(
                "SELECT id,name,revision,document FROM profiles WHERE id=?1",
                [id.to_string()],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, String>(3)?,
                    ))
                },
            )
            .optional()?;
        let (id, name, revision, data) = row.ok_or(Error::Missing)?;
        decode(id, name, revision, data)
    }
    pub fn create(&mut self, name: String, settings: NagaSettings) -> Result<Profile, Error> {
        let profile = Profile::new(name, settings)?;
        let data = document(&profile)?;
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT INTO profiles(id,name,revision,document) VALUES(?1,?2,?3,?4)",
            params![
                profile.id.to_string(),
                profile.name,
                profile.revision as i64,
                data
            ],
        )?;
        tx.commit()?;
        Ok(profile)
    }
    pub fn update(
        &mut self,
        id: ProfileId,
        expected_revision: u64,
        name: String,
        settings: NagaSettings,
    ) -> Result<Profile, Error> {
        let mut profile = self.get(id)?;
        if profile.revision != expected_revision {
            return Err(Error::Conflict);
        }
        profile.name = name;
        profile.settings = settings;
        profile.revision += 1;
        let data = document(&profile)?;
        let tx = self.db.transaction()?;
        let changed = tx.execute(
            "UPDATE profiles SET name=?1,revision=?2,document=?3 WHERE id=?4 AND revision=?5",
            params![
                profile.name,
                profile.revision as i64,
                data,
                id.to_string(),
                expected_revision as i64
            ],
        )?;
        if changed != 1 {
            return Err(Error::Conflict);
        }
        tx.commit()?;
        Ok(profile)
    }
    pub fn duplicate(&mut self, id: ProfileId, name: String) -> Result<Profile, Error> {
        let original = self.get(id)?;
        self.create(name, original.settings)
    }
    pub fn delete(&mut self, id: ProfileId, expected_revision: u64) -> Result<(), Error> {
        if self.get(id)?.revision != expected_revision {
            return Err(Error::Conflict);
        }
        let tx = self.db.transaction()?;
        let changed = tx.execute(
            "DELETE FROM profiles WHERE id=?1 AND revision=?2",
            params![id.to_string(), expected_revision as i64],
        )?;
        if changed != 1 {
            return Err(Error::Conflict);
        }
        tx.commit()?;
        Ok(())
    }
}
