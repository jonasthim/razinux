//! Mouse mat brightness reports reconstructed from the current product middleware.
//!
//! See `docs/research/mousemat-native-brightness.md`. These codecs have no
//! device admission or transport capability of their own.
use crate::{
    frame25::{self, Protocol25Encoder},
    protocol25::CommandStatus,
};

pub mod activation;
pub mod frame;
pub mod tidal;
pub mod uniform;

pub const REPORT_ID: u8 = 0;
pub const REPORT_LENGTH: usize = 91;
const PROFILE_SELECTOR: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseMatProtocol {
    LegacyLed,
    Chroma,
}

impl MouseMatProtocol {
    /// Class registered by the original middleware for the catalogue product.
    pub fn for_catalogue_product(product: u16) -> Option<Self> {
        match product {
            3072 => Some(Self::LegacyLed),
            3073 | 3074 | 3076 | 3077 | 3078 | 3080 => Some(Self::Chroma),
            _ => None,
        }
    }

    /// The region explicitly configured for the runner, or the Chroma
    /// all-region selector whose getter discovers the first reported region.
    pub fn configured_region(self) -> u8 {
        match self {
            Self::LegacyLed => 5,
            Self::Chroma => 0,
        }
    }

    fn header(self, command: Command) -> [u8; 3] {
        match (self, command) {
            (Self::LegacyLed, Command::Regions) => [80, 3, 0x89],
            (Self::LegacyLed, Command::Read { .. }) => [3, 3, 0x83],
            (Self::LegacyLed, Command::Write { .. }) => [3, 3, 0x03],
            (Self::Chroma, Command::Regions) => [80, 15, 0x80],
            (Self::Chroma, Command::Read { .. }) => [3, 15, 0x84],
            (Self::Chroma, Command::Write { .. }) => [3, 15, 0x04],
        }
    }

    fn raw_from_percent(self, percent: u8) -> u8 {
        let scaled = u16::from(percent) * 255;
        match self {
            Self::LegacyLed => scaled.div_ceil(100) as u8,
            Self::Chroma => (scaled / 100) as u8,
        }
    }

    pub fn percent_from_raw(self, raw: u8) -> u8 {
        let scaled = u16::from(raw) * 100;
        match self {
            Self::LegacyLed => (scaled / 255) as u8,
            Self::Chroma => scaled.div_ceil(255) as u8,
        }
    }

    pub fn encode(
        self,
        command: Command,
        encoder: &mut Protocol25Encoder,
    ) -> Result<Request, EncodeError> {
        let payload = match command {
            Command::Regions => [0, 0, 0],
            Command::Read { region } => [PROFILE_SELECTOR, region, 0],
            Command::Write { region, percent } if percent <= 100 => {
                [PROFILE_SELECTOR, region, self.raw_from_percent(percent)]
            }
            Command::Write { percent, .. } => return Err(EncodeError::Percent(percent)),
        };
        let body = encoder
            .encode(self.header(command), &payload, None)
            .map_err(EncodeError::Frame)?;
        Ok(Request {
            protocol: self,
            command,
            body,
        })
    }
}

/// Read and write the profile selector used by the measured brightness runner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Regions,
    Read { region: u8 },
    Write { region: u8, percent: u8 },
}

#[derive(Debug, PartialEq, Eq)]
pub enum EncodeError {
    Percent(u8),
    Frame(frame25::EncodeError),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReplyError {
    Frame(frame25::ReplyError),
    DeviceStatus { status: u8, retry: bool },
    RegionListLength(usize),
    RegionCount { reported: u8, received: usize },
    BrightnessLength(usize),
    Selector { profile: u8, region: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChromaRegion {
    pub id: u8,
    pub update_rate: u8,
    pub data_type: u8,
    pub array_x: u8,
    pub array_y: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Regions {
    LegacyLed(Vec<u8>),
    Chroma(Vec<ChromaRegion>),
}

impl Regions {
    pub fn first(&self) -> Option<u8> {
        match self {
            Self::LegacyLed(ids) => ids.first().copied(),
            Self::Chroma(regions) => regions.first().map(|region| region.id),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Brightness {
    pub region: u8,
    pub raw: u8,
    pub percent: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Response {
    Regions(Regions),
    Brightness(Brightness),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Request {
    protocol: MouseMatProtocol,
    command: Command,
    body: [u8; 90],
}

impl Request {
    pub fn body(&self) -> &[u8; 90] {
        &self.body
    }

    pub fn hid_report(&self) -> [u8; REPORT_LENGTH] {
        let mut report = [REPORT_ID; REPORT_LENGTH];
        report[1..].copy_from_slice(self.body());
        report
    }

    /// Correlate and validate a vendor bridge or HID reply. A write response
    /// describes its acknowledged setting; verification requires a later read.
    pub fn decode(&self, report: &[u8]) -> Result<Response, ReplyError> {
        let reply = frame25::decode_reply(report, self.body()).map_err(ReplyError::Frame)?;
        if reply.status != CommandStatus::Success {
            let status = report[usize::from(report.len() == REPORT_LENGTH)];
            return Err(ReplyError::DeviceStatus {
                status,
                retry: matches!(status, 0 | 1 | 3 | 4),
            });
        }
        let requested_region = match self.command {
            Command::Regions => {
                return self.decode_regions(reply.payload).map(Response::Regions);
            }
            Command::Read { region } | Command::Write { region, .. } => region,
        };
        let [profile, region, raw] = reply.payload else {
            return Err(ReplyError::BrightnessLength(reply.payload.len()));
        };
        if *profile != PROFILE_SELECTOR || (requested_region != 0 && *region != requested_region) {
            return Err(ReplyError::Selector {
                profile: *profile,
                region: *region,
            });
        }
        Ok(Response::Brightness(Brightness {
            region: *region,
            raw: *raw,
            percent: self.protocol.percent_from_raw(*raw),
        }))
    }

    fn decode_regions(&self, payload: &[u8]) -> Result<Regions, ReplyError> {
        match self.protocol {
            MouseMatProtocol::LegacyLed => {
                let Some((&reported, ids)) = payload.split_first() else {
                    return Err(ReplyError::RegionListLength(0));
                };
                if usize::from(reported) != ids.len() {
                    return Err(ReplyError::RegionCount {
                        reported,
                        received: ids.len(),
                    });
                }
                Ok(Regions::LegacyLed(ids.to_vec()))
            }
            MouseMatProtocol::Chroma => {
                let records = payload.chunks_exact(5);
                if !records.remainder().is_empty() {
                    return Err(ReplyError::RegionListLength(payload.len()));
                }
                Ok(Regions::Chroma(
                    records
                        .map(|record| ChromaRegion {
                            id: record[0],
                            update_rate: record[1],
                            data_type: record[2],
                            array_x: record[3],
                            array_y: record[4],
                        })
                        .collect(),
                ))
            }
        }
    }
}
