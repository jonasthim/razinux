//! AudioValkyrie general-message codec for the six current BlackShark V3 and V3 Pro products.
//! See `docs/research/blackshark-v3-microphone-transport.md` for the inert reference replay and
//! outstanding physical transport validation. This module has no device I/O.

pub const REPORT_LENGTH: usize = 64;
const REPORT_ID: u8 = 2;
const TRANSACTION_ID: u8 = 96;
const HEADER_OFFSET: usize = 10;
const CHECKSUM_OFFSET: usize = REPORT_LENGTH - 2;
const SUCCESS: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Direct,
    ReceiverHeadset,
}

/// Firmware status values recovered from the V3 Pro ANC feature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AncStatus {
    Off = 0,
    On = 1,
    Ambient = 80,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    GetSidetone,
    SetSidetone(bool),
    GetSidetoneVolume,
    SetSidetoneVolume(u8),
    GetMicrophonePreset,
    SetMicrophonePreset(u8),
    GetMicrophoneBands,
    GetActiveNoiseCancellation,
    SetActiveNoiseCancellation { status: AncStatus, level: u8 },
    GetGameChatBalance,
    SetGameChatBalance(u8),
    SetMicrophoneBands([i8; 10]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    InvalidPreset(u8),
    InvalidAncLevel(u8),
    InvalidGameChatBalance(u8),
    InvalidBand(i8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Response {
    Sidetone(bool),
    SidetoneVolume(u8),
    MicrophonePreset(u8),
    MicrophoneBands([i8; 10]),
    GameChatBalance(u8),
    ActiveNoiseCancellation { status: AncStatus, level: u8 },
    AncAcknowledged([u8; 2]),
    Acknowledged(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplyError {
    ReportLength(usize),
    ReportId(u8),
    TransactionId(u8),
    Header([u8; 2]),
    DeviceStatus { status: u8, retry: bool },
    InvalidSidetone(u8),
    InvalidAncStatus(u8),
    InvalidGameChatBalance(u8),
    InvalidBand(u8),
}

impl Command {
    fn command_id(self) -> u8 {
        match self {
            Self::GetActiveNoiseCancellation => 0x12,
            Self::SetActiveNoiseCancellation { .. } => 0x92,
            Self::GetSidetone => 0x18,
            Self::SetSidetone(_) => 0x98,
            Self::GetSidetoneVolume => 0x19,
            Self::SetSidetoneVolume(_) => 0x99,
            Self::GetMicrophonePreset => 0x16,
            Self::SetMicrophonePreset(_) => 0x96,
            Self::GetMicrophoneBands => 0x17,
            Self::SetMicrophoneBands(_) => 0x97,
            Self::GetGameChatBalance => 0x5c,
            Self::SetGameChatBalance(_) => 0xdc,
        }
    }

    pub fn encode(self, route: Route) -> Result<[u8; REPORT_LENGTH], EncodeError> {
        let mut payload = [0; 10];
        let length = match self {
            Self::SetActiveNoiseCancellation { status, level } => {
                if !(1..=4).contains(&level) {
                    return Err(EncodeError::InvalidAncLevel(level));
                }
                payload[..2].copy_from_slice(&[status as u8, level]);
                2
            }
            Self::SetSidetone(enabled) => {
                payload[0] = u8::from(enabled);
                1
            }
            Self::SetSidetoneVolume(volume) => {
                payload[0] = volume;
                1
            }
            Self::SetGameChatBalance(balance) => {
                if balance > 20 {
                    return Err(EncodeError::InvalidGameChatBalance(balance));
                }
                payload[0] = balance;
                1
            }
            Self::SetMicrophonePreset(preset) => {
                if !(32..=35).contains(&preset) {
                    return Err(EncodeError::InvalidPreset(preset));
                }
                payload[0] = preset;
                1
            }
            Self::SetMicrophoneBands(bands) => {
                for (encoded, gain) in payload.iter_mut().zip(bands) {
                    if gain == i8::MIN {
                        return Err(EncodeError::InvalidBand(gain));
                    }
                    *encoded = if gain < 0 {
                        128 + gain.unsigned_abs()
                    } else {
                        gain as u8
                    };
                }
                payload.len()
            }
            _ => 0,
        };
        let mut frame = [0; REPORT_LENGTH];
        frame[0] = REPORT_ID;
        frame[2] = TRANSACTION_ID;
        frame[6] = 4 + length as u8;
        frame[9] = match route {
            Route::Direct => 0,
            Route::ReceiverHeadset => 128,
        };
        frame[HEADER_OFFSET..HEADER_OFFSET + 3].copy_from_slice(&[
            self.command_id(),
            0,
            length as u8,
        ]);
        frame[HEADER_OFFSET + 3..HEADER_OFFSET + 3 + length].copy_from_slice(&payload[..length]);
        frame[CHECKSUM_OFFSET] = frame[..CHECKSUM_OFFSET]
            .iter()
            .fold(0, |checksum, &byte| checksum ^ byte);
        Ok(frame)
    }

    /// The reference correlates the report ID, transaction and first two command bytes.
    /// A successful setter response is an acknowledgement; it does not establish readback.
    pub fn decode(self, report: &[u8]) -> Result<Response, ReplyError> {
        if report.len() != REPORT_LENGTH {
            return Err(ReplyError::ReportLength(report.len()));
        }
        if report[0] != REPORT_ID {
            return Err(ReplyError::ReportId(report[0]));
        }
        if report[2] != TRANSACTION_ID {
            return Err(ReplyError::TransactionId(report[2]));
        }
        let header = [report[HEADER_OFFSET], report[HEADER_OFFSET + 1]];
        if header != [self.command_id(), 1] {
            return Err(ReplyError::Header(header));
        }
        if report[1] != SUCCESS {
            return Err(ReplyError::DeviceStatus {
                status: report[1],
                retry: matches!(report[1], 1 | 3),
            });
        }
        let value = report[HEADER_OFFSET + 3];
        match self {
            Self::GetActiveNoiseCancellation => {
                let status = match value {
                    0 => AncStatus::Off,
                    1 => AncStatus::On,
                    80 => AncStatus::Ambient,
                    _ => return Err(ReplyError::InvalidAncStatus(value)),
                };
                Ok(Response::ActiveNoiseCancellation {
                    status,
                    level: report[HEADER_OFFSET + 4],
                })
            }
            Self::SetActiveNoiseCancellation { .. } => Ok(Response::AncAcknowledged([
                value,
                report[HEADER_OFFSET + 4],
            ])),
            Self::GetSidetone => match value {
                0 => Ok(Response::Sidetone(false)),
                1 => Ok(Response::Sidetone(true)),
                _ => Err(ReplyError::InvalidSidetone(value)),
            },
            Self::GetSidetoneVolume => Ok(Response::SidetoneVolume(value)),
            Self::GetMicrophonePreset => Ok(Response::MicrophonePreset(value)),
            Self::GetGameChatBalance => {
                if value > 20 {
                    return Err(ReplyError::InvalidGameChatBalance(value));
                }
                Ok(Response::GameChatBalance(value))
            }
            Self::GetMicrophoneBands => {
                let mut gains = [0; 10];
                for (gain, &encoded) in gains
                    .iter_mut()
                    .zip(&report[HEADER_OFFSET + 3..HEADER_OFFSET + 13])
                {
                    *gain = match encoded {
                        0..=127 => encoded as i8,
                        128 => return Err(ReplyError::InvalidBand(encoded)),
                        _ => -((encoded - 128) as i8),
                    };
                }
                Ok(Response::MicrophoneBands(gains))
            }
            _ => Ok(Response::Acknowledged(value)),
        }
    }
}
