//! Onboard slot catalogue and selection for the BlackWidow V4 and Huntsman V3 Pro lab.

use super::PAYLOAD_CAPACITY;
use crate::{
    frame25::{EncodeError, Protocol25Encoder, ReplyError, decode_reply},
    protocol25::CommandStatus,
};
use std::num::NonZeroU8;

const PROFILE_CLASS: u8 = 5;
const CAPACITY: u8 = 0x8a;
const COUNT: u8 = 0x80;
const LIST: u8 = 0x81;
const ACTIVE: u8 = 0x84;
const SELECT: u8 = 0x04;

#[derive(Debug, PartialEq, Eq)]
pub struct Inventory {
    capacity: u8,
    slots: Vec<NonZeroU8>,
    active: NonZeroU8,
}

impl Inventory {
    pub fn capacity(&self) -> u8 {
        self.capacity
    }

    pub fn slots(&self) -> &[NonZeroU8] {
        &self.slots
    }

    pub fn active(&self) -> NonZeroU8 {
        self.active
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError<E> {
    Encode(EncodeError),
    Transport(E),
    Reply(ReplyError),
    DeviceStatus(CommandStatus),
    PayloadLength { command: u8, actual: usize },
    CountExceedsCapacity { count: u8, capacity: u8 },
    ListCount { count: u8, reported: u8 },
    EmptySelector,
    DuplicateSelector(u8),
    ActiveSlotNotListed(u8),
}

#[derive(Debug, PartialEq, Eq)]
pub enum StageError {
    Unchanged,
    SlotNotListed(NonZeroU8),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ApplyError<E> {
    BaselineRead(ReadError<E>),
    BaselineChanged,
    SetterUnconfirmed(ReadError<E>),
    UnexpectedAcknowledgement(u8),
    Readback(ReadError<E>),
    ReadbackMismatch,
}

#[derive(Debug)]
pub struct StagedSelection {
    baseline: Inventory,
    selected: NonZeroU8,
}

/// Read a selectable inventory through one caller-pinned device transport.
pub fn read_with_transport<E>(
    encoder: &mut Protocol25Encoder,
    mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
) -> Result<Inventory, ReadError<E>> {
    let capacity = single(encoder, &mut exchange, CAPACITY, 0)?;
    let count = single(encoder, &mut exchange, COUNT, 0)?;
    if count > capacity {
        return Err(ReadError::CountExceedsCapacity { count, capacity });
    }
    let slots = report(encoder, &mut exchange, LIST, PAYLOAD_CAPACITY, 0, |bytes| {
        let Some((&reported, entries)) = bytes.split_first() else {
            return Err(ReadError::PayloadLength {
                command: LIST,
                actual: bytes.len(),
            });
        };
        if reported != count {
            return Err(ReadError::ListCount { count, reported });
        }
        let ids = entries
            .get(..usize::from(reported))
            .ok_or(ReadError::PayloadLength {
                command: LIST,
                actual: bytes.len(),
            })?;
        let mut seen = [false; 256];
        ids.iter()
            .map(|&id| {
                let selector = NonZeroU8::new(id).ok_or(ReadError::EmptySelector)?;
                if std::mem::replace(&mut seen[usize::from(id)], true) {
                    return Err(ReadError::DuplicateSelector(id));
                }
                Ok(selector)
            })
            .collect::<Result<Vec<_>, _>>()
    })?;
    let active = single(encoder, &mut exchange, ACTIVE, 0)?;
    let active = NonZeroU8::new(active)
        .filter(|id| slots.contains(id))
        .ok_or(ReadError::ActiveSlotNotListed(active))?;
    Ok(Inventory {
        capacity,
        slots,
        active,
    })
}

impl StagedSelection {
    pub fn new(baseline: Inventory, selected: NonZeroU8) -> Result<Self, StageError> {
        if baseline.active == selected {
            return Err(StageError::Unchanged);
        }
        if !baseline.slots.contains(&selected) {
            return Err(StageError::SlotNotListed(selected));
        }
        Ok(Self { baseline, selected })
    }

    /// The caller must pin the device generation and hold exclusive transport.
    /// Any failure after SET has been attempted requires a new observation.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<Inventory, ApplyError<E>> {
        let before =
            read_with_transport(encoder, &mut exchange).map_err(ApplyError::BaselineRead)?;
        if before != self.baseline {
            return Err(ApplyError::BaselineChanged);
        }
        let acknowledgement = single(encoder, &mut exchange, SELECT, self.selected.get())
            .map_err(ApplyError::SetterUnconfirmed)?;
        if acknowledgement != self.selected.get() {
            return Err(ApplyError::UnexpectedAcknowledgement(acknowledgement));
        }
        let after = read_with_transport(encoder, exchange).map_err(ApplyError::Readback)?;
        if after.active != self.selected
            || after.slots != self.baseline.slots
            || after.capacity != self.baseline.capacity
        {
            return Err(ApplyError::ReadbackMismatch);
        }
        Ok(after)
    }
}

fn single<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    command: u8,
    parameter: u8,
) -> Result<u8, ReadError<E>> {
    report(encoder, exchange, command, 1, parameter, |bytes| {
        let [value] = bytes else {
            return Err(ReadError::PayloadLength {
                command,
                actual: bytes.len(),
            });
        };
        Ok(*value)
    })
}

fn report<E, T>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    command: u8,
    size: u8,
    parameter: u8,
    decode: impl FnOnce(&[u8]) -> Result<T, ReadError<E>>,
) -> Result<T, ReadError<E>> {
    let request = encoder
        .encode([size, PROFILE_CLASS, command], &[parameter], None)
        .map_err(ReadError::Encode)?;
    let response = exchange(&request).map_err(ReadError::Transport)?;
    let reply = decode_reply(&response, &request).map_err(ReadError::Reply)?;
    if reply.status != CommandStatus::Success {
        return Err(ReadError::DeviceStatus(reply.status));
    }
    decode(reply.payload)
}
