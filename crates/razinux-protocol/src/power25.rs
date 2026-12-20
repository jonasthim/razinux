//! Read-only protocol 2.5 power preferences. Reference evidence is recorded in
//! docs/research/hyperspeed-receiver-routes.md.
use crate::{
    frame25::{EncodeError, Protocol25Encoder, Reply},
    protocol25::CommandStatus,
};

#[derive(Debug, PartialEq, Eq)]
pub enum LowPowerModeReadError {
    DeviceStatus(CommandStatus),
    PayloadLength(usize),
}

/// Query the device's low-power preference as a raw byte. The current reference
/// renderer also uses a separate critical battery level; the two are independent.
pub fn encode_low_power_mode_read(
    encoder: &mut Protocol25Encoder,
) -> Result<[u8; 90], EncodeError> {
    encoder.encode([1, 7, 0x95], &[], None)
}

/// Decode an already correlated response. The vendor getter exposes its first
/// data byte directly. Razinux requires the one-byte response shape.
pub fn decode_low_power_mode_read(reply: Reply<'_>) -> Result<u8, LowPowerModeReadError> {
    if reply.status != CommandStatus::Success {
        return Err(LowPowerModeReadError::DeviceStatus(reply.status));
    }
    let [raw] = reply.payload else {
        return Err(LowPowerModeReadError::PayloadLength(reply.payload.len()));
    };
    Ok(*raw)
}
