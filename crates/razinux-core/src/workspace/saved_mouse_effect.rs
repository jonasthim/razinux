use crate::settings::Rgb;
use serde::{Deserialize, Serialize};

/// A software-profile effect selection, independent of onboard lighting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum SavedMouseEffect {
    Static {
        color: Rgb,
    },
    Breathing {
        first: SavedEffectColor,
        second: SavedEffectColor,
        random: bool,
    },
    Spectrum,
    Reactive {
        color: Rgb,
        duration: SavedReactiveDuration,
    },
    Audio {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<Rgb>,
        gain: SavedAudioGain,
    },
    Tidal {
        first: SavedEffectColor,
        second: SavedEffectColor,
        random: bool,
        direction: SavedTidalDirection,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SavedEffectColor {
    Blank,
    Rgb(Rgb),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SavedReactiveDuration {
    Short,
    Medium,
    Long,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SavedTidalDirection {
    In,
    Out,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct SavedAudioGain(u8);

impl TryFrom<u8> for SavedAudioGain {
    type Error = &'static str;

    fn try_from(quarters: u8) -> Result<Self, Self::Error> {
        (1..=16)
            .contains(&quarters)
            .then_some(Self(quarters))
            .ok_or("Audio gain must be in the range 1 to 16 quarter steps")
    }
}

impl From<SavedAudioGain> for u8 {
    fn from(gain: SavedAudioGain) -> Self {
        gain.0
    }
}
