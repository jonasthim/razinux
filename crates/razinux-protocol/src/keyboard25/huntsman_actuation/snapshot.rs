//! Collect the selectors for one on-board slot between full metadata reads.

use super::{Actuation, RapidTrigger, Read, Readback, RequestError, ResponseError, Setting};
use crate::{
    frame25::{EncodeError, Protocol25Encoder, ReplyError, decode_reply},
    profiles25::{ProfileMetadata, ProfileRead, ReadExchangeError},
};
use std::num::NonZeroU8;

pub struct SlotRead<'a> {
    pub slot: NonZeroU8,
    /// Ordered selector list supplied by the caller for the pinned device.
    pub selectors: &'a [u8],
}

#[derive(Debug, PartialEq, Eq)]
pub struct SlotSnapshot {
    pub metadata: ProfileMetadata,
    pub rapid_trigger: Vec<RapidTrigger>,
    pub actuation: Vec<Actuation>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SlotReadError<E> {
    EmptySelectors,
    DuplicateSelector(u8),
    MetadataBefore(ReadExchangeError<E>),
    Batch {
        setting: Setting,
        batch_number: usize,
        error: BatchError<E>,
    },
    MetadataAfter(ReadExchangeError<E>),
    MetadataChanged,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BatchError<E> {
    Request(RequestError),
    Encode(EncodeError),
    Transport(E),
    WireReply(ReplyError),
    Response(ResponseError),
}

impl SlotRead<'_> {
    /// Read each setting in the reference batch order and discard the whole
    /// snapshot if any batch fails or the slot metadata changes. The caller
    /// owns device-generation validation and exclusive access to transport.
    pub fn read_with_transport<E>(
        &self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<SlotSnapshot, SlotReadError<E>> {
        if self.selectors.is_empty() {
            return Err(SlotReadError::EmptySelectors);
        }
        let mut seen = [false; 256];
        for &selector in self.selectors {
            if std::mem::replace(&mut seen[usize::from(selector)], true) {
                return Err(SlotReadError::DuplicateSelector(selector));
            }
        }

        let profile = ProfileRead { slot: self.slot };
        let before = profile
            .read_with_transport(encoder, &mut exchange)
            .map_err(SlotReadError::MetadataBefore)?;
        let mut rapid_trigger = Vec::with_capacity(self.selectors.len());
        let mut actuation = Vec::with_capacity(self.selectors.len());
        for setting in [Setting::RapidTrigger, Setting::Actuation] {
            for (index, selectors) in self.selectors.chunks(setting.batch_limit()).enumerate() {
                let values = read_batch(setting, self.slot, selectors, encoder, &mut exchange)
                    .map_err(|error| SlotReadError::Batch {
                        setting,
                        batch_number: index + 1,
                        error,
                    })?;
                match values {
                    Readback::RapidTrigger(rows) => rapid_trigger.extend(rows),
                    Readback::Actuation(rows) => actuation.extend(rows),
                }
            }
        }
        let metadata = profile
            .read_with_transport(encoder, exchange)
            .map_err(SlotReadError::MetadataAfter)?;
        if metadata != before {
            return Err(SlotReadError::MetadataChanged);
        }
        Ok(SlotSnapshot {
            metadata,
            rapid_trigger,
            actuation,
        })
    }
}

fn read_batch<E>(
    setting: Setting,
    slot: NonZeroU8,
    selectors: &[u8],
    encoder: &mut Protocol25Encoder,
    exchange: &mut impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
) -> Result<Readback, BatchError<E>> {
    let read = Read::new(setting, slot, selectors).map_err(BatchError::Request)?;
    let request = read.encode(encoder).map_err(BatchError::Encode)?;
    let raw = exchange(&request).map_err(BatchError::Transport)?;
    let reply = decode_reply(&raw, &request).map_err(BatchError::WireReply)?;
    read.decode(reply).map_err(BatchError::Response)
}
