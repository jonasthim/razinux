use crate::ProfileId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EqualizerRouteRequest {
    pub graph_cookie: u32,
    pub target_serial: u64,
    pub reference: Vec<u8>,
    pub gains: Vec<u8>,
}

impl EqualizerRouteRequest {
    pub fn is_valid(&self) -> bool {
        let local_path =
            |path: &[u8]| path.starts_with(b"/") && path.len() <= 4096 && !path.contains(&0);
        self.target_serial != 0 && local_path(&self.reference) && local_path(&self.gains)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum EqualizerRoutePhase {
    Starting,
    FilterLoaded,
    Stopping,
    Stopped,
    Failed { message: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EqualizerRouteStatus {
    pub job: ProfileId,
    pub graph_cookie: u32,
    pub target_serial: u64,
    pub phase: EqualizerRoutePhase,
}

impl EqualizerRouteStatus {
    pub fn is_valid(&self) -> bool {
        !self.job.is_nil()
            && self.target_serial != 0
            && match &self.phase {
                EqualizerRoutePhase::Failed { message } => {
                    !message.trim().is_empty()
                        && message.chars().count() <= 512
                        && !message.chars().any(char::is_control)
                }
                _ => true,
            }
    }
}
