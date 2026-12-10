//! Ephemeral recording metadata and progress, never durable or applied state.
use crate::ProfileId;
use serde::{Deserialize, Serialize};
pub const MAX_SOURCES: usize = 256;
pub const STEP_PAGE: usize = 64;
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
    Completed,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordingStatus {
    pub id: ProfileId,
    pub phase: RecordingPhase,
    pub steps: u32,
}
