//! Huntsman V3 Pro on-board analog reports and staged edits for the lab.

use super::{COMMAND_CLASS, PAYLOAD_CAPACITY};
use crate::{
    frame25::{EncodeError, Protocol25Encoder, Reply},
    protocol25::CommandStatus,
};
use std::num::NonZeroU8;

pub mod adjustment;
pub mod edit;
pub mod snapshot;

const ONBOARD_CONTEXT: u8 = 0;
const CONTEXT_BYTES: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Actuation,
    RapidTrigger,
}

impl Setting {
    fn command(self) -> u8 {
        match self {
            Self::Actuation => 0x99,
            Self::RapidTrigger => 0x9a,
        }
    }

    fn row_size(self) -> usize {
        match self {
            Self::Actuation => 5,
            Self::RapidTrigger => 6,
        }
    }

    pub fn batch_limit(self) -> usize {
        (usize::from(PAYLOAD_CAPACITY) - CONTEXT_BYTES) / self.row_size()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Read<'a> {
    setting: Setting,
    slot: NonZeroU8,
    selectors: &'a [u8],
}

#[derive(Debug, PartialEq, Eq)]
pub enum RequestError {
    BatchSize { requested: usize, limit: usize },
    DuplicateSelector(u8),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ResponseError {
    DeviceStatus(CommandStatus),
    PayloadLength { expected: usize, actual: usize },
    UnexpectedContext { context: u8, slot: u8 },
    UnexpectedSelector { expected: u8, actual: u8 },
}

#[derive(Debug, PartialEq, Eq)]
pub struct Actuation {
    pub selector: u8,
    pub actuation: u16,
    pub release: u16,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RapidTrigger {
    pub selector: u8,
    /// Keep the device's reported enable byte for inspection.
    pub enabled: u8,
    pub up_sensitivity: u16,
    pub down_sensitivity: u16,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Readback {
    Actuation(Vec<Actuation>),
    RapidTrigger(Vec<RapidTrigger>),
}

impl<'a> Read<'a> {
    pub fn new(
        setting: Setting,
        slot: NonZeroU8,
        selectors: &'a [u8],
    ) -> Result<Self, RequestError> {
        let limit = setting.batch_limit();
        if selectors.is_empty() || selectors.len() > limit {
            return Err(RequestError::BatchSize {
                requested: selectors.len(),
                limit,
            });
        }
        for (index, selector) in selectors.iter().copied().enumerate() {
            if selectors[..index].contains(&selector) {
                return Err(RequestError::DuplicateSelector(selector));
            }
        }
        Ok(Self {
            setting,
            slot,
            selectors,
        })
    }

    pub fn encode(self, encoder: &mut Protocol25Encoder) -> Result<[u8; 90], EncodeError> {
        let mut payload = [0; PAYLOAD_CAPACITY as usize];
        let size = self.payload_size();
        payload[..CONTEXT_BYTES].copy_from_slice(&[ONBOARD_CONTEXT, self.slot.get()]);
        for (row, selector) in payload[CONTEXT_BYTES..size]
            .chunks_exact_mut(self.setting.row_size())
            .zip(self.selectors)
        {
            row[0] = *selector;
        }
        encoder.encode(
            [size as u8, COMMAND_CLASS, self.setting.command()],
            &payload,
            None,
        )
    }

    /// Use a reply correlated with this request by `frame25::decode_reply`.
    pub fn decode(self, reply: Reply<'_>) -> Result<Readback, ResponseError> {
        if reply.status != CommandStatus::Success {
            return Err(ResponseError::DeviceStatus(reply.status));
        }
        let expected = self.payload_size();
        if reply.payload.len() != expected {
            return Err(ResponseError::PayloadLength {
                expected,
                actual: reply.payload.len(),
            });
        }
        let (header, bytes) = reply.payload.split_at(CONTEXT_BYTES);
        if header != [ONBOARD_CONTEXT, self.slot.get()] {
            return Err(ResponseError::UnexpectedContext {
                context: header[0],
                slot: header[1],
            });
        }
        let rows = bytes.chunks_exact(self.setting.row_size());
        for (row, expected) in rows.clone().zip(self.selectors.iter().copied()) {
            if row[0] != expected {
                return Err(ResponseError::UnexpectedSelector {
                    expected,
                    actual: row[0],
                });
            }
        }
        Ok(match self.setting {
            Setting::Actuation => Readback::Actuation(
                rows.map(|row| Actuation {
                    selector: row[0],
                    actuation: u16::from_be_bytes([row[3], row[4]]),
                    release: u16::from_be_bytes([row[1], row[2]]),
                })
                .collect(),
            ),
            Setting::RapidTrigger => Readback::RapidTrigger(
                rows.map(|row| RapidTrigger {
                    selector: row[0],
                    enabled: row[1],
                    up_sensitivity: u16::from_be_bytes([row[2], row[3]]),
                    down_sensitivity: u16::from_be_bytes([row[4], row[5]]),
                })
                .collect(),
            ),
        })
    }

    fn payload_size(self) -> usize {
        CONTEXT_BYTES + self.setting.row_size() * self.selectors.len()
    }
}
