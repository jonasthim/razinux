use super::{AssignmentLayer, NagaButton, NagaButtonObservation};
pub use razinux_protocol::naga_pro::wired_side_button_edit::SideButtonKey;
use razinux_protocol::naga_pro::wired_side_button_edit::WiredSideButtonEdit;
use serde::{Deserialize, Serialize};

/// One keyboard assignment for a side button on the simulated wired mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SideButtonApplyDraft {
    pub button: NagaButton,
    pub baseline: SideButtonKey,
    pub target: SideButtonKey,
}

impl SideButtonApplyDraft {
    pub fn observed_key(
        observation: &NagaButtonObservation,
        button: NagaButton,
    ) -> Option<SideButtonKey> {
        if WiredSideButtonEdit::sideplate_for(button)? != observation.sideplate_status {
            return None;
        }
        let report = |layer| {
            observation
                .rows(layer)
                .iter()
                .find(|sample| sample.button == button && sample.requested_layer == layer)
                .map(|sample| &sample.report)
        };
        let normal = report(AssignmentLayer::Normal)?;
        let alternate = report(AssignmentLayer::Hypershift)?;
        if alternate.reported_mode != AssignmentLayer::Hypershift.selector()
            || !alternate.is_valid()
        {
            return None;
        }
        SideButtonKey::from_normal_report(normal)
    }

    pub fn plan(self) -> Option<WiredSideButtonEdit> {
        WiredSideButtonEdit::new(self.button, self.baseline, self.target)
    }

    pub fn accepts_outcome(self, outcome: &SideButtonApplyOutcome) -> bool {
        match outcome {
            SideButtonApplyOutcome::Verified { button, key } => {
                self.button == *button && self.target == *key
            }
            SideButtonApplyOutcome::BeforeWrite { message }
            | SideButtonApplyOutcome::Unconfirmed { message } => {
                !message.is_empty() && message.chars().count() <= 256
            }
            SideButtonApplyOutcome::BaselineChanged {} => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum SideButtonApplyOutcome {
    Verified {
        button: NagaButton,
        key: SideButtonKey,
    },
    BeforeWrite {
        message: String,
    },
    BaselineChanged {},
    Unconfirmed {
        message: String,
    },
}
