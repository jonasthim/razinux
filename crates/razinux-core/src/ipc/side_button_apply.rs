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
        let assignment = SideButtonAssignment::from_report(selected, layer)?;
        if assignment == SideButtonAssignment::LeftClick
            && !observation.rows(layer).iter().any(|sample| {
                sample.button != button
                    && sample.requested_layer == layer
                    && SideButtonAssignment::from_report(&sample.report, layer)
                        == Some(SideButtonAssignment::LeftClick)
            })
        {
            return None;
        }
        Some(assignment)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        inventory::NAGA_PRO_WIRED_PID,
        ipc::{ButtonAssignmentReport, ButtonAssignmentSample},
    };

    #[test]
    fn editor_keeps_the_last_left_click_on_its_layer_read_only() {
        let observations = |backup_layer| {
            let buttons =
                NagaButtonObservation::buttons_for_context(NAGA_PRO_WIRED_PID, 4).unwrap();
            let samples = AssignmentLayer::READBACK_ORDER
                .into_iter()
                .flat_map(|requested_layer| {
                    buttons.iter().copied().map(move |button| {
                        let left_click = button == NagaButton::Side1
                            || (button == NagaButton::Primary && requested_layer == backup_layer);
                        ButtonAssignmentSample {
                            button,
                            requested_layer,
                            report: ButtonAssignmentReport {
                                reported_mode: requested_layer.selector(),
                                function_id: 1,
                                data_size: 1,
                                data: [if left_click { 1 } else { 2 }, 0, 0, 0, 0],
                            },
                        }
                    })
                })
                .collect();
            NagaButtonObservation {
                sideplate_status: 4,
                samples,
            }
        };
        let editable_assignment = |backup_layer| {
            let observation = observations(backup_layer);
            assert!(observation.is_valid_for(NAGA_PRO_WIRED_PID));
            SideButtonApplyDraft::observed_assignment(
                &observation,
                NagaButton::Side1,
                AssignmentLayer::Normal,
            )
        };
        assert_eq!(editable_assignment(AssignmentLayer::Hypershift), None);
        assert_eq!(
            editable_assignment(AssignmentLayer::Normal),
            Some(SideButtonAssignment::LeftClick)
        );
    }
}
