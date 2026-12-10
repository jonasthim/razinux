//! Internal session protocol. Readiness is distinct from device support.
use crate::ProfileId;
use serde::{Deserialize, Serialize};
pub const VERSION: u16 = 7;
pub const MAX_FRAME: usize = 65_536;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub version: u16,
    pub request_id: u64,
    pub body: RequestBody,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "operation",
    content = "arguments",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum RequestBody {
    RecordingSources {},
    RecordingSource {
        catalogue: ProfileId,
        offset: u16,
    },
    RecordingStart {
        source: ProfileId,
        consent: bool,
        stop: crate::recording::StopTrigger,
    },
    RecordingStop {
        recording: ProfileId,
    },
    RecordingPoll {
        recording: ProfileId,
    },
    RecordingSteps {
        recording: ProfileId,
        offset: u32,
    },
    RecordingCancel {
        recording: ProfileId,
    },
    InventoryBeginRead {},
    InventoryRead {
        transfer: ProfileId,
        offset: u32,
    },
    InventoryRefresh {},
    Ping,
    Status,
    Shutdown,
    WorkspaceBeginRead,
    WorkspaceRead {
        transfer: ProfileId,
        offset: u32,
    },
    WorkspaceBeginWrite {
        expected: Option<u64>,
        length: u32,
    },
    WorkspaceWrite {
        transfer: ProfileId,
        offset: u32,
        bytes: Vec<u8>,
    },
    WorkspaceCommit {
        transfer: ProfileId,
    },
    WorkspaceAbort {
        transfer: ProfileId,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Response {
    pub version: u16,
    pub request_id: u64,
    pub body: ResponseBody,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectoryIdentity {
    pub device: u64,
    pub inode: u64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionStatus {
    pub instance: ProfileId,
    pub uptime_ms: u64,
    pub active_connections: u16,
    pub workspace_ready: bool,
    pub workspace_directory: Option<DirectoryIdentity>,
    pub device_control_ready: bool,
    pub inventory: crate::inventory::InventoryStatus,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "result",
    content = "data",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum ResponseBody {
    RecordingSources {
        catalogue: ProfileId,
        count: u16,
    },
    RecordingSource {
        catalogue: ProfileId,
        offset: u16,
        source: crate::recording::RecordingSource,
    },
    RecordingStarted {
        recording: ProfileId,
    },
    RecordingStatus(crate::recording::RecordingStatus),
    RecordingSteps {
        recording: ProfileId,
        offset: u32,
        total: u32,
        steps: Vec<crate::workspace::MacroStep>,
    },
    RecordingCancelled {},
    InventoryReadStarted {
        transfer: ProfileId,
        status: crate::inventory::InventoryStatus,
    },
    InventoryEntry {
        transfer: ProfileId,
        offset: u32,
        entry: crate::inventory::HidEndpoint,
    },
    InventoryRefreshQueued {},
    Pong {
        instance: ProfileId,
    },
    Status(SessionStatus),
    ShutdownAccepted,
    WorkspaceEmpty,
    WorkspaceReadStarted {
        transfer: ProfileId,
        generation: u64,
        length: u32,
    },
    WorkspaceWriteStarted {
        transfer: ProfileId,
        length: u32,
    },
    WorkspaceChunk {
        transfer: ProfileId,
        offset: u32,
        bytes: Vec<u8>,
    },
    WorkspaceOffset {
        transfer: ProfileId,
        next_offset: u32,
    },
    WorkspaceSaved {
        generation: u64,
    },
    WorkspaceAborted,
    Error {
        code: ErrorCode,
        message: String,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    UnsupportedVersion,
    InvalidRequest,
    Unavailable,
    Busy,
    Conflict,
    Storage,
    Limit,
    Expired,
}
