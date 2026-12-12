use crate::inventory::{NAGA_PRO_RECEIVER_PID, NAGA_PRO_WIRED_PID};
pub use razinux_protocol::naga_pro::ProfileListObservation;
use serde::{Deserialize, Serialize};

/// Keep the independently reported fields, including a short ID list.
/// Capacity is measured over the cable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NagaOnboardObservation {
    pub firmware: [u8; 2],
    pub active_id: u8,
    pub count: u8,
    pub capacity: Option<u8>,
    pub profiles: ProfileListObservation,
}

impl NagaOnboardObservation {
    pub fn is_valid(&self) -> bool {
        self.firmware == [2, 1] && self.active_id == 1 && self.profiles.is_structurally_valid()
    }

    pub fn is_valid_for(&self, product_id: u16) -> bool {
        self.is_valid()
            && matches!(
                (product_id, self.capacity),
                (NAGA_PRO_WIRED_PID, Some(_)) | (NAGA_PRO_RECEIVER_PID, None)
            )
    }
}
