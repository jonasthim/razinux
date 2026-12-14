//! One bounded transfer per peer; only a validated complete upload may commit.
use crate::workspace_repository::{self as repository, MAX_DOCUMENT, Repository, Snapshot};
use razinux_core::{
    ProfileId,
    ipc::*,
    workspace::{Macro, MouseButtonAction, Workspace},
};
use std::{
    io,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
pub const CHUNK_BYTES: usize = 8192;
pub const MAX_TRANSFERS: usize = 2;
pub const TRANSFER_LIFETIME: Duration = Duration::from_secs(60);
pub(super) struct Store {
    repository: Mutex<Repository>,
    active: Arc<AtomicUsize>,
    owner: Option<super::state::Owner>,
    revision: AtomicU64,
}
impl Store {
    pub fn new(repository: Repository) -> Self {
        Self {
            repository: Mutex::new(repository),
            active: Arc::new(AtomicUsize::new(0)),
            owner: None,
            revision: AtomicU64::new(0),
        }
    }
    pub fn owned(repository: Repository, owner: super::state::Owner) -> Self {
        Self {
            repository: Mutex::new(repository),
            active: Arc::new(AtomicUsize::new(0)),
            owner: Some(owner),
            revision: AtomicU64::new(0),
        }
    }
    pub(super) fn revision(&self) -> u64 {
        self.revision.load(Ordering::Acquire)
    }

    pub(super) fn foreground_workspace(
        &self,
        known_revision: Option<u64>,
    ) -> io::Result<Option<(u64, Option<Snapshot>)>> {
        if let Some(owner) = &self.owner {
            owner.check()?;
        }
        if known_revision == Some(self.revision()) {
            return Ok(None);
        }
        let repo = self
            .repository
            .lock()
            .map_err(|_| io::Error::other("Workspace storage worker failed"))?;
        let saved = repo.load().map_err(io::Error::other)?;
        Ok(Some((self.revision(), saved)))
    }

    pub(super) fn playback_macro(
        &self,
        id: ProfileId,
        generation: u64,
    ) -> Result<(Macro, u64), Box<ResponseBody>> {
        self.load_playback(generation, |workspace| {
            workspace
                .macros
                .into_iter()
                .find(|program| program.id == id)
        })
    }

    pub(super) fn playback_text(
        &self,
        assignment: SavedTextAssignment,
        generation: u64,
    ) -> Result<(String, u64), Box<ResponseBody>> {
        self.load_playback(generation, |workspace| {
            let profile = workspace
                .profiles
                .into_iter()
                .find(|p| p.id == assignment.profile)?;
            let bindings = profile.mouse_buttons.get(&assignment.device)?;
            bindings.iter().find_map(|binding| {
                if binding.input == assignment.input
                    && binding.layer == assignment.layer
                    && let MouseButtonAction::Text(text) = &binding.action
                {
                    Some(text.clone())
                } else {
                    None
                }
            })
        })
    }

    fn load_playback<T>(
        &self,
        generation: u64,
        select: impl FnOnce(Workspace) -> Option<T>,
    ) -> Result<(T, u64), Box<ResponseBody>> {
        if let Some(owner) = &self.owner {
            owner
                .check()
                .map_err(|e| Box::new(error(ErrorCode::Storage, e)))?;
        }
        let repo = self
            .repository
            .lock()
            .map_err(|_| Box::new(error(ErrorCode::Storage, "Workspace storage worker failed")))?;
        let snapshot = repo.load().map_err(|e| Box::new(storage_error(e)))?;
        let Some(snapshot) = snapshot.filter(|snapshot| snapshot.generation == generation) else {
            return Err(Box::new(error(
                ErrorCode::Conflict,
                "The saved workspace generation has changed",
            )));
        };
        let program = select(snapshot.workspace).ok_or_else(|| {
            Box::new(error(
                ErrorCode::InvalidRequest,
                "The assignment is missing from the saved workspace",
            ))
        })?;
        Ok((program, self.revision()))
    }

    pub fn identity(&self) -> Option<DirectoryIdentity> {
        self.owner.as_ref().and_then(|o| o.identity().ok())
    }
}
struct Permit(Arc<AtomicUsize>);
impl Permit {
    fn acquire(store: &Store) -> Result<Self, Box<ResponseBody>> {
        store
            .active
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                (n < MAX_TRANSFERS).then_some(n + 1)
            })
            .map_err(|_| {
                Box::new(error(
                    ErrorCode::Busy,
                    "Workspace transfer capacity is in use",
                ))
            })?;
        Ok(Self(store.active.clone()))
    }
}
impl Drop for Permit {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}
enum Payload {
    Read {
        bytes: Vec<u8>,
    },
    Write {
        expected: Option<u64>,
        length: usize,
        bytes: Vec<u8>,
    },
}
struct Transfer {
    id: ProfileId,
    cursor: usize,
    started: Instant,
    payload: Payload,
    _permit: Permit,
}
impl Transfer {
    fn length(&self) -> usize {
        match &self.payload {
            Payload::Read { bytes, .. } => bytes.len(),
            Payload::Write { length, .. } => *length,
        }
    }
}
pub(super) struct Session {
    store: Option<Arc<Store>>,
    transfer: Option<Transfer>,
}
pub(super) fn error(code: ErrorCode, message: impl std::fmt::Display) -> ResponseBody {
    ResponseBody::Error {
        code,
        message: message.to_string().chars().take(1024).collect(),
    }
}
fn storage_error(e: repository::Error) -> ResponseBody {
    let code = match &e {
        repository::Error::Conflict => ErrorCode::Conflict,
        repository::Error::Limit => ErrorCode::Limit,
        _ => ErrorCode::Storage,
    };
    error(code, e)
}
fn document_error(e: repository::Error) -> ResponseBody {
    let code = if matches!(&e, repository::Error::Limit) {
        ErrorCode::Limit
    } else {
        ErrorCode::InvalidRequest
    };
    error(code, e)
}

impl Session {
    pub fn new(store: Option<Arc<Store>>) -> Self {
        Self {
            store,
            transfer: None,
        }
    }
    pub fn expire(&mut self, now: Instant) -> bool {
        if self
            .transfer
            .as_ref()
            .is_some_and(|t| now.saturating_duration_since(t.started) >= TRANSFER_LIFETIME)
        {
            self.transfer = None;
            true
        } else {
            false
        }
    }
    pub fn handle(&mut self, request: RequestBody, now: Instant) -> ResponseBody {
        if self.expire(now) {
            return error(
                ErrorCode::Expired,
                "Workspace transfer expired; begin a new transfer",
            );
        }
        let result = self.apply(request, now);
        if matches!(result, ResponseBody::Error { .. }) {
            self.transfer = None;
        }
        result
    }
    fn apply(&mut self, request: RequestBody, now: Instant) -> ResponseBody {
        let Some(store) = &self.store else {
            return error(
                ErrorCode::Unavailable,
                "Workspace persistence is not connected",
            );
        };
        if let Some(owner) = &store.owner
            && let Err(e) = owner.check()
        {
            return error(ErrorCode::Storage, e);
        }
        match request {
            RequestBody::WorkspaceBeginRead => {
                if self.transfer.is_some() {
                    return error(
                        ErrorCode::Busy,
                        "Finish or abort the current workspace transfer",
                    );
                }
                let permit = match Permit::acquire(store) {
                    Ok(p) => p,
                    Err(e) => return *e,
                };
                let snapshot = match store.repository.lock() {
                    Ok(repo) => repo.load(),
                    Err(_) => return error(ErrorCode::Storage, "Workspace storage worker failed"),
                };
                let snapshot = match snapshot {
                    Ok(Some(s)) => s,
                    Ok(None) => return ResponseBody::WorkspaceEmpty,
                    Err(e) => return storage_error(e),
                };
                let bytes = match repository::encode_workspace(&snapshot.workspace) {
                    Ok(b) => b,
                    Err(e) => return storage_error(e),
                };
                let id = ProfileId::new_v4();
                let length = bytes.len() as u32;
                self.transfer = Some(Transfer {
                    id,
                    cursor: 0,
                    started: now,
                    payload: Payload::Read { bytes },
                    _permit: permit,
                });
                ResponseBody::WorkspaceReadStarted {
                    transfer: id,
                    generation: snapshot.generation,
                    length,
                }
            }
            RequestBody::WorkspaceBeginWrite { expected, length } => {
                if self.transfer.is_some() {
                    return error(
                        ErrorCode::Busy,
                        "Finish or abort the current workspace transfer",
                    );
                }
                if length == 0
                    || length as usize > MAX_DOCUMENT
                    || expected.is_some_and(|g| g == 0 || g >= i64::MAX as u64)
                {
                    return error(
                        ErrorCode::Limit,
                        "Invalid workspace document length or generation",
                    );
                }
                let permit = match Permit::acquire(store) {
                    Ok(p) => p,
                    Err(e) => return *e,
                };
                let id = ProfileId::new_v4();
                self.transfer = Some(Transfer {
                    id,
                    cursor: 0,
                    started: now,
                    payload: Payload::Write {
                        expected,
                        length: length as usize,
                        bytes: Vec::with_capacity(length as usize),
                    },
                    _permit: permit,
                });
                ResponseBody::WorkspaceWriteStarted {
                    transfer: id,
                    length,
                }
            }
            RequestBody::WorkspaceRead { transfer, offset } => {
                let Some(t) = self
                    .transfer
                    .as_mut()
                    .filter(|t| t.id == transfer && t.cursor == offset as usize)
                else {
                    return error(
                        ErrorCode::InvalidRequest,
                        "Workspace read identity or offset does not match",
                    );
                };
                let Payload::Read { bytes, .. } = &t.payload else {
                    return error(
                        ErrorCode::InvalidRequest,
                        "The current workspace transfer is not a read",
                    );
                };
                let end = (t.cursor + CHUNK_BYTES).min(bytes.len());
                let data = bytes[t.cursor..end].to_vec();
                t.cursor = end;
                let result = ResponseBody::WorkspaceChunk {
                    transfer,
                    offset,
                    bytes: data,
                };
                if end == bytes.len() {
                    self.transfer = None;
                }
                result
            }
            RequestBody::WorkspaceWrite {
                transfer,
                offset,
                bytes,
            } => {
                let Some(t) = self
                    .transfer
                    .as_mut()
                    .filter(|t| t.id == transfer && t.cursor == offset as usize)
                else {
                    return error(
                        ErrorCode::InvalidRequest,
                        "Workspace write identity or offset does not match",
                    );
                };
                let Payload::Write {
                    length,
                    bytes: buffer,
                    ..
                } = &mut t.payload
                else {
                    return error(
                        ErrorCode::InvalidRequest,
                        "The current workspace transfer is not a write",
                    );
                };
                if bytes.is_empty() || bytes.len() > CHUNK_BYTES || bytes.len() > *length - t.cursor
                {
                    return error(
                        ErrorCode::Limit,
                        "Workspace chunk exceeds its declared bounds",
                    );
                }
                buffer.extend_from_slice(&bytes);
                t.cursor += bytes.len();
                ResponseBody::WorkspaceOffset {
                    transfer,
                    next_offset: t.cursor as u32,
                }
            }
            RequestBody::WorkspaceCommit { transfer } => {
                let Some(t) = self
                    .transfer
                    .take()
                    .filter(|t| t.id == transfer && t.cursor == t.length())
                else {
                    return error(
                        ErrorCode::InvalidRequest,
                        "Workspace upload is incomplete or has a different identity",
                    );
                };
                let Payload::Write {
                    expected, bytes, ..
                } = &t.payload
                else {
                    return error(
                        ErrorCode::InvalidRequest,
                        "The current workspace transfer is not an upload",
                    );
                };
                let workspace = match repository::decode_workspace(bytes) {
                    Ok(w) => w,
                    Err(e) => return document_error(e),
                };
                let saved = match store.repository.lock() {
                    Ok(mut repo) => repo.save(*expected, &workspace).inspect(|_| {
                        store.revision.fetch_add(1, Ordering::Release);
                    }),
                    Err(_) => return error(ErrorCode::Storage, "Workspace storage worker failed"),
                };
                match saved {
                    Ok(s) => ResponseBody::WorkspaceSaved {
                        generation: s.generation,
                    },
                    Err(e) => storage_error(e),
                }
            }
            RequestBody::WorkspaceAbort { transfer } => {
                if self.transfer.as_ref().is_none_or(|t| t.id != transfer) {
                    return error(
                        ErrorCode::InvalidRequest,
                        "Workspace transfer identity does not match",
                    );
                }
                self.transfer = None;
                ResponseBody::WorkspaceAborted
            }
            _ => error(ErrorCode::InvalidRequest, "Unexpected workspace operation"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::DirBuilderExt;
    #[test]
    fn lease_expiry_is_absolute_and_releases_capacity_without_a_commit() {
        let root = std::env::temp_dir().join(format!("rz-transfer-expiry-{}", ProfileId::new_v4()));
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&root)
            .unwrap();
        let store = Arc::new(Store::new(
            Repository::open(&root.join("workspace.sqlite3")).unwrap(),
        ));
        let mut peer = Session::new(Some(store.clone()));
        let now = Instant::now();
        assert!(matches!(
            peer.handle(
                RequestBody::WorkspaceBeginWrite {
                    expected: None,
                    length: 10
                },
                now
            ),
            ResponseBody::WorkspaceWriteStarted { .. }
        ));
        assert_eq!(store.active.load(Ordering::Acquire), 1);
        assert!(!peer.expire(now + TRANSFER_LIFETIME - Duration::from_millis(1)));
        assert!(peer.expire(now + TRANSFER_LIFETIME));
        assert_eq!(store.active.load(Ordering::Acquire), 0);
        assert!(store.repository.lock().unwrap().load().unwrap().is_none());
        drop(peer);
        drop(store);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn worst_case_chunks_and_bounded_errors_fit_the_frame_limit() {
        let request = Request {
            version: VERSION,
            request_id: u64::MAX,
            body: RequestBody::WorkspaceWrite {
                transfer: ProfileId::new_v4(),
                offset: u32::MAX,
                bytes: vec![255; CHUNK_BYTES],
            },
        };
        assert!(serde_json::to_vec(&request).unwrap().len() < MAX_FRAME);
        let response = error(ErrorCode::InvalidRequest, "\u{0}".repeat(10000));
        assert!(serde_json::to_vec(&response).unwrap().len() < MAX_FRAME);
    }
}
