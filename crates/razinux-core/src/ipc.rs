//! Versioned internal protocol. Saved intent is not an applied-device observation.
use crate::{NagaSettings, Profile, ProfileId};
use serde::{Deserialize, Serialize};
pub const VERSION: u16 = 1;
pub const MAX_FRAME: usize = 65_536;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub version: u16,
    pub request_id: u64,
    pub body: RequestBody,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "operation",
    content = "arguments",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum RequestBody {
    Ping,
    ListProfiles {
        after: Option<ProfileId>,
        limit: u16,
    },
    GetProfile {
        id: ProfileId,
    },
    CreateProfile {
        name: String,
        settings: NagaSettings,
    },
    UpdateProfile {
        id: ProfileId,
        expected_revision: u64,
        name: String,
        settings: NagaSettings,
    },
    DuplicateProfile {
        id: ProfileId,
        name: String,
    },
    DeleteProfile {
        id: ProfileId,
        expected_revision: u64,
    },
    Shutdown,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Response {
    pub version: u16,
    pub request_id: u64,
    pub body: ResponseBody,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "result",
    content = "data",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum ResponseBody {
    Pong,
    Profiles {
        profiles: Vec<Profile>,
        next: Option<ProfileId>,
    },
    Profile {
        profile: Profile,
    },
    Deleted,
    ShutdownAccepted,
    Error {
        code: ErrorCode,
        message: String,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    UnsupportedVersion,
    InvalidRequest,
    InvalidProfile,
    NotFound,
    Conflict,
    Storage,
}
