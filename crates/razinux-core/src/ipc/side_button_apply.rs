use super::{AssignmentLayer, NagaButton, NagaButtonObservation};
use crate::inventory::UsbConnection;
use razinux_protocol::naga_pro::wired_side_button_edit::WiredSideButtonEdit;
pub use razinux_protocol::naga_pro::wired_side_button_edit::{
    SideButtonAssignment, SideButtonClick, SideButtonKey,
};
use serde::{Deserialize, Serialize};

/// Scope reported to the editor for an observed connection.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SideButtonApplyScope {
    #[default]
    ReadOnly,
    UsbLab,
    WiredTrial,
}

impl SideButtonApplyScope {
    pub fn for_connection(connection: &UsbConnection) -> Self {
        if !connection.supports_naga_button_read() {
            return Self::ReadOnly;
        }
        #[cfg(feature = "naga-side-button-write-lab")]
        if connection.is_naga_side_button_lab_connection() {
            return Self::UsbLab;
        }
        #[cfg(feature = "naga-side-button-wired-trial")]
        if connection.is_naga_side_button_wired_trial_connection() {
            return Self::WiredTrial;
        }
        Self::ReadOnly
    }

    pub fn permits(self, draft: SideButtonApplyDraft) -> bool {
        draft.plan().is_some_and(|plan| match self {
            Self::ReadOnly => false,
            Self::UsbLab => true,
            Self::WiredTrial => plan.supports_wired_base_key_edit(),
        })
    }

    pub fn observed_assignment(
        self,
        observation: &NagaButtonObservation,
        button: NagaButton,
        layer: AssignmentLayer,
    ) -> Option<SideButtonAssignment> {
        match (self, layer) {
            (Self::UsbLab, _) => {
                SideButtonApplyDraft::observed_assignment(observation, button, layer)
            }
            (Self::WiredTrial, AssignmentLayer::Normal) => {
                let banks = observation.verified_shared_wired_reports(button)?;
                let mut normal = banks[usize::from(layer.selector())].clone();
                // The verified bank selects the assignment. The mode byte is shared.
                normal.reported_mode = layer.selector();
                let assignment = SideButtonAssignment::from_report(&normal, layer)?;
                matches!(assignment, SideButtonAssignment::Key(_)).then_some(assignment)
            }
            _ => None,
        }
    }
}

/// One staged side-button assignment.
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
        if button == NagaButton::Side6
            && let Some(reports) = observation.verified_shared_wired_reports(button)
        {
            // Decode with the verified bank selector while retaining the raw mode in the readout.
            let mut selected = reports[usize::from(layer.selector())].clone();
            selected.reported_mode = layer.selector();
            let assignment = SideButtonAssignment::from_report(&selected, layer)?;
            if assignment.click() == Some(SideButtonClick::Left)
                && !observation.rows(layer).iter().any(|sample| {
                    sample.button != button
                        && observation.bank_verified.contains(&sample.button)
                        && sample.report.function_id == 1
                        && sample.report.data_size == 1
                        && sample.report.data == [1, 0, 0, 0, 0]
                })
            {
                return None;
            }
            return (matches!(assignment, SideButtonAssignment::Key(_))
                || assignment.click().is_some())
            .then_some(assignment);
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
        if assignment.click() == Some(SideButtonClick::Left)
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
        inventory::{NAGA_PRO_RECEIVER_PID, NAGA_PRO_WIRED_PID},
        ipc::{ButtonAssignmentReport, ButtonAssignmentSample},
    };

    #[test]
    fn shared_mode_needs_verified_banks_to_expose_plain_keys() {
        let buttons = NagaButtonObservation::buttons_for_context(NAGA_PRO_WIRED_PID, 4).unwrap();
        let samples = AssignmentLayer::READBACK_ORDER
            .into_iter()
            .flat_map(|requested_layer| {
                buttons.iter().copied().map(move |button| {
                    let key = match requested_layer {
                        AssignmentLayer::Normal => SideButtonKey::Six,
                        AssignmentLayer::Hypershift => SideButtonKey::Seven,
                    };
                    ButtonAssignmentSample {
                        button,
                        requested_layer,
                        report: ButtonAssignmentReport {
                            reported_mode: 1,
                            function_id: 2,
                            data_size: 2,
                            data: [0, key as u8, 0, 0, 0],
                        },
                    }
                })
            })
            .collect();
        let mut observation = NagaButtonObservation {
            sideplate_status: 4,
            samples,
            bank_verified: Vec::new(),
            wheel_banks: None,
            profile_button_rows: None,
        };
        let observed = SideButtonApplyDraft::observed_assignment;
        let base = AssignmentLayer::Normal;
        let second = AssignmentLayer::Hypershift;
        assert_eq!(observed(&observation, NagaButton::Side6, base), None);

        observation.bank_verified.push(NagaButton::Side6);
        assert!(observation.is_valid_for(NAGA_PRO_WIRED_PID));
        assert!(!observation.is_valid_for(NAGA_PRO_RECEIVER_PID));
        assert_eq!(observed(&observation, NagaButton::Side5, base), None);
        let wired = SideButtonApplyScope::WiredTrial;
        assert_eq!(
            wired.observed_assignment(&observation, NagaButton::Side5, base),
            None
        );
        observation.bank_verified.push(NagaButton::Side5);
        assert_eq!(
            wired.observed_assignment(&observation, NagaButton::Side5, base),
            Some(SideButtonKey::Six.into()),
        );
        assert_eq!(
            wired.observed_assignment(&observation, NagaButton::Side5, second),
            None
        );
        assert_eq!(
            observed(&observation, NagaButton::Side6, base),
            Some(SideButtonKey::Six.into())
        );
        assert_eq!(
            observed(&observation, NagaButton::Side6, second),
            Some(SideButtonKey::Seven.into())
        );

        let second_row = observation
            .samples
            .iter_mut()
            .find(|row| row.button == NagaButton::Side6 && row.requested_layer == second)
            .unwrap();
        second_row.report.data[0] = 2;
        assert_eq!(observed(&observation, NagaButton::Side6, second), None);
    }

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
                bank_verified: Vec::new(),
                wheel_banks: None,
                profile_button_rows: None,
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
