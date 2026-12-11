pub use razinux_protocol::naga_pro::ProfileListObservation;
use serde::{Deserialize, Serialize};

/// Readback from the measured wired context. Keep the three independent
/// answers, including a short list and any extra bytes the device reported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NagaOnboardObservation {
    pub firmware: [u8; 2],
    pub active_id: u8,
    pub count: u8,
    pub capacity: u8,
    pub profiles: ProfileListObservation,
}

impl NagaOnboardObservation {
    pub fn is_valid(&self) -> bool {
        self.firmware == [2, 1] && self.active_id == 1 && self.profiles.is_structurally_valid()
    }
}
