//! Lab request and readback shared by the resident and the private worker.
use base64::{Engine as _, engine::general_purpose::STANDARD_NO_PAD};
use razinux_protocol::keyboard25::onboard_edit::snapshot::{SlotRead, SlotSnapshot};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU8;

pub use razinux_protocol::keyboard25::onboard_edit::{
    Layer,
    snapshot::{ObservedAssignment, ReadStrategy, mapping::MappingLayout},
};

pub use razinux_protocol::keyboard25::layout::{CatalogueKey, KeyboardEdition, KeyboardModel};

mod analog;
mod snap_tap;
pub use analog::{ActuationDraft, AnalogKey, AnalogObservation, RapidTriggerDraft};
pub use snap_tap::{SnapTapDraft, SnapTapObservation, SnapTapSettings};

const ROW_BYTES: usize = 9;
const MAX_ROWS: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub selection: SlotSelection,
    pub action: Action,
}

impl Request {
    pub fn validate(&self) -> Result<(), String> {
        match (&self.selection, &self.action) {
            (SlotSelection::Reported(selection), Action::ReadAnalog)
                if selection.model == KeyboardModel::HuntsmanV3Pro =>
            {
                Ok(())
            }
            (_, Action::ReadAnalog) => {
                Err("Analog settings require a reported Huntsman V3 Pro layout".into())
            }
            (selection, Action::ApplyActuation { draft }) => draft.validate(selection),
            (selection, Action::ApplyRapidTrigger { draft }) => draft.validate(selection),
            (selection, Action::ReadSnapTap) => snap_tap::validate_selection(selection, None),
            (selection, Action::ApplySnapTap { draft }) => {
                snap_tap::validate_selection(selection, Some(draft.edition))
            }
            (
                SlotSelection::Explicit(_),
                Action::Apply {
                    edition: Some(_), ..
                },
            ) => Err("An explicit keyboard layout cannot carry an edition report".into()),
            (SlotSelection::Explicit(_), Action::Apply { layout: None, .. }) => {
                Err("An explicit keyboard selection requires mapping templates".into())
            }
            (SlotSelection::Explicit(selection), _) => selection.plan().map(|_| ()),
            (SlotSelection::Reported(selection), Action::Apply { edition, .. }) => edition
                .and_then(|report| selection.model.key_catalogue(report.keyboard_layout))
                .map(|_| ())
                .ok_or_else(|| {
                    "Applying a reported keyboard layout requires a supported observed edition"
                        .into()
                }),
            (SlotSelection::Reported(_), Action::Read) => Ok(()),
        }
    }

    pub fn is_apply(&self) -> bool {
        matches!(
            self.action,
            Action::Apply { .. }
                | Action::ApplyActuation { .. }
                | Action::ApplyRapidTrigger { .. }
                | Action::ApplySnapTap { .. }
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum SlotSelection {
    Explicit(Selection),
    Reported(ReportedSelection),
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReportedSelection {
    pub model: KeyboardModel,
    pub slot: NonZeroU8,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub slot: NonZeroU8,
    pub strategy: ReadStrategy,
    pub button_ids: Vec<u8>,
    pub ignored_normal: Vec<u8>,
    pub ignored_hypershift: Vec<u8>,
}

impl Selection {
    fn row_count(&self) -> usize {
        [&self.ignored_normal, &self.ignored_hypershift]
            .into_iter()
            .map(|ignored| {
                self.button_ids
                    .iter()
                    .filter(|id| !ignored.contains(id))
                    .count()
            })
            .sum()
    }

    pub fn plan(&self) -> Result<SlotRead<'_>, String> {
        let mut seen = [false; 256];
        seen[0] = true;
        if self.button_ids.len() > 255
            || self.ignored_normal.len() > 255
            || self.ignored_hypershift.len() > 255
            || !(1..=MAX_ROWS).contains(&self.row_count())
            || self
                .button_ids
                .iter()
                .any(|&id| std::mem::replace(&mut seen[usize::from(id)], true))
        {
            return Err("Keyboard slot layout exceeds the worker observation limit".into());
        }
        Ok(SlotRead {
            slot: self.slot,
            strategy: self.strategy,
            button_ids: &self.button_ids,
            ignored_normal: &self.ignored_normal,
            ignored_hypershift: &self.ignored_hypershift,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Read,
    ReadAnalog,
    ReadSnapTap,
    ApplySnapTap {
        draft: SnapTapDraft,
    },
    ApplyActuation {
        draft: ActuationDraft,
    },
    ApplyRapidTrigger {
        draft: RapidTriggerDraft,
    },
    Apply {
        observed: [u8; 32],
        #[serde(default, skip_serializing_if = "Option::is_none")]
        edition: Option<KeyboardEdition>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<MappingLayout>,
        key_id: u8,
        layer: Layer,
        usage: u8,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum Outcome {
    Read { slot: Observation },
    ReadAnalog { analog: AnalogObservation },
    ReadSnapTap { snap_tap: SnapTapObservation },
    SnapTapApplied { snap_tap: SnapTapObservation },
    SnapTapUnchanged { snap_tap: SnapTapObservation },
    ActuationApplied { analog: AnalogObservation },
    RapidTriggerApplied { analog: AnalogObservation },
    Applied { slot: Observation },
    RefusedUnchanged { slot: Observation },
    StaleBaseline,
    BeforeWrite { message: String },
    Unconfirmed { message: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub slot: NonZeroU8,
    pub observed: [u8; 32],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edition: Option<KeyboardEdition>,
    /// Ordered rows of key, layer, function, declared size and five bytes.
    assignments: String,
}

impl Outcome {
    pub fn matches_request(&self, request: &Request) -> bool {
        let observation = match (self, &request.action) {
            (Self::ReadSnapTap { snap_tap }, Action::ReadSnapTap) => {
                return snap_tap.matches_selection(&request.selection);
            }
            (Self::SnapTapApplied { snap_tap }, Action::ApplySnapTap { draft }) => {
                return snap_tap.matches_draft(&request.selection, draft)
                    && snap_tap.observed != draft.observed;
            }
            (Self::SnapTapUnchanged { snap_tap }, Action::ApplySnapTap { draft }) => {
                return snap_tap.matches_draft(&request.selection, draft)
                    && snap_tap.observed == draft.observed;
            }
            (Self::ReadAnalog { analog }, Action::ReadAnalog) => {
                return analog.selected_rows(&request.selection).is_some();
            }
            (Self::ActuationApplied { analog }, Action::ApplyActuation { draft }) => {
                return analog
                    .edited_key(
                        &request.selection,
                        draft.edition,
                        draft.observed,
                        draft.selector,
                    )
                    .is_some_and(|row| {
                        row.actuation == draft.actuation && row.release == draft.release
                    });
            }
            (Self::RapidTriggerApplied { analog }, Action::ApplyRapidTrigger { draft }) => {
                return analog
                    .edited_key(
                        &request.selection,
                        draft.edition,
                        draft.observed,
                        draft.selector,
                    )
                    .is_some_and(|row| {
                        (
                            row.rapid_trigger_enabled,
                            row.up_sensitivity,
                            row.down_sensitivity,
                        ) == (
                            u8::from(draft.enabled),
                            draft.up_sensitivity,
                            draft.down_sensitivity,
                        )
                    });
            }
            (Self::Read { slot }, Action::Read)
            | (Self::Applied { slot } | Self::RefusedUnchanged { slot }, Action::Apply { .. }) => {
                slot
            }
            (
                Self::StaleBaseline | Self::BeforeWrite { .. } | Self::Unconfirmed { .. },
                Action::Apply { .. }
                | Action::ApplyActuation { .. }
                | Action::ApplyRapidTrigger { .. }
                | Action::ApplySnapTap { .. },
            ) => return true,
            _ => return false,
        };
        if let Action::Apply { edition, .. } = &request.action
            && observation.edition != *edition
        {
            return false;
        }
        let plan = match (&request.selection, observation.edition) {
            (SlotSelection::Explicit(selection), None) => selection.plan().ok(),
            (SlotSelection::Reported(selection), Some(edition)) => selection
                .model
                .slot_read(edition.keyboard_layout, selection.slot),
            _ => None,
        };
        let Some(plan) = plan else {
            return false;
        };
        observation.slot == plan.slot
            && observation.rows().is_some_and(|rows| {
                let expected = [
                    (plan.ignored_normal, Layer::Normal),
                    (plan.ignored_hypershift, Layer::Hypershift),
                ]
                .into_iter()
                .flat_map(|(ignored, layer)| {
                    plan.button_ids
                        .iter()
                        .filter(move |id| !ignored.contains(id))
                        .map(move |&id| (layer, id))
                });
                rows.iter().map(|row| (row.layer, row.key_id)).eq(expected)
                    && match (self, &request.action) {
                        (
                            Self::Applied { .. },
                            Action::Apply {
                                observed,
                                key_id,
                                layer,
                                usage,
                                ..
                            },
                        ) => {
                            observation.observed != *observed
                                && rows.iter().any(|row| {
                                    (
                                        row.key_id,
                                        row.layer,
                                        row.function_id,
                                        row.reported_size,
                                        row.data,
                                    ) == (*key_id, *layer, 2, 2, [0, *usage, 0, 0, 0])
                                })
                        }
                        (Self::RefusedUnchanged { .. }, Action::Apply { observed, .. }) => {
                            observation.observed == *observed
                        }
                        _ => true,
                    }
            })
    }
}

impl Observation {
    pub fn from_snapshot(
        snapshot: &SlotSnapshot,
        edition: Option<KeyboardEdition>,
        make_digest: impl FnOnce(&[u8]) -> [u8; 32],
    ) -> Self {
        let mut bytes = Vec::with_capacity(snapshot.assignments.len() * ROW_BYTES);
        for row in &snapshot.assignments {
            let layer = u8::from(row.layer == Layer::Hypershift);
            bytes.extend([row.key_id, layer, row.function_id, row.reported_size]);
            bytes.extend(row.data);
        }
        Self {
            slot: snapshot.metadata.slot(),
            observed: make_digest(&bytes),
            edition,
            assignments: STANDARD_NO_PAD.encode(bytes),
        }
    }

    pub fn rows(&self) -> Option<Vec<ObservedAssignment>> {
        if self.assignments.len() > MAX_ROWS * 12 {
            return None;
        }
        let bytes = STANDARD_NO_PAD.decode(&self.assignments).ok()?;
        let (rows, extra) = bytes.as_chunks::<ROW_BYTES>();
        extra.is_empty().then_some(())?;
        rows.iter()
            .map(|&[key_id, layer, function_id, reported_size, data @ ..]| {
                let layer = match layer {
                    0 => Layer::Normal,
                    1 => Layer::Hypershift,
                    _ => return None,
                };
                (key_id != 0).then_some(ObservedAssignment {
                    layer,
                    key_id,
                    function_id,
                    reported_size,
                    data,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reported_layout_reply_requires_its_exact_selectors_and_edition() {
        let selection = ReportedSelection {
            model: KeyboardModel::HuntsmanV3Pro,
            slot: NonZeroU8::new(3).unwrap(),
        };
        let request = Request {
            selection: SlotSelection::Reported(selection.clone()),
            action: Action::Read,
        };
        let plan = selection.model.slot_read(7, selection.slot).unwrap();
        let mut bytes = Vec::new();
        for (layer, ignored) in [plan.ignored_normal, plan.ignored_hypershift]
            .into_iter()
            .enumerate()
        {
            for id in plan.button_ids.iter().filter(|id| !ignored.contains(id)) {
                bytes.extend([*id, layer as u8, 2, 2, 0, 4, 0, 0, 0]);
            }
        }
        let mut observation = Observation {
            slot: selection.slot,
            observed: [4; 32],
            edition: Some(KeyboardEdition {
                keyboard_layout: 7,
                edition: 1,
                firmware_id: 10,
            }),
            assignments: STANDARD_NO_PAD.encode(&bytes),
        };
        let matches =
            |slot: &Observation| Outcome::Read { slot: slot.clone() }.matches_request(&request);
        assert!(matches(&observation));
        let apply = Request {
            selection: request.selection.clone(),
            action: Action::Apply {
                observed: observation.observed,
                edition: observation.edition,
                layout: Some(MappingLayout::default()),
                key_id: 31,
                layer: Layer::Normal,
                usage: 7,
            },
        };
        let refusal = |slot: &Observation| {
            Outcome::RefusedUnchanged { slot: slot.clone() }.matches_request(&apply)
        };
        assert!(apply.validate().is_ok());
        assert!(refusal(&observation));
        observation.edition.as_mut().unwrap().firmware_id = 11;
        assert!(matches(&observation));
        assert!(
            !refusal(&observation),
            "Apply requires the same full report"
        );
        observation.edition.as_mut().unwrap().keyboard_layout = 1;
        assert!(!matches(&observation), "stock layout cannot carry UK rows");
        observation.edition.as_mut().unwrap().keyboard_layout = 255;
        assert!(!matches(&observation), "unrecognised edition");
        observation.edition = None;
        assert!(!matches(&observation), "missing edition");
        observation.edition = Some(KeyboardEdition {
            keyboard_layout: 7,
            edition: 1,
            firmware_id: 10,
        });
        bytes[0] = 2;
        observation.assignments = STANDARD_NO_PAD.encode(&bytes);
        assert!(!matches(&observation), "duplicated selector");
        assert_eq!(
            serde_json::to_value(&request).unwrap()["selection"],
            json!({"model": "huntsman_v3_pro", "slot": 3}),
        );
    }

    #[test]
    fn catalogue_apply_requires_a_supported_reported_layout() {
        let request = |keyboard_layout| {
            serde_json::from_value::<Request>(json!({
                "selection": {"model": "huntsman_v3_pro", "slot": 3},
                "action": {
                    "operation": "apply", "observed": vec![4; 32],
                    "edition": {"keyboard_layout": keyboard_layout, "edition": 9, "firmware_id": 42},
                    "key_id": 31, "usage": 7, "layer": "normal"
                }
            })).unwrap()
        };
        assert!(request(1).validate().is_ok());
        assert!(request(7).validate().is_ok());
        assert!(request(255).validate().is_err());
    }

    #[test]
    fn reported_layout_request_cannot_supply_a_manual_plan() {
        for selection in [
            json!({"model": "huntsman_v3_pro", "slot": 0}),
            json!({"model": "generic_keyboard", "slot": 3}),
            json!({"model": "huntsman_v3_pro", "slot": 3, "button_ids": [1]}),
            json!({"model": "huntsman_v3_pro", "slot": 3, "strategy": "single",
                    "button_ids": [1], "ignored_normal": [], "ignored_hypershift": []}),
        ] {
            assert!(serde_json::from_value::<SlotSelection>(selection).is_err());
        }
    }
}
