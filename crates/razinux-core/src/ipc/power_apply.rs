pub use razinux_protocol::naga_pro::wired_power_edit::PowerSetting;
use razinux_protocol::naga_pro::wired_power_edit::WiredPowerEdit;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "setting", rename_all = "snake_case", deny_unknown_fields)]
pub enum PowerApplyDraft {
    IdleTimeout {
        baseline_seconds: u16,
        target_minutes: u8,
        restore: bool,
    },
    CriticalThreshold {
        baseline_raw: u8,
        target_percent: u8,
        restore: bool,
    },
}

impl PowerApplyDraft {
    pub const IDLE_MINUTES: crate::device::Range = crate::device::Range {
        min: *WiredPowerEdit::IDLE_MINUTES.start() as u16,
        max: *WiredPowerEdit::IDLE_MINUTES.end() as u16,
        step: 1,
    };
    pub const THRESHOLD_PERCENT: crate::device::Range = crate::device::Range {
        min: *WiredPowerEdit::THRESHOLD_PERCENT.start() as u16,
        max: *WiredPowerEdit::THRESHOLD_PERCENT.end() as u16,
        step: WiredPowerEdit::THRESHOLD_STEP as u16,
    };

    pub fn plan(&self) -> Option<WiredPowerEdit> {
        let (edit, restore) = match *self {
            Self::IdleTimeout {
                baseline_seconds,
                target_minutes,
                restore,
            } => (
                WiredPowerEdit::idle_timeout(baseline_seconds, target_minutes)?,
                restore,
            ),
            Self::CriticalThreshold {
                baseline_raw,
                target_percent,
                restore,
            } => (
                WiredPowerEdit::critical_threshold(baseline_raw, target_percent)?,
                restore,
            ),
        };
        Some(if restore { edit.restoration() } else { edit })
    }

    pub fn accepts_outcome(&self, outcome: &PowerApplyOutcome) -> bool {
        match outcome {
            PowerApplyOutcome::Verified { value } => {
                self.plan().is_some_and(|edit| edit.target() == *value)
            }
            PowerApplyOutcome::BeforeWrite { message }
            | PowerApplyOutcome::Unconfirmed { message } => {
                !message.is_empty() && message.chars().count() <= 256
            }
            PowerApplyOutcome::BaselineChanged {} => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum PowerApplyOutcome {
    Verified { value: PowerSetting },
    BeforeWrite { message: String },
    BaselineChanged {},
    Unconfirmed { message: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_apply_checks_exact_readback_and_restores_the_original_byte() {
        let draft = PowerApplyDraft::CriticalThreshold {
            baseline_raw: 14,
            target_percent: 10,
            restore: true,
        };
        assert!(draft.accepts_outcome(&PowerApplyOutcome::Verified {
            value: PowerSetting::CriticalThreshold(14),
        }));
        assert!(!draft.accepts_outcome(&PowerApplyOutcome::Verified {
            value: PowerSetting::CriticalThreshold(13),
        }));
        assert!(!draft.accepts_outcome(&PowerApplyOutcome::Verified {
            value: PowerSetting::IdleTimeout(14),
        }));
    }
}
