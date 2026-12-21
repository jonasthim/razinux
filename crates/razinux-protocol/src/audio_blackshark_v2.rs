//! BlackShark V2 Pro (2023) Mxic hardware playback EQ packet codec.
//! Recovered from the pinned AudioMxicDevice middleware and its command table.
//! See `docs/research/blackshark-v2-pro-firmware-eq.md` for the inert replay.
//! Physical firmware application and Linux endpoint selection remain unverified.

pub const REPORT_LENGTH: usize = 64;
const REPORT_ID: u8 = 2;
const MAX_PAYLOAD_LENGTH: usize = REPORT_LENGTH - 10;
const HARDWARE_GAIN_DB: std::ops::RangeInclusive<i8> = -5..=5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SpeakerPreset {
    Default = 0,
    Game = 7,
    Music = 8,
    Movie = 9,
    ApexLegends = 250,
    Csgo = 251,
    Valorant = 252,
    Fortnite = 253,
    CallOfDuty = 254,
    Custom = 255,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SpeakerGroup {
    Standard = 1,
    Esports = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    SetRemoteMode(bool),
    GetPreset,
    SetPreset(SpeakerPreset),
    GetGroup,
    SetGroup(SpeakerGroup),
    GetBands,
    SetBands([i8; 10]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    InvalidGain(i8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplyError {
    ReportLength(usize),
    ReportId(u8),
    MalformedMessage,
    UnexpectedReply,
    AmbiguousReply,
    RemoteModeUsesInputAcknowledgement,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Response {
    /// The reference returns raw firmware values, including unknown values.
    Preset(u8),
    Group(u8),
    Bands([u8; 10]),
    /// A correlated setter result does not prove that the setting is effective.
    Acknowledged(u8),
}

impl Command {
    pub fn encode(self) -> Result<[u8; REPORT_LENGTH], EncodeError> {
        let mut command = [0; 13];
        let length = match self {
            Self::SetRemoteMode(enabled) => {
                command[..2].copy_from_slice(&[0xe1, u8::from(enabled)]);
                2
            }
            Self::GetPreset => {
                command[0] = 0x13;
                3
            }
            Self::GetGroup => {
                command[0] = 0x1d;
                3
            }
            Self::GetBands => {
                command[0] = 0x15;
                3
            }
            Self::SetPreset(preset) => {
                command[..4].copy_from_slice(&[0x93, 0, 1, preset as u8]);
                4
            }
            Self::SetGroup(group) => {
                command[..4].copy_from_slice(&[0x9d, 0, 1, group as u8]);
                4
            }
            Self::SetBands(gains) => {
                command[..3].copy_from_slice(&[0x95, 0, 10]);
                for (encoded, gain) in command[3..].iter_mut().zip(gains) {
                    if !HARDWARE_GAIN_DB.contains(&gain) {
                        return Err(EncodeError::InvalidGain(gain));
                    }
                    *encoded = gain as u8;
                }
                13
            }
        };
        let command_type = if matches!(self, Self::SetRemoteMode(_)) {
            14
        } else {
            8
        };
        let mut report = [0; REPORT_LENGTH];
        report[..10].copy_from_slice(&[
            REPORT_ID,
            128,
            (length + 5) as u8,
            0,
            0,
            80,
            65,
            command_type,
            0,
            length as u8,
        ]);
        report[10..10 + length].copy_from_slice(&command[..length]);
        Ok(report)
    }

    const fn response_header(self) -> Option<[u8; 3]> {
        match self {
            Self::SetRemoteMode(_) => None,
            Self::GetPreset => Some([0x13, 1, 1]),
            Self::SetPreset(_) => Some([0x93, 1, 1]),
            Self::GetGroup => Some([0x1d, 1, 1]),
            Self::SetGroup(_) => Some([0x9d, 1, 1]),
            Self::GetBands => Some([0x15, 1, 10]),
            Self::SetBands(_) => Some([0x95, 1, 1]),
        }
    }

    /// The original transport waits for a successful input report after each
    /// write. Remote-mode requests stop there; EQ requests then read the
    /// correlated response. Empty or unexpected acknowledgements are rejected.
    pub fn input_acknowledged(input: &[u8]) -> bool {
        input.first() == Some(&79)
    }

    pub fn decode(self, report: &[u8]) -> Result<Response, ReplyError> {
        let expected = self
            .response_header()
            .ok_or(ReplyError::RemoteModeUsesInputAcknowledgement)?;
        if !(2..=REPORT_LENGTH).contains(&report.len()) {
            return Err(ReplyError::ReportLength(report.len()));
        }
        if report[0] != REPORT_ID {
            return Err(ReplyError::ReportId(report[0]));
        }
        let mut messages = report
            .get(2..2 + usize::from(report[1]))
            .ok_or(ReplyError::MalformedMessage)?;
        let mut matched = None;
        while !messages.is_empty() {
            let header = messages.get(..10).ok_or(ReplyError::MalformedMessage)?;
            if header[..2] != [80, 73] {
                return Err(ReplyError::MalformedMessage);
            }
            let length = usize::from(u16::from_le_bytes([header[8], header[9]]));
            if length > MAX_PAYLOAD_LENGTH {
                return Err(ReplyError::MalformedMessage);
            }
            let message = messages
                .get(10..10 + length)
                .ok_or(ReplyError::MalformedMessage)?;
            messages = &messages[10 + length..];
            if let Some(payload) = message.strip_prefix(&expected) {
                if payload.len() != usize::from(expected[2]) || header[2] != 8 {
                    return Err(ReplyError::MalformedMessage);
                }
                if matched.replace(payload).is_some() {
                    return Err(ReplyError::AmbiguousReply);
                }
            }
        }
        let payload = matched.ok_or(ReplyError::UnexpectedReply)?;
        let response = match self {
            Self::GetPreset => Response::Preset(payload[0]),
            Self::GetGroup => Response::Group(payload[0]),
            Self::GetBands => Response::Bands(
                payload
                    .try_into()
                    .map_err(|_| ReplyError::MalformedMessage)?,
            ),
            _ => Response::Acknowledged(payload[0]),
        };
        Ok(response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // First request is the observed remote-mode command before every operation.
    fn original_request(prefix: &[u8]) -> [u8; REPORT_LENGTH] {
        let mut bytes = [0; REPORT_LENGTH];
        bytes[..prefix.len()].copy_from_slice(prefix);
        bytes
    }

    fn original_reply(header: [u8; 3], payload: &[u8]) -> [u8; REPORT_LENGTH] {
        let mut bytes = [0; REPORT_LENGTH];
        let length = header.len() + payload.len();
        bytes[..12].copy_from_slice(&[
            2,
            (10 + length) as u8,
            80,
            73,
            8,
            0,
            0,
            0,
            0,
            0,
            length as u8,
            0,
        ]);
        bytes[12..15].copy_from_slice(&header);
        bytes[15..15 + payload.len()].copy_from_slice(payload);
        bytes
    }

    #[test]
    fn matches_original_remote_mode_and_hardware_eq_packets() {
        let gains = [-5, -4, -3, 0, 1, 2, 3, 4, 5, 0];
        let raw = [251, 252, 253, 0, 1, 2, 3, 4, 5, 0];
        type ReplayCase<'a> = (Command, &'a [u8], [u8; 3], &'a [u8], Response);
        let cases: [ReplayCase<'_>; 6] = [
            (
                Command::GetPreset,
                &[2, 128, 8, 0, 0, 80, 65, 8, 0, 3, 19, 0, 0],
                [19, 1, 1],
                &[251],
                Response::Preset(251),
            ),
            (
                Command::SetPreset(SpeakerPreset::Custom),
                &[2, 128, 9, 0, 0, 80, 65, 8, 0, 4, 147, 0, 1, 255],
                [147, 1, 1],
                &[255],
                Response::Acknowledged(255),
            ),
            (
                Command::GetGroup,
                &[2, 128, 8, 0, 0, 80, 65, 8, 0, 3, 29, 0, 0],
                [29, 1, 1],
                &[2],
                Response::Group(2),
            ),
            (
                Command::SetGroup(SpeakerGroup::Standard),
                &[2, 128, 9, 0, 0, 80, 65, 8, 0, 4, 157, 0, 1, 1],
                [157, 1, 1],
                &[1],
                Response::Acknowledged(1),
            ),
            (
                Command::GetBands,
                &[2, 128, 8, 0, 0, 80, 65, 8, 0, 3, 21, 0, 0],
                [21, 1, 10],
                &raw,
                Response::Bands(raw),
            ),
            (
                Command::SetBands(gains),
                &[
                    2, 128, 18, 0, 0, 80, 65, 8, 0, 13, 149, 0, 10, 251, 252, 253, 0, 1, 2, 3, 4,
                    5, 0,
                ],
                [149, 1, 1],
                &[0],
                Response::Acknowledged(0),
            ),
        ];
        assert_eq!(
            Command::SetRemoteMode(true).encode().unwrap(),
            original_request(&[2, 128, 7, 0, 0, 80, 65, 14, 0, 2, 225, 1])
        );
        for (command, prefix, header, payload, response) in cases {
            assert_eq!(command.encode().unwrap(), original_request(prefix));
            assert_eq!(
                command.decode(&original_reply(header, payload)),
                Ok(response)
            );
        }
    }

    #[test]
    fn rejects_invalid_gains_incomplete_and_unrelated_replies() {
        assert_eq!(
            Command::SetBands([-6; 10]).encode(),
            Err(EncodeError::InvalidGain(-6))
        );
        assert!(!Command::input_acknowledged(&[]));
        assert!(!Command::input_acknowledged(&[70]));
        assert!(Command::input_acknowledged(&[79]));
        let good = original_reply([21, 1, 10], &[0; 10]);
        assert_eq!(
            Command::GetGroup.decode(&good),
            Err(ReplyError::UnexpectedReply)
        );
        assert_eq!(
            Command::SetRemoteMode(true).decode(&good),
            Err(ReplyError::RemoteModeUsesInputAcknowledgement)
        );
        assert_eq!(
            Command::GetBands.decode(&good[..18]),
            Err(ReplyError::MalformedMessage)
        );
        let bad = original_reply([21, 1, 10], &[0; 9]);
        assert_eq!(
            Command::GetBands.decode(&bad),
            Err(ReplyError::MalformedMessage)
        );
        let mut bad = good;
        bad[12] = 29;
        assert_eq!(
            Command::GetBands.decode(&bad),
            Err(ReplyError::UnexpectedReply)
        );
        let mut bad = good;
        bad[4] = 14;
        assert_eq!(
            Command::GetBands.decode(&bad),
            Err(ReplyError::MalformedMessage)
        );
    }
}
