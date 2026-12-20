//! Saved playback equaliser values recovered from the product profile writers.
//! These profiles do not identify or configure a physical audio endpoint.
use super::{ProfileBundle, WorkspaceError};
use crate::device::DeviceId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const HEADSET_EQ_FREQUENCIES_HZ: [u16; 10] =
    [31, 63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
const HEADSET_EQ_GAIN_DB: std::ops::RangeInclusive<i8> = -12..=12;
const STANDARD_PRESETS: [&str; 4] = ["game", "movie", "music", "custom"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SavedHeadsetModel {
    BlackSharkV2HyperSpeed,
    KrakenV3Pro,
    KrakenV4,
}

impl SavedHeadsetModel {
    pub fn from_product(product: u32) -> Option<Self> {
        match product {
            1390 => Some(Self::BlackSharkV2HyperSpeed),
            1325 => Some(Self::KrakenV3Pro),
            1387 => Some(Self::KrakenV4),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::BlackSharkV2HyperSpeed => "Razer BlackShark V2 HyperSpeed",
            Self::KrakenV3Pro => "Razer Kraken V3 Pro",
            Self::KrakenV4 => "Razer Kraken V4",
        }
    }

    fn esports_presets(self) -> Option<[&'static str; 5]> {
        let fortnite = match self {
            Self::BlackSharkV2HyperSpeed => "fortnite",
            Self::KrakenV3Pro => "fornite",
            Self::KrakenV4 => return None,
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
    fn validate(&self, expected: &[&str]) -> bool {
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
            && self
                .presets
                .iter()
                .all(|preset| valid_gains(&preset.default_db) && valid_gains(&preset.current_db))
    }

    fn selected_preset(&self) -> Option<&SavedHeadsetEqPreset> {
        self.presets
            .iter()
            .find(|preset| preset.name == self.selected)
    }
}

fn valid_gains(gains: &[i8; 10]) -> bool {
    gains.iter().all(|gain| HEADSET_EQ_GAIN_DB.contains(gain))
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
    pub fn selected_preset(&self) -> Option<&SavedHeadsetEqPreset> {
        match self.selected_mode {
            SavedHeadsetEqMode::Standard => self.standard.selected_preset(),
            SavedHeadsetEqMode::Esports => self.esports.as_ref()?.selected_preset(),
        }
    }

    fn validate(&self, model: SavedHeadsetModel) -> bool {
        self.standard.validate(&STANDARD_PRESETS)
            && match (&self.esports, model.esports_presets()) {
                (Some(bank), Some(expected)) => bank.validate(&expected),
                (None, None) => self.selected_mode == SavedHeadsetEqMode::Standard,
                _ => false,
            }
            && self.selected_preset().is_some()
            && self
                .current_frequency_data_db
                .as_ref()
                .is_none_or(valid_gains)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportedHeadsetProfile {
    pub model: SavedHeadsetModel,
    pub playback_equalizer: SavedHeadsetEqualizer,
}

impl ImportedHeadsetProfile {
    pub(super) fn validate(&self) -> Result<(), WorkspaceError> {
        if !self.playback_equalizer.validate(self.model) {
            return Err(WorkspaceError::Invalid(
                "Invalid imported headset equaliser".into(),
            ));
        }
        Ok(())
    }
}

impl ProfileBundle {
    pub(crate) fn unbound_headset(name: String, headset: ImportedHeadsetProfile) -> Self {
        let mut bundle = Self::empty(name);
        bundle
            .profile
            .imported_headsets
            .insert(DeviceId::new_v4(), headset);
        bundle
    }
}
