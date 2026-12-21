//! Barracuda X Chroma audio codec recovered from the current MabelT3C
//! and BillieT2 reference. Hardware routing and readback remain unverified.

use crate::audio_report;
pub use crate::audio_report::{REPORT_LENGTH, ReportError, Route};

const MAX_HARDWARE_LEVEL: u8 = 15;
const SPEAKER_EQ_GAIN_DB: std::ops::RangeInclusive<i8> = -6..=6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SpeakerPreset {
    Default = 0,
    Game = 7,
    Music = 8,
    Movie = 9,
    Custom = 255,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChargingStatus {
    NotCharging,
    Charging,
    ChargingFailed,
    Unknown(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    GetSidetone,
    SetSidetone(bool),
    GetSidetoneVolume,
    SetSidetoneVolume(u8),
    GetSpeakerPreset,
    SetSpeakerPreset(SpeakerPreset),
    GetSpeakerBands,
    SetSpeakerBands([i8; 10]),
    GetSpeakerGroup,
    SetSpeakerGroup(u8),
    GetSpeakerEqEnabled,
    SetSpeakerEqEnabled(bool),
    GetBrightness,
    SetBrightness(u8),
    GetBatteryStatus,
    GetChargingStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    InvalidPercentage(u8),
    InvalidGain(i8),
    InvalidGroup(u8),
    InvalidPixelCount(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Response {
    Sidetone(bool),
    SidetoneVolume { raw: u8, percent: u8 },
    SpeakerPreset(SpeakerPreset),
    SpeakerBands([i8; 10]),
    SpeakerGroup(u8),
    SpeakerEqEnabled(bool),
    Brightness { raw: u8, percent: u8 },
    BatteryLevel(u8),
    ChargingStatus(ChargingStatus),
    Acknowledged(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplyError {
    Report(ReportError),
    InvalidSidetone(u8),
    InvalidHardwareLevel(u8),
    InvalidSpeakerPreset(u8),
    InvalidSpeakerEqStatus(u8),
}

impl Command {
    const fn id(self) -> u8 {
        match self {
            Self::GetSidetone => 0x18,
            Self::SetSidetone(_) => 0x98,
            Self::GetSidetoneVolume => 0x19,
            Self::SetSidetoneVolume(_) => 0x99,
            Self::GetSpeakerPreset => 0x13,
            Self::SetSpeakerPreset(_) => 0x93,
            Self::GetSpeakerBands => 0x15,
            Self::SetSpeakerBands(_) => 0x95,
            Self::GetSpeakerGroup => 0x1d,
            Self::SetSpeakerGroup(_) => 0x9d,
            Self::GetSpeakerEqEnabled => 0x1e,
            Self::SetSpeakerEqEnabled(_) => 0x9e,
            Self::GetBrightness => 0x41,
            Self::SetBrightness(_) => 0xc1,
            Self::GetBatteryStatus => 0x21,
            Self::GetChargingStatus => 0x2a,
        }
    }

    pub fn encode(self, route: Route) -> Result<[u8; REPORT_LENGTH], EncodeError> {
        let mut payload = [0; 10];
        let length = match self {
            Self::SetSidetone(enabled) | Self::SetSpeakerEqEnabled(enabled) => {
                payload[0] = u8::from(enabled);
                1
            }
            Self::SetSidetoneVolume(percent) => {
                if percent > 100 {
                    return Err(EncodeError::InvalidPercentage(percent));
                }
                payload[0] = (u16::from(percent) * u16::from(MAX_HARDWARE_LEVEL) / 100) as u8;
                1
            }
            Self::SetBrightness(percent) => {
                if percent > 100 {
                    return Err(EncodeError::InvalidPercentage(percent));
                }
                payload[0] = ((u16::from(percent) * 255 + 50) / 100) as u8;
                1
            }
            Self::SetSpeakerPreset(preset) => {
                payload[0] = preset as u8;
                1
            }
            Self::SetSpeakerGroup(group) => {
                if group != 1 {
                    return Err(EncodeError::InvalidGroup(group));
                }
                payload[0] = group;
                1
            }
            Self::SetSpeakerBands(gains) => {
                for (encoded, gain) in payload.iter_mut().zip(gains) {
                    if !SPEAKER_EQ_GAIN_DB.contains(&gain) {
                        return Err(EncodeError::InvalidGain(gain));
                    }
                    *encoded = gain as u8;
                }
                payload.len()
            }
            _ => 0,
        };
        Ok(audio_report::encode(self.id(), &payload[..length], route))
    }

    /// The firmware setter response acknowledges the command. A separate get
    /// operation is required to observe the effective, quantised level.
    pub fn decode(self, report: &[u8]) -> Result<Response, ReplyError> {
        let payload = audio_report::reply_payload(self.id(), report).map_err(ReplyError::Report)?;
        let value = payload[0];
        match self {
            Self::GetSidetone => match value {
                0 => Ok(Response::Sidetone(false)),
                1 => Ok(Response::Sidetone(true)),
                _ => Err(ReplyError::InvalidSidetone(value)),
            },
            Self::GetSidetoneVolume => {
                if value > MAX_HARDWARE_LEVEL {
                    return Err(ReplyError::InvalidHardwareLevel(value));
                }
                Ok(Response::SidetoneVolume {
                    raw: value,
                    percent: (u16::from(value) * 100).div_ceil(u16::from(MAX_HARDWARE_LEVEL)) as u8,
                })
            }
            Self::GetBatteryStatus => Ok(Response::BatteryLevel(value)),
            Self::GetChargingStatus => Ok(Response::ChargingStatus(match value {
                0 => ChargingStatus::NotCharging,
                1 => ChargingStatus::Charging,
                2 => ChargingStatus::ChargingFailed,
                other => ChargingStatus::Unknown(other),
            })),
            Self::GetBrightness => Ok(Response::Brightness {
                raw: value,
                percent: ((u16::from(value) * 100 + 127) / 255) as u8,
            }),
            Self::GetSpeakerPreset => {
                let preset = match value {
                    0 => SpeakerPreset::Default,
                    7 => SpeakerPreset::Game,
                    8 => SpeakerPreset::Music,
                    9 => SpeakerPreset::Movie,
                    255 => SpeakerPreset::Custom,
                    _ => return Err(ReplyError::InvalidSpeakerPreset(value)),
                };
                Ok(Response::SpeakerPreset(preset))
            }
            Self::GetSpeakerBands => {
                let mut gains = [0; 10];
                for (gain, &encoded) in gains.iter_mut().zip(payload) {
                    *gain = encoded as i8;
                }
                Ok(Response::SpeakerBands(gains))
            }
            Self::GetSpeakerGroup => Ok(Response::SpeakerGroup(value)),
            Self::GetSpeakerEqEnabled => match value {
                0 => Ok(Response::SpeakerEqEnabled(false)),
                1 => Ok(Response::SpeakerEqEnabled(true)),
                _ => Err(ReplyError::InvalidSpeakerEqStatus(value)),
            },
            _ => Ok(Response::Acknowledged(value)),
        }
    }
}

/// Encode a single Chroma row of up to six RGB pixels. The reference sends
/// this custom frame without waiting for a device response. Physical LED
/// geometry and application of the frame remain unverified.
pub fn encode_chroma_row(
    route: Route,
    pixels: &[[u8; 3]],
) -> Result<[u8; REPORT_LENGTH], EncodeError> {
    if !(1..=6).contains(&pixels.len()) {
        return Err(EncodeError::InvalidPixelCount(pixels.len()));
    }
    let mut report = audio_report::empty(route);
    let rgb = pixels.as_flattened();
    report[6] = (6 + rgb.len()) as u8;
    report[7..9].copy_from_slice(&[15, 3]);
    report[14] = (pixels.len() - 1) as u8;
    report[15..15 + rgb.len()].copy_from_slice(rgb);
    Ok(report)
}
