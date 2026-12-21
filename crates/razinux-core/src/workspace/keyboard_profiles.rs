use super::{
    MacroBindingPlayback, ProfileBundle, SAVED_BRIGHTNESS_RANGE, SavedBrightness,
    SavedEffectLimits, SavedLightingEffect, WorkspaceError, validation::text,
};
use crate::device::DeviceId;
use serde::{Deserialize, Serialize};
use serde_json::Number;
use std::collections::{BTreeMap, BTreeSet};
mod game_mode_combos;
pub use game_mode_combos::{SavedGameModeCombo, SavedGameModeComboSetting};

impl ProfileBundle {
    /// Start with the supported settings from the product 678 US default profile.
    pub fn huntsman_v3_pro_default_profile(name: String) -> Self {
        let point = Number::from_f64(1.2).expect("finite default actuation point");
        Self::unbound_keyboard(
            name,
            ImportedKeyboardProfile::HuntsmanV3Pro {
                family: AnalogKeyboardModel::HuntsmanV3Pro,
                actuation: SavedKeyboardActuation {
                    profile: Some(ActuationPair {
                        actuation: point.clone(),
                        release: point,
                    }),
                    continuous_rapid_trigger: Some(false),
                    keys: Vec::new(),
                },
                snap_tap: Some(SavedSnapTap {
                    mode: None,
                    ..SavedSnapTap::default()
                }),
                brightness: Some(SavedBrightness {
                    percent: 100,
                    enabled: true,
                }),
                quick_effect: Some(SavedLightingEffect::Spectrum),
                game_mode: Some(SavedGameMode {
                    state: SavedGameModeState::Off,
                    focus_only: None,
                    super_key_disabled: Some(false),
                    alt_tab_disabled: Some(false),
                    alt_f4_disabled: Some(false),
                    alt_space_disabled: None,
                    custom_combinations: None,
                }),
            },
        )
    }
}

/// Digital keyboard models whose saved profile and US layout have been measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DigitalKeyboardModel {
    BlackWidowV3,
    BlackWidowV3MiniHyperSpeed,
    BlackWidowV3Pro,
    BlackWidowV4X,
    DeathStalkerV2,
    BlackWidowV475,
    HuntsmanV2Tenkeyless,
    HuntsmanV2,
    OrnataV3,
    DeathStalkerV2Pro,
    DeathStalkerV2ProTenkeyless,
    OrnataV3Tenkeyless,
    BlackWidowChroma,
    BlackWidowTeChroma,
    HuntsmanElite,
    Huntsman,
    BlackWidowElite,
    HuntsmanTournamentEdition,
    OrnataV2,
    CynosaV2,
    BlackWidowChromaOverwatch,
    BlackWidowXChroma,
    OrnataChroma,
    BlackWidowChromaV2,
    CynosaChroma,
    CynosaChromaPro,
    BlackWidowEssential,
    CynosaLite,
    BlackWidow,
    BlackWidowXTenkeyless,
    HuntsmanEssential,
    PokemonPikachuBacklit,
    OrnataV3XProduct660,
    OrnataV3Product673,
    OrnataV3XProduct674,
    HuntsmanV3XTenkeyless,
    BlackWidowV3Tenkeyless,
    BlackWidowLite,
    ProType,
    TurretXboxOne,
    TurretGearsOfWar5,
    HuntsmanMini,
    HuntsmanMiniJapanese,
    ProTypeUltra,
    CynosaPro,
    BlackWidowV4MiniHyperSpeed,
    Joro,
    BlackWidowV4Pro,
    BlackWidowV4Pro75,
    BlackWidowV4LowProfileHyperSpeed,
    BlackWidowV4LowProfileTenkeylessHyperSpeed,
    BlackWidowV4TenkeylessHyperSpeed,
    ProTypeErgo,
    ReclusaXMini,
    BlackWidowV475Xbox,
}

impl DigitalKeyboardModel {
    pub fn from_product(product: u32) -> Option<Self> {
        match product {
            590 => Some(Self::BlackWidowV3),
            600 => Some(Self::BlackWidowV3MiniHyperSpeed),
            602 => Some(Self::BlackWidowV3Pro),
            659 => Some(Self::BlackWidowV4X),
            661 => Some(Self::DeathStalkerV2),
            677 => Some(Self::BlackWidowV475),
            619 => Some(Self::HuntsmanV2Tenkeyless),
            620 => Some(Self::HuntsmanV2),
            655 => Some(Self::OrnataV3),
            658 => Some(Self::DeathStalkerV2Pro),
            664 => Some(Self::DeathStalkerV2ProTenkeyless),
            675 => Some(Self::OrnataV3Tenkeyless),
            515 => Some(Self::BlackWidowChroma),
            521 => Some(Self::BlackWidowTeChroma),
            550 => Some(Self::HuntsmanElite),
            551 => Some(Self::Huntsman),
            552 => Some(Self::BlackWidowElite),
            579 => Some(Self::HuntsmanTournamentEdition),
            605 => Some(Self::OrnataV2),
            606 => Some(Self::CynosaV2),
            529 => Some(Self::BlackWidowChromaOverwatch),
            534 => Some(Self::BlackWidowXChroma),
            542 => Some(Self::OrnataChroma),
            545 => Some(Self::BlackWidowChromaV2),
            554 => Some(Self::CynosaChroma),
            556 => Some(Self::CynosaChromaPro),
            567 => Some(Self::BlackWidowEssential),
            575 => Some(Self::CynosaLite),
            577 => Some(Self::BlackWidow),
            591 => Some(Self::BlackWidowXTenkeyless),
            592 => Some(Self::HuntsmanEssential),
            593 => Some(Self::PokemonPikachuBacklit),
            660 => Some(Self::OrnataV3XProduct660),
            673 => Some(Self::OrnataV3Product673),
            674 => Some(Self::OrnataV3XProduct674),
            689 => Some(Self::HuntsmanV3XTenkeyless),
            2596 => Some(Self::BlackWidowV3Tenkeyless),
            565 => Some(Self::BlackWidowLite),
            585 => Some(Self::ProType),
            574 => Some(Self::TurretXboxOne),
            2595 => Some(Self::TurretGearsOfWar5),
            599 => Some(Self::HuntsmanMini),
            617 => Some(Self::HuntsmanMiniJapanese),
            631 => Some(Self::ProTypeUltra),
            654 => Some(Self::CynosaPro),
            697 => Some(Self::BlackWidowV4MiniHyperSpeed),
            717 => Some(Self::Joro),
            653 => Some(Self::BlackWidowV4Pro),
            691 => Some(Self::BlackWidowV4Pro75),
            716 => Some(Self::BlackWidowV4LowProfileHyperSpeed),
            724 => Some(Self::BlackWidowV4LowProfileTenkeylessHyperSpeed),
            727 => Some(Self::BlackWidowV4TenkeylessHyperSpeed),
            708 => Some(Self::ProTypeErgo),
            739 => Some(Self::ReclusaXMini),
            752 => Some(Self::BlackWidowV475Xbox),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::BlackWidowV3 => "Razer BlackWidow V3",
            Self::BlackWidowV3MiniHyperSpeed => "Razer BlackWidow V3 Mini HyperSpeed",
            Self::BlackWidowV3Pro => "Razer BlackWidow V3 Pro",
            Self::BlackWidowV4X => "Razer BlackWidow V4 X",
            Self::DeathStalkerV2 => "Razer DeathStalker V2",
            Self::BlackWidowV475 => "Razer BlackWidow V4 75%",
            Self::HuntsmanV2Tenkeyless => "Razer Huntsman V2 Tenkeyless",
            Self::HuntsmanV2 => "Razer Huntsman V2",
            Self::OrnataV3 => "Razer Ornata V3",
            Self::DeathStalkerV2Pro => "Razer DeathStalker V2 Pro",
            Self::DeathStalkerV2ProTenkeyless => "Razer DeathStalker V2 Pro Tenkeyless",
            Self::OrnataV3Tenkeyless => "Razer Ornata V3 Tenkeyless",
            Self::BlackWidowChroma => "Razer BlackWidow Chroma",
            Self::BlackWidowTeChroma => "Razer BlackWidow TE Chroma",
            Self::HuntsmanElite => "Razer Huntsman Elite",
            Self::Huntsman => "Razer Huntsman",
            Self::BlackWidowElite => "Razer BlackWidow Elite",
            Self::HuntsmanTournamentEdition => "Razer Huntsman Tournament Edition",
            Self::OrnataV2 => "Razer Ornata V2",
            Self::CynosaV2 => "Razer Cynosa V2",
            Self::BlackWidowChromaOverwatch => "Razer BlackWidow Chroma Overwatch",
            Self::BlackWidowXChroma => "Razer BlackWidow X Chroma",
            Self::OrnataChroma => "Razer Ornata Chroma",
            Self::BlackWidowChromaV2 => "Razer BlackWidow Chroma V2",
            Self::CynosaChroma => "Razer Cynosa Chroma",
            Self::CynosaChromaPro => "Razer Cynosa Chroma Pro",
            Self::BlackWidowEssential => "Razer BlackWidow Essential",
            Self::CynosaLite => "Razer Cynosa Lite",
            Self::BlackWidow => "Razer BlackWidow",
            Self::BlackWidowXTenkeyless => "Razer BlackWidow X: Tenkeyless",
            Self::HuntsmanEssential => "Razer Huntsman Essential",
            Self::PokemonPikachuBacklit => "Razer Pokémon Pikachu Limited Edition Backlit Keyboard",
            Self::OrnataV3XProduct660 => "Razer Ornata V3 X",
            Self::OrnataV3Product673 => "Razer Ornata V3",
            Self::OrnataV3XProduct674 => "Razer Ornata V3 X",
            Self::HuntsmanV3XTenkeyless => "Razer Huntsman V3 X Tenkeyless",
            Self::BlackWidowV3Tenkeyless => "RAZER BLACKWIDOW V3 TENKEYLESS",
            Self::BlackWidowLite => "Razer BlackWidow Lite",
            Self::ProType => "Razer Pro Type",
            Self::TurretXboxOne => "Turret Keyboard Xbox One Edition",
            Self::TurretGearsOfWar5 => "Turret Keyboard Gears Of War 5 Edition",
            Self::HuntsmanMini => "Razer Huntsman Mini",
            Self::HuntsmanMiniJapanese => "Razer Huntsman Mini (Japanese)",
            Self::ProTypeUltra => "Razer Pro Type Ultra",
            Self::CynosaPro => "Razer Cynosa Pro",
            Self::BlackWidowV4MiniHyperSpeed => "Razer BlackWidow V4 Mini HyperSpeed",
            Self::Joro => "Razer Joro",
            Self::BlackWidowV4Pro => "Blackwidow V4 Pro",
            Self::BlackWidowV4Pro75 => "Blackwidow V4 Pro 75%",
            Self::BlackWidowV4LowProfileHyperSpeed => "Razer BlackWidow V4 Low-profile HyperSpeed",
            Self::BlackWidowV4LowProfileTenkeylessHyperSpeed => {
                "Razer BlackWidow V4 Low-profile Tenkeyless HyperSpeed"
            }
            Self::BlackWidowV4TenkeylessHyperSpeed => "Razer BlackWidow V4 Tenkeyless Hyperspeed",
            Self::ProTypeErgo => "Razer Pro Type Ergo",
            Self::ReclusaXMini => "Razer Reclusa X Mini 65%",
            Self::BlackWidowV475Xbox => "Razer BlackWidow V4 75% XBOX 25 Anniversary Edition",
        }
    }

    pub fn supports_saved_game_mode(self) -> bool {
        !matches!(
            self,
            Self::ProTypeErgo | Self::ReclusaXMini | Self::BlackWidowV475Xbox
        )
    }

    pub fn supports_saved_brightness(self) -> bool {
        !matches!(self, Self::HuntsmanElite | Self::ProTypeErgo)
    }

    pub fn supports_saved_effects(self) -> bool {
        !matches!(self, Self::HuntsmanElite | Self::ProTypeErgo)
    }

    pub fn saved_effect_limits(self) -> SavedEffectLimits {
        match self {
            Self::BlackWidowEssential
            | Self::BlackWidowXTenkeyless
            | Self::HuntsmanEssential
            | Self::PokemonPikachuBacklit
            | Self::BlackWidowLite => SavedEffectLimits::BASIC_KEYBOARD,
            Self::ProType | Self::ProTypeUltra => SavedEffectLimits::BASIC_WHITE_KEYBOARD,
            Self::Joro => SavedEffectLimits::JORO,
            Self::CynosaPro => SavedEffectLimits::CYNOSA_PRO,
            Self::CynosaLite => SavedEffectLimits::CYNOSA_LITE,
            Self::OrnataV3XProduct660 | Self::OrnataV3XProduct674 => SavedEffectLimits::ORNATA_V3_X,
            Self::OrnataV3Tenkeyless | Self::OrnataV3Product673 => {
                SavedEffectLimits::DIGITAL_KEYBOARD_WITHOUT_WHEEL
            }
            _ => SavedEffectLimits::DIGITAL_KEYBOARD,
        }
    }

    pub fn input_usages(self) -> &'static [u8] {
        match self {
            Self::BlackWidowV3
            | Self::BlackWidowV3Pro
            | Self::BlackWidowV4X
            | Self::DeathStalkerV2
            | Self::HuntsmanV2
            | Self::OrnataV3
            | Self::DeathStalkerV2Pro
            | Self::BlackWidowChroma
            | Self::HuntsmanElite
            | Self::Huntsman
            | Self::BlackWidowElite
            | Self::OrnataV2
            | Self::CynosaV2
            | Self::BlackWidowChromaOverwatch
            | Self::BlackWidowXChroma
            | Self::OrnataChroma
            | Self::BlackWidowChromaV2
            | Self::CynosaChroma
            | Self::CynosaChromaPro
            | Self::BlackWidowEssential
            | Self::CynosaLite
            | Self::BlackWidow
            | Self::HuntsmanEssential
            | Self::PokemonPikachuBacklit
            | Self::OrnataV3XProduct660
            | Self::OrnataV3Product673
            | Self::OrnataV3XProduct674
            | Self::ProType
            | Self::ProTypeUltra
            | Self::CynosaPro
            | Self::BlackWidowV4Pro => FULL_SIZE_DIGITAL_INPUTS,
            Self::HuntsmanV2Tenkeyless
            | Self::BlackWidowTeChroma
            | Self::HuntsmanTournamentEdition
            | Self::BlackWidowXTenkeyless
            | Self::HuntsmanV3XTenkeyless
            | Self::BlackWidowV3Tenkeyless
            | Self::BlackWidowLite => TENKEYLESS_DIGITAL_INPUTS,
            Self::TurretXboxOne | Self::TurretGearsOfWar5 => TURRET_DIGITAL_INPUTS,
            Self::DeathStalkerV2ProTenkeyless
            | Self::OrnataV3Tenkeyless
            | Self::BlackWidowV4TenkeylessHyperSpeed => TENKEYLESS_WITHOUT_SYSTEM_KEYS_INPUTS,
            Self::BlackWidowV3MiniHyperSpeed | Self::BlackWidowV4MiniHyperSpeed => {
                MINI_DIGITAL_INPUTS
            }
            Self::Joro => JORO_DIGITAL_INPUTS,
            Self::BlackWidowV475 | Self::BlackWidowV4Pro75 => COMPACT_DIGITAL_INPUTS,
            Self::BlackWidowV4LowProfileHyperSpeed => LOW_PROFILE_FULL_INPUTS,
            Self::BlackWidowV4LowProfileTenkeylessHyperSpeed => LOW_PROFILE_TKL_INPUTS,
            Self::HuntsmanMini => HUNTSMAN_MINI_DIGITAL_INPUTS,
            Self::HuntsmanMiniJapanese => HUNTSMAN_MINI_JAPANESE_INPUTS,
            Self::ProTypeErgo => PRO_TYPE_ERGO_INPUTS,
            Self::ReclusaXMini => MINI_DIGITAL_INPUTS,
            Self::BlackWidowV475Xbox => BLACKWIDOW_V4_75_XBOX_INPUTS,
        }
    }
}

const PRO_TYPE_ERGO_INPUTS: &[u8] = &[
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 53,
    54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 73, 74, 75, 76, 77, 78, 79,
    80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 224, 225, 226,
    228, 229, 230,
];
const BLACKWIDOW_V4_75_XBOX_INPUTS: &[u8] = &[
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 53,
    54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 73, 75, 76, 78, 79, 80, 81, 82,
    224, 225, 226, 229, 230,
];
const LOW_PROFILE_FULL_INPUTS: &[u8] = &[
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 53,
    54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77,
    78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 224,
    225, 226, 228, 229, 230,
];
const LOW_PROFILE_TKL_INPUTS: &[u8] = &[
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 53,
    54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 73, 74, 75, 76, 77, 78, 79, 80,
    81, 82, 224, 225, 226, 228, 229, 230,
];
const JORO_DIGITAL_INPUTS: &[u8] = &[
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 53,
    54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 73, 74, 75, 76, 77, 78, 79, 80,
    81, 82, 224, 225, 226, 228, 229, 230,
];
const HUNTSMAN_MINI_JAPANESE_INPUTS: &[u8] = &[
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 53, 54,
    55, 56, 57, 135, 136, 137, 138, 139, 224, 225, 226, 228, 229, 230,
];
const HUNTSMAN_MINI_DIGITAL_INPUTS: &[u8] = &[
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 54,
    55, 56, 57, 101, 224, 225, 226, 228, 229, 230,
];
const FULL_SIZE_DIGITAL_INPUTS: &[u8] = &[
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 53,
    54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77,
    78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 101,
    224, 225, 226, 228, 229, 230,
];
const TENKEYLESS_DIGITAL_INPUTS: &[u8] = &[
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 53,
    54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77,
    78, 79, 80, 81, 82, 101, 224, 225, 226, 228, 229, 230,
];
const TURRET_DIGITAL_INPUTS: &[u8] = &[
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 53,
    54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77,
    78, 79, 80, 81, 82, 101, 224, 225, 226, 229, 230,
];
const TENKEYLESS_WITHOUT_SYSTEM_KEYS_INPUTS: &[u8] = &[
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 53,
    54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 73, 74, 75, 76, 77, 78, 79, 80,
    81, 82, 101, 224, 225, 226, 228, 229, 230,
];
const MINI_DIGITAL_INPUTS: &[u8] = &[
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 54,
    55, 56, 57, 73, 75, 76, 78, 79, 80, 81, 82, 224, 225, 226, 228, 229, 230,
];
const COMPACT_DIGITAL_INPUTS: &[u8] = &[
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 53,
    54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 73, 75, 76, 78, 79, 80, 81, 82,
    224, 225, 226, 228, 229, 230,
];

const RECLUSA_MINI_ANALOG_INPUTS: &[u8] = &[
    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 51, 52, 54,
    55, 56, 57, 75, 76, 78, 79, 80, 81, 82, 224, 225, 226, 228, 229, 230,
];

/// Analogue keyboards with measured two-stage saved-profile behaviour.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnalogKeyboardModel {
    #[default]
    HuntsmanV3Pro,
    HuntsmanV2Analog,
    HuntsmanV3ProTenkeyless,
    HuntsmanV3Pro8Khz,
    HuntsmanSignatureEdition,
    HuntsmanV3ProTenkeyless8Khz,
    HuntsmanV3ProLowProfileTenkeyless8Khz,
    HuntsmanV3ProMini8Khz,
    HuntsmanV3HeMagneticMini,
    HuntsmanV3Tenkeyless8Khz,
    HuntsmanV3HeMagneticTenkeyless,
    ReclusaMini65,
}

impl AnalogKeyboardModel {
    pub fn from_product(product: u32) -> Option<Self> {
        match product {
            614 => Some(Self::HuntsmanV2Analog),
            678 => Some(Self::HuntsmanV3Pro),
            679 => Some(Self::HuntsmanV3ProTenkeyless),
            719 => Some(Self::HuntsmanV3Pro8Khz),
            728 => Some(Self::HuntsmanSignatureEdition),
            720 => Some(Self::HuntsmanV3ProTenkeyless8Khz),
            742 => Some(Self::HuntsmanV3ProLowProfileTenkeyless8Khz),
            721 => Some(Self::HuntsmanV3ProMini8Khz),
            740 => Some(Self::HuntsmanV3HeMagneticMini),
            741 => Some(Self::HuntsmanV3Tenkeyless8Khz),
            746 => Some(Self::HuntsmanV3HeMagneticTenkeyless),
            756 => Some(Self::ReclusaMini65),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::HuntsmanV3Pro => "Razer Huntsman V3 Pro",
            Self::HuntsmanV2Analog => "Razer Huntsman V2 Analog",
            Self::HuntsmanV3ProTenkeyless => "Razer Huntsman V3 Pro Tenkeyless",
            Self::HuntsmanV3Pro8Khz => "Razer Huntsman V3 Pro 8KHz",
            Self::HuntsmanSignatureEdition => "Razer Huntsman Signature Edition",
            Self::HuntsmanV3ProTenkeyless8Khz => "Razer Huntsman V3 Pro Tenkeyless 8KHz",
            Self::HuntsmanV3ProMini8Khz => "Razer Huntsman V3 Pro Mini 8KHz",
            Self::HuntsmanV3ProLowProfileTenkeyless8Khz => {
                "Razer Huntsman V3 Pro Low-Profile Tenkeyless 8KHz"
            }
            Self::HuntsmanV3HeMagneticMini => "Razer Huntsman V3 HE Magnetic Mini 65% 8KHz",
            Self::HuntsmanV3Tenkeyless8Khz => "Razer Huntsman V3 Tenkeyless 8KHz",
            Self::HuntsmanV3HeMagneticTenkeyless => "Razer Huntsman V3 HE Magnetic Tenkeyless 8KHz",
            Self::ReclusaMini65 => "Razer Reclusa Mini 65%",
        }
    }

    fn is_original(&self) -> bool {
        *self == Self::HuntsmanV3Pro
    }

    pub fn input_usages(self) -> &'static [u8] {
        match self {
            Self::HuntsmanV3Pro | Self::HuntsmanV2Analog | Self::HuntsmanV3Pro8Khz => {
                FULL_SIZE_DIGITAL_INPUTS
            }
            Self::HuntsmanSignatureEdition
            | Self::HuntsmanV3ProTenkeyless
            | Self::HuntsmanV3ProLowProfileTenkeyless8Khz
            | Self::HuntsmanV3ProTenkeyless8Khz => TENKEYLESS_WITHOUT_SYSTEM_KEYS_INPUTS,
            Self::HuntsmanV3ProMini8Khz => HUNTSMAN_MINI_DIGITAL_INPUTS,
            Self::HuntsmanV3HeMagneticMini => MINI_DIGITAL_INPUTS,
            Self::ReclusaMini65 => RECLUSA_MINI_ANALOG_INPUTS,
            Self::HuntsmanV3Tenkeyless8Khz | Self::HuntsmanV3HeMagneticTenkeyless => {
                TENKEYLESS_DIGITAL_INPUTS
            }
        }
    }

    fn is_low_profile(self) -> bool {
        self == Self::HuntsmanV3ProLowProfileTenkeyless8Khz
    }

    pub fn is_legacy_analog(self) -> bool {
        self == Self::HuntsmanV2Analog
    }

    fn actuation_step(self) -> u16 {
        if self.is_legacy_analog() {
            12
        } else {
            HUNTSMAN_ACTUATION_STEP
        }
    }

    fn minimum_actuation_step(self) -> u16 {
        if self.is_legacy_analog() {
            0
        } else {
            HUNTSMAN_MIN_STEP
        }
    }

    fn maximum_actuation_step(self) -> u16 {
        if self.is_legacy_analog() {
            21
        } else if self.is_low_profile() {
            28
        } else {
            HUNTSMAN_MAX_STEP
        }
    }

    fn maximum_first_step_for_secondary(self) -> u16 {
        if self.is_legacy_analog() {
            10
        } else {
            self.maximum_actuation_step() - HUNTSMAN_STAGE_GAP_STEPS
        }
    }

    fn minimum_secondary_step(self) -> u16 {
        if self.is_low_profile() {
            13
        } else {
            HUNTSMAN_MIN_SECONDARY_STEP
        }
    }

    fn maximum_raw_actuation(self) -> u16 {
        if self.is_legacy_analog() {
            255
        } else {
            self.maximum_actuation_step() * self.actuation_step()
        }
    }

    pub fn actuation_display_tenths(self, step: u16) -> u16 {
        step + if self.is_legacy_analog() { 15 } else { 0 }
    }

    fn slider_step(self, make: u16) -> u16 {
        let step = u32::from(self.actuation_step());
        ((u32::from(make) + step / 2) / step) as u16
    }

    fn default_threshold(self) -> ActuationPair<u16> {
        if self.is_legacy_analog() {
            self.saved_threshold(4)
        } else {
            HUNTSMAN_DEFAULT_THRESHOLD
        }
    }

    fn default_deeper_threshold(self) -> ActuationPair<u16> {
        if self.is_legacy_analog() {
            self.saved_threshold(12 * self.actuation_step())
        } else if self.is_low_profile() {
            self.saved_threshold(28 * self.actuation_step())
        } else {
            HUNTSMAN_DEFAULT_DEEPER_THRESHOLD
        }
    }

    fn saved_threshold(self, make: u16) -> ActuationPair<u16> {
        ActuationPair {
            actuation: make,
            release: make
                .saturating_sub(self.actuation_step())
                .max(self.minimum_actuation_step() * self.actuation_step()),
        }
    }

    pub fn supports_continuous_rapid_trigger(self) -> bool {
        !self.is_legacy_analog()
    }

    pub fn saved_effect_limits(self) -> SavedEffectLimits {
        match self {
            Self::HuntsmanV2Analog => SavedEffectLimits::DIGITAL_KEYBOARD,
            _ => SavedEffectLimits::HUNTSMAN_V3_PRO,
        }
    }

    pub fn supports_saved_alt_space(self) -> bool {
        self == Self::HuntsmanV3Tenkeyless8Khz
    }

    pub fn supports_global_game_mode(self) -> bool {
        matches!(
            self,
            Self::HuntsmanV3Pro8Khz
                | Self::HuntsmanSignatureEdition
                | Self::HuntsmanV3ProTenkeyless8Khz
                | Self::HuntsmanV3ProLowProfileTenkeyless8Khz
                | Self::HuntsmanV3ProMini8Khz
                | Self::HuntsmanV3HeMagneticMini
                | Self::HuntsmanV3Tenkeyless8Khz
                | Self::HuntsmanV3HeMagneticTenkeyless
                | Self::ReclusaMini65
        )
    }

    pub fn supports_saved_game_mode(self) -> bool {
        self.supports_global_game_mode()
            || matches!(
                self,
                Self::HuntsmanV3Pro | Self::HuntsmanV2Analog | Self::HuntsmanV3ProTenkeyless
            )
    }

    pub(crate) fn admits_input(self, input: &str) -> bool {
        self.is_original()
            || crate::synapse4::saved_keyboard_usage(input)
                .is_some_and(|usage| self.input_usages().contains(&usage))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "model", rename_all = "snake_case", deny_unknown_fields)]
pub enum ImportedKeyboardProfile {
    HuntsmanV3Pro {
        #[serde(default, skip_serializing_if = "AnalogKeyboardModel::is_original")]
        family: AnalogKeyboardModel,
        actuation: SavedKeyboardActuation,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        snap_tap: Option<SavedSnapTap>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        brightness: Option<SavedBrightness>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        quick_effect: Option<SavedLightingEffect>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        game_mode: Option<SavedGameMode>,
    },
    BlackWidowV4 {
        assignments: Vec<SavedKeyboardAssignment>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        brightness: Option<SavedBrightness>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        quick_effect: Option<SavedLightingEffect>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        game_mode: Option<SavedGameMode>,
    },
    Digital {
        family: DigitalKeyboardModel,
        assignments: Vec<SavedKeyboardAssignment>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        brightness: Option<SavedBrightness>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        quick_effect: Option<SavedLightingEffect>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        game_mode: Option<SavedGameMode>,
    },
}

impl ImportedKeyboardProfile {
    pub fn name(&self) -> &'static str {
        match self {
            Self::HuntsmanV3Pro { family, .. } => family.name(),
            Self::BlackWidowV4 { .. } => "Razer BlackWidow V4",
            Self::Digital { family, .. } => family.name(),
        }
    }

    pub fn assignments(&self) -> &[SavedKeyboardAssignment] {
        match self {
            Self::BlackWidowV4 { assignments, .. } | Self::Digital { assignments, .. } => {
                assignments
            }
            Self::HuntsmanV3Pro { .. } => &[],
        }
    }

    pub fn analog_family(&self) -> Option<AnalogKeyboardModel> {
        match self {
            Self::HuntsmanV3Pro { family, .. } => Some(*family),
            _ => None,
        }
    }

    pub fn digital_family(&self) -> Option<DigitalKeyboardModel> {
        match self {
            Self::Digital { family, .. } => Some(*family),
            _ => None,
        }
    }

    pub fn digital_assignments(&self) -> Option<&[SavedKeyboardAssignment]> {
        match self {
            Self::BlackWidowV4 { assignments, .. } | Self::Digital { assignments, .. } => {
                Some(assignments)
            }
            Self::HuntsmanV3Pro { .. } => None,
        }
    }

    pub fn digital_assignments_mut(&mut self) -> Option<&mut Vec<SavedKeyboardAssignment>> {
        match self {
            Self::BlackWidowV4 { assignments, .. } | Self::Digital { assignments, .. } => {
                Some(assignments)
            }
            Self::HuntsmanV3Pro { .. } => None,
        }
    }

    pub fn brightness(&self) -> Option<SavedBrightness> {
        match self {
            Self::HuntsmanV3Pro { brightness, .. }
            | Self::BlackWidowV4 { brightness, .. }
            | Self::Digital { brightness, .. } => *brightness,
        }
    }

    pub fn brightness_mut(&mut self) -> Option<&mut SavedBrightness> {
        match self {
            Self::HuntsmanV3Pro { brightness, .. }
            | Self::BlackWidowV4 { brightness, .. }
            | Self::Digital { brightness, .. } => brightness.as_mut(),
        }
    }

    pub fn quick_effect(&self) -> Option<SavedLightingEffect> {
        match self {
            Self::HuntsmanV3Pro { quick_effect, .. }
            | Self::BlackWidowV4 { quick_effect, .. }
            | Self::Digital { quick_effect, .. } => *quick_effect,
        }
    }

    pub fn quick_effect_mut(&mut self) -> &mut Option<SavedLightingEffect> {
        match self {
            Self::HuntsmanV3Pro { quick_effect, .. }
            | Self::BlackWidowV4 { quick_effect, .. }
            | Self::Digital { quick_effect, .. } => quick_effect,
        }
    }

    pub fn lighting_mut(
        &mut self,
    ) -> (
        Option<&mut SavedBrightness>,
        &mut Option<SavedLightingEffect>,
    ) {
        match self {
            Self::HuntsmanV3Pro {
                brightness,
                quick_effect,
                ..
            }
            | Self::BlackWidowV4 {
                brightness,
                quick_effect,
                ..
            }
            | Self::Digital {
                brightness,
                quick_effect,
                ..
            } => (brightness.as_mut(), quick_effect),
        }
    }

    pub fn saved_effect_limits(&self) -> SavedEffectLimits {
        match self {
            Self::HuntsmanV3Pro { family, .. } => family.saved_effect_limits(),
            Self::BlackWidowV4 { .. } => SavedEffectLimits::DIGITAL_KEYBOARD,
            Self::Digital { family, .. } => family.saved_effect_limits(),
        }
    }

    pub fn game_mode(&self) -> Option<SavedGameMode> {
        match self {
            Self::HuntsmanV3Pro { game_mode, .. }
            | Self::BlackWidowV4 { game_mode, .. }
            | Self::Digital { game_mode, .. } => game_mode.clone(),
        }
    }

    pub fn game_mode_is_global(&self) -> bool {
        self.analog_family()
            .is_some_and(AnalogKeyboardModel::supports_global_game_mode)
    }

    pub fn edit_game_mode(&mut self, change: SavedGameModeSetting) -> bool {
        let global = self.game_mode_is_global();
        let game_mode = match self {
            Self::HuntsmanV3Pro { game_mode, .. }
            | Self::BlackWidowV4 { game_mode, .. }
            | Self::Digital { game_mode, .. } => game_mode,
        };
        let Some(updated) = game_mode
            .as_ref()
            .and_then(|settings| settings.with_setting_for(change, global))
        else {
            return false;
        };
        *game_mode = Some(updated);
        true
    }

    pub fn macro_ids(&self) -> impl Iterator<Item = uuid::Uuid> + '_ {
        let analog = match self {
            Self::HuntsmanV3Pro { actuation, .. } => actuation.keys.as_slice(),
            Self::BlackWidowV4 { .. } | Self::Digital { .. } => &[],
        };
        self.assignments()
            .iter()
            .map(|row| &row.action)
            .chain(
                analog
                    .iter()
                    .flat_map(|key| key.stage_assignments.iter().flatten()),
            )
            .filter_map(SavedKeyboardAction::macro_id)
    }

    pub(crate) fn rewrite_macro_ids(&mut self, remap: impl Fn(uuid::Uuid) -> Option<uuid::Uuid>) {
        let rewrite = |action: &mut SavedKeyboardAction| {
            if let SavedKeyboardAction::Macro { macro_id, .. } = action {
                let Some(id) = remap(*macro_id) else {
                    return false;
                };
                *macro_id = id;
            }
            true
        };
        match self {
            Self::BlackWidowV4 { assignments, .. } | Self::Digital { assignments, .. } => {
                assignments.retain_mut(|row| rewrite(&mut row.action))
            }
            Self::HuntsmanV3Pro { actuation, .. } => actuation.keys.retain_mut(|key| {
                for slot in &mut key.stage_assignments {
                    if slot.as_mut().is_some_and(|action| !rewrite(action)) {
                        *slot = None;
                    }
                }
                if key.stage_assignments.iter().all(Option::is_none) {
                    key.stage_assignments.clear();
                }
                key.has_settings()
            }),
        }
    }

    pub(super) fn validate(&self) -> Result<(), WorkspaceError> {
        if self
            .analog_family()
            .is_some_and(|family| !family.supports_saved_game_mode() && self.game_mode().is_some())
        {
            return Err(WorkspaceError::Invalid(
                "Saved Game mode is unavailable for this model".into(),
            ));
        }
        if self
            .digital_family()
            .is_some_and(|family| !family.supports_saved_game_mode() && self.game_mode().is_some())
        {
            return Err(WorkspaceError::Invalid(
                "Saved Game mode is unavailable for this model".into(),
            ));
        }
        if self
            .game_mode()
            .is_some_and(|mode| mode.alt_space_disabled.is_some())
            && !self
                .analog_family()
                .is_some_and(AnalogKeyboardModel::supports_saved_alt_space)
        {
            return Err(WorkspaceError::Invalid(
                "Saved Alt+Space is unavailable for this model".into(),
            ));
        }
        if self.game_mode().is_some_and(|mode| {
            mode.custom_combinations.as_ref().is_some_and(|combos| {
                !self
                    .analog_family()
                    .is_some_and(AnalogKeyboardModel::supports_saved_alt_space)
                    || combos.iter().any(|combo| !combo.valid())
            })
        }) {
            return Err(WorkspaceError::Invalid(
                "Invalid saved custom Game mode combinations".into(),
            ));
        }
        if self.digital_family().is_some_and(|family| {
            !family.supports_saved_brightness() && self.brightness().is_some()
                || !family.supports_saved_effects() && self.quick_effect().is_some()
        }) {
            return Err(WorkspaceError::Invalid(
                "Saved keyboard lighting is unavailable for this model".into(),
            ));
        }
        if self.brightness().is_some_and(|brightness| {
            !SAVED_BRIGHTNESS_RANGE.contains(u16::from(brightness.percent))
        }) {
            return Err(WorkspaceError::Invalid(
                "Invalid saved keyboard brightness".into(),
            ));
        }
        if self
            .quick_effect()
            .is_some_and(|effect| !self.saved_effect_limits().permits(effect))
        {
            return Err(WorkspaceError::Invalid(
                "Invalid saved keyboard effect".into(),
            ));
        }
        let assignments = match self {
            Self::HuntsmanV3Pro {
                family,
                actuation,
                snap_tap,
                game_mode,
                ..
            } => {
                if actuation
                    .keys
                    .iter()
                    .any(|key| !family.admits_input(&key.input_id))
                {
                    return Err(WorkspaceError::Invalid(
                        "Saved analogue key is unavailable for this model".into(),
                    ));
                }
                if (family.is_low_profile() || family.is_legacy_analog())
                    && actuation
                        .keys
                        .iter()
                        .flat_map(|key| key.thresholds.iter().flatten())
                        .any(|pair| {
                            let maximum = family.maximum_raw_actuation();
                            pair.actuation > maximum || pair.release > maximum
                        })
                {
                    return Err(WorkspaceError::Invalid(
                        "Saved analogue actuation exceeds its measured range".into(),
                    ));
                }
                if snap_tap.as_ref().is_some_and(|settings| {
                    !settings.is_valid()
                        || !family.admits_input(&settings.first_key)
                        || !family.admits_input(&settings.second_key)
                }) {
                    return Err(WorkspaceError::Invalid(
                        "Invalid saved Snap Tap pair".into(),
                    ));
                }
                return actuation.validate(
                    snap_tap.is_some()
                        || game_mode.is_some()
                        || self.brightness().is_some()
                        || self.quick_effect().is_some(),
                );
            }
            Self::BlackWidowV4 { assignments, .. } | Self::Digital { assignments, .. } => {
                assignments
            }
        };
        if assignments.len() > MAX_KEYBOARD_ROWS {
            return Err(WorkspaceError::Limit);
        }
        let mut keys = BTreeSet::new();
        let mut usages = BTreeSet::new();
        let mut source_usages = BTreeMap::new();
        let invalid = assignments.iter().any(|entry| {
            let code = source_usages
                .entry(entry.input_id.as_str())
                .or_insert(entry.input_usage);
            self.digital_family()
                .is_some_and(|family| !family.input_usages().contains(&entry.input_usage))
                || !text(&entry.input_id, 128, false)
                || entry.input_usage < FIRST_KEYBOARD_USAGE
                || *code != entry.input_usage
                || !keys.insert((entry.input_id.as_str(), entry.layer))
                || !usages.insert((entry.input_usage, entry.layer))
                || !entry.action.is_valid()
        });
        if invalid {
            return Err(WorkspaceError::Invalid(
                "Invalid saved keyboard assignments".into(),
            ));
        }
        Ok(())
    }
}

pub(crate) const MAX_KEYBOARD_ROWS: usize = 512;
pub(crate) const FIRST_KEYBOARD_USAGE: u8 = 4;
pub const MAX_KEYBOARD_REPEAT_RATE: u8 = 20;
pub(crate) const KEYBOARD_MODIFIER_USAGES: std::ops::RangeInclusive<u8> = 224..=231;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedKeyboardAssignment {
    pub input_id: String,
    /// Usage on the HID keyboard page.
    pub input_usage: u8,
    pub layer: SavedKeyboardLayer,
    pub action: SavedKeyboardAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum SavedKeyboardAction {
    /// Usage on the same HID keyboard page.
    Key {
        usage: u8,
        /// Modifier usages on the keyboard page, in the order saved in the profile.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        modifiers: Vec<u8>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        repeat_per_second: Option<u8>,
    },
    Disabled,
    Macro {
        macro_id: uuid::Uuid,
        playback: MacroBindingPlayback,
    },
}

impl SavedKeyboardAction {
    pub fn macro_id(&self) -> Option<uuid::Uuid> {
        match self {
            Self::Macro { macro_id, .. } => Some(*macro_id),
            _ => None,
        }
    }

    fn is_valid(&self) -> bool {
        let (usage, modifiers, repeat_per_second) = match self {
            Self::Disabled => return true,
            Self::Macro { macro_id, playback } => {
                return !macro_id.is_nil() && playback.is_standard_synapse4();
            }
            Self::Key {
                usage,
                modifiers,
                repeat_per_second,
            } => (usage, modifiers, repeat_per_second),
        };
        let mut unique = BTreeSet::new();
        *usage >= FIRST_KEYBOARD_USAGE
            && modifiers.iter().all(|modifier| {
                KEYBOARD_MODIFIER_USAGES.contains(modifier) && unique.insert(modifier)
            })
            && repeat_per_second.is_none_or(|rate| (1..=MAX_KEYBOARD_REPEAT_RATE).contains(&rate))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SavedGameModeState {
    Off,
    On,
    InGame,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedGameMode {
    pub state: SavedGameModeState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus_only: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub super_key_disabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt_tab_disabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt_f4_disabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt_space_disabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_combinations: Option<[SavedGameModeCombo; 3]>,
}

impl SavedGameMode {
    pub fn enabled(&self) -> bool {
        self.state != SavedGameModeState::Off
    }

    pub fn focus_only(&self) -> bool {
        self.focus_only
            .unwrap_or(self.state == SavedGameModeState::InGame)
    }

    pub fn combo_choices(&self, index: usize, first: bool) -> Vec<&'static str> {
        let Some(combos) = &self.custom_combinations else {
            return Vec::new();
        };
        let Some(combo) = combos.get(index) else {
            return Vec::new();
        };
        let selected = if first {
            &combo.first_key
        } else {
            &combo.second_key
        };
        SavedGameModeCombo::choices()
            .iter()
            .copied()
            .filter(|key| {
                if selected.as_deref() == Some(*key) {
                    return true;
                }
                let change = if first {
                    SavedGameModeComboSetting::FirstKey((*key).to_owned())
                } else {
                    SavedGameModeComboSetting::SecondKey((*key).to_owned())
                };
                game_mode_combos::edit(&mut combos.clone(), index, change, self.focus_only())
                    .is_some()
            })
            .collect()
    }

    pub fn with_setting(&self, setting: SavedGameModeSetting) -> Option<Self> {
        self.with_setting_for(setting, false)
    }

    fn with_setting_for(&self, setting: SavedGameModeSetting, global: bool) -> Option<Self> {
        use SavedGameModeState::{InGame, Off, On};

        let mut next = self.clone();
        match setting {
            SavedGameModeSetting::Enabled(enabled) if !global && enabled != self.enabled() => {
                let focus_only = self.focus_only();
                next.state = match (enabled, focus_only) {
                    (false, _) => Off,
                    (true, false) => On,
                    (true, true) => InGame,
                };
                next.focus_only = Some(focus_only);
                next.super_key_disabled = Some(enabled);
            }
            SavedGameModeSetting::FocusOnly(enabled) if global || self.enabled() => {
                next.state = if enabled { InGame } else { On };
                next.focus_only = Some(enabled);
                next.super_key_disabled = Some(true);
            }
            SavedGameModeSetting::AltTab(disabled) if global || self.enabled() => {
                next.alt_tab_disabled = Some(disabled);
            }
            SavedGameModeSetting::AltF4(disabled) if global || self.enabled() => {
                next.alt_f4_disabled = Some(disabled);
            }
            SavedGameModeSetting::AltSpace(disabled)
                if global && self.alt_space_disabled.is_some() =>
            {
                next.alt_space_disabled = Some(disabled);
            }
            SavedGameModeSetting::Combo { index, change } if global => {
                game_mode_combos::edit(
                    next.custom_combinations.as_mut()?,
                    index,
                    change,
                    self.focus_only(),
                )?;
            }
            _ => return None,
        }
        (next != *self).then_some(next)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SavedGameModeSetting {
    Enabled(bool),
    FocusOnly(bool),
    AltTab(bool),
    AltF4(bool),
    AltSpace(bool),
    Combo {
        index: usize,
        change: SavedGameModeComboSetting,
    },
}

#[derive(Debug, Clone)]
pub struct SavedGameModeEdit {
    pub expected: SavedGameMode,
    pub changes: Vec<SavedGameModeSetting>,
}

impl SavedGameModeEdit {
    pub(super) fn apply(self, saved: &mut Option<SavedGameMode>) -> Result<(), WorkspaceError> {
        self.apply_for(saved, false)
    }

    pub(super) fn apply_for(
        self,
        saved: &mut Option<SavedGameMode>,
        global: bool,
    ) -> Result<(), WorkspaceError> {
        if saved.as_ref() != Some(&self.expected) {
            return Err(WorkspaceError::Conflict);
        }
        let updated = self
            .changes
            .into_iter()
            .try_fold(self.expected, |mode, setting| {
                mode.with_setting_for(setting, global)
                    .ok_or_else(|| WorkspaceError::Invalid("Invalid saved Game mode edit".into()))
            })?;
        *saved = Some(updated);
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedSnapTap {
    pub enabled: bool,
    pub first_key: String,
    pub second_key: String,
    pub id: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<SavedSnapTapMode>,
}

impl Default for SavedSnapTap {
    fn default() -> Self {
        // The product 678 renderer supplies this pair when an export omits Snap Tap.
        Self {
            enabled: false,
            first_key: "KEY_A".into(),
            second_key: "KEY_D".into(),
            id: 1,
            mode: Some(SavedSnapTapMode::LastInput),
        }
    }
}

impl SavedSnapTap {
    fn is_valid(&self) -> bool {
        self.id > 0
            && text(&self.first_key, 128, false)
            && text(&self.second_key, 128, false)
            && self.first_key != self.second_key
    }

    pub fn can_choose(input: &str) -> bool {
        crate::synapse4::saved_keyboard_usage(input).is_some()
            && !matches!(input, "KEY_APPLICATION" | "KEY_LEFT_GUI")
    }

    pub fn with_setting(&self, change: SavedSnapTapSetting) -> Option<Self> {
        let mut next = self.clone();
        match change {
            SavedSnapTapSetting::Enabled(enabled) => next.enabled = enabled,
            SavedSnapTapSetting::FirstKey(input) if self.enabled && Self::can_choose(&input) => {
                next.first_key = input;
            }
            SavedSnapTapSetting::SecondKey(input) if self.enabled && Self::can_choose(&input) => {
                next.second_key = input;
            }
            _ => return None,
        }
        (next != *self && next.is_valid()).then_some(next)
    }
}

#[derive(Debug, Clone)]
pub enum SavedSnapTapSetting {
    Enabled(bool),
    FirstKey(String),
    SecondKey(String),
}

#[derive(Debug, Clone)]
pub struct SavedSnapTapEdit {
    pub expected: Option<SavedSnapTap>,
    pub setting: SavedSnapTap,
}

impl SavedSnapTapEdit {
    pub(super) fn apply(self, saved: &mut Option<SavedSnapTap>) -> Result<(), WorkspaceError> {
        if *saved != self.expected {
            return Err(WorkspaceError::Conflict);
        }
        let previous = self.expected.unwrap_or_default();
        let next = self.setting;
        if !next.is_valid()
            || next.id != previous.id
            || next.mode != previous.mode
            || (next.first_key != previous.first_key && !SavedSnapTap::can_choose(&next.first_key))
            || (next.second_key != previous.second_key
                && !SavedSnapTap::can_choose(&next.second_key))
        {
            return Err(WorkspaceError::Invalid(
                "Invalid saved Snap Tap edit".into(),
            ));
        }
        *saved = Some(next);
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SavedSnapTapMode {
    LastInput,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedKeyboardActuation {
    /// The profile values have a different representation from the per-key raw words.
    pub profile: Option<ActuationPair<Number>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub continuous_rapid_trigger: Option<bool>,
    pub keys: Vec<SavedKeyActuation>,
}

#[derive(Debug, Clone, Copy)]
pub struct SavedContinuousRapidTriggerEdit {
    pub expected: Option<bool>,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActuationPair<T> {
    pub actuation: T,
    pub release: T,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SavedKeyboardLayer {
    Base,
    Second,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedKeyActuation {
    pub input_id: String,
    pub layer: SavedKeyboardLayer,
    /// Preserve the source mapping indices, including entries without thresholds.
    pub thresholds: Vec<Option<ActuationPair<u16>>>,
    /// Output at each actuation stage, in the same order as the thresholds.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stage_assignments: Vec<Option<SavedKeyboardAction>>,
    /// Synapse stores this setting in the first mapping entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rapid_trigger: Option<SavedRapidTrigger>,
}

#[derive(Debug, Clone)]
pub enum SavedHuntsmanKeyEdit {
    Stage(SavedStageEdit),
    RapidTrigger(SavedKeyRapidTriggerEdit),
    SyncRapidTrigger(Box<SavedRapidTriggerSyncEdit>),
}

impl SavedHuntsmanKeyEdit {
    pub fn apply(&self, keys: &mut Vec<SavedKeyActuation>) -> Result<(), WorkspaceError> {
        self.apply_for(AnalogKeyboardModel::HuntsmanV3Pro, keys)
    }

    pub fn apply_for(
        &self,
        family: AnalogKeyboardModel,
        keys: &mut Vec<SavedKeyActuation>,
    ) -> Result<(), WorkspaceError> {
        match self {
            Self::Stage(edit) => edit.apply_for(family, keys),
            Self::RapidTrigger(edit) => edit.apply_for(family, keys),
            Self::SyncRapidTrigger(edit) => edit.apply_for(family, keys),
        }
    }
}

mod rapid_sync;
mod rapid_sync_inputs;
pub use rapid_sync::SavedRapidTriggerSyncEdit;

#[derive(Debug, Clone, Copy)]
pub enum SavedRapidTriggerSetting {
    Enabled(bool),
    Press(u8),
    Release(u8),
    SeparateRelease(bool),
}

#[derive(Debug, Clone)]
pub struct SavedKeyRapidTriggerEdit {
    input: String,
    layer: SavedKeyboardLayer,
    expected: Box<SavedPrimaryContext>,
    setting: Option<SavedRapidTrigger>,
}

impl SavedKeyRapidTriggerEdit {
    pub const SENSITIVITY_TENTHS: std::ops::RangeInclusive<u8> = 1..=10;

    pub fn settings<'a>(
        keys: &'a [SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
    ) -> Option<&'a SavedRapidTrigger> {
        let setting = |layer| {
            huntsman_row_index(keys, input, layer).and_then(|row| keys[row].rapid_trigger.as_ref())
        };
        setting(layer).or_else(|| setting(layer.other_layer()))
    }

    pub fn can_edit(keys: &[SavedKeyActuation], input: &str, layer: SavedKeyboardLayer) -> bool {
        Self::can_edit_for(AnalogKeyboardModel::HuntsmanV3Pro, keys, input, layer)
    }

    pub fn can_edit_for(
        family: AnalogKeyboardModel,
        keys: &[SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
    ) -> bool {
        if !family.admits_input(input) {
            return false;
        }
        if family.is_legacy_analog() {
            return keys.iter().filter(|row| row.input_id == input).all(|row| {
                row.has_two_thresholds()
                    && !matches!(
                        row.stage_assignments.first(),
                        Some(Some(SavedKeyboardAction::Disabled))
                    )
                    && !matches!(
                        row.stage_assignments.get(1),
                        Some(Some(
                            SavedKeyboardAction::Key { .. } | SavedKeyboardAction::Macro { .. }
                        ))
                    )
            });
        }
        // Product 678 reserves the preset keys and excludes these controls from the selector.
        if crate::synapse4::saved_keyboard_usage(input).is_none()
            || matches!(
                input,
                "KEY_WINDOWS"
                    | "KEY_FN"
                    | "LEFT_FN"
                    | "RIGHT_FN"
                    | "DKM_KB_XBOX"
                    | "DKM_KB_LEFTKNOB"
                    | "DKM_SB_65"
                    | "DKM_SB_66"
                    | "DKM_SB_67"
                    | "KEY_INSERT"
                    | "KEY_DELETE"
                    | "KEY_PAGE_UP"
                    | "KEY_HOME"
                    | "KEY_END"
                    | "KEY_PAGE_DOWN"
            )
            || (layer == SavedKeyboardLayer::Second && input == "KEY_APPLICATION")
        {
            return false;
        }
        let mut rows = keys.iter().filter(|row| row.input_id == input);
        rows.next().is_none_or(|first| {
            first.has_two_thresholds()
                && !matches!(
                    first.stage_assignments.first(),
                    Some(Some(SavedKeyboardAction::Disabled))
                )
                && !matches!(
                    first.stage_assignments.get(1),
                    Some(Some(
                        SavedKeyboardAction::Key { .. } | SavedKeyboardAction::Macro { .. }
                    ))
                )
                && rows.all(SavedKeyActuation::has_two_thresholds)
        })
    }

    pub fn new(
        keys: &[SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
        change: SavedRapidTriggerSetting,
    ) -> Option<Self> {
        Self::new_for(
            AnalogKeyboardModel::HuntsmanV3Pro,
            keys,
            input,
            layer,
            change,
        )
    }

    pub fn new_for(
        family: AnalogKeyboardModel,
        keys: &[SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
        change: SavedRapidTriggerSetting,
    ) -> Option<Self> {
        if !Self::can_edit_for(family, keys, input, layer) {
            return None;
        }
        let current = Self::settings(keys, input, layer);
        let setting = if matches!(change, SavedRapidTriggerSetting::Enabled(false)) {
            current?;
            None
        } else {
            let mut setting = match change {
                SavedRapidTriggerSetting::Enabled(true) => SavedRapidTrigger {
                    make_sensitivity: Number::from(Self::default_sensitivity(family)),
                    break_sensitivity: Number::from(Self::default_sensitivity(family)),
                    separate_release: Some(false),
                    continuous: None,
                },
                _ => current?.clone(),
            };
            match change {
                SavedRapidTriggerSetting::Press(tenths)
                    if Self::SENSITIVITY_TENTHS.contains(&tenths) =>
                {
                    setting.make_sensitivity = Number::from(tenths);
                }
                SavedRapidTriggerSetting::Release(tenths)
                    if setting.separate_release == Some(true)
                        && Self::SENSITIVITY_TENTHS.contains(&tenths) =>
                {
                    setting.break_sensitivity = Number::from(tenths);
                }
                SavedRapidTriggerSetting::SeparateRelease(enabled) => {
                    setting.separate_release = Some(enabled);
                }
                SavedRapidTriggerSetting::Enabled(true) => {}
                _ => return None,
            }
            if setting.separate_release != Some(true) {
                setting
                    .break_sensitivity
                    .clone_from(&setting.make_sensitivity);
            }
            setting.continuous = None;
            Some(setting)
        };
        let expected = SavedPrimaryContext::capture(keys, input, layer);
        Some(Self {
            input: input.into(),
            layer,
            expected,
            setting,
        })
    }

    pub fn default_sensitivity(family: AnalogKeyboardModel) -> u8 {
        if family.is_legacy_analog() { 4 } else { 10 }
    }

    fn apply_for(
        &self,
        family: AnalogKeyboardModel,
        keys: &mut Vec<SavedKeyActuation>,
    ) -> Result<(), WorkspaceError> {
        if !self.expected.matches(keys, &self.input, self.layer)
            || !Self::can_edit_for(family, keys, &self.input, self.layer)
        {
            return Err(WorkspaceError::Conflict);
        }
        if self.expected.current.is_none() && self.expected.other.is_none() {
            for layer in [SavedKeyboardLayer::Base, SavedKeyboardLayer::Second] {
                let mut row =
                    default_analog_row(family, &self.input, layer, &family.default_threshold());
                row.rapid_trigger.clone_from(&self.setting);
                keys.push(row);
            }
        } else {
            keys.retain_mut(|row| {
                if row.input_id != self.input || row.rapid_trigger == self.setting {
                    return true;
                }
                row.rapid_trigger.clone_from(&self.setting);
                row.rapid_trigger.is_some()
                    || row.stage_assignments.iter().any(Option::is_some)
                    || row
                        .thresholds
                        .iter()
                        .any(|pair| pair.as_ref() != Some(&family.default_threshold()))
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct SavedStageEdit {
    pub input_id: String,
    pub layer: SavedKeyboardLayer,
    pub stage: usize,
    pub expected: Option<SavedKeyboardAction>,
    pub change: SavedStageChange,
}

#[derive(Debug, Clone)]
pub enum SavedStageChange {
    Assign(SavedKeyboardAction),
    RemoveDeeper {
        expected: ActuationPair<u16>,
    },
    RestoreDefault(Box<SavedPrimaryContext>),
    AssignFirst {
        action: SavedKeyboardAction,
        context: Box<SavedPrimaryContext>,
    },
    AssignDeeper {
        action: SavedKeyboardAction,
        context: Box<SavedPrimaryContext>,
    },
    RemoveImplicitDeeper(Box<SavedPrimaryContext>),
    SetActuation {
        tenths: u16,
        context: Box<SavedPrimaryContext>,
    },
}

pub struct SavedDeeperEffects {
    pub clears_rapid_trigger: bool,
    pub adds_other_layer: bool,
}

#[derive(Debug, Clone)]
pub struct SavedPrimaryContext {
    current: Option<SavedKeyActuation>,
    other: Option<SavedKeyActuation>,
}

impl SavedPrimaryContext {
    fn capture(keys: &[SavedKeyActuation], input: &str, layer: SavedKeyboardLayer) -> Box<Self> {
        let lookup = |layer| huntsman_row_index(keys, input, layer).map(|pos| keys[pos].clone());
        Box::new(Self {
            current: lookup(layer),
            other: lookup(layer.other_layer()),
        })
    }

    fn matches(&self, keys: &[SavedKeyActuation], input: &str, layer: SavedKeyboardLayer) -> bool {
        let lookup = |layer| huntsman_row_index(keys, input, layer).map(|pos| &keys[pos]);
        lookup(layer) == self.current.as_ref() && lookup(layer.other_layer()) == self.other.as_ref()
    }
}

// The default raw actuation and release values from the product 678 renderer.
const HUNTSMAN_DEFAULT_THRESHOLD: ActuationPair<u16> = ActuationPair {
    actuation: 19656,
    release: 18018,
};
// Product 678 uses one raw step per 0.1 mm. Its standard secondary
// editor initialises the actuation at 3.6 mm and saves one step of hysteresis.
const HUNTSMAN_ACTUATION_STEP: u16 = 1638;
const HUNTSMAN_MIN_STEP: u16 = 1;
const HUNTSMAN_MAX_STEP: u16 = 40;
const HUNTSMAN_STAGE_GAP_STEPS: u16 = 10;
const HUNTSMAN_MIN_SECONDARY_STEP: u16 = HUNTSMAN_MIN_STEP + HUNTSMAN_STAGE_GAP_STEPS;
const HUNTSMAN_DEFAULT_DEEPER_THRESHOLD: ActuationPair<u16> = ActuationPair {
    actuation: 36 * HUNTSMAN_ACTUATION_STEP,
    release: 35 * HUNTSMAN_ACTUATION_STEP,
};

pub struct SavedActuationControl {
    pub tenths: u16,
    pub min: u16,
    pub max: u16,
    stage: usize,
    first: u16,
    deeper: Option<u16>,
    implicit_primary: bool,
    family: AnalogKeyboardModel,
}

impl SavedActuationControl {
    fn makes_at(&self, tenths: u16) -> (u16, Option<u16>) {
        let requested = tenths * self.family.actuation_step();
        if self.stage == 0 {
            let deeper = self.deeper.map(|make| {
                if self.family.slider_step(make).saturating_sub(tenths) < HUNTSMAN_STAGE_GAP_STEPS {
                    if self.family.is_low_profile() && tenths + HUNTSMAN_STAGE_GAP_STEPS > self.max
                    {
                        make
                    } else {
                        (tenths + HUNTSMAN_STAGE_GAP_STEPS).min(self.max)
                            * self.family.actuation_step()
                    }
                } else {
                    make
                }
            });
            (requested, deeper)
        } else {
            let first = if tenths.saturating_sub(self.family.slider_step(self.first))
                < HUNTSMAN_STAGE_GAP_STEPS
            {
                (tenths - HUNTSMAN_STAGE_GAP_STEPS) * self.family.actuation_step()
            } else {
                self.first
            };
            (first, Some(requested))
        }
    }

    fn removes_row_at(&self, first: u16) -> bool {
        self.implicit_primary && first == self.family.default_threshold().actuation
    }

    pub fn clears_deeper_at(&self, tenths: u16) -> bool {
        self.deeper.is_some()
            && (self.min..=self.max).contains(&tenths)
            && tenths != self.tenths
            && self.removes_row_at(self.makes_at(tenths).0)
    }
}

impl SavedStageEdit {
    pub fn actuation_control(
        keys: &[SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
        stage: usize,
    ) -> Option<SavedActuationControl> {
        Self::actuation_control_for(
            AnalogKeyboardModel::HuntsmanV3Pro,
            keys,
            input,
            layer,
            stage,
        )
    }

    pub fn actuation_control_for(
        family: AnalogKeyboardModel,
        keys: &[SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
        stage: usize,
    ) -> Option<SavedActuationControl> {
        let lookup = |layer| huntsman_row_index(keys, input, layer).map(|pos| &keys[pos]);
        let current = lookup(layer);
        if crate::synapse4::saved_keyboard_usage(input).is_none()
            || !family.admits_input(input)
            || current.is_some_and(|row| !row.has_two_thresholds())
            || lookup(layer.other_layer()).is_some_and(|row| !row.has_two_thresholds())
        {
            return None;
        }
        let first = current
            .and_then(|row| row.thresholds.first())
            .and_then(Option::as_ref)
            .unwrap_or(&family.default_threshold())
            .actuation;
        let deeper = current.and_then(|row| {
            row.stage_assignments.get(1)?.as_ref()?;
            Some(row.thresholds[1].as_ref()?.actuation)
        });
        let (raw, min) = match stage {
            0 => (first, family.minimum_actuation_step()),
            1 if family.slider_step(first) <= family.maximum_first_step_for_secondary() => {
                let deeper = deeper?;
                if family.is_low_profile()
                    && family
                        .slider_step(deeper)
                        .saturating_sub(family.slider_step(first))
                        < HUNTSMAN_STAGE_GAP_STEPS
                {
                    return None;
                }
                (deeper, family.minimum_secondary_step())
            }
            _ => return None,
        };
        Some(SavedActuationControl {
            tenths: family.slider_step(raw).min(family.maximum_actuation_step()),
            min,
            max: family.maximum_actuation_step(),
            stage,
            family,
            first,
            deeper,
            implicit_primary: current.is_none_or(|row| {
                row.stage_assignments.first().is_none_or(Option::is_none)
                    && row.rapid_trigger.is_none()
            }),
        })
    }

    pub fn set_actuation(
        keys: &[SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
        stage: usize,
        tenths: u16,
    ) -> Option<Self> {
        Self::set_actuation_for(
            AnalogKeyboardModel::HuntsmanV3Pro,
            keys,
            input,
            layer,
            stage,
            tenths,
        )
    }

    pub fn set_actuation_for(
        family: AnalogKeyboardModel,
        keys: &[SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
        stage: usize,
        tenths: u16,
    ) -> Option<Self> {
        let control = Self::actuation_control_for(family, keys, input, layer, stage)?;
        if !(control.min..=control.max).contains(&tenths) || tenths == control.tenths {
            return None;
        }
        let context = SavedPrimaryContext::capture(keys, input, layer);
        let expected = context
            .current
            .as_ref()
            .and_then(|row| row.stage_assignments.get(stage))
            .cloned()
            .flatten();
        Some(Self {
            input_id: input.into(),
            layer,
            stage,
            expected,
            change: SavedStageChange::SetActuation { tenths, context },
        })
    }

    pub fn restore_default(
        keys: &[SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
    ) -> Option<Self> {
        let current = &keys[huntsman_row_index(keys, input, layer)?];
        let expected = current.stage_assignments.first()?.clone()?;
        let other = huntsman_row_index(keys, input, layer.other_layer()).map(|pos| &keys[pos]);
        if !current.has_two_thresholds() || other.is_some_and(|row| !row.has_two_thresholds()) {
            return None;
        }
        Some(Self {
            input_id: input.into(),
            layer,
            stage: 0,
            expected: Some(expected),
            change: SavedStageChange::RestoreDefault(Box::new(SavedPrimaryContext {
                current: Some(current.clone()),
                other: other.cloned(),
            })),
        })
    }

    pub fn can_assign_first(
        keys: &[SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
    ) -> bool {
        let lookup = |layer| huntsman_row_index(keys, input, layer).map(|pos| &keys[pos]);
        crate::synapse4::saved_keyboard_usage(input).is_some()
            && lookup(layer).is_none_or(|row| {
                row.has_two_thresholds() && row.stage_assignments.iter().all(Option::is_none)
            })
            && lookup(layer.other_layer()).is_none_or(SavedKeyActuation::has_two_thresholds)
    }

    pub fn assign_first(
        keys: &[SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
        action: SavedKeyboardAction,
    ) -> Option<Self> {
        if matches!(action, SavedKeyboardAction::Macro { .. })
            || !Self::can_assign_first(keys, input, layer)
        {
            return None;
        }
        Some(Self {
            input_id: input.into(),
            layer,
            stage: 0,
            expected: None,
            change: SavedStageChange::AssignFirst {
                action,
                context: SavedPrimaryContext::capture(keys, input, layer),
            },
        })
    }

    pub fn deeper_assignment_effects(
        keys: &[SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
    ) -> Option<SavedDeeperEffects> {
        Self::deeper_assignment_effects_for(AnalogKeyboardModel::HuntsmanV3Pro, keys, input, layer)
    }

    pub fn deeper_assignment_effects_for(
        family: AnalogKeyboardModel,
        keys: &[SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
    ) -> Option<SavedDeeperEffects> {
        let current = &keys[huntsman_row_index(keys, input, layer)?];
        let other = huntsman_row_index(keys, input, layer.other_layer()).map(|pos| &keys[pos]);
        let [Some(first), Some(_)] = current.thresholds.as_slice() else {
            return None;
        };
        let custom = first.actuation != family.default_threshold().actuation;
        let explicit = current
            .stage_assignments
            .first()
            .is_some_and(Option::is_some);
        let rapid = current.rapid_trigger.is_some();
        let first_step = family.slider_step(first.actuation);
        if crate::synapse4::saved_keyboard_usage(input).is_none()
            || !family.admits_input(input)
            || first.actuation < family.minimum_actuation_step() * family.actuation_step()
            || current
                .stage_assignments
                .get(1)
                .is_some_and(Option::is_some)
            || !(explicit || custom || rapid)
            || first_step > family.maximum_first_step_for_secondary()
            || other.is_some_and(|row| !row.has_two_thresholds())
        {
            return None;
        }
        Some(SavedDeeperEffects {
            clears_rapid_trigger: rapid,
            adds_other_layer: custom && other.is_none(),
        })
    }

    pub fn assign_deeper(
        keys: &[SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
        action: SavedKeyboardAction,
    ) -> Option<Self> {
        Self::assign_deeper_for(
            AnalogKeyboardModel::HuntsmanV3Pro,
            keys,
            input,
            layer,
            action,
        )
    }

    pub fn assign_deeper_for(
        family: AnalogKeyboardModel,
        keys: &[SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
        action: SavedKeyboardAction,
    ) -> Option<Self> {
        if matches!(action, SavedKeyboardAction::Macro { .. }) {
            return None;
        }
        Self::deeper_assignment_effects_for(family, keys, input, layer)?;
        Some(Self {
            input_id: input.into(),
            layer,
            stage: 1,
            expected: None,
            change: SavedStageChange::AssignDeeper {
                action,
                context: SavedPrimaryContext::capture(keys, input, layer),
            },
        })
    }

    pub fn remove_deeper(
        keys: &[SavedKeyActuation],
        input: &str,
        layer: SavedKeyboardLayer,
    ) -> Option<Self> {
        let current = &keys[huntsman_row_index(keys, input, layer)?];
        let [_, Some(deeper)] = current.stage_assignments.as_slice() else {
            return None;
        };
        let change = if let Some(expected) = current.deeper_removal_threshold() {
            SavedStageChange::RemoveDeeper {
                expected: expected.clone(),
            }
        } else {
            let other = huntsman_row_index(keys, input, layer.other_layer()).map(|pos| &keys[pos]);
            if !current.has_two_thresholds() || other.is_some_and(|row| !row.has_two_thresholds()) {
                return None;
            }
            SavedStageChange::RemoveImplicitDeeper(SavedPrimaryContext::capture(keys, input, layer))
        };
        Some(Self {
            input_id: input.into(),
            layer,
            stage: 1,
            expected: Some(deeper.clone()),
            change,
        })
    }

    pub fn resets_both_layers(&self) -> bool {
        matches!(self.change, SavedStageChange::RestoreDefault(_))
            && self.layer == SavedKeyboardLayer::Base
            && self.expected == Some(SavedKeyboardAction::Disabled)
    }

    pub fn apply(&self, keys: &mut Vec<SavedKeyActuation>) -> Result<(), WorkspaceError> {
        self.apply_for(AnalogKeyboardModel::HuntsmanV3Pro, keys)
    }

    pub fn apply_for(
        &self,
        family: AnalogKeyboardModel,
        keys: &mut Vec<SavedKeyActuation>,
    ) -> Result<(), WorkspaceError> {
        let unsupported = || WorkspaceError::Invalid("Unsupported saved stage edit".into());
        if self.stage > 1 {
            return Err(unsupported());
        }
        match &self.change {
            SavedStageChange::RestoreDefault(context) if self.stage == 0 => {
                return self.apply_default(family, keys, context);
            }
            SavedStageChange::AssignFirst { action, context }
                if self.stage == 0
                    && self.expected.is_none()
                    && !matches!(action, SavedKeyboardAction::Macro { .. }) =>
            {
                return self.apply_first_assignment(family, keys, action, context);
            }
            SavedStageChange::AssignDeeper { action, context }
                if self.stage == 1
                    && self.expected.is_none()
                    && !matches!(action, SavedKeyboardAction::Macro { .. }) =>
            {
                return self.apply_deeper_assignment(family, keys, action, context);
            }
            SavedStageChange::RemoveImplicitDeeper(context) if self.stage == 1 => {
                return self.apply_implicit_removal(family, keys, context);
            }
            SavedStageChange::SetActuation { tenths, context } => {
                return self.apply_actuation(family, keys, *tenths, context);
            }
            _ => {}
        }
        let key = keys
            .iter_mut()
            .find(|key| key.input_id == self.input_id && key.layer == self.layer)
            .ok_or(WorkspaceError::Missing)?;
        let action = key
            .stage_assignments
            .get(self.stage)
            .and_then(Option::as_ref)
            .ok_or(WorkspaceError::Missing)?;
        if Some(action) != self.expected.as_ref() {
            return Err(WorkspaceError::Conflict);
        }
        match &self.change {
            SavedStageChange::Assign(
                action @ (SavedKeyboardAction::Key { .. } | SavedKeyboardAction::Disabled),
            ) => {
                key.stage_assignments[self.stage] = Some(action.clone());
            }
            SavedStageChange::RemoveDeeper { expected } if self.stage == 1 => {
                let current = key.deeper_removal_threshold().ok_or_else(unsupported)?;
                if current != expected {
                    return Err(WorkspaceError::Conflict);
                }
                key.stage_assignments[1] = None;
                key.thresholds[1] = Some(family.default_threshold());
            }
            _ => return Err(unsupported()),
        }
        Ok(())
    }

    fn apply_actuation(
        &self,
        family: AnalogKeyboardModel,
        keys: &mut Vec<SavedKeyActuation>,
        tenths: u16,
        context: &SavedPrimaryContext,
    ) -> Result<(), WorkspaceError> {
        if !context.matches(keys, &self.input_id, self.layer)
            || context
                .current
                .as_ref()
                .and_then(|row| row.stage_assignments.get(self.stage))
                .and_then(Option::as_ref)
                != self.expected.as_ref()
        {
            return Err(WorkspaceError::Conflict);
        }
        let unsupported = || WorkspaceError::Invalid("Unsupported saved actuation point".into());
        let control =
            Self::actuation_control_for(family, keys, &self.input_id, self.layer, self.stage)
                .ok_or_else(unsupported)?;
        if !(control.min..=control.max).contains(&tenths) || control.tenths == tenths {
            return Err(unsupported());
        }
        let (make, deeper) = control.makes_at(tenths);
        let first = family.saved_threshold(make);
        let pos = huntsman_row_index(keys, &self.input_id, self.layer);
        if control.removes_row_at(make) {
            if let Some(pos) = pos {
                keys.remove(pos);
            }
        } else {
            let mut row = default_analog_row(family, &self.input_id, self.layer, &first);
            if let Some(current) = &context.current {
                row.stage_assignments.clone_from(&current.stage_assignments);
                if deeper.is_none() {
                    row.rapid_trigger.clone_from(&current.rapid_trigger);
                }
            }
            if let Some(deeper) = deeper {
                row.thresholds[1] = Some(family.saved_threshold(deeper));
            }
            let mirror = context.other.is_none() && make != family.default_threshold().actuation;
            let paired_deeper = deeper.and_then(|_| row.stage_assignments[1].clone());
            if let Some(pos) = pos {
                keys[pos] = row;
            } else {
                keys.push(row);
            }
            if mirror {
                let mut other =
                    default_analog_row(family, &self.input_id, self.layer.other_layer(), &first);
                if let (Some(deeper), Some(action)) = (deeper, paired_deeper) {
                    other.thresholds[1] = Some(family.saved_threshold(deeper));
                    other.stage_assignments = vec![None, Some(action)];
                }
                keys.push(other);
                return Ok(());
            }
        }
        share_analog_first_threshold(family, keys, &self.input_id, self.layer, &first);
        Ok(())
    }

    fn apply_default(
        &self,
        family: AnalogKeyboardModel,
        keys: &mut Vec<SavedKeyActuation>,
        context: &SavedPrimaryContext,
    ) -> Result<(), WorkspaceError> {
        let current = context.current.as_ref().ok_or(WorkspaceError::Missing)?;
        if !context.matches(keys, &self.input_id, self.layer)
            || current.stage_assignments.first().and_then(Option::as_ref) != self.expected.as_ref()
        {
            return Err(WorkspaceError::Conflict);
        }
        let [Some(first), Some(_)] = current.thresholds.as_slice() else {
            return Err(WorkspaceError::Invalid(
                "Unsupported saved default reset".into(),
            ));
        };
        let share_custom_actuation = first.actuation != family.default_threshold().actuation;
        let retain_row = share_custom_actuation || current.rapid_trigger.is_some();
        let layers = [self.layer, self.layer.other_layer()];
        let layer_count = if self.resets_both_layers() { 2 } else { 1 };
        for &layer in &layers[..layer_count] {
            let pos = huntsman_row_index(keys, &self.input_id, layer);
            if retain_row {
                let mut row = default_analog_row(family, &self.input_id, layer, first);
                row.rapid_trigger = current
                    .rapid_trigger
                    .clone()
                    .or_else(|| pos.and_then(|pos| keys[pos].rapid_trigger.clone()));
                if let Some(pos) = pos {
                    keys[pos] = row;
                } else {
                    keys.push(row);
                }
            } else if let Some(pos) = pos {
                keys.remove(pos);
            }
            share_analog_first_threshold(family, keys, &self.input_id, layer, first);
        }
        Ok(())
    }

    fn apply_first_assignment(
        &self,
        family: AnalogKeyboardModel,
        keys: &mut Vec<SavedKeyActuation>,
        action: &SavedKeyboardAction,
        context: &SavedPrimaryContext,
    ) -> Result<(), WorkspaceError> {
        if !context.matches(keys, &self.input_id, self.layer) {
            return Err(WorkspaceError::Conflict);
        }
        if !Self::can_assign_first(keys, &self.input_id, self.layer) {
            return Err(WorkspaceError::Invalid(
                "Unsupported first saved assignment".into(),
            ));
        }
        let default = family.default_threshold();
        let first = context
            .current
            .as_ref()
            .and_then(|row| row.thresholds.first())
            .and_then(Option::as_ref)
            .unwrap_or(&default);
        let mut row = default_analog_row(family, &self.input_id, self.layer, first);
        row.stage_assignments = vec![Some(action.clone()), None];
        row.rapid_trigger = context
            .current
            .as_ref()
            .and_then(|row| row.rapid_trigger.clone());
        if let Some(pos) = huntsman_row_index(keys, &self.input_id, self.layer) {
            keys[pos] = row;
        } else {
            keys.push(row);
        }
        share_analog_first_threshold(family, keys, &self.input_id, self.layer, first);
        Ok(())
    }

    fn apply_deeper_assignment(
        &self,
        family: AnalogKeyboardModel,
        keys: &mut Vec<SavedKeyActuation>,
        action: &SavedKeyboardAction,
        context: &SavedPrimaryContext,
    ) -> Result<(), WorkspaceError> {
        if !context.matches(keys, &self.input_id, self.layer) {
            return Err(WorkspaceError::Conflict);
        }
        let effects = Self::deeper_assignment_effects_for(family, keys, &self.input_id, self.layer)
            .ok_or_else(|| WorkspaceError::Invalid("Unsupported deeper saved assignment".into()))?;
        let pos =
            huntsman_row_index(keys, &self.input_id, self.layer).ok_or(WorkspaceError::Missing)?;
        let [Some(saved_first), Some(_)] = keys[pos].thresholds.as_slice() else {
            return Err(WorkspaceError::Invalid(
                "Unsupported deeper saved assignment".into(),
            ));
        };
        let first = family.saved_threshold(saved_first.actuation);
        let row = &mut keys[pos];
        row.thresholds = vec![Some(first.clone()), Some(family.default_deeper_threshold())];
        row.stage_assignments.resize(2, None);
        row.stage_assignments[1] = Some(action.clone());
        row.rapid_trigger = None;
        if effects.adds_other_layer {
            let mut other = row.clone();
            other.layer = self.layer.other_layer();
            other.stage_assignments[0] = None;
            keys.push(other);
        } else {
            share_analog_first_threshold(family, keys, &self.input_id, self.layer, &first);
        }
        Ok(())
    }

    fn apply_implicit_removal(
        &self,
        family: AnalogKeyboardModel,
        keys: &mut Vec<SavedKeyActuation>,
        context: &SavedPrimaryContext,
    ) -> Result<(), WorkspaceError> {
        if !context.matches(keys, &self.input_id, self.layer) {
            return Err(WorkspaceError::Conflict);
        }
        let pos =
            huntsman_row_index(keys, &self.input_id, self.layer).ok_or(WorkspaceError::Missing)?;
        let row = &keys[pos];
        let [None, Some(action)] = row.stage_assignments.as_slice() else {
            return Err(WorkspaceError::Invalid(
                "Unsupported saved stage removal".into(),
            ));
        };
        let [Some(saved_first), Some(_)] = row.thresholds.as_slice() else {
            return Err(WorkspaceError::Invalid(
                "Unsupported saved stage removal".into(),
            ));
        };
        if Some(action) != self.expected.as_ref() {
            return Err(WorkspaceError::Conflict);
        }
        let first = family.saved_threshold(saved_first.actuation);
        if first.actuation == family.default_threshold().actuation && row.rapid_trigger.is_none() {
            keys.remove(pos);
        } else {
            let row = &mut keys[pos];
            row.thresholds = vec![Some(first.clone()), Some(family.default_threshold())];
            row.stage_assignments.clear();
        }
        share_analog_first_threshold(family, keys, &self.input_id, self.layer, &first);
        Ok(())
    }
}

impl SavedKeyboardLayer {
    fn other_layer(self) -> Self {
        match self {
            Self::Base => Self::Second,
            Self::Second => Self::Base,
        }
    }
}

fn huntsman_row_index(
    keys: &[SavedKeyActuation],
    input: &str,
    layer: SavedKeyboardLayer,
) -> Option<usize> {
    keys.iter()
        .position(|row| row.input_id == input && row.layer == layer)
}

fn share_analog_first_threshold(
    family: AnalogKeyboardModel,
    keys: &mut Vec<SavedKeyActuation>,
    input: &str,
    layer: SavedKeyboardLayer,
    first: &ActuationPair<u16>,
) {
    let other = layer.other_layer();
    if let Some(pos) = huntsman_row_index(keys, input, other) {
        keys[pos].thresholds[0] = Some(first.clone());
    } else if first.actuation != family.default_threshold().actuation {
        keys.push(default_analog_row(family, input, other, first));
    }
}

fn default_analog_row(
    family: AnalogKeyboardModel,
    input: &str,
    layer: SavedKeyboardLayer,
    first: &ActuationPair<u16>,
) -> SavedKeyActuation {
    SavedKeyActuation {
        input_id: input.into(),
        layer,
        thresholds: vec![Some(first.clone()), Some(family.default_threshold())],
        stage_assignments: Vec::new(),
        rapid_trigger: None,
    }
}

impl SavedKeyActuation {
    fn has_two_thresholds(&self) -> bool {
        matches!(self.thresholds.as_slice(), [Some(_), Some(_)])
    }

    pub fn deeper_removal_threshold(&self) -> Option<&ActuationPair<u16>> {
        let [Some(_), Some(_)] = self.stage_assignments.as_slice() else {
            return None;
        };
        let [Some(_), Some(deeper)] = self.thresholds.as_slice() else {
            return None;
        };
        Some(deeper)
    }

    fn has_settings(&self) -> bool {
        self.rapid_trigger.is_some()
            || self.thresholds.iter().any(Option::is_some)
            || self.stage_assignments.iter().any(Option::is_some)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedRapidTrigger {
    /// Sensitivities are stored in tenths of a millimetre in product 678 files.
    pub make_sensitivity: Number,
    pub break_sensitivity: Number,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub separate_release: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub continuous: Option<bool>,
}

impl SavedRapidTrigger {
    pub(crate) fn is_valid(&self) -> bool {
        [&self.make_sensitivity, &self.break_sensitivity]
            .into_iter()
            .all(|sensitivity| {
                sensitivity
                    .as_f64()
                    .is_some_and(|value| (1.0..=10.0).contains(&value))
            })
    }
}

impl SavedKeyboardActuation {
    pub fn key_count(&self) -> usize {
        self.count_keys(|key| key.thresholds.iter().any(Option::is_some))
    }

    pub fn rapid_trigger_key_count(&self) -> usize {
        self.count_keys(|key| key.rapid_trigger.is_some())
    }

    pub fn assignment_count(&self) -> usize {
        self.keys
            .iter()
            .flat_map(|key| key.stage_assignments.iter().flatten())
            .count()
    }

    fn count_keys(&self, includes: impl Fn(&SavedKeyActuation) -> bool) -> usize {
        self.keys
            .iter()
            .filter(|key| includes(key))
            .map(|key| key.input_id.as_str())
            .collect::<BTreeSet<_>>()
            .len()
    }

    fn validate(&self, has_other_settings: bool) -> Result<(), WorkspaceError> {
        if self.keys.len() > MAX_KEYBOARD_ROWS
            || self
                .keys
                .iter()
                .any(|key| key.thresholds.len() > 16 || key.stage_assignments.len() > 16)
        {
            return Err(WorkspaceError::Limit);
        }
        let mut inputs = BTreeSet::new();
        if (!has_other_settings
            && self.profile.is_none()
            && self.continuous_rapid_trigger.is_none()
            && self.keys.is_empty())
            || self.keys.iter().any(|key| {
                !text(&key.input_id, 128, false)
                    || !inputs.insert((key.input_id.as_str(), key.layer))
                    || !key.has_settings()
                    || (!key.stage_assignments.is_empty()
                        && (key.stage_assignments.len() != key.thresholds.len()
                            || key.stage_assignments.iter().all(Option::is_none)
                            || key
                                .stage_assignments
                                .iter()
                                .flatten()
                                .any(|action| !action.is_valid())))
                    || key
                        .rapid_trigger
                        .as_ref()
                        .is_some_and(|rapid| !rapid.is_valid())
            })
        {
            return Err(WorkspaceError::Invalid(
                "Invalid saved keyboard actuation or Rapid Trigger settings".into(),
            ));
        }
        Ok(())
    }
}

fn measured_keyboard_stock() -> &'static BTreeMap<u32, ImportedKeyboardProfile> {
    static PROFILES: std::sync::OnceLock<BTreeMap<u32, ImportedKeyboardProfile>> =
        std::sync::OnceLock::new();
    PROFILES.get_or_init(|| {
        serde_json::from_str(include_str!("keyboard_stock_profiles.json"))
            .expect("embedded measured keyboard profiles are valid")
    })
}

fn measured_analogue_stock() -> &'static BTreeMap<u32, ImportedKeyboardProfile> {
    static PROFILES: std::sync::OnceLock<BTreeMap<u32, ImportedKeyboardProfile>> =
        std::sync::OnceLock::new();
    PROFILES.get_or_init(|| {
        serde_json::from_str(include_str!("analogue_stock_profiles.json"))
            .expect("embedded measured analogue keyboard profiles are valid")
    })
}

impl ProfileBundle {
    /// Keyboards with independently imported, measured stock settings.
    pub fn measured_keyboard_stock_models() -> impl Iterator<Item = (u32, &'static str)> {
        measured_keyboard_stock()
            .iter()
            .chain(measured_analogue_stock().iter())
            .map(|(&product, profile)| (product, profile.name()))
    }

    /// Look up the measured stock profile eligible for an observed USB identity.
    /// The reference association provides local profile selection only.
    pub fn keyboard_stock_for_usb(vendor: u16, product: u16) -> Option<(u32, &'static str)> {
        let identity = crate::catalogue::reference_usb_model(vendor, product)?;
        let canonical = u32::from(identity.catalogue_product_id);
        if canonical == 678 {
            return Some((canonical, AnalogKeyboardModel::HuntsmanV3Pro.name()));
        }
        let profile = measured_keyboard_stock()
            .get(&canonical)
            .or_else(|| measured_analogue_stock().get(&canonical))?;
        Some((canonical, profile.name()))
    }

    /// New software profile with a fresh identity, independent of physical USB devices.
    pub fn keyboard_default_profile(name: String, product: u32) -> Option<Self> {
        if product == 678 {
            return Some(Self::huntsman_v3_pro_default_profile(name));
        }
        let keyboard = measured_keyboard_stock()
            .get(&product)
            .or_else(|| measured_analogue_stock().get(&product))?
            .clone();
        Some(Self::unbound_keyboard(name, keyboard))
    }

    pub(crate) fn unbound_keyboard(name: String, keyboard: ImportedKeyboardProfile) -> Self {
        let mut bundle = Self::empty(name);
        bundle
            .profile
            .imported_keyboards
            .insert(DeviceId::new_v4(), keyboard);
        bundle
    }
}
