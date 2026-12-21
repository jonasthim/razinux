use crate::ProfileId;
use serde::{Deserialize, Serialize};

pub const EQUALIZER_BANDS: usize = 31;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "[f32; EQUALIZER_BANDS]", into = "[f32; EQUALIZER_BANDS]")]
pub struct EqualizerGains([f32; EQUALIZER_BANDS]);

// Construction rejects NaN and infinity, so equality is reflexive.
impl Eq for EqualizerGains {}

impl TryFrom<[f32; EQUALIZER_BANDS]> for EqualizerGains {
    type Error = String;

    fn try_from(values: [f32; EQUALIZER_BANDS]) -> Result<Self, Self::Error> {
        if let Some(band) = values
            .iter()
            .position(|gain| !(-12.0..=12.0).contains(gain))
        {
            return Err(format!(
                "EQ gain for band {} must be finite and within ±12 dB",
                band + 1
            ));
        }
        Ok(Self(values))
    }
}

impl From<EqualizerGains> for [f32; EQUALIZER_BANDS] {
    fn from(gains: EqualizerGains) -> Self {
        gains.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EqualizerRouteRequest {
    pub graph_cookie: u32,
    pub target_serial: u64,
    pub reference: Vec<u8>,
    pub gains: EqualizerGains,
}

impl EqualizerRouteRequest {
    pub fn is_valid(&self) -> bool {
        self.target_serial != 0 && valid_reference_path(&self.reference)
    }
}

fn valid_reference_path(path: &[u8]) -> bool {
    path.starts_with(b"/") && path.len() <= 4096 && !path.contains(&0)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaybackEqualizerSettings {
    pub reference: Vec<u8>,
    pub gains: EqualizerGains,
}

impl PlaybackEqualizerSettings {
    pub fn is_valid(&self) -> bool {
        valid_reference_path(&self.reference)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeviathanStereoRouteRequest {
    pub graph_cookie: u32,
    pub target_serial: u64,
    pub dialogue_level: Option<u8>,
    pub equalizer: Option<PlaybackEqualizerSettings>,
}

impl LeviathanStereoRouteRequest {
    pub fn is_valid(&self) -> bool {
        self.target_serial != 0
            && self.dialogue_level.is_none_or(|value| value <= 100)
            && self
                .equalizer
                .as_ref()
                .is_none_or(PlaybackEqualizerSettings::is_valid)
    }

    pub fn processor(&self) -> PlaybackRouteKind {
        if self.equalizer.is_some() {
            PlaybackRouteKind::LeviathanStereoEqualizer
        } else {
            PlaybackRouteKind::LeviathanStereo
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackRouteKind {
    BlackSharkEqualizer,
    LeviathanStereo,
    LeviathanStereoEqualizer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum EqualizerRoutePhase {
    Starting,
    FilterLoaded,
    Stopping,
    Stopped,
    Failed { message: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EqualizerRouteStatus {
    pub job: ProfileId,
    pub processor: PlaybackRouteKind,
    pub graph_cookie: u32,
    pub target_serial: u64,
    pub phase: EqualizerRoutePhase,
}

impl EqualizerRouteStatus {
    pub fn is_valid(&self) -> bool {
        !self.job.is_nil()
            && self.target_serial != 0
            && match &self.phase {
                EqualizerRoutePhase::Failed { message } => {
                    !message.trim().is_empty()
                        && message.chars().count() <= 512
                        && !message.chars().any(char::is_control)
                }
                _ => true,
            }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gain_curve_roundtrips_and_rejects_invalid_values_at_the_wire_boundary() {
        let mut bands = [0.0; EQUALIZER_BANDS];
        bands[0] = -12.0;
        bands[1] = 0.125;
        bands[2] = 12.0;
        let curve = EqualizerGains::try_from(bands).unwrap();
        let encoded = serde_json::to_vec(&curve).unwrap();
        assert_eq!(
            serde_json::from_slice::<EqualizerGains>(&encoded).unwrap(),
            curve
        );
        assert!(serde_json::from_str::<EqualizerGains>("[]").is_err());
        bands[2] = 12.01;
        assert!(
            serde_json::from_slice::<EqualizerGains>(&serde_json::to_vec(&bands).unwrap()).is_err()
        );
        bands[2] = f32::NAN;
        assert!(EqualizerGains::try_from(bands).is_err());
    }
}
