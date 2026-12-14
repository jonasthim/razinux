use super::{KeyboardEdition, KeyboardModel, SlotSelection};
use base64::{Engine as _, engine::general_purpose::STANDARD_NO_PAD};
use razinux_protocol::keyboard25::huntsman_actuation::{
    edit::RAPID_TRIGGER_SENSITIVITY, snapshot::SlotSnapshot,
};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU8;

const ROW_BYTES: usize = 10;
const MAX_SELECTORS: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ActuationDraft {
    pub observed: [u8; 32],
    pub edition: KeyboardEdition,
    pub selector: u8,
    pub actuation: u16,
    pub release: u16,
}

impl ActuationDraft {
    pub(super) fn validate(&self, selection: &SlotSelection) -> Result<(), String> {
        validate_analog_key(selection, self.edition, self.selector)?;
        if self.actuation < 1638 || self.release < 256 || self.release > self.actuation {
            return Err("Actuation and release thresholds are outside the lab range".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RapidTriggerDraft {
    pub observed: [u8; 32],
    pub edition: KeyboardEdition,
    pub selector: u8,
    pub enabled: bool,
    pub up_sensitivity: u16,
    pub down_sensitivity: u16,
}

impl RapidTriggerDraft {
    pub(super) fn validate(&self, selection: &SlotSelection) -> Result<(), String> {
        validate_analog_key(selection, self.edition, self.selector)?;
        if !RAPID_TRIGGER_SENSITIVITY.contains(&self.up_sensitivity)
            || !RAPID_TRIGGER_SENSITIVITY.contains(&self.down_sensitivity)
        {
            return Err("Rapid Trigger sensitivities are outside the lab range".into());
        }
        Ok(())
    }
}

fn validate_analog_key(
    selection: &SlotSelection,
    edition: KeyboardEdition,
    selector: u8,
) -> Result<(), String> {
    let SlotSelection::Reported(selection) = selection else {
        return Err("Analog edits require a reported keyboard layout".into());
    };
    if selection.model == KeyboardModel::HuntsmanV3Pro
        && selection
            .model
            .key_catalogue(edition.keyboard_layout)
            .is_some_and(|catalogue| catalogue.keys.iter().any(|key| key.selector == selector))
    {
        Ok(())
    } else {
        Err("Analog edits require a mapped Huntsman V3 Pro key".into())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnalogKey {
    pub selector: u8,
    pub actuation: u16,
    pub release: u16,
    pub rapid_trigger_enabled: u8,
    pub up_sensitivity: u16,
    pub down_sensitivity: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnalogObservation {
    pub slot: NonZeroU8,
    pub edition: KeyboardEdition,
    pub observed: [u8; 32],
    // Fixed-width rows keep a complete layout within the worker message limit.
    settings: String,
}

impl AnalogObservation {
    pub fn from_snapshot(
        edition: KeyboardEdition,
        snapshot: &SlotSnapshot,
        make_digest: impl FnOnce(&[u8]) -> [u8; 32],
    ) -> Option<Self> {
        let slot = snapshot.metadata.slot();
        let plan = KeyboardModel::HuntsmanV3Pro.slot_read(edition.keyboard_layout, slot)?;
        let expected = || plan.button_ids.iter().copied();
        if !snapshot
            .actuation
            .iter()
            .map(|row| row.selector)
            .eq(expected())
            || !snapshot
                .rapid_trigger
                .iter()
                .map(|row| row.selector)
                .eq(expected())
        {
            return None;
        }
        let mut bytes = Vec::with_capacity(plan.button_ids.len() * ROW_BYTES);
        for (actuation, rapid) in snapshot.actuation.iter().zip(&snapshot.rapid_trigger) {
            bytes.push(actuation.selector);
            bytes.extend(actuation.actuation.to_be_bytes());
            bytes.extend(actuation.release.to_be_bytes());
            bytes.push(rapid.enabled);
            bytes.extend(rapid.up_sensitivity.to_be_bytes());
            bytes.extend(rapid.down_sensitivity.to_be_bytes());
        }
        Some(Self {
            slot,
            edition,
            observed: make_digest(&bytes),
            settings: STANDARD_NO_PAD.encode(bytes),
        })
    }

    pub fn rows(&self) -> Option<Vec<AnalogKey>> {
        if self.settings.len() > (MAX_SELECTORS * ROW_BYTES * 4).div_ceil(3) {
            return None;
        }
        let bytes = STANDARD_NO_PAD.decode(&self.settings).ok()?;
        let (rows, extra) = bytes.as_chunks::<ROW_BYTES>();
        extra.is_empty().then_some(())?;
        Some(
            rows.iter()
                .map(
                    |&[
                        selector,
                        act_h,
                        act_l,
                        rel_h,
                        rel_l,
                        enabled,
                        up_h,
                        up_l,
                        down_h,
                        down_l,
                    ]| AnalogKey {
                        selector,
                        actuation: u16::from_be_bytes([act_h, act_l]),
                        release: u16::from_be_bytes([rel_h, rel_l]),
                        rapid_trigger_enabled: enabled,
                        up_sensitivity: u16::from_be_bytes([up_h, up_l]),
                        down_sensitivity: u16::from_be_bytes([down_h, down_l]),
                    },
                )
                .collect(),
        )
    }

    pub(super) fn edited_key(
        &self,
        selection: &SlotSelection,
        edition: KeyboardEdition,
        baseline: [u8; 32],
        selector: u8,
    ) -> Option<AnalogKey> {
        if self.edition != edition || self.observed == baseline {
            return None;
        }
        self.selected_rows(selection)?
            .into_iter()
            .find(|row| row.selector == selector)
    }

    pub(super) fn selected_rows(&self, selection: &SlotSelection) -> Option<Vec<AnalogKey>> {
        let SlotSelection::Reported(selection) = selection else {
            return None;
        };
        if selection.model != KeyboardModel::HuntsmanV3Pro || selection.slot != self.slot {
            return None;
        }
        let plan = selection
            .model
            .slot_read(self.edition.keyboard_layout, self.slot)?;
        let rows = self.rows()?;
        rows.iter()
            .map(|row| row.selector)
            .eq(plan.button_ids.iter().copied())
            .then_some(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipc::keyboard_slot::{Action, Outcome, ReportedSelection, Request};

    #[test]
    fn complete_layout_observation_preserves_raw_settings_and_rejects_mismatches() {
        let slot = NonZeroU8::new(3).unwrap();
        let edition = KeyboardEdition {
            keyboard_layout: 7,
            edition: 9,
            firmware_id: 42,
        };
        let plan = KeyboardModel::HuntsmanV3Pro
            .slot_read(edition.keyboard_layout, slot)
            .unwrap();
        let mut bytes = Vec::new();
        for &id in plan.button_ids {
            bytes.extend([id, 0x12, 0x34, 0x56, 0x78, 0x7f, 0x9a, 0xbc, 0xde, 0xf0]);
        }
        let observation = AnalogObservation {
            slot,
            edition,
            observed: [9; 32],
            settings: STANDARD_NO_PAD.encode(&bytes),
        };
        let mut request = Request {
            selection: SlotSelection::Reported(ReportedSelection {
                model: KeyboardModel::HuntsmanV3Pro,
                slot,
            }),
            action: Action::ReadAnalog,
        };
        assert!(request.validate().is_ok());
        assert!(!request.is_apply());
        let outcome = |analog: &AnalogObservation| Outcome::ReadAnalog {
            analog: analog.clone(),
        };
        let reply = serde_json::to_vec(&outcome(&observation)).unwrap();
        assert!(reply.len() < 4096);
        assert!(
            serde_json::from_slice::<Outcome>(&reply)
                .unwrap()
                .matches_request(&request)
        );
        assert_eq!(
            observation.rows().unwrap()[0],
            AnalogKey {
                selector: plan.button_ids[0],
                actuation: 0x1234,
                release: 0x5678,
                rapid_trigger_enabled: 0x7f,
                up_sensitivity: 0x9abc,
                down_sensitivity: 0xdef0,
            }
        );

        let mut wrong_slot = observation.clone();
        wrong_slot.slot = NonZeroU8::new(4).unwrap();
        assert!(!outcome(&wrong_slot).matches_request(&request));
        let mut wrong_layout = observation.clone();
        wrong_layout.edition.keyboard_layout = 1;
        assert!(!outcome(&wrong_layout).matches_request(&request));
        let mut partial = observation.clone();
        partial.settings = STANDARD_NO_PAD.encode(&bytes[..bytes.len() - ROW_BYTES]);
        assert!(!outcome(&partial).matches_request(&request));
        bytes[ROW_BYTES] = bytes[0];
        let wrong_selector = AnalogObservation {
            settings: STANDARD_NO_PAD.encode(&bytes),
            ..observation.clone()
        };
        assert!(!outcome(&wrong_selector).matches_request(&request));

        let mut applied = observation.clone();
        let selector = plan.button_ids[0];
        let mut applied_bytes = STANDARD_NO_PAD.decode(&applied.settings).unwrap();
        applied_bytes[1..5].copy_from_slice(&[0x56, 0x78, 0x12, 0x34]);
        applied.settings = STANDARD_NO_PAD.encode(applied_bytes);
        applied.observed = [10; 32];
        let draft = ActuationDraft {
            observed: observation.observed,
            edition,
            selector,
            actuation: 0x5678,
            release: 0x1234,
        };
        request.action = Action::ApplyActuation {
            draft: draft.clone(),
        };
        assert!(request.is_apply());
        assert!(request.validate().is_ok());
        assert!(Outcome::StaleBaseline.matches_request(&request));
        let result = |analog: &AnalogObservation| Outcome::ActuationApplied {
            analog: analog.clone(),
        };
        assert!(result(&applied).matches_request(&request));
        assert!(!result(&observation).matches_request(&request));
        applied.observed = observation.observed;
        assert!(!result(&applied).matches_request(&request));
        request.action = Action::ApplyActuation {
            draft: ActuationDraft {
                release: u16::MAX,
                ..draft
            },
        };
        assert!(request.validate().is_err());

        let rapid = RapidTriggerDraft {
            observed: observation.observed,
            edition,
            selector,
            enabled: true,
            up_sensitivity: 4914,
            down_sensitivity: 6552,
        };
        request.action = Action::ApplyRapidTrigger {
            draft: rapid.clone(),
        };
        assert!(request.is_apply());
        assert!(request.validate().is_ok());
        assert!(
            Outcome::Unconfirmed {
                message: "Second acknowledgement missing".into()
            }
            .matches_request(&request)
        );
        let mut rapid_bytes = STANDARD_NO_PAD.decode(&observation.settings).unwrap();
        rapid_bytes[5..10].copy_from_slice(&[1, 0x13, 0x32, 0x19, 0x98]);
        let mut rapid_observation = AnalogObservation {
            settings: STANDARD_NO_PAD.encode(&rapid_bytes),
            observed: [11; 32],
            ..observation.clone()
        };
        let rapid_applied = |analog: &AnalogObservation| Outcome::RapidTriggerApplied {
            analog: analog.clone(),
        };
        assert!(rapid_applied(&rapid_observation).matches_request(&request));
        rapid_bytes[9] = 0x97;
        rapid_observation.settings = STANDARD_NO_PAD.encode(&rapid_bytes);
        assert!(!rapid_applied(&rapid_observation).matches_request(&request));
        request.action = Action::ApplyRapidTrigger {
            draft: RapidTriggerDraft {
                up_sensitivity: 0,
                ..rapid
            },
        };
        assert!(request.validate().is_err());

        request.action = Action::Read;
        assert!(!outcome(&observation).matches_request(&request));
        request.action = Action::ReadAnalog;
        request.selection = SlotSelection::Reported(ReportedSelection {
            model: KeyboardModel::BlackWidowV4,
            slot,
        });
        assert!(request.validate().is_err());
        assert!(!outcome(&observation).matches_request(&request));
    }
}
