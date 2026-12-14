use super::{KeyboardEdition, KeyboardModel, SlotSelection};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU8;

pub use razinux_protocol::keyboard25::huntsman_snap_tap::Settings as SnapTapSettings;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SnapTapDraft {
    pub observed: [u8; 32],
    pub edition: KeyboardEdition,
    pub settings: SnapTapSettings,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SnapTapObservation {
    pub slot: NonZeroU8,
    pub edition: KeyboardEdition,
    pub observed: [u8; 32],
    pub settings: SnapTapSettings,
}

pub(super) fn validate_selection(
    selection: &SlotSelection,
    edition: Option<KeyboardEdition>,
) -> Result<(), String> {
    let SlotSelection::Reported(selection) = selection else {
        return Err("Snap Tap requires a reported keyboard layout".into());
    };
    if selection.model != KeyboardModel::HuntsmanV3Pro {
        return Err("Snap Tap requires the Huntsman V3 Pro".into());
    }
    if edition.is_some_and(|edition| {
        selection
            .model
            .key_catalogue(edition.keyboard_layout)
            .is_none()
    }) {
        return Err("Snap Tap requires a mapped keyboard layout".into());
    }
    Ok(())
}

impl SnapTapObservation {
    pub(super) fn matches_draft(&self, selection: &SlotSelection, draft: &SnapTapDraft) -> bool {
        self.matches_selection(selection)
            && self.edition == draft.edition
            && self.settings == draft.settings
    }

    pub(super) fn matches_selection(&self, selection: &SlotSelection) -> bool {
        matches!(selection, SlotSelection::Reported(selection) if self.slot == selection.slot)
            && validate_selection(selection, Some(self.edition)).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipc::keyboard_slot::{Action, Outcome, ReportedSelection, Request};

    #[test]
    fn snap_tap_confirms_the_requested_slot_edition_and_ordered_pair() {
        let slot = 3.try_into().unwrap();
        let edition = KeyboardEdition {
            keyboard_layout: 7,
            edition: 9,
            firmware_id: 42,
        };
        let settings = SnapTapSettings {
            enabled: true,
            keys: [31, 33],
        };
        let draft = SnapTapDraft {
            edition,
            observed: [2; 32],
            settings,
        };
        let request = Request {
            selection: SlotSelection::Reported(ReportedSelection {
                model: KeyboardModel::HuntsmanV3Pro,
                slot,
            }),
            action: Action::ApplySnapTap {
                draft: draft.clone(),
            },
        };
        assert!(request.is_apply());
        assert!(request.validate().is_ok());
        let correct = SnapTapObservation {
            slot,
            edition,
            observed: [3; 32],
            settings,
        };
        let outcome = |snap_tap| Outcome::SnapTapApplied { snap_tap };
        assert!(outcome(correct.clone()).matches_request(&request));
        let same = SnapTapObservation {
            observed: draft.observed,
            ..correct.clone()
        };
        assert!(Outcome::SnapTapUnchanged { snap_tap: same }.matches_request(&request));
        assert!(
            !Outcome::SnapTapUnchanged {
                snap_tap: correct.clone()
            }
            .matches_request(&request)
        );
        assert!(
            !outcome(SnapTapObservation {
                settings: SnapTapSettings {
                    keys: [33, 31],
                    ..settings
                },
                ..correct.clone()
            })
            .matches_request(&request)
        );
        assert!(
            !outcome(SnapTapObservation {
                observed: draft.observed,
                ..correct.clone()
            })
            .matches_request(&request)
        );
        assert!(
            !outcome(SnapTapObservation {
                slot: 2.try_into().unwrap(),
                ..correct.clone()
            })
            .matches_request(&request)
        );
        assert!(
            !outcome(SnapTapObservation {
                edition: KeyboardEdition {
                    firmware_id: 43,
                    ..edition
                },
                ..correct
            })
            .matches_request(&request)
        );
        assert!(
            Outcome::Unconfirmed {
                message: "Readback mismatch".into()
            }
            .matches_request(&request)
        );
        let read = Request {
            action: Action::ReadSnapTap,
            ..request
        };
        assert!(!read.is_apply());
        let wrong_model = Request {
            selection: SlotSelection::Reported(ReportedSelection {
                model: KeyboardModel::BlackWidowV4,
                slot,
            }),
            ..read
        };
        assert!(wrong_model.validate().is_err());
    }
}
