use super::NagaLightingObservation;
pub use razinux_protocol::naga_pro::wired_lighting_edit::{BrightnessSelection, BrightnessTarget};
use razinux_protocol::naga_pro::wired_lighting_edit::{PlanError, WiredBrightnessEdit};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrightnessDraft {
    pub baseline: NagaLightingObservation,
    pub selection: BrightnessSelection,
    pub percent: u8,
}

impl BrightnessDraft {
    pub const LAB_RANGE: crate::device::Range = crate::device::Range {
        min: 0,
        max: 100,
        step: 1,
    };

    #[cfg(feature = "naga-wired-brightness-trial")]
    pub const WIRED_WHEEL_TRIAL_RANGE: crate::device::Range = crate::device::Range {
        min: WiredBrightnessEdit::WIRED_WHEEL_TRIAL_PERCENT as u16,
        max: 75,
        step: 25,
    };

    #[cfg(feature = "naga-wired-brightness-trial")]
    pub fn wired_wheel_trial_edit(baseline: &NagaLightingObservation) -> Option<Self> {
        let edit = Self {
            baseline: baseline.clone(),
            selection: BrightnessSelection::Zone(std::num::NonZeroU8::MIN),
            percent: WiredBrightnessEdit::WIRED_WHEEL_TRIAL_PERCENT,
        };
        edit.plan(BrightnessTarget::NagaProWheelTrial).ok()?;
        Some(edit)
    }

    fn plan(&self, target: BrightnessTarget) -> Result<WiredBrightnessEdit, PlanError> {
        match (target, self.selection) {
            #[cfg(feature = "naga-wired-brightness-trial")]
            (BrightnessTarget::NagaProWheelTrial, BrightnessSelection::Zone(region)) => {
                WiredBrightnessEdit::new_wired_wheel_trial(&self.baseline, region, self.percent)
            }
            (BrightnessTarget::NagaPro, BrightnessSelection::AllZones) => {
                WiredBrightnessEdit::new_all_zones(&self.baseline, self.percent)
            }
            (BrightnessTarget::NagaPro, BrightnessSelection::Zone(region)) => {
                WiredBrightnessEdit::new(&self.baseline, region, self.percent)
            }
            (BrightnessTarget::NagaProReceiver, BrightnessSelection::Zone(region)) => {
                WiredBrightnessEdit::new_receiver(&self.baseline, region, self.percent)
            }
            #[cfg(feature = "viper-lighting-write-lab")]
            (BrightnessTarget::ViperMini, BrightnessSelection::Zone(region)) => {
                let [sample] = self.baseline.samples.as_slice() else {
                    return Err(PlanError::InvalidObservation);
                };
                if sample.region.id != region {
                    return Err(PlanError::UnknownRegion);
                }
                let plan = WiredBrightnessEdit::new_viper_mini(sample.raw, self.percent)?;
                if plan.baseline() != &self.baseline {
                    return Err(PlanError::InvalidObservation);
                }
                Ok(plan)
            }
            _ => Err(PlanError::InvalidObservation),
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
    #[cfg(feature = "naga-wired-brightness-trial")]
    pub fn wired_wheel_trial_restore(applied: &NagaLightingObservation) -> Option<Self> {
        let mut baseline = applied.clone();
        baseline.samples.first_mut()?.raw = 191;
        let draft = Self::Restore {
            edit: BrightnessDraft::wired_wheel_trial_edit(&baseline)?,
            applied: applied.clone(),
        };
        draft.plan(BrightnessTarget::NagaProWheelTrial).ok()?;
        Some(draft)
    }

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
