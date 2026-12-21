//! Keyboard assignment reports shared by the two pinned protocol 2.5 middleware builds.
//! See `docs/research/keyboard-assignment-transport.md` for evidence and transport limits.

use crate::{
    frame25::{EncodeError, Protocol25Encoder, Reply},
    protocol25::CommandStatus,
};

const COMMAND_CLASS: u8 = 0x02;
const PAYLOAD_CAPACITY: u8 = 80;
const MAX_BATCH_KEYS: usize = 8;
const ROW_SIZE: usize = 9;
const RETURNED_DATA_CAPACITY: usize = 5;

pub mod game_mode;
#[cfg(feature = "huntsman-actuation-lab")]
pub mod huntsman_actuation;
#[cfg(feature = "huntsman-actuation-lab")]
pub mod huntsman_snap_tap;
#[cfg(feature = "keyboard-onboard-key-write-lab")]
pub mod layout;
#[cfg(feature = "keyboard-onboard-key-write-lab")]
pub mod onboard_edit;
#[cfg(feature = "huntsman-actuation-lab")]
pub mod profile_selection;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyPosition {
    pub id: u8,
    pub mode: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SingleAssignmentSize {
    Default,
    Onboard,
}

impl SingleAssignmentSize {
    const fn bytes(self) -> u8 {
        match self {
            Self::Default => PAYLOAD_CAPACITY,
            Self::Onboard => 10,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command<'a> {
    List {
        class_id: u8,
        selectors: [u8; 2],
    },
    Read {
        class_id: u8,
        key: KeyPosition,
        size: SingleAssignmentSize,
    },
    ReadBatch {
        class_id: u8,
        keys: &'a [KeyPosition],
    },
    Write {
        class_id: u8,
        key: KeyPosition,
        function_id: u8,
        data: &'a [u8],
        size: SingleAssignmentSize,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum RequestError {
    BatchSize(usize),
    AssignmentSize(usize),
    Frame(EncodeError),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ResponseError {
    DeviceStatus(CommandStatus),
    PayloadLength(usize),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Assignment<'a> {
    pub key: KeyPosition,
    pub function_id: u8,
    pub reported_size: u8,
    /// Up to five returned bytes, including any padding present in the report.
    pub data: &'a [u8],
}

#[derive(Debug, PartialEq, Eq)]
pub enum Response<'a> {
    List {
        class_id: u8,
        mode: u8,
        key_ids: &'a [u8],
    },
    Single {
        class_id: u8,
        assignment: Assignment<'a>,
    },
    Batch {
        class_id: u8,
        assignments: Vec<Assignment<'a>>,
    },
}

impl Command<'_> {
    pub fn encode(self, encoder: &mut Protocol25Encoder) -> Result<[u8; 90], RequestError> {
        let mut payload = [0; PAYLOAD_CAPACITY as usize];
        let (command, size) = match self {
            Self::List {
                class_id,
                selectors: [first, second],
            } => {
                payload[..3].copy_from_slice(&[class_id, first, second]);
                (0x8f, PAYLOAD_CAPACITY)
            }
            Self::Read {
                class_id,
                key,
                size,
            } => {
                payload[..3].copy_from_slice(&[class_id, key.id, key.mode]);
                (0x8d, size.bytes())
            }
            Self::ReadBatch { class_id, keys } => {
                if keys.len() > MAX_BATCH_KEYS {
                    return Err(RequestError::BatchSize(keys.len()));
                }
                payload[0] = class_id;
                for (row, key) in payload[1..].chunks_exact_mut(ROW_SIZE).zip(keys) {
                    row[..2].copy_from_slice(&[key.id, key.mode]);
                }
                (0x9e, (1 + ROW_SIZE * keys.len()) as u8)
            }
            Self::Write {
                class_id,
                key,
                function_id,
                data,
                size,
            } => {
                let size = size.bytes();
                let (header, destination) = payload[..usize::from(size)].split_at_mut(5);
                if data.len() > destination.len() {
                    return Err(RequestError::AssignmentSize(data.len()));
                }
                header.copy_from_slice(&[
                    class_id,
                    key.id,
                    key.mode,
                    function_id,
                    data.len() as u8,
                ]);
                destination[..data.len()].copy_from_slice(data);
                (0x0d, size)
            }
        };
        encoder
            .encode([size, COMMAND_CLASS, command], &payload, None)
            .map_err(RequestError::Frame)
    }

    /// Decode a correlated frame from `frame25::decode_reply`. Keep returned
    /// selectors as observed. Callers must verify them before claiming readback.
    /// A successful setter reply alone cannot verify a change.
    pub fn decode<'a>(self, reply: Reply<'a>) -> Result<Response<'a>, ResponseError> {
        if reply.status != CommandStatus::Success {
            return Err(ResponseError::DeviceStatus(reply.status));
        }
        let length = ResponseError::PayloadLength(reply.payload.len());
        match (self, reply.payload) {
            (Self::List { .. }, [class_id, mode, key_ids @ ..]) => Ok(Response::List {
                class_id: *class_id,
                mode: *mode,
                key_ids,
            }),
            (Self::Read { .. } | Self::Write { .. }, [class_id, row @ ..]) => {
                Ok(Response::Single {
                    class_id: *class_id,
                    assignment: assignment(row).ok_or(length)?,
                })
            }
            (Self::ReadBatch { .. }, [class_id, rows @ ..])
                if rows.len() % ROW_SIZE == 0 && rows.len() / ROW_SIZE <= MAX_BATCH_KEYS =>
            {
                let assignments = rows
                    .chunks_exact(ROW_SIZE)
                    .map(assignment)
                    .collect::<Option<_>>()
                    .ok_or(length)?;
                Ok(Response::Batch {
                    class_id: *class_id,
                    assignments,
                })
            }
            _ => Err(length),
        }
    }
}

fn assignment(row: &[u8]) -> Option<Assignment<'_>> {
    let &[id, mode, function_id, reported_size, ref data @ ..] = row else {
        return None;
    };
    Some(Assignment {
        key: KeyPosition { id, mode },
        function_id,
        reported_size,
        data: &data[..data.len().min(RETURNED_DATA_CAPACITY)],
    })
}
