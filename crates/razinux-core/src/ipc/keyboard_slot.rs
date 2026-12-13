//! Lab request and readback shared by the resident and the private worker.
use base64::{Engine as _, engine::general_purpose::STANDARD_NO_PAD};
use razinux_protocol::keyboard25::onboard_edit::snapshot::{SlotRead, SlotSnapshot};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU8;

pub use razinux_protocol::keyboard25::onboard_edit::{
    Layer,
    snapshot::{ObservedAssignment, ReadStrategy, mapping::MappingLayout},
};

const ROW_BYTES: usize = 9;
const MAX_ROWS: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub selection: Selection,
    pub action: Action,
}

impl Request {
    pub fn is_apply(&self) -> bool {
        matches!(self.action, Action::Apply { .. })
    }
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
    Apply {
        observed: [u8; 32],
        layout: MappingLayout,
        key_id: u8,
        layer: Layer,
        usage: u8,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum Outcome {
    Read { slot: Observation },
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
    /// Ordered rows of key, layer, function, declared size and five bytes.
    assignments: String,
}

impl Outcome {
    pub fn matches_request(&self, request: &Request) -> bool {
        let observation = match (self, &request.action) {
            (Self::Read { slot }, Action::Read)
            | (Self::Applied { slot } | Self::RefusedUnchanged { slot }, Action::Apply { .. }) => {
                slot
            }
            (
                Self::StaleBaseline | Self::BeforeWrite { .. } | Self::Unconfirmed { .. },
                Action::Apply { .. },
            ) => return true,
            _ => return false,
        };
        observation.slot == request.selection.slot
            && observation.rows().is_some_and(|rows| {
                let expected = [
                    (&request.selection.ignored_normal, Layer::Normal),
                    (&request.selection.ignored_hypershift, Layer::Hypershift),
                ]
                .into_iter()
                .flat_map(|(ignored, layer)| {
                    request
                        .selection
                        .button_ids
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
