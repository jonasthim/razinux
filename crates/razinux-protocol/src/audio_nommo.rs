//! Nommo V2 Pro and Nommo V2 subwoofer report codec. See
//! `docs/research/nommo-v2-subwoofer-transport.md` for reference and scope.

use crate::frame25::{self, Protocol25Encoder};

pub const REPORT_ID: u8 = 7;
pub const REPORT_LENGTH: usize = 91;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    GetSubwoofer,
    SetSubwoofer(u8),
}

#[derive(Debug, PartialEq, Eq)]
pub enum EncodeError {
    InvalidLevel(u8),
    Frame(frame25::EncodeError),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReplyError {
    Frame(frame25::ReplyError),
    DeviceStatus { status: u8, retry: bool },
    PayloadLength(usize),
    UnexpectedProfile(u8),
}

#[derive(Debug, PartialEq, Eq)]
pub struct SubwooferReport {
    body: [u8; 90],
}

impl Command {
    pub fn encode(self, encoder: &mut Protocol25Encoder) -> Result<SubwooferReport, EncodeError> {
        let (header, payload) = match self {
            Self::GetSubwoofer => ([2, 8, 0x87], [0, 0]),
            Self::SetSubwoofer(level) if (1..=7).contains(&level) => ([2, 8, 7], [0, level]),
            Self::SetSubwoofer(level) => return Err(EncodeError::InvalidLevel(level)),
        };
        let body = encoder
            .encode(header, &payload, None)
            .map_err(EncodeError::Frame)?;
        Ok(SubwooferReport { body })
    }
}

impl SubwooferReport {
    pub fn bytes(&self) -> [u8; REPORT_LENGTH] {
        let mut report = [0; REPORT_LENGTH];
        report[0] = REPORT_ID;
        report[1..].copy_from_slice(&self.body);
        report
    }

    /// Decode the reference bridge body or a report with ID 7. A setter's
    /// response is an acknowledgement; an independent read is required to
    /// verify application. Raw getter levels are preserved.
    pub fn decode(&self, report: &[u8]) -> Result<u8, ReplyError> {
        let body = match report.len() {
            90 => report,
            REPORT_LENGTH if report[0] == REPORT_ID => &report[1..],
            REPORT_LENGTH => {
                return Err(ReplyError::Frame(frame25::ReplyError::ReportId(report[0])));
            }
            length => return Err(ReplyError::Frame(frame25::ReplyError::Length(length))),
        };
        let reply = frame25::decode_reply(body, &self.body).map_err(ReplyError::Frame)?;
        if body[0] != 2 {
            return Err(ReplyError::DeviceStatus {
                status: body[0],
                retry: matches!(body[0], 0 | 1 | 3 | 4),
            });
        }
        if reply.payload.len() < 2 {
            return Err(ReplyError::PayloadLength(reply.payload.len()));
        }
        if reply.payload[0] != 0 {
            return Err(ReplyError::UnexpectedProfile(reply.payload[0]));
        }
        Ok(reply.payload[1])
    }
}
