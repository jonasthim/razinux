use super::DpiStageBank;
use crate::device::Range;
use razinux_protocol::naga_pro::stages;
use razinux_protocol::naga_pro::wired_edit::{PlanError, WiredStageEdit};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DpiApplyDraft {
    pub baseline: DpiStageBank,
    pub dpi: u16,
}

impl DpiApplyDraft {
    pub const LAB_RANGE: Range = Range {
        min: stages::DPI_MIN,
        max: stages::DPI_MAX,
        step: stages::DPI_STEP,
    };

    pub fn supports_baseline(bank: &DpiStageBank) -> bool {
        WiredStageEdit::supports_baseline(bank)
    }

    pub fn plan(&self) -> Result<WiredStageEdit, PlanError> {
        WiredStageEdit::new(&self.baseline, self.dpi)
    }

    pub fn accepts_outcome(&self, outcome: &DpiApplyOutcome) -> bool {
        match outcome {
            DpiApplyOutcome::Verified { bank } => self
                .plan()
                .is_ok_and(|plan| plan.verify_readback(bank).is_ok()),
            DpiApplyOutcome::BeforeWrite { message } | DpiApplyOutcome::Unconfirmed { message } => {
                !message.is_empty() && message.chars().count() <= 256
            }
            DpiApplyOutcome::BaselineChanged {} => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum DpiApplyOutcome {
    Verified { bank: DpiStageBank },
    BeforeWrite { message: String },
    BaselineChanged {},
    Unconfirmed { message: String },
}
