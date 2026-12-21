//! Saved lighting from the original per-product mouse mat profile exporters.
use super::{
    ProfileBundle, SAVED_BRIGHTNESS_RANGE, SavedBrightness, SavedEffectLimits, SavedLightingEffect,
    SavedLightingEffectKind, SavedWaveDirection, WorkspaceError,
};
use crate::device::DeviceId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SavedMatModel {
    FireflyHardEdition,
    GoliathusChroma,
    GoliathusExtendedChroma,
    FireflyV2,
    StriderChroma,
    GoliathusChroma3Xl,
    FireflyV2Pro,
}

impl SavedMatModel {
    pub const ALL: [Self; 7] = [
        Self::FireflyHardEdition,
        Self::GoliathusChroma,
        Self::GoliathusExtendedChroma,
        Self::FireflyV2,
        Self::StriderChroma,
        Self::GoliathusChroma3Xl,
        Self::FireflyV2Pro,
    ];

    /// Select a saved profile model from a recovered direct USB association.
    pub fn from_usb(vendor: u16, product: u16) -> Option<Self> {
        let identity = crate::catalogue::reference_usb_model(vendor, product)?;
        if identity.connection != crate::device::Connection::Usb {
            return None;
        }
        Self::from_product(u32::from(identity.catalogue_product_id))
    }

    pub fn from_product(product: u32) -> Option<Self> {
        match product {
            3072 => Some(Self::FireflyHardEdition),
            3073 => Some(Self::GoliathusChroma),
            3074 => Some(Self::GoliathusExtendedChroma),
            3076 => Some(Self::FireflyV2),
            3077 => Some(Self::StriderChroma),
            3078 => Some(Self::GoliathusChroma3Xl),
            3080 => Some(Self::FireflyV2Pro),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::FireflyHardEdition => "Razer Firefly Hard Edition",
            Self::GoliathusChroma => "Razer Goliathus Chroma",
            Self::GoliathusExtendedChroma => "Razer Goliathus Extended Chroma",
            Self::FireflyV2 => "Razer Firefly V2",
            Self::StriderChroma => "Razer Strider Chroma",
            Self::GoliathusChroma3Xl => "Razer Goliathus Chroma 3XL",
            Self::FireflyV2Pro => "Razer Firefly V2 Pro",
        }
    }

    pub const fn effect_limits(self) -> SavedEffectLimits {
        use SavedLightingEffectKind as Kind;
        const WAVE_EFFECTS: &[Kind] = &[
            Kind::Static,
            Kind::Breathing,
            Kind::Spectrum,
            Kind::Reactive,
            Kind::Audio,
            Kind::Tidal,
            Kind::Wave,
        ];
        match self {
            Self::FireflyHardEdition | Self::FireflyV2 | Self::StriderChroma => {
                SavedEffectLimits::new(WAVE_EFFECTS, &SavedWaveDirection::ROTATIONAL)
            }
            Self::FireflyV2Pro => {
                SavedEffectLimits::new(WAVE_EFFECTS, &SavedWaveDirection::HORIZONTAL)
            }
            Self::GoliathusChroma | Self::GoliathusExtendedChroma | Self::GoliathusChroma3Xl => {
                SavedEffectLimits::new(&Kind::COBRA, &[])
            }
        }
    }
}

/// The stock Strider selects Wave without a persisted direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum SavedMatEffect {
    Configured(SavedLightingEffect),
    UnconfiguredWave,
}

/// Display-triggered switch-off and the latent settings preserved by the vendor callback.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedMatSwitchOff {
    pub display_off: bool,
    pub idle_enabled: bool,
    pub idle_minutes: u32,
}

impl Default for SavedMatSwitchOff {
    fn default() -> Self {
        Self {
            display_off: false,
            idle_enabled: false,
            idle_minutes: 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportedMatProfile {
    pub model: SavedMatModel,
    pub brightness: SavedBrightness,
    pub quick_effect: SavedMatEffect,
    pub switch_off: SavedMatSwitchOff,
}

impl ImportedMatProfile {
    pub fn validate(&self) -> Result<(), WorkspaceError> {
        let effect_allowed = match self.quick_effect {
            SavedMatEffect::Configured(effect) => self.model.effect_limits().permits(effect),
            SavedMatEffect::UnconfiguredWave => self.model == SavedMatModel::StriderChroma,
        };
        if !effect_allowed || !SAVED_BRIGHTNESS_RANGE.contains(u16::from(self.brightness.percent)) {
            return Err(WorkspaceError::Invalid(
                "Invalid saved mouse mat lighting".into(),
            ));
        }
        Ok(())
    }

    pub fn permits_edit(&self, edited: &Self) -> bool {
        self.model == edited.model
            && self.switch_off.idle_enabled == edited.switch_off.idle_enabled
            && self.switch_off.idle_minutes == edited.switch_off.idle_minutes
            && edited.validate().is_ok()
    }
}

impl ProfileBundle {
    pub fn mat_default_profile(name: String, model: SavedMatModel) -> Self {
        let brightness = match model {
            SavedMatModel::FireflyV2
            | SavedMatModel::StriderChroma
            | SavedMatModel::FireflyV2Pro => 66,
            _ => 100,
        };
        let quick_effect = match model {
            SavedMatModel::StriderChroma => SavedMatEffect::UnconfiguredWave,
            _ => SavedMatEffect::Configured(SavedLightingEffect::Spectrum),
        };
        Self::unbound_mat(
            name,
            ImportedMatProfile {
                model,
                brightness: SavedBrightness {
                    enabled: true,
                    percent: brightness,
                },
                quick_effect,
                switch_off: SavedMatSwitchOff::default(),
            },
        )
    }

    pub(crate) fn unbound_mat(name: String, mat: ImportedMatProfile) -> Self {
        let mut bundle = Self::empty(name);
        bundle.profile.imported_mats.insert(DeviceId::new_v4(), mat);
        bundle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_catalogue_associates_exactly_seven_usb_mouse_mat_stock_models() {
        let identities = [
            (0x0c00, SavedMatModel::FireflyHardEdition),
            (0x0c01, SavedMatModel::GoliathusChroma),
            (0x0c02, SavedMatModel::GoliathusExtendedChroma),
            (0x0c04, SavedMatModel::FireflyV2),
            (0x0c05, SavedMatModel::StriderChroma),
            (0x0c06, SavedMatModel::GoliathusChroma3Xl),
            (0x0c08, SavedMatModel::FireflyV2Pro),
        ];
        assert_eq!(identities.len(), SavedMatModel::ALL.len());
        for (raw, model) in identities {
            assert_eq!(SavedMatModel::from_usb(0x1532, raw), Some(model));
            assert_eq!(SavedMatModel::from_usb(0x046d, raw), None);
        }
        for raw in [0x0c03, 0x0c07, 0x008f, 0xffff] {
            assert_eq!(SavedMatModel::from_usb(0x1532, raw), None);
        }
    }
}
