use super::NagaLightingObservation;
pub use razinux_protocol::naga_pro::wired_lighting_edit::BrightnessTarget;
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

    fn plan(&self, target: BrightnessTarget) -> Result<WiredBrightnessEdit, PlanError> {
        match target {
            BrightnessTarget::NagaPro => {
                WiredBrightnessEdit::new(&self.baseline, self.region, self.percent)
            }
            BrightnessTarget::NagaProReceiver => {
                WiredBrightnessEdit::new_receiver(&self.baseline, self.region, self.percent)
            }
            #[cfg(feature = "viper-lighting-write-lab")]
            BrightnessTarget::ViperMini => {
                let [sample] = self.baseline.samples.as_slice() else {
                    return Err(PlanError::InvalidObservation);
                };
                if sample.region.id != self.region {
                    return Err(PlanError::UnknownRegion);
                }
                let plan = WiredBrightnessEdit::new_viper_mini(sample.raw, self.percent)?;
                if plan.baseline() != &self.baseline {
                    return Err(PlanError::InvalidObservation);
                }
                Ok(plan)
            }
            #[cfg(not(feature = "viper-lighting-write-lab"))]
            BrightnessTarget::ViperMini => Err(PlanError::InvalidObservation),
        }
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
    pub fn plan(&self, target: BrightnessTarget) -> Result<WiredBrightnessEdit, PlanError> {
        match self {
            Self::Set { edit } => edit.plan(target),
            Self::Restore { edit, applied } => edit.plan(target)?.restoration(applied),
        }
    }

    pub fn accepts_outcome(
        &self,
        target: BrightnessTarget,
        outcome: &LightingApplyOutcome,
    ) -> bool {
        match outcome {
            LightingApplyOutcome::Verified { observation } => self
                .plan(target)
                .is_ok_and(|plan| plan.verifies(observation)),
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
