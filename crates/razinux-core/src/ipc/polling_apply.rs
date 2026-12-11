use super::PollingRate;
use razinux_protocol::naga_pro::wired_polling_edit::WiredPollingEdit;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PollingApplyDraft {
    pub baseline: PollingRate,
    pub target: PollingRate,
}

impl PollingApplyDraft {
    pub const LAB_RATES: [PollingRate; 3] =
        [PollingRate::Hz125, PollingRate::Hz500, PollingRate::Hz1000];

    pub fn plan(&self) -> Option<WiredPollingEdit> {
        WiredPollingEdit::new(self.baseline, self.target)
    }

    pub fn accepts_outcome(&self, outcome: &PollingApplyOutcome) -> bool {
        match outcome {
            PollingApplyOutcome::Verified { rate } => *rate == self.target && self.plan().is_some(),
            PollingApplyOutcome::BeforeWrite { message }
            | PollingApplyOutcome::Unconfirmed { message } => {
                !message.is_empty() && message.chars().count() <= 256
            }
            PollingApplyOutcome::BaselineChanged {} => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum PollingApplyOutcome {
    Verified { rate: PollingRate },
    BeforeWrite { message: String },
    BaselineChanged {},
    Unconfirmed { message: String },
}
