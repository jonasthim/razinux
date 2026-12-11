use super::NagaLightingObservation;
use razinux_protocol::naga_pro::wired_lighting_edit::{PlanError, WiredBrightnessEdit};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU8;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrightnessDraft {
    pub baseline: NagaLightingObservation,
    pub region: NonZeroU8,
    pub percent: u8,
}

impl BrightnessDraft {
    pub const LAB_RANGE: crate::device::Range = crate::device::Range {
        min: 0,
        max: 100,
        step: 1,
    };

    fn plan(&self) -> Result<WiredBrightnessEdit, PlanError> {
        WiredBrightnessEdit::new(&self.baseline, self.region, self.percent)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "change", rename_all = "snake_case", deny_unknown_fields)]
pub enum LightingApplyDraft {
    Set {
        edit: BrightnessDraft,
    },
    Restore {
        edit: BrightnessDraft,
        applied: NagaLightingObservation,
    },
}

impl LightingApplyDraft {
    pub fn plan(&self) -> Result<WiredBrightnessEdit, PlanError> {
        match self {
            Self::Set { edit } => edit.plan(),
            Self::Restore { edit, applied } => edit.plan()?.restoration(applied),
        }
    }

    pub fn accepts_outcome(&self, outcome: &LightingApplyOutcome) -> bool {
        match outcome {
            LightingApplyOutcome::Verified { observation } => {
                self.plan().is_ok_and(|plan| plan.verifies(observation))
            }
            LightingApplyOutcome::BeforeWrite { message }
            | LightingApplyOutcome::Unconfirmed { message } => {
                !message.is_empty() && message.chars().count() <= 256
            }
            LightingApplyOutcome::BaselineChanged {} => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum LightingApplyOutcome {
    Verified {
        observation: NagaLightingObservation,
    },
    BeforeWrite {
        message: String,
    },
    BaselineChanged {},
    Unconfirmed {
        message: String,
    },
}
