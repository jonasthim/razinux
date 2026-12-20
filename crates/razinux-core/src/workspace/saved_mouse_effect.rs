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
    Fire,
    Starlight {
        first: SavedEffectColor,
        second: SavedEffectColor,
        random: bool,
        duration: SavedReactiveDuration,
    },
    Wave {
        direction: SavedWaveDirection,
    },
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SavedMouseEffectKind {
    Static,
    Breathing,
    Spectrum,
    Fire,
    Starlight,
    Wave,
    Reactive,
    Audio,
    Tidal,
}

impl SavedMouseEffectKind {
    pub const NAGA_PRO: [Self; 6] = [
        Self::Static,
        Self::Breathing,
        Self::Spectrum,
        Self::Reactive,
        Self::Audio,
        Self::Tidal,
    ];

    pub const COBRA: [Self; 5] = [
        Self::Static,
        Self::Breathing,
        Self::Spectrum,
        Self::Reactive,
        Self::Audio,
    ];

    pub const BASILISK_V3_PRO: [Self; 9] = [
        Self::Static,
        Self::Breathing,
        Self::Spectrum,
        Self::Wave,
        Self::Reactive,
        Self::Starlight,
        Self::Audio,
        Self::Tidal,
        Self::Fire,
    ];

    pub const LEGACY_WIRED_WAVE: [Self; 7] = [
        Self::Static,
        Self::Breathing,
        Self::Spectrum,
        Self::Wave,
        Self::Reactive,
        Self::Audio,
        Self::Tidal,
    ];

    pub(crate) fn for_legacy_wired_product(product: u32) -> &'static [Self] {
        match product {
            70 | 108 => &Self::LEGACY_WIRED_WAVE,
            92 | 120 | 132 | 133 | 150 => &Self::NAGA_PRO,
            _ => &[],
        }
    }

    pub const fn naga_default(self) -> SavedMouseEffect {
        const GREEN: Rgb = [0, 255, 0];
        match self {
            Self::Static => SavedMouseEffect::Static { color: GREEN },
            Self::Breathing => SavedMouseEffect::Breathing {
                first: SavedEffectColor::Rgb(GREEN),
                second: SavedEffectColor::Blank,
                random: false,
            },
            Self::Spectrum => SavedMouseEffect::Spectrum,
            Self::Fire => SavedMouseEffect::Fire,
            Self::Starlight => SavedMouseEffect::Starlight {
                first: SavedEffectColor::Rgb(GREEN),
                second: SavedEffectColor::Blank,
                random: false,
                duration: SavedReactiveDuration::Medium,
            },
            Self::Wave => SavedMouseEffect::Wave {
                direction: SavedWaveDirection::Down,
            },
            Self::Reactive => SavedMouseEffect::Reactive {
                color: GREEN,
                duration: SavedReactiveDuration::Medium,
            },
            Self::Audio => SavedMouseEffect::Audio {
                color: Some(GREEN),
                gain: SavedAudioGain(4),
            },
            Self::Tidal => SavedMouseEffect::Tidal {
                first: SavedEffectColor::Rgb(GREEN),
                second: SavedEffectColor::Rgb([0, 0, 255]),
                random: false,
                direction: SavedTidalDirection::Out,
            },
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Static => "Static",
            Self::Breathing => "Breathing",
            Self::Spectrum => "Spectrum",
            Self::Fire => "Fire",
            Self::Starlight => "Starlight",
            Self::Wave => "Wave",
            Self::Reactive => "Reactive",
            Self::Audio => "Audio",
            Self::Tidal => "Tidal",
        }
    }
}

impl SavedMouseEffect {
    pub const fn kind(self) -> SavedMouseEffectKind {
        match self {
            Self::Static { .. } => SavedMouseEffectKind::Static,
            Self::Breathing { .. } => SavedMouseEffectKind::Breathing,
            Self::Spectrum => SavedMouseEffectKind::Spectrum,
            Self::Fire => SavedMouseEffectKind::Fire,
            Self::Starlight { .. } => SavedMouseEffectKind::Starlight,
            Self::Wave { .. } => SavedMouseEffectKind::Wave,
            Self::Reactive { .. } => SavedMouseEffectKind::Reactive,
            Self::Audio { .. } => SavedMouseEffectKind::Audio,
            Self::Tidal { .. } => SavedMouseEffectKind::Tidal,
        }
    }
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
pub enum SavedWaveDirection {
    Up,
    Down,
    Clockwise,
    Anticlockwise,
}

impl SavedWaveDirection {
    pub const VERTICAL: [Self; 2] = [Self::Up, Self::Down];
    pub const ROTATIONAL: [Self; 2] = [Self::Clockwise, Self::Anticlockwise];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Up => "Up",
            Self::Down => "Down",
            Self::Clockwise => "Clockwise",
            Self::Anticlockwise => "Anticlockwise",
        }
    }
}

/// The measured effect choices and permitted orientation for a saved profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedEffectLimits {
    pub kinds: &'static [SavedMouseEffectKind],
    pub wave_directions: &'static [SavedWaveDirection],
}

impl SavedEffectLimits {
    pub const fn new(
        kinds: &'static [SavedMouseEffectKind],
        wave_directions: &'static [SavedWaveDirection],
    ) -> Self {
        Self {
            kinds,
            wave_directions,
        }
    }

    pub fn permits(self, effect: SavedMouseEffect) -> bool {
        self.kinds.contains(&effect.kind())
            && match effect {
                SavedMouseEffect::Wave { direction } => self.wave_directions.contains(&direction),
                _ => true,
            }
    }

    pub fn default_effect(self, kind: SavedMouseEffectKind) -> SavedMouseEffect {
        if kind == SavedMouseEffectKind::Wave
            && let Some(&direction) = self.wave_directions.last()
        {
            SavedMouseEffect::Wave { direction }
        } else {
            kind.naga_default()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SavedTidalDirection {
    In,
    Out,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct SavedAudioGain(u8);

impl SavedAudioGain {
    pub fn choices() -> impl Iterator<Item = Self> {
        (1..=16).map(Self)
    }

    pub fn multiplier(self) -> f32 {
        f32::from(self.0) / 4.0
    }
}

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
