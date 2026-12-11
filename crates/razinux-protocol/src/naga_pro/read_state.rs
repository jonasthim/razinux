//! Reported identity/profile data is distinct from verified physical identity.
use serde::{Deserialize, Serialize};

/// The measured Naga getter scales the returned byte with integer flooring.
pub fn battery_percent(raw: u8) -> u8 {
    (u16::from(raw) * 100 / 255) as u8
}

/// Exactly the 22 returned serial bytes, including NUL and nonprintable bytes.
/// Neither these bytes nor their filtered display establish receiver/child or
/// cross-transport identity. Empty text is not replaced with a storage sentinel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReportedSerial {
    pub raw: [u8; 22],
}
impl ReportedSerial {
    /// Reference display filtering drops nonprintable bytes anywhere, rather
    /// than stopping at NUL. Distinct raw values may produce the same text.
    pub fn display_ascii(&self) -> String {
        self.raw
            .iter()
            .copied()
            .filter(|v| (32..=126).contains(v))
            .map(char::from)
            .collect()
    }
}

/// Preserve the reported total and every following byte without filling gaps.
/// Actual firmware2.1 returned total5 with only one ID. Extra bytes may be
/// padding; only the declared prefix is exposed by ids(). No ID is a software
/// profile GUID and this reply alone proves no complete onboard-slot mapping.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileListObservation {
    pub reported_total: u8,
    pub returned: Vec<u8>,
}
impl ProfileListObservation {
    pub fn is_structurally_valid(&self) -> bool {
        self.returned.len() < 80
    }

    pub fn ids(&self) -> &[u8] {
        &self.returned[..usize::from(self.reported_total).min(self.returned.len())]
    }
    /// Whether enough bytes arrived for the reported total, not whether the
    /// device's complete durable profile set or slot identities are verified.
    pub fn is_complete(&self) -> bool {
        self.returned.len() >= usize::from(self.reported_total)
    }
}
