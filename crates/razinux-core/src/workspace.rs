//! Multi-device workspace intent. Pre-1.0 data shapes are not compatibility guarantees.
use crate::{
    device::{DeviceId, NagaIdentityKey, Range},
    settings::{DeviceSettings, MouseAction, Sensitivity, Sensor},
};
use serde::{Deserialize, Serialize};
use serde_json::Number;
use std::collections::BTreeMap;

mod naga_v2_wheel;
pub use naga_v2_wheel::{
    NagaV2BrowserAppError, NagaV2BrowserEvent, NagaV2WheelDirection, NagaV2WheelMode,
    NagaV2WheelPointId, SavedNagaV2Wheel, SavedNagaV2WheelApp, SavedNagaV2WheelCoordinates,
    SavedNagaV2WheelCustom, SavedNagaV2WheelDirection, SavedNagaV2WheelPoint,
    SavedNagaV2WheelStage,
};
mod saved_mouse_performance;
mod sensitivity_curve;
pub(crate) use saved_mouse_performance::{
    BASILISK_V3_WIRED_PROFILE_LIMITS, NAGA_WIRED_PROFILE_LIMITS, VIPER_MINI_WIRED_PROFILE_LIMITS,
};
pub use saved_mouse_performance::{SavedMousePerformanceLimits, SavedMousePerformanceSettings};

pub(crate) const BASILISK_V3_MODEL: &str = "Razer Basilisk V3";
pub(crate) const DUAL_RATE_MOUSE_DPI: Range = Range {
    min: 100,
    max: 30_000,
    step: 50,
};
pub(crate) const DUAL_RATE_MOUSE_MAX_STAGES: usize = 5;
pub(crate) const MOUSE_STANDARD_POLLING_HZ: [u16; 3] = [125, 500, 1000];
pub(crate) const NAGA_PRO_MODEL: &str = "Razer Naga Pro";
pub(crate) const VIPER_MINI_MODEL: &str = "Razer Viper Mini";

#[derive(Clone, Copy)]
pub(crate) enum SavedMouseModel {
    DeathAdderV3Pro,
    DeathAdderV3ProHyperPolling,
    DeathAdderV3HyperSpeed,
    CobraPro,
    NagaV2Pro,
    NagaV2HyperSpeed,
    OrochiV2,
    NagaTrinity,
    ViperUltimate,
    DeathAdderV2Pro,
    ViperV2Pro,
    BasiliskV3Pro,
    BasiliskV3XHyperSpeed,
    ViperV3Pro,
    Viper8Khz,
    Cobra,
    DeathAdderV3,
    ViperV3HyperSpeed,
    DeathAdderV4Pro,
    ViperV4Pro,
    MambaElite70,
    MambaElite108,
    DeathAdderElite,
    DeathAdderEssential,
    DeathAdderEssential152,
    Viper,
    DeathAdderV2,
    BasiliskV2,
    NagaX,
    NagaHexV2,
    NagaChroma,
    LanceheadTe,
    Jugan,
    Basilisk,
    BasiliskEssential,
    DeathAdderV2Mini,
    NagaLeftHanded,
    NagaClassic,
    Atheris,
    AbyssusEliteDva,
    AbyssusEssential,
    LanceheadWireless,
    MambaWireless,
    AbyssusLite,
    ProClick,
    BasiliskXHyperSpeed,
    BasiliskUltimate,
    ProClickMini,
    ProClickV2Vertical,
    ProClickV2,
    DeathAdderV2XHyperSpeed,
    ViperMiniSignatureEdition,
    DeathAdderV2Lite,
    TurretMouseGearsOfWar5,
    Lancehead,
    TurretMouseXboxOne,
    BasiliskV3Pro35K,
    BasiliskMobile,
    BasiliskV3Pro35KPhantom,
    CobraHyperSpeed,
    ViperV3ProSe,
    NagaV3Pro,
    DeathAdderV4ProCarbonFiber,
    BasiliskV335K,
    Krakoff,
    BasiliskV4Pro,
    BasiliskV4HyperSpeed,
    ViperV4HyperSpeed,
    DeathAdderV4HyperSpeed,
    BasiliskV3Pro35KXbox,
}

impl SavedMouseModel {
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        [
            Self::DeathAdderV3Pro,
            Self::DeathAdderV3ProHyperPolling,
            Self::DeathAdderV3HyperSpeed,
            Self::CobraPro,
            Self::NagaV2Pro,
            Self::NagaV2HyperSpeed,
            Self::OrochiV2,
            Self::NagaTrinity,
            Self::ViperUltimate,
            Self::DeathAdderV2Pro,
            Self::ViperV2Pro,
            Self::BasiliskV3Pro,
            Self::BasiliskV3XHyperSpeed,
            Self::ViperV3Pro,
            Self::Viper8Khz,
            Self::Cobra,
            Self::DeathAdderV3,
            Self::ViperV3HyperSpeed,
            Self::DeathAdderV4Pro,
            Self::ViperV4Pro,
        ]
        .into_iter()
        .find(|model| name.eq_ignore_ascii_case(model.name()))
    }

    pub(crate) fn legacy_wired_product(product: u32) -> Option<Self> {
        match product {
            70 => Some(Self::MambaElite70),
            108 => Some(Self::MambaElite108),
            92 => Some(Self::DeathAdderElite),
            110 | 113 => Some(Self::DeathAdderEssential),
            152 => Some(Self::DeathAdderEssential152),
            120 => Some(Self::Viper),
            132 => Some(Self::DeathAdderV2),
            133 => Some(Self::BasiliskV2),
            150 => Some(Self::NagaX),
            80 => Some(Self::NagaHexV2),
            83 => Some(Self::NagaChroma),
            96 => Some(Self::LanceheadTe),
            99 => Some(Self::Jugan),
            100 => Some(Self::Basilisk),
            101 => Some(Self::BasiliskEssential),
            140 => Some(Self::DeathAdderV2Mini),
            141 => Some(Self::NagaLeftHanded),
            147 => Some(Self::NagaClassic),
            _ => None,
        }
    }

    pub(crate) fn performance_only_product(product: u32) -> Option<Self> {
        match product {
            89 => Some(Self::Lancehead),
            117 => Some(Self::TurretMouseXboxOne),
            98 => Some(Self::Atheris),
            106 => Some(Self::AbyssusEliteDva),
            107 => Some(Self::AbyssusEssential),
            112 => Some(Self::LanceheadWireless),
            115 => Some(Self::MambaWireless),
            116 => Some(Self::AbyssusLite),
            128 => Some(Self::ProClick),
            131 => Some(Self::BasiliskXHyperSpeed),
            134 => Some(Self::BasiliskUltimate),
            154 => Some(Self::ProClickMini),
            156 => Some(Self::DeathAdderV2XHyperSpeed),
            158 => Some(Self::ViperMiniSignatureEdition),
            161 => Some(Self::DeathAdderV2Lite),
            204 => Some(Self::BasiliskV3Pro35K),
            211 => Some(Self::BasiliskMobile),
            214 => Some(Self::BasiliskV3Pro35KPhantom),
            218 => Some(Self::CobraHyperSpeed),
            222 => Some(Self::ViperV3ProSe),
            231 => Some(Self::NagaV3Pro),
            239 => Some(Self::DeathAdderV4ProCarbonFiber),
            203 => Some(Self::BasiliskV335K),
            221 => Some(Self::Krakoff),
            226 => Some(Self::BasiliskV4Pro),
            235 => Some(Self::BasiliskV4HyperSpeed),
            45061 => Some(Self::ViperV4HyperSpeed),
            45063 => Some(Self::DeathAdderV4HyperSpeed),
            45066 => Some(Self::BasiliskV3Pro35KXbox),
            2594 => Some(Self::TurretMouseGearsOfWar5),
            _ => None,
        }
    }

    pub(crate) fn application_profile_product(product: u32) -> Option<Self> {
        match product {
            199 => Some(Self::ProClickV2Vertical),
            208 => Some(Self::ProClickV2),
            _ => None,
        }
    }

    pub(crate) fn catalogue_button_product(product: u32) -> Option<Self> {
        Self::legacy_wired_product(product)
            .or_else(|| {
                matches!(
                    product,
                    89 | 98
                        | 106
                        | 107
                        | 112
                        | 115
                        | 116
                        | 117
                        | 128
                        | 131
                        | 134
                        | 154
                        | 156
                        | 158
                        | 161
                        | 203
                        | 204
                        | 211
                        | 214
                        | 218
                        | 221
                        | 222
                        | 226
                        | 231
                        | 235
                        | 239
                        | 2594
                        | 45061
                        | 45063
                        | 45066
                )
                .then(|| Self::performance_only_product(product))
                .flatten()
            })
            .or_else(|| Self::application_profile_product(product))
    }

    pub(crate) fn from_profile(profile: &ImportedMouseProfile) -> Option<Self> {
        if let Some(product) = profile.source_product_id {
            return Self::legacy_wired_product(product)
                .or_else(|| Self::performance_only_product(product))
                .or_else(|| Self::application_profile_product(product))
                .filter(|model| profile.model.eq_ignore_ascii_case(model.name()));
        }
        Self::from_name(&profile.model)
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::DeathAdderV3Pro => "Razer DeathAdder V3 Pro",
            Self::DeathAdderV3ProHyperPolling => "Razer DeathAdder V3 Pro Hyperpolling Technology",
            Self::DeathAdderV3HyperSpeed => "Razer DeathAdder V3 HyperSpeed",
            Self::CobraPro => "Razer Cobra Pro",
            Self::NagaV2Pro => "Razer Naga V2 Pro",
            Self::NagaV2HyperSpeed => "Razer Naga V2 HyperSpeed",
            Self::OrochiV2 => "Razer Orochi V2",
            Self::NagaTrinity => "Razer Naga Trinity",
            Self::ViperUltimate => "Razer Viper Ultimate",
            Self::DeathAdderV2Pro => "Razer DeathAdder V2 Pro",
            Self::ViperV2Pro => "Razer Viper V2 Pro",
            Self::BasiliskV3Pro => "Razer Basilisk V3 Pro",
            Self::BasiliskV3XHyperSpeed => "Razer Basilisk V3 X HyperSpeed",
            Self::ViperV3Pro => "Razer Viper V3 Pro",
            Self::Viper8Khz => "Razer Viper 8Khz",
            Self::Cobra => "Razer Cobra",
            Self::DeathAdderV3 => "Razer DeathAdder V3",
            Self::ViperV3HyperSpeed => "Razer Viper V3 HyperSpeed",
            Self::DeathAdderV4Pro => "Razer DeathAdder V4 Pro",
            Self::ViperV4Pro => "Razer Viper V4 Pro",
            Self::MambaElite70 | Self::MambaElite108 => "Razer Mamba Elite",
            Self::DeathAdderElite => "Razer DeathAdder Elite",
            Self::DeathAdderEssential | Self::DeathAdderEssential152 => {
                "Razer DeathAdder Essential"
            }
            Self::Viper => "Razer Viper",
            Self::DeathAdderV2 => "Razer DeathAdder V2",
            Self::BasiliskV2 => "Razer Basilisk V2",
            Self::NagaX => "Razer Naga X",
            Self::NagaHexV2 => "Razer Naga Hex V2",
            Self::NagaChroma => "Razer Naga Chroma",
            Self::LanceheadTe => "Razer Lancehead TE",
            Self::Jugan => "Razer Jugan",
            Self::Basilisk => "Razer Basilisk",
            Self::BasiliskEssential => "Razer Basilisk Essential",
            Self::DeathAdderV2Mini => "Razer DeathAdder V2 Mini",
            Self::NagaLeftHanded => "Razer Naga Left-Handed Edition",
            Self::NagaClassic => "Razer Naga Classic Edition",
            Self::Atheris => "Razer Atheris",
            Self::AbyssusEliteDva => "D.VA Razer Abyssus Elite",
            Self::AbyssusEssential => "Razer Abyssus Essential",
            Self::LanceheadWireless => "Razer Lancehead Wireless",
            Self::MambaWireless => "Razer Mamba Wireless",
            Self::AbyssusLite => "Razer Abyssus Lite",
            Self::ProClick => "Razer Pro Click",
            Self::BasiliskXHyperSpeed => "Razer Basilisk X HyperSpeed",
            Self::BasiliskUltimate => "Razer Basilisk Ultimate",
            Self::ProClickMini => "Razer Pro Click Mini",
            Self::ProClickV2Vertical => "Razer Pro Click V2 Vertical Edition",
            Self::ProClickV2 => "Razer Pro Click V2",
            Self::DeathAdderV2XHyperSpeed => "Razer DeathAdder V2 X HyperSpeed",
            Self::ViperMiniSignatureEdition => "Razer Viper Mini Signature Edition",
            Self::DeathAdderV2Lite => "Razer DeathAdder V2 Lite",
            Self::TurretMouseGearsOfWar5 => "Razer Turret Mouse Gears Of War 5 Edition",
            Self::Lancehead => "Razer Lancehead",
            Self::TurretMouseXboxOne => "Razer Turret Mouse Xbox One Edition",
            Self::BasiliskV3Pro35K => "Razer Basilisk V3 Pro 35K",
            Self::BasiliskMobile => "Razer Basilisk Mobile",
            Self::BasiliskV3Pro35KPhantom => "Razer Basilisk V3 Pro 35K Phantom Green Edition",
            Self::CobraHyperSpeed => "Razer Cobra HyperSpeed",
            Self::ViperV3ProSe => "Razer Viper V3 Pro SE",
            Self::NagaV3Pro => "Razer Naga V3 Pro",
            Self::DeathAdderV4ProCarbonFiber => "Razer DeathAdder V4 Pro Carbon Fiber Edition",
            Self::BasiliskV335K => "Razer Basilisk V3 35K",
            Self::Krakoff => "Razer Krakoff",
            Self::BasiliskV4Pro => "Razer Basilisk V4 Pro",
            Self::BasiliskV4HyperSpeed => "Razer Basilisk V4 HyperSpeed",
            Self::ViperV4HyperSpeed => "Razer Viper V4 HyperSpeed",
            Self::DeathAdderV4HyperSpeed => "Razer DeathAdder V4 HyperSpeed",
            Self::BasiliskV3Pro35KXbox => "Razer Basilisk V3 Pro 35K - Xbox 25 Anniversary Edition",
        }
    }

    pub(crate) fn dpi_range(self) -> Range {
        match self {
            Self::ProClickV2Vertical => Range {
                min: 400,
                max: 30_000,
                step: 50,
            },
            Self::ProClickV2 => Range {
                min: 100,
                max: 30_000,
                step: 50,
            },
            Self::DeathAdderV3HyperSpeed | Self::CobraHyperSpeed => Range {
                min: 100,
                max: 26_000,
                step: 50,
            },
            Self::MambaElite70 | Self::NagaHexV2 | Self::NagaChroma | Self::Lancehead => Range {
                min: 100,
                max: 16_000,
                step: 1,
            },
            Self::NagaTrinity
            | Self::MambaElite108
            | Self::DeathAdderElite
            | Self::Viper
            | Self::LanceheadTe
            | Self::Basilisk
            | Self::NagaClassic
            | Self::LanceheadWireless
            | Self::MambaWireless
            | Self::ProClick
            | Self::BasiliskXHyperSpeed
            | Self::TurretMouseGearsOfWar5
            | Self::TurretMouseXboxOne => Range {
                min: 100,
                max: 16_000,
                step: 50,
            },
            Self::ViperUltimate
            | Self::DeathAdderV2Pro
            | Self::Viper8Khz
            | Self::DeathAdderV2
            | Self::BasiliskV2
            | Self::BasiliskUltimate => Range {
                min: 100,
                max: 20_000,
                step: 50,
            },
            Self::OrochiV2 | Self::BasiliskV3XHyperSpeed | Self::BasiliskMobile => Range {
                min: 100,
                max: 18_000,
                step: 50,
            },
            Self::ViperV3Pro
            | Self::ViperV3ProSe
            | Self::BasiliskV3Pro35K
            | Self::BasiliskV3Pro35KPhantom
            | Self::BasiliskV335K
            | Self::BasiliskV3Pro35KXbox => Range {
                min: 100,
                max: 35_000,
                step: 1,
            },
            Self::DeathAdderEssential
            | Self::DeathAdderEssential152
            | Self::BasiliskEssential
            | Self::AbyssusLite => Range {
                min: 200,
                max: 6_400,
                step: 100,
            },
            Self::NagaX => Range {
                min: 100,
                max: 18_000,
                step: 100,
            },
            Self::Cobra | Self::DeathAdderV2Mini | Self::DeathAdderV2Lite => Range {
                min: 200,
                max: 8_500,
                step: 100,
            },
            Self::Jugan | Self::Atheris | Self::AbyssusEliteDva | Self::AbyssusEssential => Range {
                min: 200,
                max: 7200,
                step: 100,
            },
            Self::ProClickMini => Range {
                min: 200,
                max: 12000,
                step: 50,
            },
            Self::DeathAdderV2XHyperSpeed => Range {
                min: 200,
                max: 14000,
                step: 100,
            },
            Self::ViperMiniSignatureEdition => Range {
                min: 100,
                max: 30000,
                step: 50,
            },
            Self::NagaLeftHanded => Range {
                min: 100,
                max: 20000,
                step: 100,
            },
            Self::DeathAdderV4Pro | Self::Krakoff => Range {
                min: 100,
                max: 45_000,
                step: 1,
            },
            Self::BasiliskV4HyperSpeed | Self::ViperV4HyperSpeed | Self::DeathAdderV4HyperSpeed => {
                Range {
                    min: 100,
                    max: 33_000,
                    step: 1,
                }
            }
            Self::ViperV4Pro
            | Self::NagaV3Pro
            | Self::DeathAdderV4ProCarbonFiber
            | Self::BasiliskV4Pro => Range {
                min: 100,
                max: 50_000,
                step: 1,
            },
            _ => DUAL_RATE_MOUSE_DPI,
        }
    }

    fn paired_layer_hold_layout(self) -> Option<PairedLayerHoldLayout> {
        match self {
            Self::DeathAdderV3Pro | Self::DeathAdderV3ProHyperPolling => {
                Some(PairedLayerHoldLayout::StandardMouse)
            }
            Self::CobraPro => Some(PairedLayerHoldLayout::CobraPro),
            Self::NagaV2Pro
            | Self::MambaElite70
            | Self::MambaElite108
            | Self::DeathAdderElite
            | Self::DeathAdderEssential
            | Self::DeathAdderEssential152
            | Self::Viper
            | Self::DeathAdderV2
            | Self::BasiliskV2
            | Self::NagaX
            | Self::NagaHexV2
            | Self::NagaChroma
            | Self::LanceheadTe
            | Self::Jugan
            | Self::Basilisk
            | Self::BasiliskEssential
            | Self::DeathAdderV2Mini
            | Self::NagaLeftHanded
            | Self::NagaClassic
            | Self::Atheris
            | Self::AbyssusEliteDva
            | Self::AbyssusEssential
            | Self::LanceheadWireless
            | Self::MambaWireless
            | Self::AbyssusLite
            | Self::ProClick
            | Self::BasiliskXHyperSpeed
            | Self::BasiliskUltimate
            | Self::ProClickMini
            | Self::ProClickV2Vertical
            | Self::ProClickV2
            | Self::DeathAdderV2XHyperSpeed
            | Self::ViperMiniSignatureEdition
            | Self::DeathAdderV2Lite
            | Self::TurretMouseGearsOfWar5
            | Self::Lancehead
            | Self::TurretMouseXboxOne
            | Self::BasiliskV3Pro35K
            | Self::BasiliskMobile
            | Self::BasiliskV3Pro35KPhantom
            | Self::CobraHyperSpeed
            | Self::ViperV3ProSe
            | Self::NagaV3Pro
            | Self::DeathAdderV4ProCarbonFiber
            | Self::BasiliskV335K
            | Self::Krakoff
            | Self::BasiliskV4Pro
            | Self::BasiliskV4HyperSpeed
            | Self::ViperV4HyperSpeed
            | Self::DeathAdderV4HyperSpeed
            | Self::BasiliskV3Pro35KXbox => None,
            Self::Viper8Khz => Some(PairedLayerHoldLayout::Viper8Khz),
            Self::Cobra => Some(PairedLayerHoldLayout::Cobra),
            Self::DeathAdderV3 => Some(PairedLayerHoldLayout::DeathAdderV3),
            Self::ViperV3HyperSpeed => Some(PairedLayerHoldLayout::ViperV3HyperSpeed),
            Self::DeathAdderV4Pro => Some(PairedLayerHoldLayout::DeathAdderV4Pro),
            Self::ViperV4Pro => Some(PairedLayerHoldLayout::ViperV4Pro),
            Self::NagaTrinity => Some(PairedLayerHoldLayout::NagaTrinity),
            Self::BasiliskV3XHyperSpeed => Some(PairedLayerHoldLayout::BasiliskV3XHyperSpeed),
            Self::BasiliskV3Pro => Some(PairedLayerHoldLayout::BasiliskV3Pro),
            Self::ViperUltimate => Some(PairedLayerHoldLayout::ViperUltimate),
            Self::DeathAdderV2Pro => Some(PairedLayerHoldLayout::DeathAdderV2Pro),
            Self::ViperV2Pro => Some(PairedLayerHoldLayout::ViperV2Pro),
            Self::NagaV2HyperSpeed => Some(PairedLayerHoldLayout::NagaV2HyperSpeed),
            Self::OrochiV2 => Some(PairedLayerHoldLayout::OrochiV2),
            Self::ViperV3Pro => Some(PairedLayerHoldLayout::ViperV3Pro),
            Self::DeathAdderV3HyperSpeed => Some(PairedLayerHoldLayout::DeathAdderV3HyperSpeed),
        }
    }

    pub(crate) fn wired_profile_rates(self) -> &'static [u16] {
        match self {
            Self::Viper8Khz
            | Self::DeathAdderV3
            | Self::DeathAdderV4Pro
            | Self::ViperV4Pro
            | Self::DeathAdderV4ProCarbonFiber
            | Self::Krakoff
            | Self::BasiliskV4Pro
            | Self::BasiliskV4HyperSpeed
            | Self::ViperV4HyperSpeed
            | Self::DeathAdderV4HyperSpeed => &[125, 500, 1000, 2000, 4000, 8000],
            Self::DeathAdderEssential => &[500, 1000],
            Self::Atheris => &[250, 500, 1000],
            Self::ProClickV2Vertical | Self::ProClickV2 => &[125, 250, 500, 1000],
            _ => &MOUSE_STANDARD_POLLING_HZ,
        }
    }

    pub(crate) fn wireless_profile_rates(self) -> &'static [u16] {
        match self {
            Self::NagaTrinity
            | Self::Cobra
            | Self::DeathAdderV3
            | Self::MambaElite70
            | Self::MambaElite108
            | Self::DeathAdderElite
            | Self::DeathAdderEssential
            | Self::DeathAdderEssential152
            | Self::Viper
            | Self::DeathAdderV2
            | Self::BasiliskV2
            | Self::NagaX
            | Self::NagaHexV2
            | Self::NagaChroma
            | Self::LanceheadTe
            | Self::Jugan
            | Self::Basilisk
            | Self::BasiliskEssential
            | Self::DeathAdderV2Mini
            | Self::NagaLeftHanded
            | Self::NagaClassic
            | Self::AbyssusEliteDva
            | Self::AbyssusEssential
            | Self::AbyssusLite
            | Self::DeathAdderV2Lite
            | Self::BasiliskV335K => &[],
            Self::Atheris => &[250, 500, 1000],
            Self::ProClickV2Vertical | Self::ProClickV2 => &[125, 250, 500, 1000],
            Self::ViperMiniSignatureEdition => &[125, 500, 1000, 2000, 4000],
            Self::DeathAdderV3Pro
            | Self::NagaV2Pro
            | Self::NagaV2HyperSpeed
            | Self::OrochiV2
            | Self::ViperUltimate
            | Self::DeathAdderV2Pro
            | Self::ViperV2Pro
            | Self::BasiliskV3Pro
            | Self::BasiliskV3XHyperSpeed
            | Self::LanceheadWireless
            | Self::MambaWireless
            | Self::ProClick
            | Self::BasiliskXHyperSpeed
            | Self::BasiliskUltimate
            | Self::ProClickMini
            | Self::DeathAdderV2XHyperSpeed
            | Self::TurretMouseGearsOfWar5
            | Self::Lancehead
            | Self::TurretMouseXboxOne
            | Self::BasiliskV3Pro35K
            | Self::BasiliskMobile
            | Self::BasiliskV3Pro35KPhantom
            | Self::CobraHyperSpeed
            | Self::ViperV3ProSe
            | Self::NagaV3Pro
            | Self::BasiliskV4HyperSpeed
            | Self::ViperV4HyperSpeed
            | Self::DeathAdderV4HyperSpeed
            | Self::BasiliskV3Pro35KXbox => &MOUSE_STANDARD_POLLING_HZ,
            Self::DeathAdderV3ProHyperPolling
            | Self::DeathAdderV3HyperSpeed
            | Self::CobraPro
            | Self::ViperV3Pro
            | Self::Viper8Khz
            | Self::ViperV3HyperSpeed
            | Self::DeathAdderV4Pro
            | Self::ViperV4Pro
            | Self::DeathAdderV4ProCarbonFiber
            | Self::Krakoff
            | Self::BasiliskV4Pro => &[125, 500, 1000, 2000, 4000, 8000],
        }
    }

    pub(crate) fn accepts_wireless_rate(self, hertz: Option<u16>) -> bool {
        let rates = self.wireless_profile_rates();
        hertz.map_or_else(
            || rates.is_empty() || self.wireless_rate_optional(),
            |rate| rates.contains(&rate),
        )
    }

    pub(crate) fn wireless_rate_optional(self) -> bool {
        matches!(self, Self::TurretMouseXboxOne)
    }

    pub(crate) fn supports_separate_xy(self) -> bool {
        !matches!(
            self,
            Self::OrochiV2
                | Self::BasiliskV3XHyperSpeed
                | Self::Cobra
                | Self::DeathAdderEssential
                | Self::DeathAdderEssential152
                | Self::NagaX
                | Self::Jugan
                | Self::DeathAdderV2Mini
                | Self::Atheris
                | Self::AbyssusEliteDva
                | Self::AbyssusEssential
                | Self::AbyssusLite
                | Self::ProClick
                | Self::BasiliskXHyperSpeed
                | Self::ProClickMini
                | Self::ProClickV2Vertical
                | Self::ProClickV2
                | Self::DeathAdderV2XHyperSpeed
                | Self::DeathAdderV2Lite
                | Self::BasiliskMobile
        )
    }

    pub(crate) fn supports_per_stage_axes(self) -> bool {
        matches!(
            self,
            Self::NagaV2Pro
                | Self::NagaV2HyperSpeed
                | Self::NagaTrinity
                | Self::ViperUltimate
                | Self::DeathAdderV2Pro
                | Self::ViperV2Pro
                | Self::BasiliskV3Pro
                | Self::Viper8Khz
                | Self::DeathAdderV3
                | Self::ViperV3HyperSpeed
                | Self::DeathAdderV4Pro
                | Self::ViperV4Pro
                | Self::MambaElite70
                | Self::MambaElite108
                | Self::DeathAdderElite
                | Self::Viper
                | Self::DeathAdderV2
                | Self::BasiliskV2
                | Self::NagaHexV2
                | Self::NagaChroma
                | Self::LanceheadTe
                | Self::Basilisk
                | Self::BasiliskEssential
                | Self::NagaLeftHanded
                | Self::NagaClassic
                | Self::LanceheadWireless
                | Self::MambaWireless
                | Self::BasiliskUltimate
                | Self::ViperMiniSignatureEdition
                | Self::TurretMouseGearsOfWar5
                | Self::Lancehead
                | Self::TurretMouseXboxOne
                | Self::BasiliskV3Pro35K
                | Self::BasiliskV3Pro35KPhantom
                | Self::CobraHyperSpeed
                | Self::ViperV3ProSe
                | Self::NagaV3Pro
                | Self::DeathAdderV4ProCarbonFiber
                | Self::BasiliskV335K
                | Self::Krakoff
                | Self::BasiliskV4Pro
                | Self::BasiliskV4HyperSpeed
                | Self::ViperV4HyperSpeed
                | Self::DeathAdderV4HyperSpeed
                | Self::BasiliskV3Pro35KXbox
        ) || self.supports_saved_advanced_performance()
    }

    pub(crate) fn supports_saved_rotation_and_game_polling(self) -> bool {
        matches!(self, Self::DeathAdderV4Pro | Self::ViperV4Pro)
            || self.supports_saved_advanced_performance()
    }

    pub(crate) fn supports_saved_advanced_performance(self) -> bool {
        matches!(self, Self::DeathAdderV3HyperSpeed | Self::ViperV3Pro)
    }
}

pub(crate) fn is_naga_model(model: &str) -> bool {
    model.eq_ignore_ascii_case(NAGA_PRO_MODEL) || model.eq_ignore_ascii_case("Naga Pro")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedProfile {
    pub id: uuid::Uuid,
    pub name: String,
    pub description: String,
    #[serde(deserialize_with = "unique_map::deserialize")]
    pub devices: BTreeMap<DeviceId, DeviceSettings>,
    #[serde(deserialize_with = "unique_map::deserialize")]
    pub device_names: BTreeMap<DeviceId, String>,
    /// Imported mouse settings. Only wired Naga Pro entries can have a local physical target.
    #[serde(
        default,
        alias = "unbound_mice",
        alias = "imported_naga",
        deserialize_with = "unique_map::deserialize",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub imported_mice: BTreeMap<DeviceId, ImportedMouseProfile>,
    #[serde(
        default,
        deserialize_with = "unique_map::deserialize",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub imported_keyboards: BTreeMap<DeviceId, ImportedKeyboardProfile>,
    #[serde(
        default,
        deserialize_with = "unique_map::deserialize",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub imported_headsets: BTreeMap<DeviceId, ImportedHeadsetProfile>,
    #[serde(
        default,
        deserialize_with = "unique_map::deserialize",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub imported_mats: BTreeMap<DeviceId, ImportedMatProfile>,
    #[serde(
        default,
        deserialize_with = "unique_map::deserialize",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub mouse_macros: BTreeMap<DeviceId, Vec<MouseMacroBinding>>,
    #[serde(
        default,
        deserialize_with = "unique_map::deserialize",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub mouse_keys: BTreeMap<DeviceId, Vec<MouseKeyBinding>>,
    #[serde(
        default,
        deserialize_with = "unique_map::deserialize",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub mouse_buttons: BTreeMap<DeviceId, Vec<MouseButtonBinding>>,
    /// Base-layer inputs that hold the second layer while pressed.
    #[serde(
        default,
        deserialize_with = "unique_map::deserialize",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub mouse_layer_triggers: BTreeMap<DeviceId, Vec<MouseBindingInput>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportedMouseProfile {
    pub model: String,
    /// Original application catalogue product, for saved profiles whose variants have different limits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_product_id: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sensitivity: Option<Sensitivity>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub polling_hz: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub application_profile: Option<SavedMouseApplicationProfile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brightness: Option<SavedBrightness>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smart_dimming: Option<SavedBrightness>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quick_effect: Option<SavedLightingEffect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance: Option<SavedMousePerformance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scroll_wheel: Option<SavedMouseScrollWheel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub naga_v2_wheel: Option<SavedNagaV2Wheel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sensor: Option<Sensor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<NagaIdentityKey>,
}

/// Identity and optional wireless polling preference stored inside an application profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedMouseApplicationProfile {
    pub short_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wireless_polling_hz: Option<u16>,
}

/// Performance fields stored alongside the selected DPI stage and wired polling rate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedMousePerformance {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wireless_polling_hz: Option<u16>,
    pub dpi: [u16; 2],
    pub dpi_stages_enabled: bool,
    pub visible_dpi_stages: Vec<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub independent_dpi_stages: Option<Vec<bool>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_game_polling: Option<SavedMouseGamePolling>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation: Option<SavedMouseRotation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dynamic_sensitivity: Option<SavedDynamicSensitivity>,
}

/// Curve preferences and samples retained from a supported mouse profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedDynamicSensitivity {
    pub enabled: bool,
    pub mode: SensitivityCurveMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<SensitivityCurveMode>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<SensitivityCurvePoint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub samples: Vec<Number>,
}

impl SavedDynamicSensitivity {
    fn is_valid(&self) -> bool {
        matches!(self.points.len(), 0 | 5)
            && self.points.iter().all(|point| {
                point.x.as_f64().is_some_and(|x| (0.0..=280.0).contains(&x))
                    && point.y.as_f64().is_some_and(|y| (0.1..=6.0).contains(&y))
            })
            && (self.points.is_empty()
                || (self.points[0].x.as_f64() == Some(0.0)
                    && self
                        .points
                        .windows(2)
                        .all(|pair| pair[0].x.as_f64() < pair[1].x.as_f64())))
            && matches!(self.samples.len(), 0 | 250)
            && self.samples.iter().all(|sample| {
                sample
                    .as_f64()
                    .is_some_and(|value| (0.1..=f64::from(f32::MAX)).contains(&value))
            })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SensitivityCurveMode {
    Classic,
    Natural,
    Jump,
    Custom,
}

impl SensitivityCurveMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Natural => "Natural",
            Self::Jump => "Jump",
            Self::Custom => "Custom",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SensitivityCurvePoint {
    pub x: Number,
    pub y: Number,
}

/// The saved mouse rotation, with the signed angle retained when disabled.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedMouseRotation {
    pub enabled: bool,
    pub angle_degrees: i8,
}

impl SavedMouseRotation {
    pub const ANGLES: std::ops::RangeInclusive<i8> = -44..=44;

    fn is_valid(self) -> bool {
        Self::ANGLES.contains(&self.angle_degrees)
    }
}

/// Polling preferences for game activity stored separately from normal rates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedMouseGamePolling {
    pub enabled: bool,
    pub wired_hz: u16,
    pub wireless_hz: u16,
}

impl SavedMouseGamePolling {
    /// Factory preference loaded into the renderer by both supported profiles.
    pub const STOCK: Self = Self {
        enabled: false,
        wired_hz: 1000,
        wireless_hz: 1000,
    };

    fn valid_for(self, wired_rates: &[u16], wireless_rates: &[u16]) -> bool {
        wired_rates.contains(&self.wired_hz) && wireless_rates.contains(&self.wireless_hz)
    }
}

/// Software-profile light level, with the percentage retained when disabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedBrightness {
    pub enabled: bool,
    pub percent: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedBrightnessEdit {
    pub expected: SavedBrightness,
    pub edited: SavedBrightness,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedEffectEdit {
    pub expected: Option<SavedLightingEffect>,
    pub edited: SavedLightingEffect,
}

pub const SAVED_BRIGHTNESS_RANGE: Range = Range {
    min: 0,
    max: 100,
    step: 1,
};
pub const COBRA_PRO_DIMMING_LEVELS: [u8; 3] = [0, 25, 50];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedMouseLighting {
    pub effect_limits: SavedEffectLimits,
    pub brightness: Option<SavedBrightness>,
    pub smart_dimming: Option<SavedBrightness>,
    pub quick_effect: Option<SavedLightingEffect>,
}

impl SavedMouseLighting {
    pub fn effect_choices(self) -> &'static [SavedLightingEffectKind] {
        if self.quick_effect.is_some() {
            self.effect_limits.kinds
        } else {
            &[]
        }
    }

    pub fn permits_edit(self, edited: Self) -> bool {
        self.effect_limits == edited.effect_limits
            && edited
                .quick_effect
                .is_none_or(|effect| self.effect_limits.permits(effect))
            && self.brightness.is_some() == edited.brightness.is_some()
            && self.smart_dimming.is_some() == edited.smart_dimming.is_some()
            && self.quick_effect.is_some() == edited.quick_effect.is_some()
            && edited
                .brightness
                .is_none_or(|value| SAVED_BRIGHTNESS_RANGE.contains(u16::from(value.percent)))
            && edited
                .smart_dimming
                .is_none_or(|value| COBRA_PRO_DIMMING_LEVELS.contains(&value.percent))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SavedBrightnessSlider {
    KeepSwitch,
    SetSwitchFromLevel,
}

impl SavedBrightnessSlider {
    pub fn set_level(self, brightness: &mut SavedBrightness, percent: u8) {
        brightness.percent = percent;
        if self == Self::SetSwitchFromLevel {
            brightness.enabled = percent > 0;
        }
    }
}

impl ImportedMouseProfile {
    fn saved_effect_kinds(&self) -> &'static [SavedLightingEffectKind] {
        if self.is_naga() {
            &SavedLightingEffectKind::NAGA_PRO
        } else if let Some(product) = self.source_product_id {
            SavedLightingEffectKind::for_legacy_wired_product(product)
        } else {
            match SavedMouseModel::from_profile(self) {
                Some(
                    SavedMouseModel::NagaTrinity
                    | SavedMouseModel::ViperUltimate
                    | SavedMouseModel::DeathAdderV2Pro
                    | SavedMouseModel::BasiliskV3XHyperSpeed
                    | SavedMouseModel::Viper8Khz,
                ) => &SavedLightingEffectKind::NAGA_PRO,
                Some(SavedMouseModel::Cobra) => &SavedLightingEffectKind::COBRA,
                Some(SavedMouseModel::BasiliskV3Pro) => &SavedLightingEffectKind::BASILISK_V3_PRO,
                _ => &[],
            }
        }
    }

    pub(crate) fn saved_effect_limits(&self) -> SavedEffectLimits {
        let wave_directions: &[_] =
            match (self.source_product_id, SavedMouseModel::from_profile(self)) {
                (Some(70 | 89 | 96 | 108 | 112 | 134), _) => &SavedWaveDirection::VERTICAL,
                (Some(199 | 203 | 204 | 208 | 214 | 218 | 221 | 226 | 45066), _)
                | (_, Some(SavedMouseModel::BasiliskV3Pro)) => &SavedWaveDirection::ROTATIONAL,
                _ => &[],
            };
        SavedEffectLimits::new(self.saved_effect_kinds(), wave_directions)
    }

    pub fn editable_lighting(&self) -> Option<(SavedBrightnessSlider, SavedMouseLighting)> {
        let slider = if self
            .model
            .eq_ignore_ascii_case(SavedMouseModel::CobraPro.name())
        {
            SavedBrightnessSlider::KeepSwitch
        } else if !self.saved_effect_kinds().is_empty()
            || self
                .source_product_id
                .and_then(SavedMouseModel::legacy_wired_product)
                .is_some()
                && SavedMouseModel::from_profile(self).is_some()
            || self.model.eq_ignore_ascii_case(VIPER_MINI_MODEL)
            || self.model.eq_ignore_ascii_case(BASILISK_V3_MODEL)
        {
            SavedBrightnessSlider::SetSwitchFromLevel
        } else {
            return None;
        };
        let effect_limits = self.saved_effect_limits();
        let quick_effect = self
            .quick_effect
            .filter(|effect| effect_limits.permits(*effect))
            .or_else(|| {
                self.application_profile
                    .as_ref()
                    .filter(|_| {
                        effect_limits
                            .kinds
                            .contains(&SavedLightingEffectKind::Spectrum)
                    })
                    .map(|_| SavedLightingEffect::Spectrum)
            });
        (self.brightness.is_some() || self.smart_dimming.is_some() || quick_effect.is_some())
            .then_some((
                slider,
                SavedMouseLighting {
                    effect_limits,
                    brightness: self.brightness,
                    smart_dimming: self.smart_dimming,
                    quick_effect,
                },
            ))
    }
}

/// Wheel settings saved in a software profile, with independent toggles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedMouseScrollWheel {
    pub mode: MouseScrollMode,
    pub acceleration: bool,
    pub auto_switch: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseScrollMode {
    Tactile,
    FreeSpin,
}

impl MouseScrollMode {
    pub const CHOICES: [Self; 2] = [Self::Tactile, Self::FreeSpin];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Tactile => "Tactile",
            Self::FreeSpin => "Free-spin",
        }
    }
}

impl ImportedMouseProfile {
    pub fn is_naga(&self) -> bool {
        is_naga_model(&self.model)
    }
}

impl SavedProfile {
    pub fn saved_mouse_name(&self, device: DeviceId) -> Option<&str> {
        if let Some(mouse) = self.imported_mice.get(&device) {
            return Some(&mouse.model);
        }
        matches!(self.devices.get(&device), Some(DeviceSettings::Mouse(_))).then(|| {
            self.device_names
                .get(&device)
                .map_or("Mouse", String::as_str)
        })
    }

    pub fn is_saved_naga(&self, device: DeviceId) -> bool {
        self.saved_mouse_name(device).is_some_and(is_naga_model)
    }

    pub fn is_saved_viper_mini(&self, device: DeviceId) -> bool {
        self.saved_mouse_name(device).is_some_and(|model| {
            model.eq_ignore_ascii_case(VIPER_MINI_MODEL) || model.eq_ignore_ascii_case("Viper Mini")
        })
    }

    pub fn paired_layer_hold_layout(&self, device: DeviceId) -> Option<PairedLayerHoldLayout> {
        if self.is_saved_viper_mini(device) {
            return Some(PairedLayerHoldLayout::StandardMouse);
        }
        let mouse = self.imported_mice.get(&device)?;
        let model = SavedMouseModel::from_profile(mouse)?;
        if let Some(product) = mouse.source_product_id {
            return SavedMouseModel::catalogue_button_product(product)
                .map(|_| PairedLayerHoldLayout::LegacyWired(product));
        }
        model.paired_layer_hold_layout()
    }

    pub fn standard_mouse_macro_layout(
        &self,
        device: DeviceId,
    ) -> Option<StandardMouseMacroLayout> {
        if self.is_saved_viper_mini(device) {
            return Some(StandardMouseMacroLayout::ViperMini);
        }
        let mouse = self.imported_mice.get(&device)?;
        let model = SavedMouseModel::from_profile(mouse)?;
        if let Some(product) = mouse.source_product_id {
            return SavedMouseModel::catalogue_button_product(product)
                .map(|_| StandardMouseMacroLayout::LegacyWired(product));
        }
        match model {
            SavedMouseModel::DeathAdderV3Pro => Some(StandardMouseMacroLayout::DeathAdderV3Pro),
            SavedMouseModel::DeathAdderV3ProHyperPolling => {
                Some(StandardMouseMacroLayout::DeathAdderV3ProHyperPolling)
            }
            SavedMouseModel::ViperV3Pro => Some(StandardMouseMacroLayout::ViperV3Pro),
            SavedMouseModel::DeathAdderV3HyperSpeed => {
                Some(StandardMouseMacroLayout::DeathAdderV3HyperSpeed)
            }
            SavedMouseModel::OrochiV2 => Some(StandardMouseMacroLayout::OrochiV2),
            SavedMouseModel::NagaV2HyperSpeed => Some(StandardMouseMacroLayout::NagaV2HyperSpeed),
            SavedMouseModel::CobraPro
            | SavedMouseModel::NagaV2Pro
            | SavedMouseModel::MambaElite70
            | SavedMouseModel::MambaElite108
            | SavedMouseModel::DeathAdderElite
            | SavedMouseModel::DeathAdderEssential
            | SavedMouseModel::DeathAdderEssential152
            | SavedMouseModel::Viper
            | SavedMouseModel::DeathAdderV2
            | SavedMouseModel::BasiliskV2
            | SavedMouseModel::NagaX
            | SavedMouseModel::NagaHexV2
            | SavedMouseModel::NagaChroma
            | SavedMouseModel::LanceheadTe
            | SavedMouseModel::Jugan
            | SavedMouseModel::Basilisk
            | SavedMouseModel::BasiliskEssential
            | SavedMouseModel::DeathAdderV2Mini
            | SavedMouseModel::NagaLeftHanded
            | SavedMouseModel::NagaClassic
            | SavedMouseModel::Atheris
            | SavedMouseModel::AbyssusEliteDva
            | SavedMouseModel::AbyssusEssential
            | SavedMouseModel::LanceheadWireless
            | SavedMouseModel::MambaWireless
            | SavedMouseModel::AbyssusLite
            | SavedMouseModel::ProClick
            | SavedMouseModel::BasiliskXHyperSpeed
            | SavedMouseModel::BasiliskUltimate
            | SavedMouseModel::ProClickMini
            | SavedMouseModel::ProClickV2Vertical
            | SavedMouseModel::ProClickV2
            | SavedMouseModel::DeathAdderV2XHyperSpeed
            | SavedMouseModel::ViperMiniSignatureEdition
            | SavedMouseModel::DeathAdderV2Lite
            | SavedMouseModel::TurretMouseGearsOfWar5
            | SavedMouseModel::Lancehead
            | SavedMouseModel::TurretMouseXboxOne
            | SavedMouseModel::BasiliskV3Pro35K
            | SavedMouseModel::BasiliskMobile
            | SavedMouseModel::BasiliskV3Pro35KPhantom
            | SavedMouseModel::CobraHyperSpeed
            | SavedMouseModel::ViperV3ProSe
            | SavedMouseModel::NagaV3Pro
            | SavedMouseModel::DeathAdderV4ProCarbonFiber
            | SavedMouseModel::BasiliskV335K
            | SavedMouseModel::Krakoff
            | SavedMouseModel::BasiliskV4Pro
            | SavedMouseModel::BasiliskV4HyperSpeed
            | SavedMouseModel::ViperV4HyperSpeed
            | SavedMouseModel::DeathAdderV4HyperSpeed
            | SavedMouseModel::BasiliskV3Pro35KXbox => None,
            SavedMouseModel::Viper8Khz => Some(StandardMouseMacroLayout::Viper8Khz),
            SavedMouseModel::Cobra => Some(StandardMouseMacroLayout::Cobra),
            SavedMouseModel::DeathAdderV3 => Some(StandardMouseMacroLayout::DeathAdderV3),
            SavedMouseModel::ViperV3HyperSpeed => Some(StandardMouseMacroLayout::ViperV3HyperSpeed),
            SavedMouseModel::DeathAdderV4Pro => Some(StandardMouseMacroLayout::DeathAdderV4Pro),
            SavedMouseModel::ViperV4Pro => Some(StandardMouseMacroLayout::ViperV4Pro),
            SavedMouseModel::NagaTrinity => Some(StandardMouseMacroLayout::NagaTrinity),
            SavedMouseModel::BasiliskV3XHyperSpeed => {
                Some(StandardMouseMacroLayout::BasiliskV3XHyperSpeed)
            }
            SavedMouseModel::BasiliskV3Pro => Some(StandardMouseMacroLayout::BasiliskV3Pro),
            SavedMouseModel::ViperUltimate => Some(StandardMouseMacroLayout::ViperUltimate),
            SavedMouseModel::DeathAdderV2Pro => Some(StandardMouseMacroLayout::DeathAdderV2Pro),
            SavedMouseModel::ViperV2Pro => Some(StandardMouseMacroLayout::ViperV2Pro),
        }
    }

    pub(crate) fn supports_saved_macro_assignment(
        &self,
        device: DeviceId,
        input: MouseBindingInput,
        playback: MacroBindingPlayback,
    ) -> bool {
        if let Some(layout) = self.standard_mouse_macro_layout(device) {
            return layout.supports(input, playback);
        }
        if self.is_saved_basilisk_v3(device) {
            return input.supports_basilisk_v3_macro(playback);
        }
        playback == MacroBindingPlayback::Once
            && (self.is_saved_naga(device)
                || self
                    .paired_layer_hold_layout(device)
                    .is_some_and(|layout| layout.supports_macro_assignment(input)))
    }

    pub fn uses_paired_layer_holds(&self, device: DeviceId) -> bool {
        self.paired_layer_hold_layout(device).is_some()
    }

    pub fn is_saved_basilisk_v3(&self, device: DeviceId) -> bool {
        self.saved_mouse_name(device)
            .is_some_and(|model| model.eq_ignore_ascii_case(BASILISK_V3_MODEL))
    }

    pub fn sole_imported_naga(&self) -> Option<(DeviceId, &ImportedMouseProfile)> {
        let mut entries = self
            .imported_mice
            .iter()
            .filter(|(_, mouse)| mouse.is_naga());
        let (&id, mouse) = entries.next()?;
        entries.next().is_none().then_some((id, mouse))
    }

    pub fn bound_naga_entry(&self, target: NagaIdentityKey) -> Option<DeviceId> {
        self.imported_mice
            .iter()
            .find_map(|(&id, mouse)| (mouse.target == Some(target)).then_some(id))
    }
}

mod mouse_macro;
pub use mouse_macro::{
    MacroBindingPlayback, MouseAiPromptKind, MouseBindingEdit, MouseBindingInput,
    MouseButtonAction, MouseButtonBinding, MouseButtonLayer, MouseButtonTurbo,
    MouseInterDeviceAction, MouseInterDeviceBinding, MouseKeyBinding, MouseKeyModifier,
    MouseKeymapNavigation, MouseMacroBinding, MouseMacroPlayback, MouseProfileNavigation,
    MouseScrollDirection, MouseSensitivityAction, MouseSensitivityBinding, MouseSideplate,
    MouseWindowsShortcut, PairedLayerHoldEdit, PairedLayerHoldLayout, SavedMouseAssignment,
    StandardMouseMacroLayout,
};
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppRule {
    pub id: uuid::Uuid,
    pub label: String,
    pub window_class: String,
    pub profile: uuid::Uuid,
    pub enabled: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunMode {
    Once,
    WhileHeld,
    Toggle,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepAction {
    KeyDown(MacroKey),
    KeyUp(MacroKey),
    MouseDown(MouseAction),
    MouseUp(MouseAction),
    DelayUs(u64),
    LinuxInputFrame(LinuxInputFrame),
}
mod linux_frame;
pub use linux_frame::{
    LinuxInputEvent, LinuxInputFrame, LinuxInputSample, LinuxRelativeAxis, MAX_INPUT_SAMPLES,
    MAX_LINUX_FRAME_SAMPLES,
};
mod macro_key;
pub use macro_key::{MacroKey, ModifierKey};
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MacroStep {
    pub at_us: u64,
    pub action: StepAction,
}
impl<'de> Deserialize<'de> for MacroStep {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            at_us: u64,
            action: StepAction,
        }
        let fields: Fields = linux_frame::map_only(d)?;
        Ok(Self {
            at_us: fields.at_us,
            action: fields.action,
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Macro {
    pub id: uuid::Uuid,
    pub name: String,
    pub steps: Vec<MacroStep>,
    pub run: RunMode,
    pub speed_pct: u16,
    pub keep_delays: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportDirection {
    ToDevice,
    FromDevice,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub at_ms: u64,
    pub direction: ReportDirection,
    pub bytes: Vec<u8>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mark {
    pub at_ms: u64,
    pub label: String,
    pub report_indices: Vec<usize>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capture {
    pub device: DeviceId,
    pub reports: Vec<Report>,
    pub marks: Vec<Mark>,
}

/// Local device-level defaults for an application-profile mouse model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedMouseDeviceDefaults {
    pub brightness: SavedBrightness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance: Option<SavedMouseDevicePerformance>,
}

impl Default for SavedMouseDeviceDefaults {
    fn default() -> Self {
        Self {
            brightness: SavedBrightness {
                enabled: true,
                percent: 33,
            },
            performance: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedMouseDevicePerformance {
    pub sensitivity: Sensitivity,
    pub polling_hz: u16,
    pub settings: SavedMousePerformance,
}

impl SavedMouseDevicePerformance {
    fn factory(product: u32) -> Option<Self> {
        let (active, polling_hz) = match product {
            199 => (1, 250),
            208 => (2, 500),
            _ => return None,
        };
        Some(Self {
            sensitivity: Sensitivity {
                stages: [400, 800, 1600, 3200, 6400].map(|dpi| [dpi, dpi]).to_vec(),
                active,
                separate_xy: false,
            },
            polling_hz,
            settings: SavedMousePerformance {
                wireless_polling_hz: Some(polling_hz),
                dpi: [1800, 1800],
                dpi_stages_enabled: false,
                visible_dpi_stages: vec![true; 5],
                independent_dpi_stages: None,
                in_game_polling: None,
                rotation: None,
                dynamic_sensitivity: None,
            },
        })
    }

    fn editable(
        &self,
        product: u32,
    ) -> Option<(SavedMousePerformanceLimits, SavedMousePerformanceSettings)> {
        let limits = SavedMousePerformanceLimits::for_application_mouse(product)?;
        let saved = SavedMousePerformanceSettings {
            sensitivity: self.sensitivity.clone(),
            polling_hz: self.polling_hz,
            dual_rate: Some(self.settings.clone()),
            scroll_wheel: None,
            naga_v2_wheel: None,
            sensor: None,
        };
        (saved.valid_for(limits)
            && saved.sensitivity.stages.len() == 5
            && self
                .settings
                .visible_dpi_stages
                .iter()
                .filter(|&&visible| visible)
                .count()
                >= 2
            && self.settings.independent_dpi_stages.is_none()
            && self.settings.wireless_polling_hz.is_some())
        .then_some((limits, saved))
    }
}

/// Validated editable intent, independent of which devices are currently connected.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Workspace {
    pub profiles: Vec<SavedProfile>,
    pub macros: Vec<Macro>,
    pub rules: Vec<AppRule>,
    pub active_profile: Option<uuid::Uuid>,
    pub fallback_profile: Option<uuid::Uuid>,
    pub app_switching: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub mouse_device_defaults: BTreeMap<u32, SavedMouseDeviceDefaults>,
}

impl Workspace {
    pub fn application_mouse_product(&self, profile: uuid::Uuid, device: DeviceId) -> Option<u32> {
        let mouse = self
            .profiles
            .iter()
            .find(|saved| saved.id == profile)?
            .imported_mice
            .get(&device)?;
        mouse.application_profile.as_ref()?;
        mouse
            .source_product_id
            .filter(|product| SavedMouseModel::application_profile_product(*product).is_some())
    }

    pub fn editable_mouse_performance(
        &self,
        profile: uuid::Uuid,
        device: DeviceId,
    ) -> Option<(SavedMousePerformanceLimits, SavedMousePerformanceSettings)> {
        let mouse = self
            .profiles
            .iter()
            .find(|saved| saved.id == profile)?
            .imported_mice
            .get(&device)?;
        if let Some(product) = self.application_mouse_product(profile, device) {
            if let Some(settings) = self
                .mouse_device_defaults
                .get(&product)
                .and_then(|defaults| defaults.performance.as_ref())
            {
                return settings.editable(product);
            }
            return SavedMouseDevicePerformance::factory(product)?.editable(product);
        }
        mouse.editable_performance()
    }

    pub fn editable_mouse_lighting(
        &self,
        profile: uuid::Uuid,
        device: DeviceId,
    ) -> Option<(SavedBrightnessSlider, SavedMouseLighting)> {
        let mouse = self
            .profiles
            .iter()
            .find(|saved| saved.id == profile)?
            .imported_mice
            .get(&device)?;
        let (slider, mut lighting) = mouse.editable_lighting()?;
        if let Some(product) = self.application_mouse_product(profile, device) {
            lighting.brightness = Some(
                self.mouse_device_defaults
                    .get(&product)
                    .map_or(SavedMouseDeviceDefaults::default().brightness, |defaults| {
                        defaults.brightness
                    }),
            );
        }
        Some((slider, lighting))
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceError {
    Invalid(String),
    Missing,
    Conflict,
    InUse,
    Limit,
}
#[derive(Debug, Clone)]
pub enum WorkspaceEdit {
    CreateProfile {
        name: String,
        description: String,
        devices: BTreeMap<DeviceId, DeviceSettings>,
        device_names: BTreeMap<DeviceId, String>,
        imported_mice: BTreeMap<DeviceId, ImportedMouseProfile>,
        imported_keyboards: BTreeMap<DeviceId, ImportedKeyboardProfile>,
        imported_headsets: BTreeMap<DeviceId, ImportedHeadsetProfile>,
        imported_mats: BTreeMap<DeviceId, ImportedMatProfile>,
        mouse_macros: BTreeMap<DeviceId, Vec<MouseMacroBinding>>,
        mouse_keys: BTreeMap<DeviceId, Vec<MouseKeyBinding>>,
        mouse_buttons: BTreeMap<DeviceId, Vec<MouseButtonBinding>>,
        mouse_layer_triggers: BTreeMap<DeviceId, Vec<MouseBindingInput>>,
    },
    RenameProfile {
        id: uuid::Uuid,
        name: String,
        description: String,
    },
    DuplicateProfile {
        id: uuid::Uuid,
        name: String,
    },
    DeleteProfile(uuid::Uuid),
    ActivateProfile(uuid::Uuid),
    SaveDevice {
        profile: uuid::Uuid,
        device: DeviceId,
        settings: DeviceSettings,
        model: Option<String>,
    },
    AssignImportedNaga {
        profile: uuid::Uuid,
        entry: DeviceId,
        target: NagaIdentityKey,
    },
    SaveBoundNagaKey {
        profile: uuid::Uuid,
        target: NagaIdentityKey,
        binding: MouseKeyBinding,
    },
    EditSavedMousePerformance {
        profile: uuid::Uuid,
        device: DeviceId,
        expected: SavedMousePerformanceSettings,
        edited: SavedMousePerformanceSettings,
    },
    EditSavedHeadsetAudio {
        profile: uuid::Uuid,
        device: DeviceId,
        expected: ImportedHeadsetProfile,
        edited: ImportedHeadsetProfile,
    },
    EditSavedMatLighting {
        profile: uuid::Uuid,
        device: DeviceId,
        expected: ImportedMatProfile,
        edited: ImportedMatProfile,
    },
    EditSavedMouseLighting {
        profile: uuid::Uuid,
        device: DeviceId,
        expected: SavedMouseLighting,
        edited: SavedMouseLighting,
    },
    EditMouseBindings {
        profile: uuid::Uuid,
        device: DeviceId,
        changes: Vec<MouseBindingEdit>,
    },
    EditHuntsmanSettings {
        profile: uuid::Uuid,
        device: DeviceId,
        changes: Vec<SavedHuntsmanKeyEdit>,
        continuous_rapid_trigger: Option<SavedContinuousRapidTriggerEdit>,
        snap_tap: Option<SavedSnapTapEdit>,
        game_mode: Option<SavedGameModeEdit>,
        brightness: Option<SavedBrightnessEdit>,
        quick_effect: Option<SavedEffectEdit>,
    },
    EditBlackWidowSettings {
        profile: uuid::Uuid,
        device: DeviceId,
        expected: Vec<SavedKeyboardAssignment>,
        assignments: Vec<SavedKeyboardAssignment>,
        game_mode: Option<SavedGameModeEdit>,
        brightness: Option<SavedBrightnessEdit>,
        quick_effect: Option<SavedEffectEdit>,
    },
    PutRule(AppRule),
    MoveRule {
        id: uuid::Uuid,
        index: usize,
    },
    RemoveRule(uuid::Uuid),
    SetFallback(uuid::Uuid),
    SetAppSwitching(bool),
    PutMacro(Macro),
    DeleteMacro {
        id: uuid::Uuid,
        unassign: bool,
    },
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EditResult {
    pub profile: Option<uuid::Uuid>,
    pub macro_id: Option<uuid::Uuid>,
}
mod edit;
mod validation;
pub use validation::{
    MAX_DURATION_US, MAX_HELD_INPUTS, MAX_MACROS, MAX_PROFILES, MAX_RULES, MAX_SPEED, MAX_STEPS,
    MIN_SPEED,
};
impl std::fmt::Display for WorkspaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(reason) => f.write_str(reason),
            Self::Missing => f.write_str("Profile, macro or rule no longer exists"),
            Self::Conflict => f.write_str("A name or identity already exists"),
            Self::InUse => f.write_str("This item is still assigned"),
            Self::Limit => f.write_str("The workspace limit was reached"),
        }
    }
}
impl std::error::Error for WorkspaceError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileBundle {
    pub profile: SavedProfile,
    pub macros: Vec<Macro>,
}
impl ProfileBundle {
    fn empty(name: String) -> Self {
        Self {
            profile: SavedProfile {
                id: uuid::Uuid::new_v4(),
                name,
                description: String::new(),
                devices: BTreeMap::new(),
                device_names: BTreeMap::new(),
                imported_mice: BTreeMap::new(),
                imported_keyboards: BTreeMap::new(),
                imported_headsets: BTreeMap::new(),
                imported_mats: BTreeMap::new(),
                mouse_macros: BTreeMap::new(),
                mouse_keys: BTreeMap::new(),
                mouse_buttons: BTreeMap::new(),
                mouse_layer_triggers: BTreeMap::new(),
            },
            macros: Vec::new(),
        }
    }

    pub(crate) fn unbound_mouse(
        model: &str,
        name: String,
        sensitivity: Sensitivity,
        polling_hz: u16,
        brightness: Option<SavedBrightness>,
    ) -> (Self, DeviceId) {
        let entry = DeviceId::new_v4();
        let mut bundle = Self::empty(name);
        bundle.profile.imported_mice.insert(
            entry,
            ImportedMouseProfile {
                model: model.into(),
                source_product_id: None,
                sensitivity: Some(sensitivity),
                polling_hz: Some(polling_hz),
                application_profile: None,
                brightness,
                smart_dimming: None,
                quick_effect: None,
                performance: None,
                scroll_wheel: None,
                naga_v2_wheel: None,
                sensor: None,
                target: None,
            },
        );
        (bundle, entry)
    }

    pub(crate) fn unbound_application_mouse(
        model: SavedMouseModel,
        product: u32,
        name: String,
        application_profile: SavedMouseApplicationProfile,
        polling_hz: Option<u16>,
    ) -> (Self, DeviceId) {
        let entry = DeviceId::new_v4();
        let mut bundle = Self::empty(name);
        bundle.profile.imported_mice.insert(
            entry,
            ImportedMouseProfile {
                model: model.name().into(),
                source_product_id: Some(product),
                sensitivity: None,
                polling_hz,
                application_profile: Some(application_profile),
                brightness: None,
                smart_dimming: None,
                quick_effect: None,
                performance: None,
                scroll_wheel: None,
                naga_v2_wheel: None,
                sensor: None,
                target: None,
            },
        );
        (bundle, entry)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportConflict {
    Reject,
    Replace,
    KeepBoth,
}
mod saved_lighting_effect;
pub use saved_lighting_effect::{
    SavedAmbientScreen, SavedAudioGain, SavedCynosaColour, SavedCynosaEffectMode, SavedEffectColor,
    SavedEffectLimits, SavedLightingEffect, SavedLightingEffectKind, SavedReactiveDuration,
    SavedTidalDirection, SavedWaveDirection, SavedWheelDirection,
};

mod mousemat_profiles;
pub use mousemat_profiles::{ImportedMatProfile, SavedMatEffect, SavedMatModel, SavedMatSwitchOff};
mod headset_profiles;
pub use headset_profiles::{
    BlackSharkEqualizerIntent, HEADSET_ENHANCEMENT_LEVEL, HEADSET_EQ_FREQUENCIES_HZ,
    HEADSET_EQ_GAIN_DB, HEADSET_GAME_CHAT_BALANCE, ImportedHeadsetProfile, LeviathanStereoIntent,
    SavedAudioLevel, SavedHeadsetEnhancements, SavedHeadsetEqBank, SavedHeadsetEqMode,
    SavedHeadsetEqPreset, SavedHeadsetEqualizer, SavedHeadsetModel, SavedMicrophoneControl,
    SavedMicrophoneEqMode, SavedMicrophoneEqualizer, SavedMicrophoneSettings,
    SavedPlaybackEnhancement, SavedSpatialAudioMode,
};
mod keyboard_profiles;
pub use keyboard_profiles::{
    ActuationPair, AnalogKeyboardModel, DigitalKeyboardModel, ImportedKeyboardProfile,
    MAX_KEYBOARD_REPEAT_RATE, SavedContinuousRapidTriggerEdit, SavedGameMode, SavedGameModeCombo,
    SavedGameModeComboSetting, SavedGameModeEdit, SavedGameModeSetting, SavedGameModeState,
    SavedHuntsmanKeyEdit, SavedKeyActuation, SavedKeyRapidTriggerEdit, SavedKeyboardAction,
    SavedKeyboardActuation, SavedKeyboardAssignment, SavedKeyboardLayer, SavedRapidTrigger,
    SavedRapidTriggerSetting, SavedRapidTriggerSyncEdit, SavedSnapTap, SavedSnapTapEdit,
    SavedSnapTapMode, SavedSnapTapSetting, SavedStageChange, SavedStageEdit,
};
pub(crate) use keyboard_profiles::{
    FIRST_KEYBOARD_USAGE, KEYBOARD_MODIFIER_USAGES, MAX_KEYBOARD_ROWS,
};
mod mouse_profiles;
pub(crate) use mouse_profiles::naga_default_bindings;
mod transfer;
pub(crate) use transfer::unique_name;
mod unique_map;
