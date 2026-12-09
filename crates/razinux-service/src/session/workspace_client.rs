//! Synchronous native client operations; desktop callers use a background worker.
use super::{CHUNK_BYTES, Client, workspace::TRANSFER_LIFETIME};
use crate::workspace_repository::{self as repository, MAX_DOCUMENT, Snapshot};
use razinux_core::{ipc::*, workspace::Workspace};
use std::{
    io,
    time::{Duration, Instant},
};
const RESPONSE_BUDGET: Duration = Duration::from_secs(15);
impl Client {
    fn workspace_request(&mut self, body: RequestBody) -> io::Result<ResponseBody> {
        self.request_with_budget(body, RESPONSE_BUDGET)
    }
    pub fn load_workspace(&mut self) -> io::Result<Option<Snapshot>> {
        let started = Instant::now();
        let (transfer, generation, length) =
            match self.workspace_request(RequestBody::WorkspaceBeginRead)? {
                ResponseBody::WorkspaceEmpty => return Ok(None),
                ResponseBody::WorkspaceReadStarted {
                    transfer,
                    generation,
                    length,
                } if !transfer.is_nil()
                    && generation > 0
                    && generation <= i64::MAX as u64
                    && length > 0
                    && length as usize <= MAX_DOCUMENT =>
                {
                    (transfer, generation, length as usize)
                }
                _ => return self.reject("Invalid workspace read declaration"),
            };
        let mut document = Vec::with_capacity(length);
        while document.len() < length {
            if started.elapsed() >= TRANSFER_LIFETIME {
                return self.reject("Workspace read expired");
            }
            let offset = document.len() as u32;
            match self.workspace_request(RequestBody::WorkspaceRead { transfer, offset })? {
                ResponseBody::WorkspaceChunk {
                    transfer: id,
                    offset: at,
                    bytes,
                } if id == transfer
                    && at == offset
                    && !bytes.is_empty()
                    && bytes.len() <= CHUNK_BYTES
                    && bytes.len() <= length - document.len() =>
                {
                    document.extend(bytes)
                }
                _ => {
                    return self
                        .reject("Workspace chunk identity, offset or length does not match");
                }
            }
        }
        let workspace = match repository::decode_workspace(&document) {
            Ok(w) => w,
            Err(e) => return self.reject(&format!("Invalid saved workspace: {e}")),
        };
        Ok(Some(Snapshot {
            generation,
            workspace,
        }))
    }
    pub fn save_workspace(
        &mut self,
        expected: Option<u64>,
        workspace: &Workspace,
    ) -> io::Result<u64> {
        // Validate and encode before beginning a remote mutation; never replay a commit.
        let document = repository::encode_workspace(workspace)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
        let started = Instant::now();
        let length = document.len() as u32;
        let transfer =
            match self.workspace_request(RequestBody::WorkspaceBeginWrite { expected, length })? {
                ResponseBody::WorkspaceWriteStarted {
                    transfer,
                    length: announced,
                } if !transfer.is_nil() && announced == length => transfer,
                _ => return self.reject("Invalid workspace upload declaration"),
            };
        let mut offset = 0;
        for bytes in document.chunks(CHUNK_BYTES) {
            if started.elapsed() >= TRANSFER_LIFETIME {
                return self.reject("Workspace upload expired");
            }
            let next = offset + bytes.len() as u32;
            match self.workspace_request(RequestBody::WorkspaceWrite {
                transfer,
                offset,
                bytes: bytes.to_vec(),
            })? {
                ResponseBody::WorkspaceOffset {
                    transfer: id,
                    next_offset,
                } if id == transfer && next_offset == next => offset = next,
                _ => return self.reject("Workspace upload acknowledgement does not match"),
            }
        }
        let generation = expected.unwrap_or(0).checked_add(1).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Workspace generation exhausted",
            )
        })?;
        match self.workspace_request(RequestBody::WorkspaceCommit { transfer })? {
            ResponseBody::WorkspaceSaved { generation: saved } if saved == generation => Ok(saved),
            _ => self.reject("Workspace commit generation does not match"),
        }
    }
}
