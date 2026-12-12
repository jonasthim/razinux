use razinux_protocol::naga_pro::wired_onboard_profile::WiredOnboardProfileSelection;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OnboardApplyDraft {
    pub baseline: u8,
    pub target: u8,
}

impl OnboardApplyDraft {
    pub fn plan(&self) -> Option<WiredOnboardProfileSelection> {
        WiredOnboardProfileSelection::new(self.baseline, self.target)
    }

    pub fn accepts_outcome(&self, outcome: &OnboardApplyOutcome) -> bool {
        match outcome {
            OnboardApplyOutcome::Verified { active_id } => {
                *active_id == self.target && self.plan().is_some()
            }
            OnboardApplyOutcome::BeforeWrite { message }
            | OnboardApplyOutcome::Unconfirmed { message } => {
                !message.is_empty() && message.chars().count() <= 256
            }
            OnboardApplyOutcome::BaselineChanged {} => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum OnboardApplyOutcome {
    Verified { active_id: u8 },
    BeforeWrite { message: String },
    BaselineChanged {},
    Unconfirmed { message: String },
}
