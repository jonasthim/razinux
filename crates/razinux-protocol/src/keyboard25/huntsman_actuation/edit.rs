//! Stage one actuation change and verify the full on-board slot in the lab.

use super::{
    Actuation, COMMAND_CLASS, ONBOARD_CONTEXT,
    snapshot::{SlotRead, SlotReadError, SlotSnapshot},
};
use crate::{
    frame25::{EncodeError, Protocol25Encoder, ReplyError, decode_reply},
    protocol25::CommandStatus,
};

const SET_ACTUATION: u8 = 0x19;
const PAYLOAD_BYTES: u8 = 7;

#[derive(Debug, PartialEq, Eq)]
pub enum StageError {
    InconsistentSnapshot,
    UnknownSelector(u8),
    ReleaseAboveActuation,
    Unchanged,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ApplyError<E> {
    BaselineRead(SlotReadError<E>),
    BaselineChanged,
    Encode(EncodeError),
    Unconfirmed(Unconfirmed<E>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Unconfirmed<E> {
    Transport(E),
    WireReply(ReplyError),
    DeviceStatus(CommandStatus),
    UnexpectedAcknowledgement,
    Readback(SlotReadError<E>),
    ReadbackMismatch,
}

#[derive(Debug)]
pub struct StagedEdit {
    baseline: SlotSnapshot,
    selectors: Vec<u8>,
    edited_index: usize,
    target: Actuation,
}

impl StagedEdit {
    pub fn new(baseline: SlotSnapshot, target: Actuation) -> Result<Self, StageError> {
        if target.release > target.actuation {
            return Err(StageError::ReleaseAboveActuation);
        }
        let selectors: Vec<_> = baseline.actuation.iter().map(|row| row.selector).collect();
        let mut seen = [false; 256];
        if !selectors
            .iter()
            .copied()
            .eq(baseline.rapid_trigger.iter().map(|row| row.selector))
            || selectors
                .iter()
                .any(|&selector| std::mem::replace(&mut seen[usize::from(selector)], true))
        {
            return Err(StageError::InconsistentSnapshot);
        }
        let edited_index = selectors
            .iter()
            .position(|&selector| selector == target.selector)
            .ok_or(StageError::UnknownSelector(target.selector))?;
        if baseline.actuation[edited_index] == target {
            return Err(StageError::Unchanged);
        }
        Ok(Self {
            baseline,
            selectors,
            edited_index,
            target,
        })
    }

    /// The caller must pin the device generation and hold exclusive access.
    /// Once the setter has been attempted, failures require a new observation.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<SlotSnapshot, ApplyError<E>> {
        let plan = SlotRead {
            slot: self.baseline.metadata.slot(),
            selectors: &self.selectors,
        };
        let actual = plan
            .read_with_transport(encoder, &mut exchange)
            .map_err(ApplyError::BaselineRead)?;
        if actual != self.baseline {
            return Err(ApplyError::BaselineChanged);
        }

        let [release_high, release_low] = self.target.release.to_be_bytes();
        let [actuation_high, actuation_low] = self.target.actuation.to_be_bytes();
        let payload = [
            ONBOARD_CONTEXT,
            plan.slot.get(),
            self.target.selector,
            release_high,
            release_low,
            actuation_high,
            actuation_low,
        ];
        let request = encoder
            .encode(
                [PAYLOAD_BYTES, COMMAND_CLASS, SET_ACTUATION],
                &payload,
                None,
            )
            .map_err(ApplyError::Encode)?;
        let raw = exchange(&request)
            .map_err(|error| ApplyError::Unconfirmed(Unconfirmed::Transport(error)))?;
        let reply = decode_reply(&raw, &request)
            .map_err(|error| ApplyError::Unconfirmed(Unconfirmed::WireReply(error)))?;
        if reply.status != CommandStatus::Success {
            return Err(ApplyError::Unconfirmed(Unconfirmed::DeviceStatus(
                reply.status,
            )));
        }
        if reply.payload != payload {
            return Err(ApplyError::Unconfirmed(
                Unconfirmed::UnexpectedAcknowledgement,
            ));
        }

        let observed = plan
            .read_with_transport(encoder, exchange)
            .map_err(|error| ApplyError::Unconfirmed(Unconfirmed::Readback(error)))?;
        let expected_actuation = self
            .baseline
            .actuation
            .iter()
            .enumerate()
            .map(|(index, row)| {
                if index == self.edited_index {
                    &self.target
                } else {
                    row
                }
            });
        if observed.metadata != self.baseline.metadata
            || observed.rapid_trigger != self.baseline.rapid_trigger
            || !observed.actuation.iter().eq(expected_actuation)
        {
            return Err(ApplyError::Unconfirmed(Unconfirmed::ReadbackMismatch));
        }
        Ok(observed)
    }
}
