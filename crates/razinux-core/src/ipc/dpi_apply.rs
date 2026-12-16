use super::DpiStageBank;
use crate::device::Range;
use razinux_protocol::naga_pro::stages;
#[cfg(feature = "viper-dpi-write-lab")]
use razinux_protocol::naga_pro::viper_stage_edit::{self, ViperStageEdit};
#[cfg(feature = "naga-dpi-wired")]
use razinux_protocol::naga_pro::wired_edit::WiredActiveStageEdit;
use razinux_protocol::naga_pro::wired_edit::{PlanError, WiredStageEdit};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DpiApplyDraft {
    pub baseline: DpiStageBank,
    pub change: DpiApplyChange,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DpiApplyChange {
    ActiveStage {
        dpi: u16,
    },
    StageBank {
        active: usize,
        stages: Vec<[u16; 2]>,
    },
    #[cfg(feature = "viper-dpi-write-lab")]
    ViperStageBank {
        levels: [u16; 5],
    },
}

/// Capability advertised by the resident for one resolved mouse connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DpiApplyScope {
    NagaUsbLab,
    #[cfg(feature = "naga-dpi-wired")]
    NagaWiredActiveStage,
    #[cfg(feature = "viper-dpi-write-lab")]
    ViperUsbLab,
}

impl DpiApplyScope {
    pub const fn range(self) -> Range {
        match self {
            Self::NagaUsbLab => DpiApplyDraft::NAGA_RANGE,
            #[cfg(feature = "naga-dpi-wired")]
            Self::NagaWiredActiveStage => DpiApplyDraft::NAGA_RANGE,
            #[cfg(feature = "viper-dpi-write-lab")]
            Self::ViperUsbLab => DpiApplyDraft::VIPER_RANGE,
        }
    }
}

impl DpiApplyDraft {
    pub const NAGA_RANGE: Range = Range {
        min: stages::DPI_MIN,
        max: stages::DPI_MAX,
        step: stages::DPI_STEP,
    };

    #[cfg(feature = "naga-dpi-wired")]
    pub fn supports_wired_dpi_baseline(bank: &DpiStageBank) -> bool {
        WiredActiveStageEdit::supports_baseline(bank)
    }

    #[cfg(feature = "naga-dpi-wired")]
    pub fn wired_dpi_plan(&self) -> Result<WiredActiveStageEdit, PlanError> {
        let DpiApplyChange::ActiveStage { dpi } = self.change else {
            return Err(PlanError::UnsupportedBank);
        };
        WiredActiveStageEdit::new(&self.baseline, dpi)
    }

    #[cfg(feature = "viper-dpi-write-lab")]
    pub const VIPER_RANGE: Range = Range {
        min: viper_stage_edit::DPI_MIN,
        max: viper_stage_edit::DPI_MAX,
        step: viper_stage_edit::DPI_STEP,
    };

    #[cfg(feature = "viper-dpi-write-lab")]
    pub fn supports_viper_baseline(bank: &DpiStageBank) -> bool {
        ViperStageEdit::supports_baseline(bank)
    }

    pub fn supports_baseline(bank: &DpiStageBank) -> bool {
        WiredStageEdit::supports_baseline(bank)
    }

    pub fn plan(&self) -> Result<WiredStageEdit, PlanError> {
        match &self.change {
            DpiApplyChange::ActiveStage { dpi } => WiredStageEdit::new(&self.baseline, *dpi),
            DpiApplyChange::StageBank { active, stages } => {
                WiredStageEdit::replace_bank(&self.baseline, *active, stages)
            }
            #[cfg(feature = "viper-dpi-write-lab")]
            DpiApplyChange::ViperStageBank { .. } => Err(PlanError::UnsupportedBank),
        }
    }

    #[cfg(feature = "viper-dpi-write-lab")]
    pub fn viper_plan(&self) -> Result<ViperStageEdit, PlanError> {
        match self.change {
            DpiApplyChange::ViperStageBank { levels } => {
                ViperStageEdit::new(self.baseline.clone(), levels)
            }
            _ => Err(PlanError::UnsupportedBank),
        }
    }

    pub fn validate(&self) -> Result<(), PlanError> {
        #[cfg(feature = "viper-dpi-write-lab")]
        if matches!(self.change, DpiApplyChange::ViperStageBank { .. }) {
            return self.viper_plan().map(|_| ());
        }
        self.plan().map(|_| ())
    }

    pub fn accepts_outcome(&self, outcome: &DpiApplyOutcome) -> bool {
        match outcome {
            DpiApplyOutcome::Verified { bank } => {
                #[cfg(feature = "viper-dpi-write-lab")]
                if matches!(self.change, DpiApplyChange::ViperStageBank { .. }) {
                    return self
                        .viper_plan()
                        .is_ok_and(|plan| plan.verify_readback(bank).is_ok());
                }
                self.plan()
                    .is_ok_and(|plan| plan.verify_readback(bank).is_ok())
            }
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
