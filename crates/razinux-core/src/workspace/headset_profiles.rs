//! Saved playback equaliser values recovered from the product profile writers.
//! These profiles do not identify or configure a physical audio endpoint.
use super::{ProfileBundle, WorkspaceError};
use crate::{
    device::DeviceId,
    ipc::{EQUALIZER_BANDS, EqualizerGains},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const HEADSET_EQ_FREQUENCIES_HZ: [u16; 10] =
    [31, 63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
pub const HEADSET_EQ_GAIN_DB: std::ops::RangeInclusive<i8> = -12..=12;
const STANDARD_PRESETS: [&str; 4] = ["game", "movie", "music", "custom"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SavedHeadsetModel {
    BlackSharkV2Pro2020,
    BlackSharkV2Pro2023,
    BlackSharkV2HyperSpeed,
    BlackSharkV3Pro,
    BlackSharkV3,
    BlackSharkV3ProXbox,
    BlackSharkV3Xbox,
    BlackSharkV3ProPlayStation,
    BlackSharkV3PlayStation,
    KrakenV3Pro,
    KrakenV3HyperSense,
    KrakenV3,
    KrakenKittyV2Pro,
    KrakenV4,
    BarracudaPro,
    Barracuda24,
    BarracudaV2X,
    BarracudaV2Pro,
    BarracudaPro1411,
    Barracuda24Variant1412,
    BarracudaXChroma,
    NommoV2Pro,
    NommoV2,
    NommoV2X,
    LeviathanV2,
    LeviathanV2Variant1443,
}

impl SavedHeadsetModel {
    pub fn from_product(product: u32) -> Option<Self> {
        match product {
            1320 => Some(Self::BlackSharkV2Pro2020),
            1365 => Some(Self::BlackSharkV2Pro2023),
            1390 => Some(Self::BlackSharkV2HyperSpeed),
            1398 => Some(Self::BlackSharkV3Pro),
            1401 => Some(Self::BlackSharkV3),
            2638 => Some(Self::BlackSharkV3ProXbox),
            2641 => Some(Self::BlackSharkV3Xbox),
            4124 => Some(Self::BlackSharkV3ProPlayStation),
            4126 => Some(Self::BlackSharkV3PlayStation),
            1325 => Some(Self::KrakenV3Pro),
            1331 => Some(Self::KrakenV3HyperSense),
            1353 => Some(Self::KrakenV3),
            1364 => Some(Self::KrakenKittyV2Pro),
            1387 => Some(Self::KrakenV4),
            1337 => Some(Self::BarracudaPro),
            1339 => Some(Self::Barracuda24),
            1459 => Some(Self::BarracudaV2X),
            1427 => Some(Self::BarracudaV2Pro),
            1411 => Some(Self::BarracudaPro1411),
            1412 => Some(Self::Barracuda24Variant1412),
            1396 => Some(Self::BarracudaXChroma),
            1370 => Some(Self::NommoV2Pro),
            1372 => Some(Self::NommoV2),
            1374 => Some(Self::NommoV2X),
            1330 => Some(Self::LeviathanV2),
            1443 => Some(Self::LeviathanV2Variant1443),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::BlackSharkV2Pro2020 => "Razer BlackShark V2 Pro (2020)",
            Self::BlackSharkV2Pro2023 => "Razer BlackShark V2 Pro (2023)",
            Self::BlackSharkV2HyperSpeed => "Razer BlackShark V2 HyperSpeed",
            Self::BlackSharkV3Pro => "BlackShark V3 Pro",
            Self::BlackSharkV3 => "BlackShark V3",
            Self::BlackSharkV3ProXbox => "BlackShark V3 Pro Xbox",
            Self::BlackSharkV3Xbox => "BlackShark V3 Xbox",
            Self::BlackSharkV3ProPlayStation => "BlackShark V3 Pro PS",
            Self::BlackSharkV3PlayStation => "BlackShark V3 PS",
            Self::KrakenV3Pro => "Razer Kraken V3 Pro",
            Self::KrakenV3HyperSense => "Razer Kraken V3 HyperSense",
            Self::KrakenV3 => "Razer Kraken V3",
            Self::KrakenKittyV2Pro => "Razer Kraken Kitty V2 Pro",
            Self::KrakenV4 => "Razer Kraken V4",
            Self::BarracudaPro => "Razer Barracuda Pro",
            Self::Barracuda24 => "Razer Barracuda 2.4",
            Self::BarracudaV2X => "Razer Barracuda V2 X",
            Self::BarracudaV2Pro => "Razer Barracuda V2 Pro",
            Self::BarracudaPro1411 => "Razer Barracuda Pro (1411)",
            Self::Barracuda24Variant1412 => "Razer Barracuda 2.4 (1412)",
            Self::BarracudaXChroma => "Razer Barracuda X Chroma",
            Self::NommoV2Pro => "Razer Nommo V2 Pro",
            Self::NommoV2 => "Razer Nommo V2",
            Self::NommoV2X => "Razer Nommo V2 X",
            Self::LeviathanV2 => "Razer Leviathan V2",
            Self::LeviathanV2Variant1443 => "Razer Leviathan V2 (1443)",
        }
    }

    pub const fn is_speaker(self) -> bool {
        matches!(
            self,
            Self::NommoV2Pro
                | Self::NommoV2
                | Self::NommoV2X
                | Self::LeviathanV2
                | Self::LeviathanV2Variant1443
        )
    }

    pub const fn uses_compact_playback_equalizer(self) -> bool {
        matches!(
            self,
            Self::NommoV2Pro
                | Self::NommoV2
                | Self::NommoV2X
                | Self::LeviathanV2
                | Self::LeviathanV2Variant1443
        )
    }

    pub const fn subwoofer_level_range(self) -> Option<crate::device::Range> {
        match self {
            Self::NommoV2Pro | Self::NommoV2 => Some(crate::device::Range {
                min: 1,
                max: 7,
                step: 1,
            }),
            _ => None,
        }
    }

    pub fn playback_eq_gain_db(self) -> std::ops::RangeInclusive<i8> {
        match self {
            Self::BlackSharkV2Pro2023 => -5..=5,
            Self::BarracudaV2X | Self::BarracudaV2Pro => -6..=6,
            _ => HEADSET_EQ_GAIN_DB,
        }
    }

    pub fn microphone_eq_gain_db(self) -> std::ops::RangeInclusive<i8> {
        match self {
            Self::BarracudaPro | Self::BarracudaPro1411 => -10..=10,
            _ => HEADSET_EQ_GAIN_DB,
        }
    }

    pub const fn supports_saved_playback_equalizer(self) -> bool {
        matches!(
            self,
            Self::BlackSharkV2Pro2020
                | Self::BlackSharkV2Pro2023
                | Self::BlackSharkV2HyperSpeed
                | Self::KrakenV3Pro
                | Self::KrakenV3HyperSense
                | Self::KrakenV3
                | Self::KrakenKittyV2Pro
                | Self::KrakenV4
                | Self::BarracudaPro
                | Self::Barracuda24
                | Self::BarracudaV2X
                | Self::BarracudaV2Pro
                | Self::BarracudaPro1411
                | Self::Barracuda24Variant1412
                | Self::NommoV2Pro
                | Self::NommoV2
                | Self::NommoV2X
                | Self::LeviathanV2
                | Self::LeviathanV2Variant1443
        )
    }

    pub const fn supports_saved_playback_enhancements(self) -> bool {
        !self.uses_compact_playback_equalizer()
            && !matches!(self, Self::BarracudaV2X | Self::BarracudaXChroma)
    }

    pub const fn may_omit_saved_voice_clarity(self) -> bool {
        matches!(self, Self::Barracuda24 | Self::Barracuda24Variant1412)
    }

    pub const fn supports_saved_microphone_enhancements(self) -> bool {
        !self.uses_compact_playback_equalizer() && !matches!(self, Self::BarracudaV2X)
    }

    pub const fn supports_saved_microphone_volume(self) -> bool {
        matches!(
            self,
            Self::BarracudaPro
                | Self::Barracuda24
                | Self::BarracudaPro1411
                | Self::Barracuda24Variant1412
                | Self::BarracudaXChroma
        )
    }

    pub const fn microphone_noise_reduction_has_discrete_levels(self) -> bool {
        matches!(
            self,
            Self::BarracudaPro | Self::Barracuda24 | Self::BarracudaPro1411
        )
    }

    pub const fn supports_saved_spatial_audio(self) -> bool {
        matches!(
            self,
            Self::BarracudaV2Pro
                | Self::BarracudaPro
                | Self::BarracudaPro1411
                | Self::Barracuda24
                | Self::Barracuda24Variant1412
                | Self::NommoV2Pro
                | Self::NommoV2
                | Self::NommoV2X
                | Self::LeviathanV2
                | Self::LeviathanV2Variant1443
        )
    }

    pub const fn supports_saved_center_focus(self) -> bool {
        matches!(self, Self::LeviathanV2 | Self::LeviathanV2Variant1443)
    }

    pub const fn leviathan_usb_product_id(self) -> Option<u16> {
        match self {
            Self::LeviathanV2 => Some(0x0532),
            Self::LeviathanV2Variant1443 => Some(0x05a3),
            _ => None,
        }
    }

    pub const fn blackshark_usb_product_id(self) -> Option<u16> {
        match self {
            Self::BlackSharkV2Pro2020 => Some(0x0528),
            Self::BlackSharkV2Pro2023 => Some(0x0555),
            _ => None,
        }
    }

    pub fn playback_usb_product_id(self) -> Option<u16> {
        self.leviathan_usb_product_id()
            .or(self.blackshark_usb_product_id())
    }

    pub const fn retains_saved_spatial_mode(self) -> bool {
        matches!(self, Self::Barracuda24 | Self::Barracuda24Variant1412)
    }

    pub const fn supports_saved_game_chat_balance(self) -> bool {
        matches!(
            self,
            Self::BlackSharkV3Pro
                | Self::BlackSharkV3
                | Self::BlackSharkV3ProXbox
                | Self::BlackSharkV3Xbox
                | Self::BlackSharkV3ProPlayStation
                | Self::BlackSharkV3PlayStation
        )
    }

    pub const fn microphone_enhancements_exclusive(self) -> bool {
        matches!(self, Self::BarracudaV2Pro)
            || (!self.supports_saved_playback_equalizer()
                && !self.supports_saved_microphone_volume())
    }

    pub const fn supports_saved_sidetone(self) -> bool {
        !self.uses_compact_playback_equalizer()
            && (matches!(self, Self::BarracudaV2Pro) || !self.microphone_enhancements_exclusive())
    }

    pub fn enhancements_exclusive(self) -> bool {
        matches!(self, Self::KrakenV4 | Self::BarracudaV2Pro)
            || !self.supports_saved_playback_equalizer()
    }

    fn updates_saved_current_frequency_data(self) -> bool {
        self != Self::BarracudaV2Pro
    }

    fn reapplies_standard_on_spatial_enable(self) -> bool {
        matches!(
            self,
            Self::NommoV2X | Self::LeviathanV2 | Self::LeviathanV2Variant1443
        )
    }

    fn resets_named_playback_presets(self) -> bool {
        matches!(
            self,
            Self::NommoV2X | Self::LeviathanV2 | Self::LeviathanV2Variant1443
        )
    }

    fn standard_presets(self) -> &'static [&'static str] {
        match self {
            Self::BarracudaV2X | Self::BarracudaV2Pro => &["default", "game", "movie", "music"],
            Self::NommoV2Pro
            | Self::NommoV2
            | Self::NommoV2X
            | Self::LeviathanV2
            | Self::LeviathanV2Variant1443 => &["default", "game", "movie", "music", "custom"],
            _ => &STANDARD_PRESETS,
        }
    }

    fn esports_presets(self) -> Option<[&'static str; 5]> {
        let fortnite = match self {
            Self::BlackSharkV2Pro2020
            | Self::BlackSharkV2Pro2023
            | Self::BlackSharkV2HyperSpeed
            | Self::KrakenKittyV2Pro
            | Self::BarracudaPro
            | Self::Barracuda24
            | Self::BarracudaPro1411
            | Self::Barracuda24Variant1412
            | Self::NommoV2
            | Self::NommoV2X => "fortnite",
            Self::KrakenV3Pro | Self::KrakenV3HyperSense | Self::KrakenV3 => "fornite",
            _ => return None,
        };
        Some(["apexLegends", "callOfDuty", "csgo", fortnite, "valorant"])
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SavedHeadsetEqMode {
    Standard,
    Esports,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedHeadsetEqPreset {
    pub name: String,
    pub default_db: [i8; 10],
    pub current_db: [i8; 10],
}

impl SavedHeadsetEqPreset {
    pub fn label(&self) -> &str {
        match self.name.as_str() {
            "default" => "Default",
            "game" => "Game",
            "movie" => "Movie",
            "music" => "Music",
            "custom" => "Custom",
            "apexLegends" => "Apex Legends",
            "callOfDuty" => "Call of Duty",
            "csgo" => "CS:GO",
            "fornite" | "fortnite" => "Fortnite",
            "valorant" => "Valorant",
            _ => &self.name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedHeadsetEqBank {
    pub selected: String,
    pub presets: Vec<SavedHeadsetEqPreset>,
}

impl SavedHeadsetEqBank {
    fn validate(&self, expected: &[&str], model: SavedHeadsetModel) -> bool {
        self.presets.len() == expected.len()
            && self
                .presets
                .iter()
                .map(|preset| preset.name.as_str())
                .collect::<BTreeSet<_>>()
                == expected.iter().copied().collect()
            && self
                .presets
                .iter()
                .any(|preset| preset.name == self.selected)
            && self.presets.iter().all(|preset| {
                valid_playback_gains(model, &preset.default_db)
                    && valid_playback_gains(model, &preset.current_db)
            })
    }

    fn selected_preset(&self) -> Option<&SavedHeadsetEqPreset> {
        self.presets
            .iter()
            .find(|preset| preset.name == self.selected)
    }
}

fn valid_playback_gains(model: SavedHeadsetModel, gains: &[i8; 10]) -> bool {
    let range = model.playback_eq_gain_db();
    gains.iter().all(|gain| range.contains(gain))
}

fn valid_microphone_gains(model: SavedHeadsetModel, gains: &[i8; 10]) -> bool {
    let range = model.microphone_eq_gain_db();
    gains.iter().all(|gain| range.contains(gain))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedHeadsetEqualizer {
    pub selected_mode: SavedHeadsetEqMode,
    pub standard: SavedHeadsetEqBank,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub esports: Option<SavedHeadsetEqBank>,
    /// A separately stored current curve, which may be absent in stock profiles.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_frequency_data_db: Option<[i8; 10]>,
}

impl SavedHeadsetEqualizer {
    pub fn selected_bank(&self) -> Option<&SavedHeadsetEqBank> {
        match self.selected_mode {
            SavedHeadsetEqMode::Standard => Some(&self.standard),
            SavedHeadsetEqMode::Esports => self.esports.as_ref(),
        }
    }

    pub fn selected_preset(&self) -> Option<&SavedHeadsetEqPreset> {
        self.selected_bank()?.selected_preset()
    }

    /// The reference selection author sends the selected preset's current curve.
    pub fn select_mode(&mut self, model: SavedHeadsetModel, mode: SavedHeadsetEqMode) -> bool {
        if model.uses_compact_playback_equalizer() {
            return false;
        }
        let bank = match mode {
            SavedHeadsetEqMode::Standard => &self.standard,
            SavedHeadsetEqMode::Esports => match &self.esports {
                Some(bank) => bank,
                None => return false,
            },
        };
        let Some(preset) = bank.selected_preset() else {
            return false;
        };
        let gains = preset.current_db;
        self.selected_mode = mode;
        if model.updates_saved_current_frequency_data() {
            self.current_frequency_data_db = Some(gains);
        }
        true
    }

    pub fn select_preset(&mut self, model: SavedHeadsetModel, name: &str) -> bool {
        if !self.can_edit_playback(model) {
            return false;
        }
        let Some(bank) = self.selected_bank_mut() else {
            return false;
        };
        let Some(preset) = bank.presets.iter_mut().find(|preset| preset.name == name) else {
            return false;
        };
        if model.resets_named_playback_presets() && name != "custom" {
            preset.current_db = preset.default_db;
        }
        let gains = preset.current_db;
        bank.selected = name.to_owned();
        if model.updates_saved_current_frequency_data() {
            self.current_frequency_data_db = Some(gains);
        }
        true
    }

    pub fn set_current_gains(&mut self, model: SavedHeadsetModel, gains: [i8; 10]) -> bool {
        if !self.can_edit_playback(model) || !valid_playback_gains(model, &gains) {
            return false;
        }
        let Some(bank) = self.selected_bank_mut() else {
            return false;
        };
        let selected = if model.uses_compact_playback_equalizer() {
            "custom"
        } else {
            bank.selected.as_str()
        };
        let Some(preset) = bank
            .presets
            .iter_mut()
            .find(|preset| preset.name == selected)
        else {
            return false;
        };
        preset.current_db = gains;
        if model.uses_compact_playback_equalizer() {
            bank.selected = "custom".into();
        }
        if model.updates_saved_current_frequency_data() {
            self.current_frequency_data_db = Some(gains);
        }
        true
    }

    fn reapply_standard_preset(&mut self, model: SavedHeadsetModel) -> bool {
        if self.standard.selected_preset().is_none() {
            return false;
        }
        self.selected_mode = SavedHeadsetEqMode::Standard;
        let selected = self.standard.selected.clone();
        self.select_preset(model, &selected)
    }

    pub fn can_edit_playback(&self, model: SavedHeadsetModel) -> bool {
        !model.uses_compact_playback_equalizer()
            || self.selected_mode == SavedHeadsetEqMode::Standard
    }

    pub fn can_restore_selected_defaults(&self, model: SavedHeadsetModel) -> bool {
        !model.uses_compact_playback_equalizer()
            || (model == SavedHeadsetModel::NommoV2 && self.standard.selected == "custom")
    }

    pub fn restore_selected_defaults(&mut self, model: SavedHeadsetModel) -> bool {
        if !self.can_restore_selected_defaults(model) {
            return false;
        }
        let Some(preset) = self.selected_preset() else {
            return false;
        };
        self.set_current_gains(model, preset.default_db)
    }

    fn selected_bank_mut(&mut self) -> Option<&mut SavedHeadsetEqBank> {
        match self.selected_mode {
            SavedHeadsetEqMode::Standard => Some(&mut self.standard),
            SavedHeadsetEqMode::Esports => self.esports.as_mut(),
        }
    }

    pub(super) fn permits_edit(&self, edited: &Self, model: SavedHeadsetModel) -> bool {
        fn same_defaults(original: &SavedHeadsetEqBank, edited: &SavedHeadsetEqBank) -> bool {
            original.presets.len() == edited.presets.len()
                && original
                    .presets
                    .iter()
                    .zip(&edited.presets)
                    .all(|(original, edited)| {
                        original.name == edited.name && original.default_db == edited.default_db
                    })
        }
        let compact_edit_allowed = !model.uses_compact_playback_equalizer()
            || (self.selected_mode == edited.selected_mode
                && self.esports == edited.esports
                && (self.selected_mode == SavedHeadsetEqMode::Standard || self == edited)
                && self
                    .standard
                    .presets
                    .iter()
                    .zip(&edited.standard.presets)
                    .all(|(before, after)| {
                        before.name == "custom"
                            || before.current_db == after.current_db
                            || (model.resets_named_playback_presets()
                                && after.current_db == after.default_db)
                    }));
        compact_edit_allowed
            && edited.validate(model)
            && same_defaults(&self.standard, &edited.standard)
            && match (&self.esports, &edited.esports) {
                (Some(original), Some(edited)) => same_defaults(original, edited),
                (None, None) => true,
                _ => false,
            }
            && (self == edited
                || edited.selected_preset().is_some_and(|preset| {
                    if model.updates_saved_current_frequency_data() {
                        edited.current_frequency_data_db == Some(preset.current_db)
                    } else {
                        edited.current_frequency_data_db == self.current_frequency_data_db
                    }
                }))
    }

    fn validate(&self, model: SavedHeadsetModel) -> bool {
        self.standard.validate(model.standard_presets(), model)
            && match (&self.esports, model.esports_presets()) {
                (Some(bank), Some(expected)) => bank.validate(&expected, model),
                (None, None) => self.selected_mode == SavedHeadsetEqMode::Standard,
                _ => false,
            }
            && self.selected_preset().is_some()
            && self
                .current_frequency_data_db
                .as_ref()
                .is_none_or(|gains| valid_playback_gains(model, gains))
    }
}

/// The vendor's three playback enhancement sliders use integral 10–100 levels.
pub const HEADSET_GAME_CHAT_BALANCE: crate::device::Range = crate::device::Range {
    min: 0,
    max: 20,
    step: 1,
};

pub const HEADSET_ENHANCEMENT_LEVEL: crate::device::Range = crate::device::Range {
    min: 10,
    max: 100,
    step: 1,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SavedPlaybackEnhancement {
    BassBoost,
    SoundNormalisation,
    VoiceClarity,
}

impl SavedPlaybackEnhancement {
    pub const ALL: [Self; 3] = [
        Self::BassBoost,
        Self::SoundNormalisation,
        Self::VoiceClarity,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::BassBoost => "Bass boost",
            Self::SoundNormalisation => "Sound normalisation",
            Self::VoiceClarity => "Voice clarity",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedAudioLevel {
    pub enabled: bool,
    pub level: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedHeadsetEnhancements {
    pub bass_boost: SavedAudioLevel,
    pub sound_normalisation: SavedAudioLevel,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_clarity: Option<SavedAudioLevel>,
}

impl SavedHeadsetEnhancements {
    // Both Barracuda 2.4 stock exports omit this field. Their current renderer
    // uses this initial value until its first profile-storage update.
    const VOICE_CLARITY_INITIAL: SavedAudioLevel = SavedAudioLevel {
        enabled: false,
        level: 10,
    };

    pub fn setting(&self, effect: SavedPlaybackEnhancement) -> SavedAudioLevel {
        match effect {
            SavedPlaybackEnhancement::BassBoost => self.bass_boost,
            SavedPlaybackEnhancement::SoundNormalisation => self.sound_normalisation,
            SavedPlaybackEnhancement::VoiceClarity => {
                self.voice_clarity.unwrap_or(Self::VOICE_CLARITY_INITIAL)
            }
        }
    }

    fn setting_mut(&mut self, effect: SavedPlaybackEnhancement) -> &mut SavedAudioLevel {
        match effect {
            SavedPlaybackEnhancement::BassBoost => &mut self.bass_boost,
            SavedPlaybackEnhancement::SoundNormalisation => &mut self.sound_normalisation,
            SavedPlaybackEnhancement::VoiceClarity => self
                .voice_clarity
                .get_or_insert(Self::VOICE_CLARITY_INITIAL),
        }
    }

    pub fn set_enabled(
        &mut self,
        model: SavedHeadsetModel,
        effect: SavedPlaybackEnhancement,
        enabled: bool,
    ) {
        if enabled && model.enhancements_exclusive() {
            for other in SavedPlaybackEnhancement::ALL {
                self.setting_mut(other).enabled = other == effect;
            }
        } else {
            self.setting_mut(effect).enabled = enabled;
        }
    }

    pub fn set_level(&mut self, effect: SavedPlaybackEnhancement, level: u16) -> bool {
        if !self.setting(effect).enabled || !HEADSET_ENHANCEMENT_LEVEL.contains(level) {
            return false;
        }
        self.setting_mut(effect).level = level;
        true
    }

    fn validate(&self, model: SavedHeadsetModel) -> bool {
        let settings = SavedPlaybackEnhancement::ALL.map(|effect| self.setting(effect));
        (self.voice_clarity.is_some() || model.may_omit_saved_voice_clarity())
            && settings
                .iter()
                .all(|setting| HEADSET_ENHANCEMENT_LEVEL.contains(setting.level))
            && (!model.enhancements_exclusive()
                || settings.iter().filter(|setting| setting.enabled).count() <= 1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SavedMicrophoneControl {
    Volume,
    Sidetone,
    VolumeNormalisation,
    VoiceClarity,
    NoiseReduction,
    Sensitivity,
}

impl SavedMicrophoneControl {
    const INDEPENDENT: [Self; 4] = [
        Self::Sidetone,
        Self::VolumeNormalisation,
        Self::VoiceClarity,
        Self::NoiseReduction,
    ];
    const EXCLUSIVE: [Self; 4] = [
        Self::VolumeNormalisation,
        Self::VoiceClarity,
        Self::NoiseReduction,
        Self::Sensitivity,
    ];

    const LEGACY_BARRACUDA: [Self; 3] = [Self::Volume, Self::Sidetone, Self::NoiseReduction];
    const BARRACUDA_X_CHROMA: [Self; 2] = [Self::Volume, Self::Sidetone];
    const BARRACUDA_V2_PRO: [Self; 4] = [
        Self::Sidetone,
        Self::VolumeNormalisation,
        Self::VoiceClarity,
        Self::Sensitivity,
    ];

    pub const fn choices(model: SavedHeadsetModel) -> &'static [Self] {
        if matches!(model, SavedHeadsetModel::BarracudaXChroma) {
            &Self::BARRACUDA_X_CHROMA
        } else if model.supports_saved_microphone_volume() {
            &Self::LEGACY_BARRACUDA
        } else if matches!(model, SavedHeadsetModel::BarracudaV2Pro) {
            &Self::BARRACUDA_V2_PRO
        } else if model.microphone_enhancements_exclusive() {
            &Self::EXCLUSIVE
        } else {
            &Self::INDEPENDENT
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Volume => "Microphone volume",
            Self::Sidetone => "Sidetone",
            Self::VolumeNormalisation => "Volume normalisation",
            Self::VoiceClarity => "Voice clarity",
            Self::NoiseReduction => "Ambient noise reduction",
            Self::Sensitivity => "Microphone sensitivity",
        }
    }

    pub const fn range(self, model: SavedHeadsetModel) -> crate::device::Range {
        match self {
            Self::Volume => crate::device::Range {
                min: 0,
                max: 100,
                step: 1,
            },
            Self::Sidetone => crate::device::Range {
                min: 0,
                max: if matches!(model, SavedHeadsetModel::BarracudaV2Pro) {
                    15
                } else {
                    100
                },
                step: 1,
            },
            Self::Sensitivity => crate::device::Range {
                min: 1,
                max: 5,
                step: 1,
            },
            Self::NoiseReduction if model.microphone_noise_reduction_has_discrete_levels() => {
                crate::device::Range {
                    min: 50,
                    max: 100,
                    step: 50,
                }
            }
            _ => HEADSET_ENHANCEMENT_LEVEL,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedMicrophoneSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<SavedAudioLevel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sidetone: Option<SavedAudioLevel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume_normalisation: Option<SavedAudioLevel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_clarity: Option<SavedAudioLevel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noise_reduction: Option<SavedAudioLevel>,
    // Legacy Barracuda profile restoration accepts both names. The original
    // editor writes micAmbientNoiseReduction and leaves ambientNoiseReduction intact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legacy_noise_reduction: Option<SavedAudioLevel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sensitivity: Option<SavedAudioLevel>,
}

impl SavedMicrophoneSettings {
    pub fn setting(&self, control: SavedMicrophoneControl) -> Option<SavedAudioLevel> {
        match control {
            SavedMicrophoneControl::Volume => self.volume,
            SavedMicrophoneControl::Sidetone => self.sidetone,
            SavedMicrophoneControl::VolumeNormalisation => self.volume_normalisation,
            SavedMicrophoneControl::VoiceClarity => self.voice_clarity,
            SavedMicrophoneControl::NoiseReduction => {
                self.noise_reduction.or(self.legacy_noise_reduction)
            }
            SavedMicrophoneControl::Sensitivity => self.sensitivity,
        }
    }

    fn setting_mut(&mut self, control: SavedMicrophoneControl) -> Option<&mut SavedAudioLevel> {
        match control {
            SavedMicrophoneControl::Volume => self.volume.as_mut(),
            SavedMicrophoneControl::Sidetone => self.sidetone.as_mut(),
            SavedMicrophoneControl::VolumeNormalisation => self.volume_normalisation.as_mut(),
            SavedMicrophoneControl::VoiceClarity => self.voice_clarity.as_mut(),
            SavedMicrophoneControl::NoiseReduction => {
                if self.noise_reduction.is_none() {
                    self.noise_reduction = self.legacy_noise_reduction;
                }
                self.noise_reduction.as_mut()
            }
            SavedMicrophoneControl::Sensitivity => self.sensitivity.as_mut(),
        }
    }

    pub fn control_editable(&self, control: SavedMicrophoneControl) -> bool {
        control != SavedMicrophoneControl::Sidetone
            || self.volume.is_none_or(|volume| volume.enabled)
    }

    pub fn set_enabled(
        &mut self,
        model: SavedHeadsetModel,
        control: SavedMicrophoneControl,
        enabled: bool,
    ) {
        if !SavedMicrophoneControl::choices(model).contains(&control)
            || self.setting(control).is_none()
            || !self.control_editable(control)
        {
            return;
        }
        if enabled
            && model.microphone_enhancements_exclusive()
            && control != SavedMicrophoneControl::Sidetone
        {
            for &other in SavedMicrophoneControl::choices(model)
                .iter()
                .filter(|&&other| other != SavedMicrophoneControl::Sidetone)
            {
                if let Some(setting) = self.setting_mut(other) {
                    setting.enabled = other == control;
                }
            }
        } else if let Some(setting) = self.setting_mut(control) {
            setting.enabled = enabled;
        }
    }

    pub fn set_level(
        &mut self,
        model: SavedHeadsetModel,
        control: SavedMicrophoneControl,
        level: u16,
    ) -> bool {
        if !SavedMicrophoneControl::choices(model).contains(&control)
            || !self.control_editable(control)
        {
            return false;
        }
        if !self.setting(control).is_some_and(|setting| setting.enabled)
            || !control.range(model).contains(level)
        {
            return false;
        }
        let Some(setting) = self.setting_mut(control) else {
            return false;
        };
        setting.level = level;
        if control == SavedMicrophoneControl::Sidetone {
            setting.enabled = level > 0;
        }
        true
    }

    fn validate(&self, model: SavedHeadsetModel) -> bool {
        let exclusive = model.microphone_enhancements_exclusive();
        let volume_support = model.supports_saved_microphone_volume();
        if self.volume.is_some() != volume_support
            || self.volume_normalisation.is_some() == volume_support
            || self.voice_clarity.is_some() == volume_support
            || (!volume_support
                && (self.noise_reduction.is_none() || self.legacy_noise_reduction.is_some()))
            || self.sensitivity.is_some() != exclusive
            || self.sidetone.is_some() != model.supports_saved_sidetone()
        {
            return false;
        }
        if model == SavedHeadsetModel::BarracudaXChroma
            && (self.noise_reduction.is_some() || self.legacy_noise_reduction.is_some())
        {
            return false;
        }
        if volume_support
            && [self.noise_reduction, self.legacy_noise_reduction]
                .into_iter()
                .flatten()
                .any(|setting| !HEADSET_ENHANCEMENT_LEVEL.contains(setting.level))
        {
            return false;
        }
        let mut enabled = 0;
        for &control in SavedMicrophoneControl::choices(model) {
            let Some(setting) = self.setting(control) else {
                if volume_support && control == SavedMicrophoneControl::NoiseReduction {
                    continue;
                }
                return false;
            };
            if !(volume_support && control == SavedMicrophoneControl::NoiseReduction
                || control.range(model).contains(setting.level))
            {
                return false;
            }
            if control != SavedMicrophoneControl::Sidetone {
                enabled += usize::from(setting.enabled);
            }
        }
        !exclusive || enabled <= 1
    }
}

/// The saved microphone editor uses these preset names. Actual firmware DSP
/// frequencies require separate device-level validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SavedMicrophoneEqMode {
    Default,
    MicBoost,
    Broadcast,
    Conference,
    Custom,
}

impl SavedMicrophoneEqMode {
    const EDITABLE: [Self; 5] = [
        Self::Default,
        Self::MicBoost,
        Self::Broadcast,
        Self::Conference,
        Self::Custom,
    ];
    const PRESETS: [Self; 3] = [Self::MicBoost, Self::Broadcast, Self::Conference];

    pub const fn choices(model: SavedHeadsetModel) -> &'static [Self] {
        match model {
            SavedHeadsetModel::KrakenV4 => &Self::PRESETS,
            SavedHeadsetModel::BlackSharkV2Pro2020
            | SavedHeadsetModel::BlackSharkV2Pro2023
            | SavedHeadsetModel::BlackSharkV2HyperSpeed
            | SavedHeadsetModel::KrakenV3Pro
            | SavedHeadsetModel::KrakenV3HyperSense
            | SavedHeadsetModel::KrakenV3
            | SavedHeadsetModel::KrakenKittyV2Pro
            | SavedHeadsetModel::BarracudaPro
            | SavedHeadsetModel::Barracuda24
            | SavedHeadsetModel::BarracudaPro1411
            | SavedHeadsetModel::Barracuda24Variant1412 => &Self::EDITABLE,
            _ => &[],
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::MicBoost => "Mic boost",
            Self::Broadcast => "Broadcast",
            Self::Conference => "Conference",
            Self::Custom => "Custom",
        }
    }

    fn preset(self, model: SavedHeadsetModel) -> Option<[i8; 10]> {
        use SavedHeadsetModel::*;
        if !Self::choices(model).contains(&self) {
            return None;
        }
        Some(match (model, self) {
            (_, Self::Default | Self::Custom) => [0; 10],
            (BlackSharkV2HyperSpeed, Self::MicBoost) => [2, 4, 6, 7, 7, 7, 7, 6, 4, 2],
            (
                KrakenV3Pro
                | KrakenV3HyperSense
                | KrakenV3
                | BlackSharkV2Pro2020
                | BlackSharkV2Pro2023
                | BarracudaPro
                | Barracuda24
                | BarracudaPro1411
                | Barracuda24Variant1412,
                Self::MicBoost,
            ) => [0, 2, 3, 4, 5, 5, 5, 4, 3, 1],
            (KrakenKittyV2Pro, Self::MicBoost) => [0, 3, 5, 5, 5, 5, 5, 5, 4, 3],
            (KrakenV4, Self::MicBoost) => [1, 2, 2, 3, 3, 3, 3, 3, 2, 1],
            (
                BlackSharkV2HyperSpeed
                | KrakenV3Pro
                | KrakenV3HyperSense
                | KrakenV3
                | BlackSharkV2Pro2020
                | BlackSharkV2Pro2023
                | Barracuda24
                | Barracuda24Variant1412,
                Self::Broadcast,
            ) => [4, 4, 4, 3, -2, -7, -4, -2, -3, -5],
            (BarracudaPro | BarracudaPro1411, Self::Broadcast) => {
                [4, 4, 4, 3, -2, -5, -4, -2, -3, -5]
            }
            (KrakenKittyV2Pro, Self::Broadcast) => [4, 4, 4, 0, 0, 0, 0, 2, 2, 2],
            (KrakenV4, Self::Broadcast) => [2, 1, 0, -2, -2, -2, -1, 0, 0, 0],
            (BlackSharkV2HyperSpeed, Self::Conference) => [-8, -6, -5, -3, -1, 1, 3, 2, 1, 0],
            (
                KrakenV3Pro
                | KrakenV3HyperSense
                | KrakenV3
                | BlackSharkV2Pro2020
                | BlackSharkV2Pro2023
                | Barracuda24
                | Barracuda24Variant1412,
                Self::Conference,
            ) => [-8, -7, -5, -3, -1, 1, 3, 2, 1, 0],
            (BarracudaPro | BarracudaPro1411, Self::Conference) => {
                [-5, -5, -5, -3, -1, 1, 3, 2, 1, 0]
            }
            (KrakenKittyV2Pro, Self::Conference) => [-5, -2, 2, 2, 2, 2, 2, -3, -5, -5],
            (KrakenV4, Self::Conference) => [-6, -4, -2, 0, 1, 2, 2, 2, 2, 1],
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedMicrophoneEqualizer {
    pub selected_mode: SavedMicrophoneEqMode,
    pub custom_db: Option<[i8; 10]>,
    pub current_db: Option<[i8; 10]>,
}

impl SavedMicrophoneEqualizer {
    pub fn gains(&self, model: SavedHeadsetModel) -> Option<[i8; 10]> {
        if !SavedMicrophoneEqMode::choices(model).contains(&self.selected_mode) {
            return None;
        }
        if self.selected_mode == SavedMicrophoneEqMode::Custom {
            Some(self.custom_db.unwrap_or([0; 10]))
        } else {
            self.selected_mode.preset(model)
        }
    }

    pub fn select_mode(&mut self, model: SavedHeadsetModel, mode: SavedMicrophoneEqMode) -> bool {
        if !SavedMicrophoneEqMode::choices(model).contains(&mode) {
            return false;
        }
        self.selected_mode = mode;
        if mode == SavedMicrophoneEqMode::Custom {
            self.custom_db.get_or_insert([0; 10]);
        }
        true
    }

    pub fn set_gains(&mut self, model: SavedHeadsetModel, gains: [i8; 10]) -> bool {
        if !SavedMicrophoneEqMode::choices(model).contains(&SavedMicrophoneEqMode::Custom)
            || !valid_microphone_gains(model, &gains)
        {
            return false;
        }
        self.selected_mode = SavedMicrophoneEqMode::Custom;
        self.custom_db = Some(gains);
        true
    }

    pub fn reset(&mut self, model: SavedHeadsetModel) -> bool {
        self.set_gains(model, [0; 10])
    }

    fn validate(&self, model: SavedHeadsetModel) -> bool {
        SavedMicrophoneEqMode::choices(model).contains(&self.selected_mode)
            && self
                .custom_db
                .as_ref()
                .is_none_or(|gains| valid_microphone_gains(model, gains))
            && self
                .current_db
                .as_ref()
                .is_none_or(|gains| valid_microphone_gains(model, gains))
    }

    fn permits_edit(&self, edited: &Self, model: SavedHeadsetModel) -> bool {
        self.current_db == edited.current_db
            && (model != SavedHeadsetModel::KrakenV4 || self.custom_db == edited.custom_db)
            && edited.validate(model)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SavedSpatialAudioMode {
    Auto,
    Manual,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportedHeadsetProfile {
    pub model: SavedHeadsetModel,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_chat_balance: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spatial_audio: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spatial_audio_mode: Option<SavedSpatialAudioMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subwoofer: Option<SavedAudioLevel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub center_focus: Option<SavedAudioLevel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playback_equalizer: Option<SavedHeadsetEqualizer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playback_enhancements: Option<SavedHeadsetEnhancements>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub microphone: Option<SavedMicrophoneSettings>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub microphone_equalizer: Option<SavedMicrophoneEqualizer>,
}

/// The native controls for the measured Leviathan V2 48 kHz stereo path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeviathanStereoIntent {
    pub product_id: u16,
    pub gains: EqualizerGains,
    pub dialogue_level: Option<u8>,
}

/// The selected saved curve for the measured BlackShark software playback EQ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlackSharkEqualizerIntent {
    pub product_id: u16,
    pub gains: EqualizerGains,
}

fn native_thx_v3_gains(preset: &SavedHeadsetEqPreset) -> Result<EqualizerGains, WorkspaceError> {
    let mut native = [0.0; EQUALIZER_BANDS];
    for (bands, gain) in native[1..]
        .as_chunks_mut::<3>()
        .0
        .iter_mut()
        .zip(preset.current_db)
    {
        bands.fill(f32::from(gain));
    }
    EqualizerGains::try_from(native).map_err(WorkspaceError::Invalid)
}

impl ImportedHeadsetProfile {
    /// Resolve the selected ten-band curve through the measured THX v3 adapter.
    /// The resulting intent configures the selected Linux software playback EQ.
    pub fn blackshark_equalizer_intent(&self) -> Result<BlackSharkEqualizerIntent, WorkspaceError> {
        let product_id = self.model.blackshark_usb_product_id().ok_or_else(|| {
            WorkspaceError::Invalid(
                "This saved product has no verified BlackShark playback equaliser".into(),
            )
        })?;
        self.validate()?;
        let preset = self
            .playback_equalizer
            .as_ref()
            .and_then(SavedHeadsetEqualizer::selected_preset)
            .ok_or_else(|| WorkspaceError::Invalid("Select a saved playback preset".into()))?;
        Ok(BlackSharkEqualizerIntent {
            product_id,
            gains: native_thx_v3_gains(preset)?,
        })
    }

    /// Resolve the selected saved Standard preset and centre-focus selection.
    /// The reference THX v3 ten-band adapter leaves the first native band at zero
    /// and copies each saved dB target into the next three native bands.
    pub fn leviathan_stereo_intent(&self) -> Result<LeviathanStereoIntent, WorkspaceError> {
        let product_id = self.model.leviathan_usb_product_id().ok_or_else(|| {
            WorkspaceError::Invalid(
                "This saved product has no verified Leviathan stereo route".into(),
            )
        })?;
        self.validate()?;
        if self.spatial_audio != Some(false) {
            return Err(WorkspaceError::Invalid(
                "Disable spatial audio to apply the verified stereo route".into(),
            ));
        }
        let equalizer = self
            .playback_equalizer
            .as_ref()
            .filter(|eq| eq.selected_mode == SavedHeadsetEqMode::Standard)
            .ok_or_else(|| {
                WorkspaceError::Invalid("A saved Standard playback equaliser is required".into())
            })?;
        let preset = equalizer
            .selected_preset()
            .ok_or_else(|| WorkspaceError::Invalid("Select a saved playback preset".into()))?;
        let gains = native_thx_v3_gains(preset)?;
        let dialogue_level = self
            .center_focus
            .filter(|value| value.enabled)
            .map(|value| value.level as u8);
        Ok(LeviathanStereoIntent {
            product_id,
            gains,
            dialogue_level,
        })
    }

    pub fn center_focus_enabled(&self) -> bool {
        self.center_focus.is_some_and(|setting| setting.enabled)
    }

    pub fn set_center_focus(&mut self, enabled: bool) -> bool {
        if !self.model.supports_saved_center_focus() {
            return false;
        }
        self.center_focus = Some(SavedAudioLevel {
            enabled,
            level: 100,
        });
        true
    }

    pub fn set_subwoofer_level(&mut self, level: u16) -> bool {
        if !self
            .model
            .subwoofer_level_range()
            .is_some_and(|range| range.contains(level))
        {
            return false;
        }
        let Some(subwoofer) = self.subwoofer.as_mut() else {
            return false;
        };
        *subwoofer = SavedAudioLevel {
            enabled: true,
            level,
        };
        true
    }

    /// For models whose renderer reapplies the Standard EQ on spatial enable,
    /// save the coupled spatial and equaliser edits together.
    pub fn set_spatial_audio(&mut self, enabled: bool) -> bool {
        let Some(previous) = self.spatial_audio else {
            return false;
        };
        if previous == enabled {
            return true;
        }
        if self.model.reapplies_standard_on_spatial_enable() && enabled {
            let Some(equalizer) = self.playback_equalizer.as_mut() else {
                return false;
            };
            if !equalizer.reapply_standard_preset(self.model) {
                return false;
            }
        }
        self.spatial_audio = Some(enabled);
        true
    }

    fn permits_playback_edit(&self, edited: &Self) -> bool {
        match (&self.playback_equalizer, &edited.playback_equalizer) {
            (Some(before), Some(after)) => {
                let direct_edit = before.permits_edit(after, self.model);
                if !self.model.reapplies_standard_on_spatial_enable()
                    || self.spatial_audio.is_none()
                {
                    return direct_edit;
                }
                let mut reapplied = before.clone();
                let standard_mode = reapplied.reapply_standard_preset(self.model)
                    && reapplied.permits_edit(after, self.model);
                if self.spatial_audio == Some(false) && edited.spatial_audio == Some(true) {
                    standard_mode
                } else {
                    // A draft can contain an enable and disable cycle before saving.
                    direct_edit || standard_mode
                }
            }
            (None, None) => true,
            _ => false,
        }
    }

    pub(super) fn validate(&self) -> Result<(), WorkspaceError> {
        if self.game_chat_balance.is_some_and(|balance| {
            !self.model.supports_saved_game_chat_balance()
                || !HEADSET_GAME_CHAT_BALANCE.contains(balance)
        }) {
            return Err(WorkspaceError::Invalid(
                "Invalid saved game/chat balance".into(),
            ));
        }
        if self.spatial_audio_mode.is_some()
            && (self.spatial_audio.is_none() || !self.model.retains_saved_spatial_mode())
        {
            return Err(WorkspaceError::Invalid(
                "Invalid stored spatial audio mode".into(),
            ));
        }
        if self.spatial_audio.is_some() && !self.model.supports_saved_spatial_audio() {
            return Err(WorkspaceError::Invalid(
                "Invalid saved spatial audio setting".into(),
            ));
        }
        if self
            .center_focus
            .is_some_and(|setting| !self.model.supports_saved_center_focus() || setting.level > 100)
        {
            return Err(WorkspaceError::Invalid(
                "Invalid saved centre focus setting".into(),
            ));
        }
        if self.subwoofer.is_some_and(|settings| {
            !self
                .model
                .subwoofer_level_range()
                .is_some_and(|range| range.contains(settings.level))
        }) {
            return Err(WorkspaceError::Invalid(
                "Invalid saved subwoofer setting".into(),
            ));
        }
        if self.playback_equalizer.is_some() != self.model.supports_saved_playback_equalizer()
            || self
                .playback_equalizer
                .as_ref()
                .is_some_and(|equalizer| !equalizer.validate(self.model))
        {
            return Err(WorkspaceError::Invalid(
                "Invalid imported headset equaliser".into(),
            ));
        }
        if self.model == SavedHeadsetModel::BarracudaXChroma {
            if self.microphone.is_none() {
                return Err(WorkspaceError::Invalid(
                    "Missing saved headset microphone settings".into(),
                ));
            }
        } else if !self.model.supports_saved_playback_equalizer()
            && self.playback_enhancements.is_none()
        {
            return Err(WorkspaceError::Invalid(
                "Invalid saved headset capabilities".into(),
            ));
        }
        if self.playback_enhancements.as_ref().is_some_and(|settings| {
            !self.model.supports_saved_playback_enhancements() || !settings.validate(self.model)
        }) {
            return Err(WorkspaceError::Invalid(
                "Invalid imported headset playback enhancements".into(),
            ));
        }
        if self.microphone.as_ref().is_some_and(|settings| {
            !self.model.supports_saved_microphone_enhancements() || !settings.validate(self.model)
        }) {
            return Err(WorkspaceError::Invalid(
                "Invalid imported headset microphone settings".into(),
            ));
        }
        if self
            .microphone_equalizer
            .as_ref()
            .is_some_and(|settings| !settings.validate(self.model))
        {
            return Err(WorkspaceError::Invalid(
                "Invalid imported microphone equaliser".into(),
            ));
        }
        Ok(())
    }

    pub(super) fn permits_edit(&self, edited: &Self) -> bool {
        self.model == edited.model
            && self.game_chat_balance.is_some() == edited.game_chat_balance.is_some()
            && self.spatial_audio.is_some() == edited.spatial_audio.is_some()
            && self.spatial_audio_mode == edited.spatial_audio_mode
            && (self.center_focus == edited.center_focus
                || (self.model.supports_saved_center_focus()
                    && edited
                        .center_focus
                        .is_some_and(|setting| setting.level == 100)))
            && match (self.subwoofer, edited.subwoofer) {
                (Some(before), Some(after)) => before == after || after.enabled,
                (None, None) => true,
                _ => false,
            }
            && match (&self.playback_enhancements, &edited.playback_enhancements) {
                (Some(before), Some(after)) => {
                    before.voice_clarity.is_none() || after.voice_clarity.is_some()
                }
                (None, None) => true,
                _ => false,
            }
            && match (&self.microphone, &edited.microphone) {
                (Some(before), Some(after)) if self.model == SavedHeadsetModel::BarracudaV2Pro => {
                    before.noise_reduction == after.noise_reduction
                }
                (Some(before), Some(after)) if self.model.supports_saved_microphone_volume() => {
                    before.legacy_noise_reduction == after.legacy_noise_reduction
                        && (before.noise_reduction.is_none() || after.noise_reduction.is_some())
                }
                (Some(_), Some(_)) | (None, None) => true,
                _ => false,
            }
            && match (&self.microphone_equalizer, &edited.microphone_equalizer) {
                (Some(before), Some(after)) => before.permits_edit(after, self.model),
                (None, None) => true,
                _ => false,
            }
            && self.permits_playback_edit(edited)
            && edited.validate().is_ok()
    }
}

/// Mapped settings from the stock exports produced by the isolated reference
/// product writers. The bundled data contains only Razinux's saved settings.
fn measured_stock_profiles() -> &'static [ImportedHeadsetProfile] {
    static PROFILES: std::sync::OnceLock<Vec<ImportedHeadsetProfile>> = std::sync::OnceLock::new();
    PROFILES.get_or_init(|| {
        serde_json::from_str(include_str!("headset_stock_profiles.json"))
            .expect("embedded measured audio profiles are valid")
    })
}

impl SavedHeadsetModel {
    /// Devices with a complete measured stock export for their mapped settings.
    pub fn measured_stock_models() -> impl Iterator<Item = Self> {
        measured_stock_profiles()
            .iter()
            .map(|profile| profile.model)
    }
}

impl ProfileBundle {
    /// Create an unbound profile without a Synapse file or a connected device.
    pub fn headset_default_profile(name: String, model: SavedHeadsetModel) -> Option<Self> {
        let settings = measured_stock_profiles()
            .iter()
            .find(|profile| profile.model == model)?;
        Some(Self::unbound_headset(name, settings.clone()))
    }

    pub(crate) fn unbound_headset(name: String, headset: ImportedHeadsetProfile) -> Self {
        let mut bundle = Self::empty(name);
        bundle
            .profile
            .imported_headsets
            .insert(DeviceId::new_v4(), headset);
        bundle
    }
}
