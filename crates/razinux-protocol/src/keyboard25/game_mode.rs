//! Game mode reports reconstructed from the current product 741 middleware.
//! See `docs/research/keyboard-game-mode-transport.md` for the reference scope.

use crate::{
    frame25::{EncodeError, Protocol25Encoder, ReplyError, decode_reply},
    protocol25::CommandStatus,
};
use std::num::NonZeroU8;

const COMMAND_CLASS: u8 = 0;
const GET_SELECTION: u8 = 0xda;
const SET_SELECTION: u8 = 0x5a;
const GET_COMBINATIONS: u8 = 0xdd;
const SET_COMBINATIONS: u8 = 0x5d;
const COMBINATION_ENABLE_MASK: u8 = 0b1110;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub mode: u8,
    pub extended: Option<u8>,
}

impl Selection {
    /// Update the three reference combination flags and retain all other bits.
    pub fn with_combination_flags(self, flags: [bool; 3]) -> Option<Self> {
        let bits = flags
            .into_iter()
            .enumerate()
            .fold(0, |bits, (index, enabled)| {
                bits | (u8::from(enabled) << (index + 1))
            });
        Some(Self {
            mode: self.mode,
            extended: Some((self.extended? & !COMBINATION_ENABLE_MASK) | bits),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Combination {
    key_count: u8,
    pub key_ids: [u8; 2],
}

impl Combination {
    pub fn new(key_count: u8, key_ids: [u8; 2]) -> Option<Self> {
        (key_count <= 2).then_some(Self { key_count, key_ids })
    }

    pub fn key_count(self) -> u8 {
        self.key_count
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    GetSelection {
        slot: NonZeroU8,
    },
    SetSelection {
        slot: NonZeroU8,
        selection: Selection,
    },
    GetCombinations {
        slot: NonZeroU8,
    },
    SetCombinations {
        slot: NonZeroU8,
        combinations: [Combination; 3],
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Response {
    Selection(Selection),
    Combinations([Combination; 3]),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ResponseError {
    Frame(ReplyError),
    DeviceStatus(CommandStatus),
    PayloadLength(usize),
    UnexpectedSlot(u8),
    InvalidKeyCount(u8),
}

impl Command {
    fn slot(self) -> NonZeroU8 {
        match self {
            Self::GetSelection { slot }
            | Self::SetSelection { slot, .. }
            | Self::GetCombinations { slot }
            | Self::SetCombinations { slot, .. } => slot,
        }
    }

    fn request(self) -> ([u8; 3], [u8; 10]) {
        let mut payload = [0; 10];
        payload[0] = self.slot().get();
        let (command, size) = match self {
            Self::GetSelection { .. } => (GET_SELECTION, 3),
            Self::SetSelection { selection, .. } => {
                payload[1] = selection.mode;
                if let Some(extended) = selection.extended {
                    payload[2] = extended;
                    (SET_SELECTION, 3)
                } else {
                    (SET_SELECTION, 2)
                }
            }
            Self::GetCombinations { .. } => (GET_COMBINATIONS, 10),
            Self::SetCombinations { combinations, .. } => {
                for (bytes, combination) in payload[1..].chunks_exact_mut(3).zip(combinations) {
                    bytes[0] = combination.key_count;
                    bytes[1..].copy_from_slice(&combination.key_ids);
                }
                (SET_COMBINATIONS, 10)
            }
        };
        ([size, COMMAND_CLASS, command], payload)
    }

    pub fn encode(self, encoder: &mut Protocol25Encoder) -> Result<[u8; 90], EncodeError> {
        let (header, payload) = self.request();
        encoder.encode(header, &payload, None)
    }

    /// Check report correlation, status, selector and decoded fields.
    /// A successful reply still requires independent readback before stating that a write applied.
    pub fn decode(self, sent: &[u8; 90], received: &[u8]) -> Result<Response, ResponseError> {
        let (header, payload) = self.request();
        let size = usize::from(header[0]);
        if sent[5..8] != header || sent[8..8 + size] != payload[..size] {
            return Err(ResponseError::Frame(ReplyError::Correlation));
        }
        let reply = decode_reply(received, sent).map_err(ResponseError::Frame)?;
        if reply.status != CommandStatus::Success {
            return Err(ResponseError::DeviceStatus(reply.status));
        }
        let payload = reply.payload;
        let Some((&slot, data)) = payload.split_first() else {
            return Err(ResponseError::PayloadLength(0));
        };
        if slot != self.slot().get() {
            return Err(ResponseError::UnexpectedSlot(slot));
        }
        match self {
            Self::GetSelection { .. } | Self::SetSelection { .. } => {
                let selection = match data {
                    [mode] => Selection {
                        mode: *mode,
                        extended: None,
                    },
                    [mode, extended] => Selection {
                        mode: *mode,
                        extended: Some(*extended),
                    },
                    _ => return Err(ResponseError::PayloadLength(payload.len())),
                };
                Ok(Response::Selection(selection))
            }
            Self::GetCombinations { .. } | Self::SetCombinations { .. } => {
                let [a, b, c, d, e, f, g, h, i] = data else {
                    return Err(ResponseError::PayloadLength(payload.len()));
                };
                let combination = |count, first, second| {
                    Combination::new(count, [first, second])
                        .ok_or(ResponseError::InvalidKeyCount(count))
                };
                Ok(Response::Combinations([
                    combination(*a, *b, *c)?,
                    combination(*d, *e, *f)?,
                    combination(*g, *h, *i)?,
                ]))
            }
        }
    }
}
