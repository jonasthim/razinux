//! Onboard mapping hash transaction verified against a simulated device.
//! The caller must pin a verified device generation and hold exclusive access.

use super::{
    FRAGMENT_COUNT, HEADER_SIZE, MAPPING_HASH_OFFSET, ProfileMetadata, ProfileRead, RECORD_SIZE,
    ReadError, ReadExchangeError,
};
use crate::{
    frame25::{EncodeError, Protocol25Encoder, ReplyError, decode_reply},
    protocol25::CommandStatus,
};

#[derive(Debug, PartialEq, Eq)]
pub enum PlanError {
    Unchanged,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ExchangeError<E> {
    Encode(EncodeError),
    Transport(E),
    WireReply(ReplyError),
    DeviceStatus(CommandStatus),
    Read(ReadError),
    RecordMismatch,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ApplyError<E> {
    BeforeWrite(ExchangeError<E>),
    BaselineChanged,
    BeforeWriteGuard(E),
    Unconfirmed {
        accepted_fragments: usize,
        failure: ExchangeError<E>,
    },
}

/// A change to the six trailing bytes of one complete, observed slot record.
pub struct MappingHashEdit {
    read: ProfileRead,
    baseline: [u8; RECORD_SIZE],
    edited: [u8; RECORD_SIZE],
}

impl MappingHashEdit {
    pub fn new(baseline: &ProfileMetadata, hash: [u8; 6]) -> Result<Self, PlanError> {
        if baseline.mapping_hash() == &hash {
            return Err(PlanError::Unchanged);
        }
        let mut edited = baseline.record;
        edited[MAPPING_HASH_OFFSET..].copy_from_slice(&hash);
        Ok(Self {
            read: ProfileRead {
                slot: baseline.slot(),
            },
            baseline: baseline.record,
            edited,
        })
    }

    /// Prepare a separate restore. The complete edited record must be present
    /// before the restore can send any writes.
    pub fn restore(&self) -> Self {
        Self {
            read: self.read,
            baseline: self.edited,
            edited: self.baseline,
        }
    }

    /// Re-read before writing. Send each fragment once and require a complete,
    /// independent readback afterward. Any failure after a write is uncertain.
    pub fn apply_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<ProfileMetadata, ApplyError<E>> {
        self.apply_with_guard(encoder, &mut exchange, |_, _| Ok(()))
    }

    pub(crate) fn apply_with_guard<E, T>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: &mut T,
        before_write: impl FnOnce(&mut Protocol25Encoder, &mut T) -> Result<(), E>,
    ) -> Result<ProfileMetadata, ApplyError<E>>
    where
        T: FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    {
        self.verify_baseline(encoder, exchange)?;
        before_write(encoder, exchange).map_err(ApplyError::BeforeWriteGuard)?;

        for (accepted_fragments, fragment) in self.read.fragments().into_iter().enumerate() {
            let [high, low] = (fragment.offset as u16).to_be_bytes();
            let [total_high, total_low] = (RECORD_SIZE as u16).to_be_bytes();
            let size = fragment.len();
            let mut payload = [0; 80];
            payload[..HEADER_SIZE].copy_from_slice(&[
                fragment.slot.get(),
                high,
                low,
                total_high,
                total_low,
            ]);
            payload[HEADER_SIZE..HEADER_SIZE + size]
                .copy_from_slice(&self.edited[fragment.offset..fragment.offset + size]);
            let result = encoder
                .encode([(size + HEADER_SIZE) as u8, 0x05, 0x08], &payload, None)
                .map_err(ExchangeError::Encode)
                .and_then(|frame| exchange_fragment(&frame, exchange));
            result.map_err(|failure| ApplyError::Unconfirmed {
                accepted_fragments,
                failure,
            })?;
        }

        let readback = read_profile(self.read, encoder, exchange).map_err(unconfirmed_readback)?;
        if readback.record != self.edited {
            return Err(unconfirmed_readback(ExchangeError::RecordMismatch));
        }
        Ok(readback)
    }

    pub(crate) fn verify_baseline<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<(), ApplyError<E>> {
        let current =
            read_profile(self.read, encoder, exchange).map_err(ApplyError::BeforeWrite)?;
        if current.record != self.baseline {
            return Err(ApplyError::BaselineChanged);
        }
        Ok(())
    }
}

fn unconfirmed_readback<E>(failure: ExchangeError<E>) -> ApplyError<E> {
    ApplyError::Unconfirmed {
        accepted_fragments: FRAGMENT_COUNT,
        failure,
    }
}

pub(crate) fn read_profile<E>(
    read: ProfileRead,
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
) -> Result<ProfileMetadata, ExchangeError<E>> {
    read.read_with_transport(encoder, exchange)
        .map_err(|error| match error {
            ReadExchangeError::Encode(error) => ExchangeError::Encode(error),
            ReadExchangeError::Transport(error) => ExchangeError::Transport(error),
            ReadExchangeError::WireReply(error) => ExchangeError::WireReply(error),
            ReadExchangeError::DeviceStatus(status) => ExchangeError::DeviceStatus(status),
            ReadExchangeError::Read(error) => ExchangeError::Read(error),
        })
}

fn exchange_fragment<E>(
    frame: &[u8; 90],
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
) -> Result<[u8; 91], ExchangeError<E>> {
    let response = exchange(frame).map_err(ExchangeError::Transport)?;
    let reply = decode_reply(&response, frame).map_err(ExchangeError::WireReply)?;
    if reply.status != CommandStatus::Success {
        return Err(ExchangeError::DeviceStatus(reply.status));
    }
    Ok(response)
}
