use crate::settings::Rgb;
use serde::{Deserialize, Serialize};

/// A software-profile effect selection, independent of onboard lighting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum SavedLightingEffect {
    CynosaPro {
        active: SavedCynosaEffectMode,
        static_colour: SavedCynosaColour,
        breathing_colour: SavedCynosaColour,
    },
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
    Radiate {
        color: Rgb,
        gradient: bool,
    },
    Ripple {
        color: Rgb,
    },
    Ambient {
        screen: SavedAmbientScreen,
    },
    Wheel {
        direction: SavedWheelDirection,
    },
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
pub enum SavedLightingEffectKind {
    Static,
    Breathing,
    Spectrum,
    Fire,
    Radiate,
    Ripple,
    Ambient,
    Wheel,
    Starlight,
    Wave,
    Reactive,
    Audio,
    Tidal,
}

impl SavedLightingEffectKind {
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

    pub const DIGITAL_KEYBOARD: [Self; 12] = [
        Self::Static,
        Self::Breathing,
        Self::Spectrum,
        Self::Wave,
        Self::Reactive,
        Self::Starlight,
        Self::Audio,
        Self::Ambient,
        Self::Fire,
        Self::Ripple,
        Self::Tidal,
        Self::Wheel,
    ];

    pub const DIGITAL_KEYBOARD_WITHOUT_WHEEL: [Self; 11] = [
        Self::Static,
        Self::Breathing,
        Self::Spectrum,
        Self::Wave,
        Self::Reactive,
        Self::Starlight,
        Self::Audio,
        Self::Ambient,
        Self::Fire,
        Self::Ripple,
        Self::Tidal,
    ];

    pub const HUNTSMAN_V3_PRO: [Self; 13] = [
        Self::Static,
        Self::Breathing,
        Self::Spectrum,
        Self::Wave,
        Self::Reactive,
        Self::Starlight,
        Self::Audio,
        Self::Ambient,
        Self::Fire,
        Self::Radiate,
        Self::Ripple,
        Self::Tidal,
        Self::Wheel,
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

    pub const BASILISK_V4_PRO: [Self; 8] = [
        Self::Static,
        Self::Breathing,
        Self::Spectrum,
        Self::Wave,
        Self::Reactive,
        Self::Starlight,
        Self::Audio,
        Self::Fire,
    ];

    pub const BASILISK_V4_HYPERSPEED: [Self; 7] = [
        Self::Static,
        Self::Breathing,
        Self::Spectrum,
        Self::Reactive,
        Self::Starlight,
        Self::Audio,
        Self::Fire,
    ];

    pub const COBRA_HYPERSPEED: [Self; 8] = [
        Self::Static,
        Self::Breathing,
        Self::Spectrum,
        Self::Wave,
        Self::Reactive,
        Self::Starlight,
        Self::Audio,
        Self::Tidal,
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
            70 | 89 | 96 | 108 | 112 | 134 => &Self::LEGACY_WIRED_WAVE,
            80 | 83 | 92 | 99 | 100 | 101 | 106 | 107 | 115 | 116 | 117 | 120 | 132 | 133 | 140
            | 141 | 147 | 150 | 161 | 2594 => &Self::NAGA_PRO,
            203 | 204 | 214 | 45066 => &Self::BASILISK_V3_PRO,
            211 | 231 => &Self::COBRA,
            199 | 208 | 218 => &Self::COBRA_HYPERSPEED,
            221 | 226 => &Self::BASILISK_V4_PRO,
            235 => &Self::BASILISK_V4_HYPERSPEED,
            _ => &[],
        }
    }

    pub const fn naga_default(self) -> SavedLightingEffect {
        const GREEN: Rgb = [0, 255, 0];
        match self {
            Self::Static => SavedLightingEffect::Static { color: GREEN },
            Self::Breathing => SavedLightingEffect::Breathing {
                first: SavedEffectColor::Rgb(GREEN),
                second: SavedEffectColor::Blank,
                random: false,
            },
            Self::Spectrum => SavedLightingEffect::Spectrum,
            Self::Fire => SavedLightingEffect::Fire,
            Self::Radiate => SavedLightingEffect::Radiate {
                color: GREEN,
                gradient: false,
            },
            Self::Ripple => SavedLightingEffect::Ripple { color: GREEN },
            Self::Ambient => SavedLightingEffect::Ambient {
                screen: SavedAmbientScreen::Full,
            },
            Self::Wheel => SavedLightingEffect::Wheel {
                direction: SavedWheelDirection::Clockwise,
            },
            Self::Starlight => SavedLightingEffect::Starlight {
                first: SavedEffectColor::Rgb(GREEN),
                second: SavedEffectColor::Blank,
                random: false,
                duration: SavedReactiveDuration::Medium,
            },
            Self::Wave => SavedLightingEffect::Wave {
                direction: SavedWaveDirection::Down,
            },
            Self::Reactive => SavedLightingEffect::Reactive {
                color: GREEN,
                duration: SavedReactiveDuration::Medium,
            },
            Self::Audio => SavedLightingEffect::Audio {
                color: Some(GREEN),
                gain: SavedAudioGain(4),
            },
            Self::Tidal => SavedLightingEffect::Tidal {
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
            Self::Radiate => "Radiate",
            Self::Ripple => "Ripple",
            Self::Ambient => "Screen",
            Self::Wheel => "Wheel",
            Self::Starlight => "Starlight",
            Self::Wave => "Wave",
            Self::Reactive => "Reactive",
            Self::Audio => "Audio",
            Self::Tidal => "Tidal",
        }
    }
}

impl SavedLightingEffect {
    pub const fn kind(self) -> SavedLightingEffectKind {
        match self {
            Self::CynosaPro { active, .. } => match active {
                SavedCynosaEffectMode::Static => SavedLightingEffectKind::Static,
                SavedCynosaEffectMode::Breathing => SavedLightingEffectKind::Breathing,
            },
            Self::Static { .. } => SavedLightingEffectKind::Static,
            Self::Breathing { .. } => SavedLightingEffectKind::Breathing,
            Self::Spectrum => SavedLightingEffectKind::Spectrum,
            Self::Fire => SavedLightingEffectKind::Fire,
            Self::Radiate { .. } => SavedLightingEffectKind::Radiate,
            Self::Ripple { .. } => SavedLightingEffectKind::Ripple,
            Self::Ambient { .. } => SavedLightingEffectKind::Ambient,
            Self::Wheel { .. } => SavedLightingEffectKind::Wheel,
            Self::Starlight { .. } => SavedLightingEffectKind::Starlight,
            Self::Wave { .. } => SavedLightingEffectKind::Wave,
            Self::Reactive { .. } => SavedLightingEffectKind::Reactive,
            Self::Audio { .. } => SavedLightingEffectKind::Audio,
            Self::Tidal { .. } => SavedLightingEffectKind::Tidal,
        }
    }
}

/// The Cynosa Pro preserves the selected effect and the inactive colour choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SavedCynosaEffectMode {
    Static,
    Breathing,
}

impl SavedCynosaEffectMode {
    pub const CHOICES: [(Self, &'static str); 2] =
        [(Self::Static, "Static"), (Self::Breathing, "Breathing")];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SavedCynosaColour {
    Green,
    Blue,
    Cyan,
    Gradient,
}

impl SavedCynosaColour {
    pub const STATIC_CHOICES: [(Self, &'static str); 3] = [
        (Self::Green, "Green"),
        (Self::Blue, "Blue"),
        (Self::Cyan, "Cyan"),
    ];
    pub const BREATHING_CHOICES: [(Self, &'static str); 4] = [
        (Self::Green, "Green"),
        (Self::Blue, "Blue"),
        (Self::Cyan, "Cyan"),
        (Self::Gradient, "Green / Blue / Cyan"),
    ];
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
    Left,
    Right,
    Up,
    Down,
    Clockwise,
    Anticlockwise,
}

impl SavedWaveDirection {
    pub const HORIZONTAL: [Self; 2] = [Self::Left, Self::Right];
    pub const VERTICAL: [Self; 2] = [Self::Up, Self::Down];
    pub const ROTATIONAL: [Self; 2] = [Self::Clockwise, Self::Anticlockwise];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Up => "Up",
            Self::Down => "Down",
            Self::Clockwise => "Clockwise",
            Self::Anticlockwise => "Anticlockwise",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SavedWheelDirection {
    Clockwise,
    Anticlockwise,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SavedAmbientScreen {
    Full,
    Left,
    Top,
    Right,
    Bottom,
}

impl SavedAmbientScreen {
    pub const CHOICES: [(Self, &'static str); 5] = [
        (Self::Full, "Full screen"),
        (Self::Left, "Left"),
        (Self::Top, "Top"),
        (Self::Right, "Right"),
        (Self::Bottom, "Bottom"),
    ];
}

/// The measured effect choices and permitted orientation for a saved profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedEffectLimits {
    pub kinds: &'static [SavedLightingEffectKind],
    pub wave_directions: &'static [SavedWaveDirection],
    pub fixed_defaults: &'static [SavedLightingEffect],
    pub cynosa_pro: bool,
}

impl SavedEffectLimits {
    pub const BASIC_KEYBOARD: Self = Self {
        kinds: &[
            SavedLightingEffectKind::Static,
            SavedLightingEffectKind::Breathing,
        ],
        wave_directions: &[],
        cynosa_pro: false,
        fixed_defaults: &[
            SavedLightingEffectKind::Static.naga_default(),
            SavedLightingEffectKind::Breathing.naga_default(),
        ],
    };

    pub const BASIC_WHITE_KEYBOARD: Self = Self {
        kinds: &[
            SavedLightingEffectKind::Static,
            SavedLightingEffectKind::Breathing,
        ],
        wave_directions: &[],
        cynosa_pro: false,
        fixed_defaults: &[
            SavedLightingEffect::Static { color: [255; 3] },
            SavedLightingEffect::Breathing {
                first: SavedEffectColor::Rgb([255; 3]),
                second: SavedEffectColor::Rgb([255; 3]),
                random: false,
            },
        ],
    };

    pub const ORNATA_V3_X: Self = Self::new(
        &[
            SavedLightingEffectKind::Static,
            SavedLightingEffectKind::Breathing,
            SavedLightingEffectKind::Spectrum,
            SavedLightingEffectKind::Audio,
        ],
        &[],
    );

    pub const CYNOSA_PRO: Self = Self {
        kinds: &[
            SavedLightingEffectKind::Static,
            SavedLightingEffectKind::Breathing,
        ],
        wave_directions: &[],
        fixed_defaults: &[],
        cynosa_pro: true,
    };

    pub const JORO: Self = Self::new(
        &[
            SavedLightingEffectKind::Static,
            SavedLightingEffectKind::Breathing,
            SavedLightingEffectKind::Spectrum,
        ],
        &[],
    );

    pub const CYNOSA_LITE: Self = Self::new(
        &[
            SavedLightingEffectKind::Static,
            SavedLightingEffectKind::Breathing,
            SavedLightingEffectKind::Spectrum,
            SavedLightingEffectKind::Audio,
            SavedLightingEffectKind::Tidal,
        ],
        &[],
    );

    pub const DIGITAL_KEYBOARD: Self = Self::new(
        &SavedLightingEffectKind::DIGITAL_KEYBOARD,
        &SavedWaveDirection::HORIZONTAL,
    );

    pub const DIGITAL_KEYBOARD_WITHOUT_WHEEL: Self = Self::new(
        &SavedLightingEffectKind::DIGITAL_KEYBOARD_WITHOUT_WHEEL,
        &SavedWaveDirection::HORIZONTAL,
    );

    pub const HUNTSMAN_V3_PRO: Self = Self::new(
        &SavedLightingEffectKind::HUNTSMAN_V3_PRO,
        &SavedWaveDirection::HORIZONTAL,
    );

    pub const fn new(
        kinds: &'static [SavedLightingEffectKind],
        wave_directions: &'static [SavedWaveDirection],
    ) -> Self {
        Self {
            kinds,
            wave_directions,
            fixed_defaults: &[],
            cynosa_pro: false,
        }
    }

    pub fn permits(self, effect: SavedLightingEffect) -> bool {
        if let SavedLightingEffect::CynosaPro { static_colour, .. } = effect {
            return self.cynosa_pro && static_colour != SavedCynosaColour::Gradient;
        }
        !self.cynosa_pro
            && self.kinds.contains(&effect.kind())
            && (self.fixed_defaults.is_empty() || self.fixed_defaults.contains(&effect))
            && match effect {
                SavedLightingEffect::Wave { direction } => {
                    self.wave_directions.contains(&direction)
                }
                _ => true,
            }
    }

    pub fn default_effect(self, kind: SavedLightingEffectKind) -> SavedLightingEffect {
        if self.cynosa_pro {
            return SavedLightingEffect::CynosaPro {
                active: if kind == SavedLightingEffectKind::Breathing {
                    SavedCynosaEffectMode::Breathing
                } else {
                    SavedCynosaEffectMode::Static
                },
                static_colour: SavedCynosaColour::Green,
                breathing_colour: SavedCynosaColour::Green,
            };
        }
        if let Some(&effect) = self
            .fixed_defaults
            .iter()
            .find(|effect| effect.kind() == kind)
        {
            return effect;
        }
        if kind == SavedLightingEffectKind::Wave
            && let Some(&direction) = self.wave_directions.last()
        {
            SavedLightingEffect::Wave { direction }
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
