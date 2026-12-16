pub use razinux_protocol::naga_pro::wired_effect_edit::{
    WheelTrialEffect, WiredEffectSnapshot, WiredWheelEffectTrial,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    Read {},
    Apply {
        baseline: WiredEffectSnapshot,
        effect: WheelTrialEffect,
    },
}

impl Request {
    pub fn is_valid(&self) -> bool {
        match self {
            Self::Read {} => true,
            Self::Apply { baseline, effect } => {
                WiredWheelEffectTrial::new(baseline, *effect).is_ok()
            }
        }
    }

    pub fn accepts(&self, outcome: &Outcome) -> bool {
        match (self, outcome) {
            (Self::Read {}, Outcome::Observed { snapshot }) => {
                WiredWheelEffectTrial::current(snapshot).is_ok()
            }
            (Self::Apply { baseline, effect }, Outcome::Verified { snapshot }) => {
                WiredWheelEffectTrial::new(baseline, *effect)
                    .is_ok_and(|plan| plan.confirms(snapshot))
            }
            (_, Outcome::BeforeWrite { message }) | (_, Outcome::Unconfirmed { message }) => {
                !message.is_empty() && message.chars().count() <= 256
            }
            (Self::Apply { .. }, Outcome::BaselineChanged {}) => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum Outcome {
    Observed { snapshot: WiredEffectSnapshot },
    Verified { snapshot: WiredEffectSnapshot },
    BeforeWrite { message: String },
    BaselineChanged {},
    Unconfirmed { message: String },
}
