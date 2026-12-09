//! Recovered Naga Pro operations; transport and physical acceptance are separate.
use crate::{
    frame25::{EncodeError, Protocol25Encoder, Reply},
    protocol25::CommandStatus,
};
use serde::{Deserialize, Serialize};

mod read_state;
pub mod stages;
pub use read_state::{ProfileListObservation, ReportedSerial};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PollingRate {
    Hz125,
    Hz500,
    Hz1000,
}

/// Getter-only operations admitted by an isolated diagnostic worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "query", rename_all = "snake_case", deny_unknown_fields)]
pub enum Query {
    FirmwareVersion {},
    DeviceMode {},
    Polling {},
    Dpi { class_id: u8 },
    ProfilePolling { profile_id: u8 },
    Serial {},
    Edition {},
    Sideplate {},
    ActiveProfile {},
    ProfileCount {},
    ProfileList {},
    NormalStages {},
}
impl Query {
    pub fn matches_response(self, response: &Response) -> bool {
        match (self, response) {
            (Self::FirmwareVersion {}, Response::Firmware { .. })
            | (Self::DeviceMode {}, Response::DeviceMode { .. })
            | (Self::Polling {}, Response::Polling { .. }) => true,
            (Self::Serial {}, Response::Serial { .. })
            | (Self::Edition {}, Response::Edition { .. })
            | (Self::Sideplate {}, Response::Sideplate { .. })
            | (Self::ActiveProfile {}, Response::ActiveProfile { .. })
            | (Self::ProfileCount {}, Response::ProfileCount { .. }) => true,
            (Self::ProfileList {}, Response::ProfileList { value }) => value.returned.len() < 80,
            (Self::NormalStages {}, Response::NormalStages { bank }) => {
                bank.is_structurally_valid()
            }
            (
                Self::Dpi { class_id },
                Response::Dpi {
                    class_id: returned, ..
                },
            ) => class_id == *returned,
            (
                Self::ProfilePolling { profile_id },
                Response::ProfilePolling {
                    profile_id: returned,
                    ..
                },
            ) => profile_id == *returned,
            _ => false,
        }
    }
}
impl From<Query> for Command {
    fn from(query: Query) -> Self {
        match query {
            Query::FirmwareVersion {} => Self::FirmwareVersion,
            Query::DeviceMode {} => Self::DeviceMode,
            Query::Polling {} => Self::Polling,
            Query::Dpi { class_id } => Self::Dpi { class_id },
            Query::ProfilePolling { profile_id } => Self::ProfilePolling { profile_id },
            Query::Serial {} => Self::Serial,
            Query::Edition {} => Self::Edition,
            Query::Sideplate {} => Self::Sideplate,
            Query::ActiveProfile {} => Self::ActiveProfile,
            Query::ProfileCount {} => Self::ProfileCount,
            Query::ProfileList {} => Self::ProfileList,
            Query::NormalStages {} => Self::NormalStages,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Command {
    FirmwareVersion,
    DeviceMode,
    Polling,
    Dpi { class_id: u8 },
    SetDpi { class_id: u8, x: u16, y: u16 },
    ProfilePolling { profile_id: u8 },
    SetProfilePolling { profile_id: u8, rate: PollingRate },
    Serial,
    Edition,
    Sideplate,
    ActiveProfile,
    ProfileCount,
    ProfileList,
    NormalStages,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "response", rename_all = "snake_case", deny_unknown_fields)]
pub enum Response {
    Serial {
        value: ReportedSerial,
    },
    Edition {
        keyboard_layout: u8,
        edition: u8,
        firmware_id: u8,
    },
    Sideplate {
        status: u8,
    },
    ActiveProfile {
        profile_id: u8,
    },
    ProfileCount {
        count: u8,
    },
    ProfileList {
        value: ProfileListObservation,
    },
    NormalStages {
        bank: stages::Observation,
    },
    DeviceMode {
        mode: u8,
        parameter: u8,
    },
    Polling {
        rate: PollingRate,
    },
    Firmware {
        major: u8,
        minor: u8,
    },
    Dpi {
        class_id: u8,
        x: u16,
        y: u16,
        z: u16,
    },
    ProfilePolling {
        profile_id: u8,
        rate: PollingRate,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Frame(EncodeError),
    DpiValue(u16),
    DeviceStatus(CommandStatus),
    PayloadLength { expected: usize, actual: usize },
    SelectorMismatch,
    PollingPeriod(u8),
    ProfileListLength(usize),
    Stages(stages::Error),
}

impl PollingRate {
    pub fn hertz(self) -> u16 {
        match self {
            Self::Hz125 => 125,
            Self::Hz500 => 500,
            Self::Hz1000 => 1000,
        }
    }
    fn period(self) -> u8 {
        match self {
            Self::Hz125 => 8,
            Self::Hz500 => 2,
            Self::Hz1000 => 1,
        }
    }
    fn from_period(value: u8) -> Result<Self, Error> {
        match value {
            8 => Ok(Self::Hz125),
            2 => Ok(Self::Hz500),
            1 => Ok(Self::Hz1000),
            other => Err(Error::PollingPeriod(other)),
        }
    }
}

impl Command {
    /// Encode the operation body. Class/profile selectors are raw protocol IDs;
    /// choosing a software or onboard context requires separately traced state.
    pub fn encode(self, encoder: &mut Protocol25Encoder) -> Result<[u8; 90], Error> {
        if matches!(self, Self::NormalStages) {
            return stages::encode_query(encoder).map_err(Error::Stages);
        }
        let (header, payload) = match self {
            Self::Serial => ([22, 0, 0x82], [0; 7]),
            Self::Edition => ([3, 0, 0x86], [0; 7]),
            Self::Sideplate => ([1, 0, 0xb9], [0; 7]),
            Self::ActiveProfile => ([1, 5, 0x84], [0; 7]),
            Self::ProfileCount => ([1, 5, 0x80], [0; 7]),
            Self::ProfileList => ([80, 5, 0x81], [0; 7]),
            Self::NormalStages => unreachable!("handled above"),
            Self::DeviceMode => ([2, 0, 0x84], [0; 7]),
            Self::Polling => ([1, 0, 0x85], [0; 7]),
            Self::FirmwareVersion => ([2, 0, 0x81], [0; 7]),
            Self::Dpi { class_id } => ([7, 4, 0x85], [class_id, 0, 0, 0, 0, 0, 0]),
            Self::SetDpi { class_id, x, y } => {
                for value in [x, y] {
                    if !(100..=20_000).contains(&value) || value % 50 != 0 {
                        return Err(Error::DpiValue(value));
                    }
                }
                let [xh, xl] = x.to_be_bytes();
                let [yh, yl] = y.to_be_bytes();
                ([7, 4, 5], [class_id, xh, xl, yh, yl, 0, 0])
            }
            Self::ProfilePolling { profile_id } => ([2, 0, 0x8e], [profile_id, 0, 0, 0, 0, 0, 0]),
            Self::SetProfilePolling { profile_id, rate } => {
                ([2, 0, 14], [profile_id, rate.period(), 0, 0, 0, 0, 0])
            }
        };
        encoder.encode(header, &payload, None).map_err(Error::Frame)
    }

    /// Decode an already correlated successful operation response. A set response
    /// is an acknowledgement; independent readback is still required to establish
    /// observed state. Unknown polling periods are rejected, never guessed.
    pub fn decode(self, reply: Reply<'_>) -> Result<Response, Error> {
        if reply.status != CommandStatus::Success {
            return Err(Error::DeviceStatus(reply.status));
        }
        if matches!(self, Self::NormalStages) {
            return stages::decode_observation(reply)
                .map(|bank| Response::NormalStages { bank })
                .map_err(Error::Stages);
        }
        if matches!(self, Self::ProfileList) {
            let data = reply.payload;
            if !(1..=80).contains(&data.len()) {
                return Err(Error::ProfileListLength(data.len()));
            }
            return Ok(Response::ProfileList {
                value: ProfileListObservation {
                    reported_total: data[0],
                    returned: data[1..].to_vec(),
                },
            });
        }
        let expected = match self {
            Self::Serial => 22,
            Self::Edition => 3,
            Self::Polling | Self::Sideplate | Self::ActiveProfile | Self::ProfileCount => 1,
            Self::Dpi { .. } | Self::SetDpi { .. } => 7,
            _ => 2,
        };
        if reply.payload.len() != expected {
            return Err(Error::PayloadLength {
                expected,
                actual: reply.payload.len(),
            });
        }
        let data = reply.payload;
        match self {
            Self::Serial => {
                let mut raw = [0; 22];
                raw.copy_from_slice(data);
                Ok(Response::Serial {
                    value: ReportedSerial { raw },
                })
            }
            Self::Edition => Ok(Response::Edition {
                keyboard_layout: data[0],
                edition: data[1],
                firmware_id: data[2],
            }),
            Self::Sideplate => Ok(Response::Sideplate { status: data[0] }),
            Self::ActiveProfile => Ok(Response::ActiveProfile {
                profile_id: data[0],
            }),
            Self::ProfileCount => Ok(Response::ProfileCount { count: data[0] }),
            Self::ProfileList | Self::NormalStages => unreachable!("handled above"),
            Self::DeviceMode => Ok(Response::DeviceMode {
                mode: data[0],
                parameter: data[1],
            }),
            Self::Polling => Ok(Response::Polling {
                rate: PollingRate::from_period(data[0])?,
            }),
            Self::FirmwareVersion => Ok(Response::Firmware {
                major: data[0],
                minor: data[1],
            }),
            Self::Dpi { class_id } | Self::SetDpi { class_id, .. } => {
                if data[0] != class_id {
                    return Err(Error::SelectorMismatch);
                }
                Ok(Response::Dpi {
                    class_id,
                    x: u16::from_be_bytes([data[1], data[2]]),
                    y: u16::from_be_bytes([data[3], data[4]]),
                    z: u16::from_be_bytes([data[5], data[6]]),
                })
            }
            Self::ProfilePolling { profile_id } | Self::SetProfilePolling { profile_id, .. } => {
                if data[0] != profile_id {
                    return Err(Error::SelectorMismatch);
                }
                Ok(Response::ProfilePolling {
                    profile_id,
                    rate: PollingRate::from_period(data[1])?,
                })
            }
        }
    }
}
