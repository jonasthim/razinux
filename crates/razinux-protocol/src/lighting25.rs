//! Shared protocol 2.5 lighting reports.
use crate::{
    frame25::{EncodeError, Protocol25Encoder, Reply},
    protocol25::CommandStatus,
};
use std::num::NonZeroU8;

const MATRIX_HEADER_SIZE: usize = 5;
const MATRIX_PAYLOAD_CAPACITY: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatrixRow<'a> {
    pub profile: u8,
    pub region: u8,
    pub row: u8,
    pub first_column: u8,
    pub colours: &'a [[u8; 3]],
}

#[derive(Debug, PartialEq, Eq)]
pub enum MatrixRowError {
    ColumnCount,
    ColumnRange,
    Protocol(EncodeError),
}

impl MatrixRow<'_> {
    pub const MAX_COLOURS: usize = (MATRIX_PAYLOAD_CAPACITY - MATRIX_HEADER_SIZE) / 3;

    /// Encode the observed class 0x0f command 0x03 row with an inclusive
    /// last column. Addressing and geometry come from the caller.
    pub fn encode(self, encoder: &mut Protocol25Encoder) -> Result<[u8; 90], MatrixRowError> {
        if !(1..=Self::MAX_COLOURS).contains(&self.colours.len()) {
            return Err(MatrixRowError::ColumnCount);
        }
        let last_column = self
            .first_column
            .checked_add((self.colours.len() - 1) as u8)
            .ok_or(MatrixRowError::ColumnRange)?;
        let size = MATRIX_HEADER_SIZE + self.colours.len() * 3;
        let mut payload = [0; MATRIX_PAYLOAD_CAPACITY];
        payload[..MATRIX_HEADER_SIZE].copy_from_slice(&[
            self.profile,
            self.region,
            self.row,
            self.first_column,
            last_column,
        ]);
        for (output, colour) in payload[MATRIX_HEADER_SIZE..size]
            .chunks_exact_mut(3)
            .zip(self.colours)
        {
            output.copy_from_slice(colour);
        }
        encoder
            .encode([size as u8, 0x0f, 0x03], &payload[..size], None)
            .map_err(MatrixRowError::Protocol)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrightnessQuery {
    profile_selector: u8,
    region_id: NonZeroU8,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BrightnessReadError {
    DeviceStatus(CommandStatus),
    PayloadLength(usize),
    SelectorMismatch,
}

impl BrightnessQuery {
    const HEADER: [u8; 3] = [3, 0x0f, 0x84];

    pub fn live(region_id: NonZeroU8) -> Self {
        Self {
            profile_selector: 0,
            region_id,
        }
    }

    pub fn stored(profile_id: NonZeroU8, region_id: NonZeroU8) -> Self {
        Self {
            profile_selector: profile_id.get(),
            region_id,
        }
    }

    fn selectors(self) -> [u8; 2] {
        [self.profile_selector, self.region_id.get()]
    }

    pub fn encode(self, encoder: &mut Protocol25Encoder) -> Result<[u8; 90], EncodeError> {
        encoder.encode(Self::HEADER, &self.selectors(), None)
    }

    pub fn decode(self, reply: Reply<'_>) -> Result<u8, BrightnessReadError> {
        if reply.status != CommandStatus::Success {
            return Err(BrightnessReadError::DeviceStatus(reply.status));
        }
        let [profile_id, region_id, raw] = reply.payload else {
            return Err(BrightnessReadError::PayloadLength(reply.payload.len()));
        };
        if [*profile_id, *region_id] != self.selectors() {
            return Err(BrightnessReadError::SelectorMismatch);
        }
        Ok(*raw)
    }
}
