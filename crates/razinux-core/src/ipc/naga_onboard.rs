use crate::inventory::{NAGA_PRO_RECEIVER_PID, NAGA_PRO_WIRED_PID};
pub use razinux_protocol::naga_pro::ProfileListObservation;
use serde::{Deserialize, Serialize};

/// Keep the independently reported fields, including a short ID list.
/// Capacity is measured over the cable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NagaOnboardObservation {
    pub firmware: [u8; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extended_firmware: Option<[u8; 4]>,
    pub active_id: u8,
    pub count: u8,
    pub capacity: Option<u8>,
    pub profiles: ProfileListObservation,
}

impl NagaOnboardObservation {
    pub fn is_valid(&self) -> bool {
        if self.firmware != [2, 1]
            || self
                .extended_firmware
                .is_some_and(|[major, minor, _, _]| [major, minor] != self.firmware)
            || !self.profiles.is_structurally_valid()
        {
            return false;
        }
        #[cfg(feature = "naga-onboard-profile-write-lab")]
        if self.occupied_ids().is_some() {
            return true;
        }
        self.active_id == 1
    }

    #[cfg(feature = "naga-onboard-profile-write-lab")]
    pub fn occupied_ids(&self) -> Option<&[u8]> {
        if self.firmware != [2, 1] {
            return None;
        }
        razinux_protocol::naga_pro::wired_onboard_profile::occupied_profile_ids(
            self.active_id,
            self.count,
            self.capacity?,
            &self.profiles,
        )
    }

    pub fn is_valid_for(&self, product_id: u16) -> bool {
        self.is_valid()
            && matches!(
                (product_id, self.capacity),
                (NAGA_PRO_WIRED_PID, Some(_)) | (NAGA_PRO_RECEIVER_PID, None)
            )
            && (product_id == NAGA_PRO_WIRED_PID || self.extended_firmware.is_none())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extended_firmware_has_to_match_the_basic_wired_version() {
        let mut observation = NagaOnboardObservation {
            firmware: [2, 1],
            extended_firmware: Some([2, 1, 0, 0]),
            active_id: 1,
            count: 1,
            capacity: Some(5),
            profiles: ProfileListObservation {
                reported_total: 5,
                returned: vec![1],
            },
        };
        assert!(observation.is_valid_for(NAGA_PRO_WIRED_PID));
        observation.extended_firmware = Some([2, 3, 0, 0]);
        assert!(!observation.is_valid_for(NAGA_PRO_WIRED_PID));
        observation.extended_firmware = Some([2, 1, 0, 0]);
        observation.capacity = None;
        assert!(!observation.is_valid_for(NAGA_PRO_RECEIVER_PID));
        observation.extended_firmware = None;
        assert!(observation.is_valid_for(NAGA_PRO_RECEIVER_PID));
    }

    #[cfg(feature = "naga-onboard-profile-write-lab")]
    #[test]
    fn only_a_measured_wired_capacity_can_produce_a_selectable_profile_list() {
        let wired = NagaOnboardObservation {
            firmware: [2, 1],
            extended_firmware: None,
            active_id: 1,
            count: 2,
            capacity: Some(5),
            profiles: ProfileListObservation {
                reported_total: 5,
                returned: vec![1, 2],
            },
        };
        assert_eq!(wired.occupied_ids(), Some(&[1, 2][..]));
        assert!(wired.is_valid_for(NAGA_PRO_WIRED_PID));
        assert!(!wired.is_valid_for(NAGA_PRO_RECEIVER_PID));

        let receiver = NagaOnboardObservation {
            capacity: None,
            ..wired
        };
        assert!(receiver.is_valid_for(NAGA_PRO_RECEIVER_PID));
        assert_eq!(receiver.occupied_ids(), None);
    }
}
