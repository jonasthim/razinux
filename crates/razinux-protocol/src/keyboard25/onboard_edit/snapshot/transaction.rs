use super::{
    SlotRead, SlotReadError, SlotSnapshot,
    mapping::{MappingLayout, SnapshotMappingError},
};
use crate::{
    frame25::Protocol25Encoder,
    keyboard25::onboard_edit::{ApplyError, Layer, OnboardKeyEdit},
};

/// One plain-key edit bound to the contents of the slot at staging time.
pub struct StagedSlotEdit {
    baseline: SlotSnapshot,
    edit: OnboardKeyEdit,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SlotEditOutcome {
    Applied,
    RefusedUnchanged,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SlotEditResult {
    pub outcome: SlotEditOutcome,
    pub readback: SlotSnapshot,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SlotEditError<E> {
    WrongSlot,
    Before(SlotReadError<E>),
    StaleBaseline,
    Edit(ApplyError<E>),
    Readback(SlotReadError<E>),
    ReadbackMismatch,
}

impl SlotSnapshot {
    /// Stage an edit only after the observed mapping matches the stored hash.
    pub fn stage_plain_key_edit(
        self,
        layout: &MappingLayout,
        key_id: u8,
        layer: Layer,
        new_usage: u8,
    ) -> Result<StagedSlotEdit, SnapshotMappingError> {
        let edit = self.prepare_plain_key_edit(layout, key_id, layer, new_usage)?;
        Ok(StagedSlotEdit {
            baseline: self,
            edit,
        })
    }
}

impl StagedSlotEdit {
    /// Compare the entire staged slot before any write and independently
    /// read it again before confirming the edit or a correlated refusal.
    /// Use one pinned device generation for every exchange.
    pub fn apply_with_transport<E>(
        &self,
        read: &SlotRead<'_>,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<SlotEditResult, SlotEditError<E>> {
        if read.slot != self.baseline.metadata.slot() {
            return Err(SlotEditError::WrongSlot);
        }
        let before = read
            .read_with_transport(encoder, &mut exchange)
            .map_err(SlotEditError::Before)?;
        if before != self.baseline {
            return Err(SlotEditError::StaleBaseline);
        }

        let applied = match self.edit.apply_with_transport(encoder, &mut exchange) {
            Ok(metadata) => Some(metadata),
            Err(ApplyError::KeyWriteRefused) => None,
            Err(error) => return Err(SlotEditError::Edit(error)),
        };
        let readback = read
            .read_with_transport(encoder, &mut exchange)
            .map_err(SlotEditError::Readback)?;
        let outcome = if let Some(metadata) = applied {
            let mut expected = before;
            expected.metadata = metadata;
            let target = expected
                .assignments
                .iter_mut()
                .find(|row| row.key_id == self.edit.key_id && row.layer == self.edit.layer)
                .expect("staging requires the target row in the verified baseline");
            target.data[1] = self.edit.edited[usize::from(self.edit.layer.mode())][1];
            if expected != readback {
                return Err(SlotEditError::ReadbackMismatch);
            }
            SlotEditOutcome::Applied
        } else {
            if before != readback {
                return Err(SlotEditError::ReadbackMismatch);
            }
            SlotEditOutcome::RefusedUnchanged
        };
        Ok(SlotEditResult { outcome, readback })
    }
}
