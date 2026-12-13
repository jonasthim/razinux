//! Apply one keyboard edit to explicitly selected onboard slots.

use super::{ApplyError, OnboardKeyEdit};
use crate::frame25::Protocol25Encoder;
use std::num::NonZeroU8;

#[derive(Debug, PartialEq, Eq)]
pub enum BatchPlanError {
    Empty,
    DuplicateSlot(NonZeroU8),
    KeyOrLayerMismatch(NonZeroU8),
}

#[derive(Debug, PartialEq, Eq)]
pub enum SlotFailure<E> {
    Apply(ApplyError<E>),
    RefusalReadback(ApplyError<E>),
    FinalReadback(ApplyError<E>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum SlotOutcome<E> {
    Applied,
    RefusedUnchanged,
    Unconfirmed(SlotFailure<E>),
    NotAttempted,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SlotResult<E> {
    pub slot: NonZeroU8,
    pub outcome: SlotOutcome<E>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BatchReport<E> {
    pub slots: Vec<SlotResult<E>>,
    /// True if every target was re-read after the last write. If false,
    /// successful outcomes describe their last independent read.
    pub final_readback_complete: bool,
}

pub struct OnboardKeyBatch<'a> {
    edits: &'a [OnboardKeyEdit],
}

impl<'a> OnboardKeyBatch<'a> {
    /// Preserve the caller's observed slot order for one key and layer. Each
    /// slot carries its own baseline and target, including for restoration.
    pub fn new(edits: &'a [OnboardKeyEdit]) -> Result<Self, BatchPlanError> {
        let first = edits.first().ok_or(BatchPlanError::Empty)?;
        let mut seen = [false; 256];
        for edit in edits {
            if std::mem::replace(&mut seen[usize::from(edit.slot.get())], true) {
                return Err(BatchPlanError::DuplicateSlot(edit.slot));
            }
            if edit.key_id != first.key_id || edit.layer != first.layer {
                return Err(BatchPlanError::KeyOrLayerMismatch(edit.slot));
            }
        }
        Ok(Self { edits })
    }

    /// Keep processing after a correlated key-write refusal only when both
    /// layers and the whole slot record still match their original baseline.
    /// Other failures stop further exchanges. No writes are automatically
    /// repeated or rolled back. The caller must own the connection generation.
    ///
    /// The exchange must return the raw refusal report to continue processing.
    /// A transport error cannot verify the refusal's slot, key and layer.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> BatchReport<E> {
        let mut slots: Vec<_> = self
            .edits
            .iter()
            .map(|edit| SlotResult {
                slot: edit.slot,
                outcome: SlotOutcome::NotAttempted,
            })
            .collect();

        for (edit, result) in self.edits.iter().zip(&mut slots) {
            result.outcome = match edit.apply_with_transport(encoder, &mut exchange) {
                Ok(_) => SlotOutcome::Applied,
                Err(ApplyError::KeyWriteRefused) => {
                    match edit.verify_baseline(encoder, &mut exchange) {
                        Ok(()) => SlotOutcome::RefusedUnchanged,
                        Err(error) => SlotOutcome::Unconfirmed(SlotFailure::RefusalReadback(error)),
                    }
                }
                Err(error) => SlotOutcome::Unconfirmed(SlotFailure::Apply(error)),
            };
            if matches!(result.outcome, SlotOutcome::Unconfirmed(_)) {
                return BatchReport {
                    slots,
                    final_readback_complete: false,
                };
            }
        }

        for (edit, result) in self.edits.iter().zip(&mut slots) {
            let verified = if matches!(result.outcome, SlotOutcome::Applied) {
                edit.restore().verify_baseline(encoder, &mut exchange)
            } else {
                edit.verify_baseline(encoder, &mut exchange)
            };
            if let Err(error) = verified {
                result.outcome = SlotOutcome::Unconfirmed(SlotFailure::FinalReadback(error));
                return BatchReport {
                    slots,
                    final_readback_complete: false,
                };
            }
        }

        BatchReport {
            slots,
            final_readback_complete: true,
        }
    }
}
