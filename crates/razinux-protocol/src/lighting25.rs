//! Shared protocol 2.5 readback of brightness stored for a profile and region.
use crate::{
    frame25::{EncodeError, Protocol25Encoder, Reply},
    protocol25::CommandStatus,
};
use std::num::NonZeroU8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoredBrightness {
    pub profile_id: NonZeroU8,
    pub region_id: NonZeroU8,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BrightnessReadError {
    DeviceStatus(CommandStatus),
    PayloadLength(usize),
    SelectorMismatch,
}

impl StoredBrightness {
    const HEADER: [u8; 3] = [3, 0x0f, 0x84];

    fn selectors(self) -> [u8; 2] {
        [self.profile_id.get(), self.region_id.get()]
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
