//! Bounded, transactional multi-device intent. No legacy schema migrations.
use razinux_core::workspace::{ProfileBundle, Workspace, WorkspaceError};
use rusqlite::{Connection, OpenFlags, TransactionBehavior, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    io::{self, Write},
    path::Path,
    time::Duration,
};
mod unique_keys;
pub const MAX_DOCUMENT: usize = 16 * 1024 * 1024;
const SCHEMA: i64 = 5;
const APPLICATION: i64 = 0x525a5753;
#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Sql(rusqlite::Error),
    Json(serde_json::Error),
    Invalid(WorkspaceError),
    Format,
    Limit,
    Conflict,
    Corrupt,
    UnsupportedSchema(i64),
}
impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sql(e)
    }
}
impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}
impl From<WorkspaceError> for Error {
    fn from(e: WorkspaceError) -> Self {
        Self::Invalid(e)
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "Workspace file access failed: {e}"),
            Self::Sql(e) => write!(f, "Workspace storage failed: {e}"),
            Self::Json(e) => write!(f, "Unreadable workspace document: {e}"),
            Self::Invalid(e) => write!(f, "Invalid workspace: {e}"),
            Self::Format => f.write_str("Unsupported document format"),
            Self::Limit => f.write_str("Document exceeds the size limit"),
            Self::Conflict => {
                f.write_str("The workspace changed in another process; reload before saving")
            }
            Self::Corrupt => f.write_str("The workspace database is corrupt or unrecognised"),
            Self::UnsupportedSchema(v) => write!(
                f,
                "Unsupported workspace schema {v}; the file was preserved"
            ),
        }
    }
}
impl std::error::Error for Error {}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub generation: u64,
    pub workspace: Workspace,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document<T> {
    format: String,
    version: u16,
    data: T,
}
fn encode<T: Serialize>(format: &str, value: T) -> Result<Vec<u8>, Error> {
    struct Bounded(Vec<u8>);
    impl Write for Bounded {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if bytes.len() > MAX_DOCUMENT - self.0.len() {
                return Err(io::Error::other("document size limit"));
            }
            self.0.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut buffer = Bounded(Vec::new());
    serde_json::to_writer(
        &mut buffer,
        &Document {
            format: format.into(),
            version: SCHEMA as u16,
            data: value,
        },
    )
    .map_err(|e| {
        if e.is_io() {
            Error::Limit
        } else {
            Error::Json(e)
        }
    })?;
    Ok(buffer.0)
}
fn decode<T: DeserializeOwned>(format: &str, bytes: &[u8]) -> Result<T, Error> {
    if bytes.is_empty() || bytes.len() > MAX_DOCUMENT {
        return Err(Error::Limit);
    }
    unique_keys::check(bytes)?;
    let document: Document<T> = serde_json::from_slice(bytes)?;
    if document.version != SCHEMA as u16 || document.format != format {
        return Err(Error::Format);
    }
    Ok(document.data)
}
pub fn encode_profile(bundle: &ProfileBundle) -> Result<Vec<u8>, Error> {
    bundle.validate()?;
    encode("razinux-profile", bundle)
}
pub fn decode_profile(bytes: &[u8]) -> Result<ProfileBundle, Error> {
    let bundle: ProfileBundle = decode("razinux-profile", bytes)?;
    bundle.validate()?;
    Ok(bundle)
}
/// Bounded internal document codec, shared by storage and private IPC.
pub fn encode_workspace(workspace: &Workspace) -> Result<Vec<u8>, Error> {
    workspace.validate()?;
    encode("razinux-workspace", workspace)
}
pub fn decode_workspace(bytes: &[u8]) -> Result<Workspace, Error> {
    let workspace: Workspace = decode("razinux-workspace", bytes)?;
    workspace.validate()?;
    Ok(workspace)
}
pub struct Repository {
    db: Connection,
}
impl Repository {
    /// The caller places this file in its private user state directory. Final
    /// symlinks are refused; this API never adopts or migrates unknown databases.
    pub fn open(path: &Path) -> Result<Self, Error> {
        use std::{fs::OpenOptions, os::unix::fs::OpenOptionsExt};
        // Only a file atomically created by this call may receive a new schema.
        // A pre-existing empty file may be a truncated user workspace.
        let fresh = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)
        {
            Ok(file) => {
                drop(file);
                true
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => false,
            Err(error) => return Err(Error::Io(error)),
        };
        let mut db = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )?;
        db.busy_timeout(Duration::from_secs(2))?;
        {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let version: i64 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
            let app: i64 = tx.pragma_query_value(None, "application_id", |r| r.get(0))?;
            let objects: i64 = tx.query_row(
                "SELECT count(*) FROM sqlite_master WHERE name NOT LIKE 'sqlite_%'",
                [],
                |r| r.get(0),
            )?;
            match version {
                0 if fresh && objects == 0 && app == 0 => {
                    tx.execute_batch(&format!("CREATE TABLE workspace_snapshot(singleton INTEGER PRIMARY KEY CHECK(singleton=1),generation INTEGER NOT NULL CHECK(generation>=1),document TEXT NOT NULL CHECK(length(CAST(document AS BLOB)) BETWEEN 1 AND {MAX_DOCUMENT}));"))?;
                    tx.pragma_update(None, "application_id", APPLICATION)?;
                    tx.pragma_update(None, "user_version", SCHEMA)?;
                }
                SCHEMA if app == APPLICATION && objects == 1 => {
                    let table:i64=tx.query_row("SELECT count(*) FROM sqlite_master WHERE name='workspace_snapshot' AND type='table'",[],|r|r.get(0))?;
                    let columns: Vec<String> = tx
                        .prepare("PRAGMA table_info(workspace_snapshot)")?
                        .query_map([], |r| r.get(1))?
                        .collect::<Result<_, _>>()?;
                    if table != 1 || columns != ["singleton", "generation", "document"] {
                        return Err(Error::Corrupt);
                    }
                }
                0 => return Err(Error::Corrupt),
                SCHEMA => return Err(Error::Corrupt),
                version => return Err(Error::UnsupportedSchema(version)),
            }
            tx.commit()?;
        }
        Ok(Self { db })
    }
    pub fn load(&self) -> Result<Option<Snapshot>, Error> {
        read_snapshot(&self.db)
    }
    /// Compare-and-swap a complete valid snapshot. On failure neither the prior
    /// document nor the caller's in-memory intent is modified.
    pub fn save(
        &mut self,
        expected: Option<u64>,
        workspace: &Workspace,
    ) -> Result<Snapshot, Error> {
        workspace.validate()?;
        let bytes = encode_workspace(workspace)?;
        let text = std::str::from_utf8(&bytes).map_err(|_| Error::Corrupt)?;
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current = read_snapshot(&tx)?;
        if current.as_ref().map(|s| s.generation) != expected {
            return Err(Error::Conflict);
        }
        let generation = expected
            .unwrap_or(0)
            .checked_add(1)
            .filter(|v| *v <= i64::MAX as u64)
            .ok_or(Error::Limit)?;
        if expected.is_some() {
            tx.execute(
                "UPDATE workspace_snapshot SET generation=?1,document=?2 WHERE singleton=1",
                params![generation as i64, text],
            )?;
        } else {
            tx.execute(
                "INSERT INTO workspace_snapshot(singleton,generation,document) VALUES(1,?1,?2)",
                params![generation as i64, text],
            )?;
        }
        tx.commit()?;
        Ok(Snapshot {
            generation,
            workspace: workspace.clone(),
        })
    }
}
fn read_snapshot(db: &Connection) -> Result<Option<Snapshot>, Error> {
    let mut statement=db.prepare("SELECT singleton,generation,length(CAST(document AS BLOB)),document FROM workspace_snapshot")?;
    let mut rows = statement.query([])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    let id: i64 = row.get(0)?;
    let generation: i64 = row.get(1)?;
    let length: i64 = row.get(2)?;
    if id != 1 || generation < 1 || !(1..=MAX_DOCUMENT as i64).contains(&length) {
        return Err(Error::Corrupt);
    }
    let data: String = row.get(3)?;
    let workspace = decode_workspace(data.as_bytes())?;
    if rows.next()?.is_some() {
        return Err(Error::Corrupt);
    }
    Ok(Some(Snapshot {
        generation: generation as u64,
        workspace,
    }))
}
