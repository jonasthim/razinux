//! Normal class-1 stage-bank contracts recovered from Naga middleware.
//!
//! This module performs no I/O. See docs/research/protocol-25.md for provenance,
//! stricter validation choices and outstanding physical acceptance.
use crate::{
    frame25::{EncodeError, Protocol25Encoder, Reply},
    protocol25::CommandStatus,
};
use serde::{Deserialize, Serialize};

const CLASS: u8 = 1;
const PAYLOAD_CAPACITY: usize = 80;
const HEADER_BYTES: usize = 3;
const ROW_BYTES: usize = 7;
const WIRE_ROWS: usize = (PAYLOAD_CAPACITY - HEADER_BYTES) / ROW_BYTES;
const NAGA_ROWS: usize = 5;
pub const DPI_MIN: u16 = 100;
pub const DPI_MAX: u16 = 20_000;
pub const DPI_STEP: u16 = 50;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Frame(EncodeError),
    DeviceStatus(CommandStatus),
    PayloadLength(usize),
    Class(u8),
    StageCount(usize),
    ActiveStage(usize),
    DpiValue(u16),
    NonzeroPadding,
    ReadbackMismatch,
}

/// A raw observed row. IDs and values are retained without normalisation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageRecord {
    pub id: u8,
    pub x: u16,
    pub y: u16,
    pub z: u16,
}

/// A structurally valid reply; this is not proof a requested write was applied.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub class_id: u8,
    pub active_stage: u8,
    pub stages: Vec<StageRecord>,
    pub padding_bytes: usize,
}
impl Observation {
    /// Recheck a typed worker observation against the decoder's structural
    /// bounds. Raw IDs/axis values remain data, never inferred capabilities.
    pub fn is_structurally_valid(&self) -> bool {
        self.class_id == CLASS
            && !self.stages.is_empty()
            && self.stages.len() <= WIRE_ROWS
            && self.active_stage > 0
            && usize::from(self.active_stage) <= self.stages.len()
            && self.padding_bytes <= PAYLOAD_CAPACITY - HEADER_BYTES - ROW_BYTES * self.stages.len()
    }
}

/// Validated intent after the caller has resolved visible/enabled stages.
///
/// One level represents disabled stage mode; normal Naga stage selection offers
/// two through five levels. The active index is zero-based in the input slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageWrite {
    active: usize,
    levels: Vec<[u16; 3]>,
}

impl StageWrite {
    pub fn new(active: usize, levels: &[[u16; 2]]) -> Result<Self, Error> {
        if levels.is_empty() || levels.len() > NAGA_ROWS {
            return Err(Error::StageCount(levels.len()));
        }
        if active >= levels.len() {
            return Err(Error::ActiveStage(active));
        }
        for value in levels.iter().flatten().copied() {
            if !(DPI_MIN..=DPI_MAX).contains(&value) || value % DPI_STEP != 0 {
                return Err(Error::DpiValue(value));
            }
        }
        Ok(Self {
            active,
            levels: levels.iter().map(|&[x, y]| [x, y, 0]).collect(),
        })
    }

    /// The caller has validated the captured bank for its product and firmware.
    #[cfg(feature = "viper-dpi-write-lab")]
    pub(super) fn restoring(bank: &Observation) -> Self {
        Self {
            active: usize::from(bank.active_stage) - 1,
            levels: bank
                .stages
                .iter()
                .map(|row| [row.x, row.y, row.z])
                .collect(),
        }
    }

    /// Encode intent only. A successful transfer/acknowledgement is not readback.
    pub fn encode(&self, encoder: &mut Protocol25Encoder) -> Result<[u8; 90], Error> {
        let size = HEADER_BYTES + ROW_BYTES * self.levels.len();
        let mut payload = [0; PAYLOAD_CAPACITY];
        payload[..HEADER_BYTES].copy_from_slice(&[
            CLASS,
            (self.active + 1) as u8,
            self.levels.len() as u8,
        ]);
        for (index, [x, y, z]) in self.levels.iter().enumerate() {
            let start = HEADER_BYTES + ROW_BYTES * index;
            payload[start] = index as u8;
            payload[start + 1..start + 3].copy_from_slice(&x.to_be_bytes());
            payload[start + 3..start + 5].copy_from_slice(&y.to_be_bytes());
            payload[start + 5..start + 7].copy_from_slice(&z.to_be_bytes());
        }
        encoder
            .encode([80, 4, 6], &payload, Some(size as u8))
            .map_err(Error::Frame)
    }

    /// Compare a separately queried observation with this intent.
    ///
    /// The reference runner expects returned IDs to equal sent IDs plus one.
    /// Physical renumbering is still unverified. Unlike its sentinel-based loop,
    /// this comparison also requires the entire count, selection and every row.
    /// It never treats a write acknowledgement or an empty prefix as readback.
    pub fn verify_readback(&self, observation: &Observation) -> Result<(), Error> {
        if !observation.is_structurally_valid()
            || usize::from(observation.active_stage) != self.active + 1
            || observation.stages.len() != self.levels.len()
            || observation.stages.iter().zip(&self.levels).enumerate().any(
                |(index, (row, [x, y, z]))| {
                    usize::from(row.id) != index + 1 || row.x != *x || row.y != *y || row.z != *z
                },
            )
        {
            return Err(Error::ReadbackMismatch);
        }
        Ok(())
    }
}

pub fn encode_query(encoder: &mut Protocol25Encoder) -> Result<[u8; 90], Error> {
    encoder
        .encode([80, 4, 0x86], &[CLASS], None)
        .map_err(Error::Frame)
}

/// Decode an already correlated reply using its advertised row count.
///
/// The wire holds up to eleven rows even though the Naga UI offers five.
/// Zero IDs are data, not terminators. Trailing padding must be zero; unknown
/// layouts fail explicitly instead of becoming successful setting observations.
pub fn decode_observation(reply: Reply<'_>) -> Result<Observation, Error> {
    if reply.status != CommandStatus::Success {
        return Err(Error::DeviceStatus(reply.status));
    }
    let data = reply.payload;
    if !(HEADER_BYTES..=PAYLOAD_CAPACITY).contains(&data.len()) {
        return Err(Error::PayloadLength(data.len()));
    }
    if data[0] != CLASS {
        return Err(Error::Class(data[0]));
    }
    let count = usize::from(data[2]);
    if count == 0 || count > WIRE_ROWS {
        return Err(Error::StageCount(count));
    }
    let required = HEADER_BYTES + ROW_BYTES * count;
    if data.len() < required {
        return Err(Error::PayloadLength(data.len()));
    }
    if data[1] == 0 || usize::from(data[1]) > count {
        return Err(Error::ActiveStage(usize::from(data[1])));
    }
    if data[required..].iter().any(|byte| *byte != 0) {
        return Err(Error::NonzeroPadding);
    }
    let stages = data[HEADER_BYTES..required]
        .chunks_exact(ROW_BYTES)
        .map(|row| StageRecord {
            id: row[0],
            x: u16::from_be_bytes([row[1], row[2]]),
            y: u16::from_be_bytes([row[3], row[4]]),
            z: u16::from_be_bytes([row[5], row[6]]),
        })
        .collect();
    Ok(Observation {
        class_id: data[0],
        active_stage: data[1],
        stages,
        padding_bytes: data.len() - required,
    })
}
