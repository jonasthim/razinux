//! Stage one analog setting change and verify the full on-board slot in the lab.

use super::{
    Actuation, COMMAND_CLASS, ONBOARD_CONTEXT, RapidTrigger,
    snapshot::{SlotRead, SlotReadError, SlotSnapshot},
};
use crate::{
    frame25::{EncodeError, Protocol25Encoder, ReplyError, decode_reply},
    protocol25::CommandStatus,
};

const SET_ACTUATION: u8 = 0x19;
const SET_RAPID_TRIGGER: u8 = 0x1a;
pub const RAPID_TRIGGER_SENSITIVITY: std::ops::RangeInclusive<u16> = 1638..=16380;
const BROADCAST_SELECTOR: u8 = 255;

#[derive(Debug, PartialEq, Eq)]
pub enum StageError {
    InconsistentSnapshot,
    UnknownSelector(u8),
    BroadcastSelector,
    ReleaseAboveActuation,
    InvalidRapidTriggerEnable(u8),
    InvalidRapidTriggerSensitivity,
    Unchanged,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ApplyError<E> {
    BaselineRead(SlotReadError<E>),
    BaselineChanged,
    BeforeWriteGuard(E),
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
    target: Target,
}

#[derive(Debug)]
enum Target {
    Actuation(Actuation),
    RapidTrigger(RapidTrigger),
}

impl StagedEdit {
    pub fn new(baseline: SlotSnapshot, target: Actuation) -> Result<Self, StageError> {
        if target.release > target.actuation {
            return Err(StageError::ReleaseAboveActuation);
        }
        Self::stage(baseline, target.selector, Target::Actuation(target))
    }

    pub fn new_rapid_trigger(
        baseline: SlotSnapshot,
        target: RapidTrigger,
    ) -> Result<Self, StageError> {
        if target.enabled > 1 {
            return Err(StageError::InvalidRapidTriggerEnable(target.enabled));
        }
        if !RAPID_TRIGGER_SENSITIVITY.contains(&target.up_sensitivity)
            || !RAPID_TRIGGER_SENSITIVITY.contains(&target.down_sensitivity)
        {
            return Err(StageError::InvalidRapidTriggerSensitivity);
        }
        Self::stage(baseline, target.selector, Target::RapidTrigger(target))
    }

    fn stage(baseline: SlotSnapshot, selector: u8, target: Target) -> Result<Self, StageError> {
        if selector == BROADCAST_SELECTOR {
            return Err(StageError::BroadcastSelector);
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
            .position(|&candidate| candidate == selector)
            .ok_or(StageError::UnknownSelector(selector))?;
        let unchanged = match &target {
            Target::Actuation(row) => &baseline.actuation[edited_index] == row,
            Target::RapidTrigger(row) => &baseline.rapid_trigger[edited_index] == row,
        };
        if unchanged {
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
        exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<SlotSnapshot, ApplyError<E>> {
        self.apply_with_guard(encoder, exchange, |_, _| Ok(()))
    }

    /// Confirm caller-specific state after the baseline read and before the setter.
    pub fn apply_with_guard<E, Exchange>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: Exchange,
        guard: impl FnOnce(&mut Protocol25Encoder, &mut Exchange) -> Result<(), E>,
    ) -> Result<SlotSnapshot, ApplyError<E>>
    where
        Exchange: FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    {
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

        guard(encoder, &mut exchange).map_err(ApplyError::BeforeWriteGuard)?;
        let slot = plan.slot.get();
        let actuation_payload;
        let rapid_trigger_payload;
        let (command, payload): (_, &[u8]) = match &self.target {
            Target::Actuation(row) => {
                let [release_high, release_low] = row.release.to_be_bytes();
                let [actuation_high, actuation_low] = row.actuation.to_be_bytes();
                actuation_payload = [
                    ONBOARD_CONTEXT,
                    slot,
                    row.selector,
                    release_high,
                    release_low,
                    actuation_high,
                    actuation_low,
                ];
                (SET_ACTUATION, &actuation_payload)
            }
            Target::RapidTrigger(row) => {
                let [up_high, up_low] = row.up_sensitivity.to_be_bytes();
                let [down_high, down_low] = row.down_sensitivity.to_be_bytes();
                rapid_trigger_payload = [
                    ONBOARD_CONTEXT,
                    slot,
                    row.selector,
                    row.enabled,
                    up_high,
                    up_low,
                    down_high,
                    down_low,
                ];
                (SET_RAPID_TRIGGER, &rapid_trigger_payload)
            }
        };
        let encode_set = |encoder: &mut Protocol25Encoder| {
            encoder
                .encode([payload.len() as u8, COMMAND_CLASS, command], payload, None)
                .map_err(ApplyError::Encode)
        };
        let first = encode_set(encoder)?;
        // The pinned Huntsman task issues two identical Rapid Trigger setters.
        let second = (command == SET_RAPID_TRIGGER)
            .then(|| encode_set(encoder))
            .transpose()?;
        for request in std::iter::once(first).chain(second) {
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
        }

        let observed = plan
            .read_with_transport(encoder, exchange)
            .map_err(|error| ApplyError::Unconfirmed(Unconfirmed::Readback(error)))?;
        let matched = match &self.target {
            Target::Actuation(row) => {
                observed.rapid_trigger == self.baseline.rapid_trigger
                    && matches_edit(
                        &observed.actuation,
                        &self.baseline.actuation,
                        self.edited_index,
                        row,
                    )
            }
            Target::RapidTrigger(row) => {
                observed.actuation == self.baseline.actuation
                    && matches_edit(
                        &observed.rapid_trigger,
                        &self.baseline.rapid_trigger,
                        self.edited_index,
                        row,
                    )
            }
        };
        if !matched || observed.metadata != self.baseline.metadata {
            return Err(ApplyError::Unconfirmed(Unconfirmed::ReadbackMismatch));
        }
        Ok(observed)
    }
}

fn matches_edit<T: Eq>(observed: &[T], baseline: &[T], index: usize, target: &T) -> bool {
    let (unchanged_before, edited_and_after) = baseline.split_at(index);
    observed.iter().eq(unchanged_before
        .iter()
        .chain(std::iter::once(target))
        .chain(&edited_and_after[1..]))
}
