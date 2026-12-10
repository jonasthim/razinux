//! Ephemeral recording metadata and progress, never durable or applied state.
use crate::ProfileId;
use serde::{Deserialize, Serialize};
pub const MAX_SOURCES: usize = 256;
pub const RECORDING_CHUNK_BYTES: usize = 8192;
pub const MAX_RECORDING_BYTES: usize = 16 * 1024 * 1024;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum StopTrigger {
    External {},
    Key { code: u16 },
}
impl StopTrigger {
    pub fn valid(self) -> bool {
        match self {
            Self::External {} => true,
            Self::Key { code } => (1..=0x2ff).contains(&code),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordingSource {
    pub id: ProfileId,
    pub path: Vec<u8>,
    pub name: Option<Vec<u8>>,
}
impl RecordingSource {
    pub fn valid(&self) -> bool {
        !self.id.is_nil()
            && !self.path.is_empty()
            && self.path.len() <= 512
            && self.path[0] == b'/'
            && !self.path.contains(&0)
            && self.name.as_ref().is_none_or(|n| n.len() <= 256)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordingPhase {
    Waiting,
    Recording,
    Stopping,
    Completed,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordingStatus {
    pub id: ProfileId,
    pub phase: RecordingPhase,
    pub steps: u32,
    /// Successfully consumed native reports, including reports filtered from
    /// macro intent. Admission and synthetic held releases do not add reports.
    pub reports: u64,
    pub stop: StopTrigger,
}
