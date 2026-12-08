//! Independently reconstructed protocol 2.5 frames; see docs/research/protocol-25.md.
use crate::protocol25::{CommandStatus, get_command_send_status};

#[derive(Debug, Default)]
pub struct Protocol25Encoder {
    transaction_id: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub enum EncodeError {
    PayloadSize(u8),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReplyError {
    Length(usize),
    ReportId(u8),
    PayloadSize(u8),
    Checksum,
    Correlation,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Reply<'a> {
    pub status: CommandStatus,
    pub payload: &'a [u8],
}

impl Protocol25Encoder {
    /// Encode a 90-byte report body (without the hidraw report-ID prefix).
    ///
    /// Header fields are payload size, command class and command ID. As in the
    /// reference, a positive override replaces the size; data beyond that size
    /// is ignored and missing data is zero-filled. Sizes above the 80-byte
    /// payload capacity are rejected before consuming a transaction ID.
    pub fn encode(
        &mut self,
        header: [u8; 3],
        payload: &[u8],
        packet_size_override: Option<u8>,
    ) -> Result<[u8; 90], EncodeError> {
        let size = packet_size_override
            .filter(|size| *size > 0)
            .unwrap_or(header[0]);
        if size > 80 {
            return Err(EncodeError::PayloadSize(size));
        }
        let mut frame = [0; 90];
        frame[1] = self.transaction_id;
        self.transaction_id = (self.transaction_id + 1) % 31;
        frame[5..8].copy_from_slice(&[size, header[1], header[2]]);
        let copied = payload.len().min(usize::from(size));
        frame[8..8 + copied].copy_from_slice(&payload[..copied]);
        frame[88] = checksum(&frame);
        Ok(frame)
    }
}

fn checksum(frame: &[u8]) -> u8 {
    frame[2..88].iter().fold(0, |sum, byte| sum ^ byte)
}

/// Decode a full protocol 2.5 body, optionally prefixed with report ID zero.
///
/// Length, payload capacity and checksum checks are additional fail-closed
/// validation. The middleware correlates transaction/class/command before
/// interpreting status. A valid frame can still report a device failure.
pub fn decode_reply<'a>(data: &'a [u8], sent: &[u8; 90]) -> Result<Reply<'a>, ReplyError> {
    let frame = match data.len() {
        90 => data,
        91 if data[0] == 0 => &data[1..],
        91 => return Err(ReplyError::ReportId(data[0])),
        len => return Err(ReplyError::Length(len)),
    };
    if frame[5] > 80 {
        return Err(ReplyError::PayloadSize(frame[5]));
    }
    if frame[88] != checksum(frame) {
        return Err(ReplyError::Checksum);
    }
    if frame[1] != sent[1] || frame[6..8] != sent[6..8] {
        return Err(ReplyError::Correlation);
    }
    Ok(Reply {
        status: get_command_send_status(frame, [sent[6], sent[7]]),
        payload: &frame[8..8 + usize::from(frame[5])],
    })
}
