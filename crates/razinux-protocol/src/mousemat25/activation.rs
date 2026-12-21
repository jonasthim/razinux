//! Host lighting activation and default-exit report construction for mouse mats.
use super::MouseMatProtocol;
use crate::{
    frame25::{self, Protocol25Encoder},
    protocol25::CommandStatus,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceMode {
    pub mode: u8,
    pub parameter: u8,
}

/// Mode observation obtained by correlating a response with its read request.
#[derive(Debug, PartialEq, Eq)]
pub struct ModeRequest([u8; 90]);

#[derive(Debug, PartialEq, Eq)]
pub enum ModeReplyError {
    Frame(frame25::ReplyError),
    DeviceStatus(CommandStatus),
    PayloadLength(usize),
}

impl ModeRequest {
    pub fn encode(encoder: &mut Protocol25Encoder) -> Result<Self, frame25::EncodeError> {
        encoder.encode([2, 0, 0x84], &[], None).map(Self)
    }

    pub fn body(&self) -> &[u8; 90] {
        &self.0
    }

    pub fn decode(&self, report: &[u8]) -> Result<DeviceMode, ModeReplyError> {
        let reply = frame25::decode_reply(report, self.body()).map_err(ModeReplyError::Frame)?;
        if reply.status != CommandStatus::Success {
            return Err(ModeReplyError::DeviceStatus(reply.status));
        }
        let [mode, parameter] = reply.payload else {
            return Err(ModeReplyError::PayloadLength(reply.payload.len()));
        };
        Ok(DeviceMode {
            mode: *mode,
            parameter: *parameter,
        })
    }
}

impl MouseMatProtocol {
    pub(crate) fn encode_custom_frame(
        self,
        encoder: &mut Protocol25Encoder,
    ) -> Result<[u8; 90], frame25::EncodeError> {
        match self {
            Self::LegacyLed => encoder.encode([80, 3, 0x0a], &[5, 0], Some(2)),
            Self::Chroma => encoder.encode([80, 15, 2], &[0, 0, 8, 0, 0, 0], Some(6)),
        }
    }

    /// Original activation sequence following a successful mode read. The
    /// transport must execute reports in order and handle each response.
    pub fn encode_activation(
        self,
        observation: DeviceMode,
        encoder: &mut Protocol25Encoder,
    ) -> Result<Vec<[u8; 90]>, frame25::EncodeError> {
        let mut reports = Vec::with_capacity(2);
        if observation.mode != 3 {
            reports.push(encoder.encode([2, 0, 4], &[3, 0], None)?);
        }
        reports.push(self.encode_custom_frame(encoder)?);
        Ok(reports)
    }
}

/// Build the catalogue's original default-device exit reports. None denotes
/// an identity omitted from this particular reference builder. This is not a
/// captured pre-activation state and cannot verify restoration.
pub fn encode_catalogue_exit(
    product: u16,
    encoder: &mut Protocol25Encoder,
) -> Result<Option<[[u8; 90]; 2]>, frame25::EncodeError> {
    if MouseMatProtocol::for_catalogue_product(product) != Some(MouseMatProtocol::Chroma) {
        return Ok(None);
    }
    let effect = if product == 3077 {
        [1, 0, 4, 1, 40, 0]
    } else {
        [1, 0, 3, 0, 0, 0]
    };
    Ok(Some([
        encoder.encode([2, 0, 4], &[0, 0], None)?,
        encoder.encode([80, 15, 2], &effect, Some(6))?,
    ]))
}
