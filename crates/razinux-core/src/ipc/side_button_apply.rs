use super::{AssignmentLayer, NagaButton, NagaButtonObservation};
use razinux_protocol::naga_pro::wired_side_button_edit::WiredSideButtonEdit;
pub use razinux_protocol::naga_pro::wired_side_button_edit::{SideButtonAssignment, SideButtonKey};
use serde::{Deserialize, Serialize};

/// One side-button assignment on the simulated wired mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SideButtonApplyDraft {
    pub button: NagaButton,
    pub layer: AssignmentLayer,
    pub baseline: SideButtonAssignment,
    pub target: SideButtonAssignment,
}

impl SideButtonApplyDraft {
    pub fn observed_assignment(
        observation: &NagaButtonObservation,
        button: NagaButton,
        layer: AssignmentLayer,
    ) -> Option<SideButtonAssignment> {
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
        if normal.reported_mode != AssignmentLayer::Normal.selector()
            || !normal.is_valid()
            || alternate.reported_mode != AssignmentLayer::Hypershift.selector()
            || !alternate.is_valid()
        {
            return None;
        }
        let selected = match layer {
            AssignmentLayer::Normal => normal,
            AssignmentLayer::Hypershift => alternate,
        };
        SideButtonAssignment::from_report(selected, layer)
    }

    pub fn plan(self) -> Option<WiredSideButtonEdit> {
        WiredSideButtonEdit::new(self.button, self.layer, self.baseline, self.target)
    }

    pub fn accepts_outcome(self, outcome: &SideButtonApplyOutcome) -> bool {
        match outcome {
            SideButtonApplyOutcome::Verified {
                button,
                layer,
                assignment,
            } => self.button == *button && self.layer == *layer && self.target == *assignment,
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
        layer: AssignmentLayer,
        assignment: SideButtonAssignment,
    },
    BeforeWrite {
        message: String,
    },
    BaselineChanged {},
    Unconfirmed {
        message: String,
    },
}
