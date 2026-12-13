//! Onboard profile metadata reads from the pinned Naga and Huntsman middleware.
//! See `docs/research/profile-metadata-transport.md` for evidence and scope.

use crate::{
    frame25::{EncodeError, Protocol25Encoder, Reply, ReplyError, decode_reply},
    protocol25::CommandStatus,
};
use std::{num::NonZeroU8, str::Utf8Error};

const RECORD_SIZE: usize = 250;
const FRAGMENT_SIZE: usize = 64;
const FRAGMENT_COUNT: usize = RECORD_SIZE.div_ceil(FRAGMENT_SIZE);
const HEADER_SIZE: usize = 5;
const MAPPING_HASH_OFFSET: usize = 244;

#[cfg(feature = "profile-mapping-hash-write-lab")]
pub mod hash_write;
#[cfg(feature = "profile-mapping-hash-write-lab")]
pub mod mapping_hash;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProfileRead {
    pub slot: NonZeroU8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FragmentRead {
    slot: NonZeroU8,
    offset: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    DeviceStatus {
        offset: usize,
        status: CommandStatus,
    },
    PayloadLength {
        offset: usize,
        expected: usize,
        actual: usize,
    },
    SelectorMismatch {
        offset: usize,
        returned_slot: u8,
        returned_offset: u16,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReadExchangeError<E> {
    Encode(EncodeError),
    Transport(E),
    WireReply(ReplyError),
    DeviceStatus(CommandStatus),
    Read(ReadError),
}

#[derive(Debug, PartialEq, Eq)]
pub struct ProfileMetadata {
    slot: NonZeroU8,
    record: [u8; RECORD_SIZE],
    reported_sizes: [u16; FRAGMENT_COUNT],
}

impl ProfileRead {
    pub fn fragments(self) -> [FragmentRead; FRAGMENT_COUNT] {
        std::array::from_fn(|index| FragmentRead {
            slot: self.slot,
            offset: index * FRAGMENT_SIZE,
        })
    }

    /// Fetch all fragments through a caller-pinned transport. Stop as soon
    /// as a request fails or its reply is uncorrelated or unsuccessful.
    pub fn read_with_transport<E>(
        self,
        encoder: &mut Protocol25Encoder,
        mut exchange: impl FnMut(&[u8; 90]) -> Result<[u8; 91], E>,
    ) -> Result<ProfileMetadata, ReadExchangeError<E>> {
        let mut requests = [[0; 90]; FRAGMENT_COUNT];
        let mut replies = [[0; 91]; FRAGMENT_COUNT];
        for ((request, response), fragment) in
            requests.iter_mut().zip(&mut replies).zip(self.fragments())
        {
            *request = fragment
                .encode(encoder)
                .map_err(ReadExchangeError::Encode)?;
            *response = exchange(request).map_err(ReadExchangeError::Transport)?;
            let reply = decode_reply(response, request).map_err(ReadExchangeError::WireReply)?;
            if reply.status != CommandStatus::Success {
                return Err(ReadExchangeError::DeviceStatus(reply.status));
            }
        }
        let [first, second, third, fourth] = std::array::from_fn(|index| {
            decode_reply(&replies[index], &requests[index]).map_err(ReadExchangeError::WireReply)
        });
        self.decode([first?, second?, third?, fourth?])
            .map_err(ReadExchangeError::Read)
    }

    /// Assemble four replies in request order, after verifying each full frame
    /// with `frame25::decode_reply`. A partial or mismatched read yields no record.
    pub fn decode(
        self,
        replies: [Reply<'_>; FRAGMENT_COUNT],
    ) -> Result<ProfileMetadata, ReadError> {
        let mut record = [0; RECORD_SIZE];
        let mut reported_sizes = [0; FRAGMENT_COUNT];
        for ((request, reply), reported_size) in self
            .fragments()
            .into_iter()
            .zip(replies)
            .zip(&mut reported_sizes)
        {
            let offset = request.offset;
            if reply.status != CommandStatus::Success {
                return Err(ReadError::DeviceStatus {
                    offset,
                    status: reply.status,
                });
            }
            let length = request.len();
            let expected = length + HEADER_SIZE;
            if reply.payload.len() != expected {
                return Err(ReadError::PayloadLength {
                    offset,
                    expected,
                    actual: reply.payload.len(),
                });
            }
            let (header, block) = reply.payload.split_at(HEADER_SIZE);
            let returned_slot = header[0];
            let returned_offset = u16::from_be_bytes([header[1], header[2]]);
            if returned_slot != self.slot.get() || usize::from(returned_offset) != offset {
                return Err(ReadError::SelectorMismatch {
                    offset,
                    returned_slot,
                    returned_offset,
                });
            }
            *reported_size = u16::from_be_bytes([header[3], header[4]]);
            record[offset..offset + length].copy_from_slice(block);
        }
        Ok(ProfileMetadata {
            slot: self.slot,
            record,
            reported_sizes,
        })
    }
}

impl FragmentRead {
    pub fn encode(self, encoder: &mut Protocol25Encoder) -> Result<[u8; 90], EncodeError> {
        let [offset_high, offset_low] = (self.offset as u16).to_be_bytes();
        encoder.encode(
            [(self.len() + HEADER_SIZE) as u8, 0x05, 0x88],
            &[self.slot.get(), offset_high, offset_low, 0, 0],
            None,
        )
    }

    fn len(self) -> usize {
        FRAGMENT_SIZE.min(RECORD_SIZE - self.offset)
    }
}

impl ProfileMetadata {
    pub fn slot(&self) -> NonZeroU8 {
        self.slot
    }

    /// The entire record, including reserved fields and text padding.
    pub fn as_bytes(&self) -> &[u8; RECORD_SIZE] {
        &self.record
    }

    /// The raw size fields, which are separate from the decoded fragment lengths.
    pub fn reported_sizes(&self) -> [u16; FRAGMENT_COUNT] {
        self.reported_sizes
    }

    /// GUID bytes in canonical display order.
    pub fn guid(&self) -> [u8; 16] {
        let mut bytes: [u8; 16] = self.record[..16].try_into().unwrap();
        bytes[..4].reverse();
        bytes[4..6].reverse();
        bytes[6..8].reverse();
        bytes
    }

    pub fn name(&self) -> Result<&str, Utf8Error> {
        std::str::from_utf8(before_nul(&self.record[16..116]))
    }

    /// The owner bytes read by the reference renderer, up to the first NUL.
    pub fn owner(&self) -> &[u8] {
        before_nul(&self.record[116..180])
    }

    pub fn mapping_hash(&self) -> &[u8; 6] {
        self.record[MAPPING_HASH_OFFSET..].try_into().unwrap()
    }
}

fn before_nul(field: &[u8]) -> &[u8] {
    &field[..field
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(field.len())]
}
