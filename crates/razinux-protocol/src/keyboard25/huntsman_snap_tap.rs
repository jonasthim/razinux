//! Huntsman V3 Pro single-pair Snap Tap reports for the on-board lab.

use super::COMMAND_CLASS;
use crate::{
    frame25::{EncodeError, Protocol25Encoder, ReplyError, decode_reply},
    profiles25::{ProfileMetadata, ProfileRead, ReadExchangeError},
    protocol25::CommandStatus,
};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU8;

const GET: u8 = 0xa1;
const SET: u8 = 0x21;
const PAYLOAD_SIZE: u8 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub enabled: bool,
    /// Ordered firmware selectors reported by the keyboard or selected for a draft.
    pub keys: [u8; 2],
}

#[derive(Debug, PartialEq, Eq)]
pub struct Snapshot {
    metadata: ProfileMetadata,
    settings: Settings,
}

impl Snapshot {
    pub fn metadata(&self) -> &ProfileMetadata {
        &self.metadata
    }

    pub fn settings(&self) -> Settings {
        self.settings
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReportError<E> {
    Encode(EncodeError),
    Transport(E),
    WireReply(ReplyError),
    DeviceStatus(CommandStatus),
    PayloadLength(usize),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError<E> {
    MetadataBefore(ReadExchangeError<E>),
    MetadataAfter(ReadExchangeError<E>),
    MetadataChanged,
    Report(ReportError<E>),
    UnexpectedSlot(u8),
    InvalidEnable(u8),
}

#[derive(Debug, PartialEq, Eq)]
pub enum StageError {
    Unchanged,
    DuplicateSelector(u8),
    UnmappedSelector(u8),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ApplyError<E> {
    BaselineRead(ReadError<E>),
    BaselineChanged,
    BeforeWriteGuard(E),
    SetterUnconfirmed(ReportError<E>),
    UnexpectedAcknowledgement,
    Readback(ReadError<E>),
    ReadbackMismatch,
}

#[derive(Debug)]
pub struct StagedEdit {
    baseline: Snapshot,
    target: Settings,
}

/// Read a caller-selected slot through a pinned device transport.
pub fn read_with_transport<E>(
    slot: NonZeroU8,
    encoder: &mut Protocol25Encoder,
    mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
) -> Result<Snapshot, ReadError<E>> {
    let profile = ProfileRead { slot };
    let before = profile
        .read_with_transport(encoder, &mut exchange)
        .map_err(ReadError::MetadataBefore)?;
    let [reported_slot, enabled, first, second] =
        report(encoder, &mut exchange, GET, [slot.get(), 0, 0, 0]).map_err(ReadError::Report)?;
    if reported_slot != slot.get() {
        return Err(ReadError::UnexpectedSlot(reported_slot));
    }
    let enabled = match enabled {
        0 => false,
        1 => true,
        value => return Err(ReadError::InvalidEnable(value)),
    };
    let metadata = profile
        .read_with_transport(encoder, exchange)
        .map_err(ReadError::MetadataAfter)?;
    if metadata != before {
        return Err(ReadError::MetadataChanged);
    }
    Ok(Snapshot {
        metadata,
        settings: Settings {
            enabled,
            keys: [first, second],
        },
    })
}

impl StagedEdit {
    /// Validate every newly selected or enabled pair against the caller's map.
    /// Disabling an existing pair preserves its reported selectors as-is.
    pub fn new(
        baseline: Snapshot,
        target: Settings,
        mapped_keys: &[u8],
    ) -> Result<Self, StageError> {
        if target == baseline.settings {
            return Err(StageError::Unchanged);
        }
        if target.enabled || target.keys != baseline.settings.keys {
            let [first, second] = target.keys;
            if first == second {
                return Err(StageError::DuplicateSelector(first));
            }
            for key in target.keys {
                if key == u8::MAX || !mapped_keys.contains(&key) {
                    return Err(StageError::UnmappedSelector(key));
                }
            }
        }
        Ok(Self { baseline, target })
    }

    /// The caller must pin the device generation and hold exclusive transport
    /// access. After a setter attempt, any error requires a fresh observation.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<Snapshot, ApplyError<E>> {
        self.apply_with_guard(encoder, exchange, |_, _| Ok(()))
    }

    /// Confirm caller-specific state after reading the baseline and before SET.
    pub fn apply_with_guard<E, Exchange>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: Exchange,
        guard: impl FnOnce(&mut Protocol25Encoder, &mut Exchange) -> Result<(), E>,
    ) -> Result<Snapshot, ApplyError<E>>
    where
        Exchange: FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    {
        let slot = self.baseline.metadata.slot();
        let before =
            read_with_transport(slot, encoder, &mut exchange).map_err(ApplyError::BaselineRead)?;
        if before != self.baseline {
            return Err(ApplyError::BaselineChanged);
        }
        guard(encoder, &mut exchange).map_err(ApplyError::BeforeWriteGuard)?;
        let [first, second] = self.target.keys;
        let payload = [slot.get(), u8::from(self.target.enabled), first, second];
        let acknowledgement =
            report(encoder, &mut exchange, SET, payload).map_err(ApplyError::SetterUnconfirmed)?;
        if acknowledgement != payload {
            return Err(ApplyError::UnexpectedAcknowledgement);
        }

        let after = read_with_transport(slot, encoder, exchange).map_err(ApplyError::Readback)?;
        if after.settings != self.target || after.metadata != self.baseline.metadata {
            return Err(ApplyError::ReadbackMismatch);
        }
        Ok(after)
    }
}

fn report<E>(
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    command: u8,
    payload: [u8; 4],
) -> Result<[u8; 4], ReportError<E>> {
    let request = encoder
        .encode([PAYLOAD_SIZE, COMMAND_CLASS, command], &payload, None)
        .map_err(ReportError::Encode)?;
    let raw = exchange(&request).map_err(ReportError::Transport)?;
    let reply = decode_reply(&raw, &request).map_err(ReportError::WireReply)?;
    if reply.status != CommandStatus::Success {
        return Err(ReportError::DeviceStatus(reply.status));
    }
    reply
        .payload
        .try_into()
        .map_err(|_| ReportError::PayloadLength(reply.payload.len()))
}
