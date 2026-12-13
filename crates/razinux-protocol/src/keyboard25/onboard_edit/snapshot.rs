//! Collect raw onboard assignments using an observed model and layout list.

use super::{KeyError, Layer, perform};
use crate::{
    frame25::Protocol25Encoder,
    keyboard25::{Assignment, Command, KeyPosition, Response, SingleAssignmentSize},
    profiles25::{ProfileMetadata, ProfileRead, hash_write},
};
use std::num::NonZeroU8;

const BATCH_SIZE: usize = 8;

pub mod mapping;
mod transaction;
pub use transaction::{SlotEditError, SlotEditOutcome, SlotEditResult, StagedSlotEdit};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadStrategy {
    Single,
    Batch,
}

pub struct SlotRead<'a> {
    pub slot: NonZeroU8,
    pub strategy: ReadStrategy,
    pub button_ids: &'a [u8],
    pub ignored_normal: &'a [u8],
    pub ignored_hypershift: &'a [u8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservedAssignment {
    pub layer: Layer,
    pub key_id: u8,
    pub function_id: u8,
    pub reported_size: u8,
    pub data: [u8; 5],
}

impl ObservedAssignment {
    pub fn plain_key_usage(&self) -> Option<u8> {
        let [0, usage, 0, 0, 0] = self.data else {
            return None;
        };
        (self.function_id == 2 && self.reported_size == 2).then_some(usage)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct SlotSnapshot {
    pub metadata: ProfileMetadata,
    pub button_ids: Vec<u8>,
    pub assignments: Vec<ObservedAssignment>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SlotReadError<E> {
    InvalidButtonList,
    MetadataBefore(hash_write::ExchangeError<E>),
    Assignment(KeyError<E>),
    UnexpectedSelectors,
    MetadataAfter(hash_write::ExchangeError<E>),
    MetadataChanged,
}

impl SlotRead<'_> {
    /// Read both assignment layers between full metadata reads. The caller
    /// must keep the same device generation and supply the matching layout
    /// list. The result retains unknown functions in raw form.
    pub fn read_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<SlotSnapshot, SlotReadError<E>> {
        let mut seen = [false; 256];
        seen[0] = true;
        if self.button_ids.is_empty()
            || self
                .button_ids
                .iter()
                .any(|id| std::mem::replace(&mut seen[usize::from(*id)], true))
        {
            return Err(SlotReadError::InvalidButtonList);
        }
        let plan = ProfileRead { slot: self.slot };
        let before = hash_write::read_profile(plan, encoder, &mut exchange)
            .map_err(SlotReadError::MetadataBefore)?;
        let mut assignments = Vec::new();
        let chunk_size = match self.strategy {
            ReadStrategy::Single => 1,
            ReadStrategy::Batch => BATCH_SIZE,
        };
        let class_id = self.slot.get();
        for (layer, ignored) in [
            (Layer::Normal, self.ignored_normal),
            (Layer::Hypershift, self.ignored_hypershift),
        ] {
            let keys: Vec<_> = self
                .button_ids
                .iter()
                .filter(|id| !ignored.contains(id))
                .map(|&id| KeyPosition {
                    id,
                    mode: layer.mode(),
                })
                .collect();
            for keys in keys.chunks(chunk_size) {
                let command = match self.strategy {
                    ReadStrategy::Single => Command::Read {
                        class_id,
                        key: keys[0],
                        size: SingleAssignmentSize::Onboard,
                    },
                    ReadStrategy::Batch => Command::ReadBatch { class_id, keys },
                };
                let mut raw = [0; 91];
                let response = perform(command, encoder, &mut exchange, &mut raw)
                    .map_err(SlotReadError::Assignment)?;
                let (reported_class, rows) = match &response {
                    Response::Single {
                        class_id,
                        assignment,
                    } => (*class_id, std::slice::from_ref(assignment)),
                    Response::Batch {
                        class_id,
                        assignments,
                    } => (*class_id, assignments.as_slice()),
                    _ => return Err(SlotReadError::UnexpectedSelectors),
                };
                if reported_class != class_id || !append_rows(&mut assignments, layer, keys, rows) {
                    return Err(SlotReadError::UnexpectedSelectors);
                }
            }
        }
        let metadata = hash_write::read_profile(plan, encoder, &mut exchange)
            .map_err(SlotReadError::MetadataAfter)?;
        if metadata.as_bytes() != before.as_bytes() {
            return Err(SlotReadError::MetadataChanged);
        }
        Ok(SlotSnapshot {
            metadata,
            button_ids: self.button_ids.to_vec(),
            assignments,
        })
    }
}

fn append_rows(
    output: &mut Vec<ObservedAssignment>,
    layer: Layer,
    keys: &[KeyPosition],
    rows: &[Assignment<'_>],
) -> bool {
    if rows.len() != keys.len() {
        return false;
    }
    let mut matched = [None; BATCH_SIZE];
    for row in rows {
        let Some(index) = keys.iter().position(|key| *key == row.key) else {
            return false;
        };
        if matched[index].is_some() {
            return false;
        }
        let Ok(data) = row.data.try_into() else {
            return false;
        };
        matched[index] = Some(ObservedAssignment {
            layer,
            key_id: row.key.id,
            function_id: row.function_id,
            reported_size: row.reported_size,
            data,
        });
    }
    output.extend(matched.into_iter().flatten());
    true
}
