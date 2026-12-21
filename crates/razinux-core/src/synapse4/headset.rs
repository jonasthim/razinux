use super::{Record, Synapse4File, naga::invalid};
use crate::workspace::{
    HEADSET_EQ_FREQUENCIES_HZ, ImportedHeadsetProfile, ProfileBundle, SavedAudioLevel,
    SavedHeadsetEnhancements, SavedHeadsetEqBank, SavedHeadsetEqMode, SavedHeadsetEqPreset,
    SavedHeadsetEqualizer, SavedHeadsetModel, SavedMicrophoneEqMode, SavedMicrophoneEqualizer,
    SavedMicrophoneSettings,
};
use serde::Deserialize;
use std::io;

/// The saved audio configuration is independent of the live 31-band host DSP route.
impl Synapse4File {
    pub fn draft_headset_profile(&self, index: usize) -> io::Result<ProfileBundle> {
        let model = SavedHeadsetModel::from_product(self.product_id)
            .filter(|_| self.category == "AUDIO")
            .ok_or_else(|| invalid("Expected a supported headset profile"))?;
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        let playback_equalizer = Equalizer::deserialize(&payload["audioEqualizer"])
            .map_err(invalid)?
            .into_saved()?;
        let playback_enhancements = if model.supports_saved_audio_enhancements() {
            match (
                payload.get("bassBoost"),
                payload.get("soundNormalization"),
                payload.get("voiceClarity"),
            ) {
                (Some(bass), Some(normalisation), Some(voice)) => Some(SavedHeadsetEnhancements {
                    bass_boost: Enhancement::deserialize(bass)
                        .map_err(invalid)?
                        .into_saved(),
                    sound_normalisation: Enhancement::deserialize(normalisation)
                        .map_err(invalid)?
                        .into_saved(),
                    voice_clarity: Enhancement::deserialize(voice)
                        .map_err(invalid)?
                        .into_saved(),
                }),
                (None, None, None) => None,
                _ => return Err(invalid("Incomplete saved playback enhancements")),
            }
        } else {
            None
        };
        let microphone = if model.supports_saved_audio_enhancements() {
            match (
                payload.get("micSideTone"),
                payload.get("micVolumeNormalization"),
                payload.get("micVoiceClarity"),
                payload
                    .get("ambientNoiseReduction")
                    .or_else(|| payload.get("micAmbientNoiseReduction")),
            ) {
                (Some(sidetone), Some(normalisation), Some(voice), Some(noise)) => {
                    Some(SavedMicrophoneSettings {
                        sidetone: Enhancement::deserialize(sidetone)
                            .map_err(invalid)?
                            .into_saved(),
                        volume_normalisation: Enhancement::deserialize(normalisation)
                            .map_err(invalid)?
                            .into_saved(),
                        voice_clarity: Enhancement::deserialize(voice)
                            .map_err(invalid)?
                            .into_saved(),
                        noise_reduction: Enhancement::deserialize(noise)
                            .map_err(invalid)?
                            .into_saved(),
                    })
                }
                _ => None,
            }
        } else {
            None
        };
        let microphone_equalizer = model
            .supports_saved_audio_enhancements()
            .then(|| payload.get("micEqualizer"))
            .flatten()
            .and_then(|value| MicrophoneEqualizer::deserialize(value).ok())
            .and_then(|eq| eq.into_saved(model));
        let bundle = ProfileBundle::unbound_headset(
            name.clone(),
            ImportedHeadsetProfile {
                model,
                playback_equalizer,
                playback_enhancements,
                microphone,
                microphone_equalizer,
            },
        );
        bundle.validate().map_err(invalid)?;
        Ok(bundle)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Equalizer {
    selected_mode: SavedHeadsetEqMode,
    presets: Presets,
    current_frequency_data: Option<[i8; 10]>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Presets {
    selected_preset: Selection,
    standard: Vec<Preset>,
    esports: Option<Vec<Preset>>,
}

#[derive(Deserialize)]
struct Selection {
    standard: String,
    esports: Option<String>,
}

#[derive(Deserialize)]
struct Preset {
    name: String,
    default: [i8; 10],
    current: [i8; 10],
}

impl Equalizer {
    fn into_saved(self) -> io::Result<SavedHeadsetEqualizer> {
        let bank = |selected: String, presets: Vec<Preset>| SavedHeadsetEqBank {
            selected,
            presets: presets
                .into_iter()
                .map(|preset| SavedHeadsetEqPreset {
                    name: preset.name,
                    default_db: preset.default,
                    current_db: preset.current,
                })
                .collect(),
        };
        let esports = match (self.presets.selected_preset.esports, self.presets.esports) {
            (Some(selected), Some(presets)) => Some(bank(selected, presets)),
            (None, None) => None,
            _ => return Err(invalid("Incomplete saved esports equaliser bank")),
        };
        Ok(SavedHeadsetEqualizer {
            selected_mode: self.selected_mode,
            standard: bank(self.presets.selected_preset.standard, self.presets.standard),
            esports,
            current_frequency_data_db: self.current_frequency_data,
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Enhancement {
    is_enabled: bool,
    value: u16,
}

impl Enhancement {
    fn into_saved(self) -> SavedAudioLevel {
        SavedAudioLevel {
            enabled: self.is_enabled,
            level: self.value,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MicrophoneEqualizer {
    mode: SavedMicrophoneEqMode,
    custom_bands: Vec<MicrophoneBand>,
    #[serde(default)]
    current_bands: Vec<MicrophoneBand>,
}

#[derive(Deserialize)]
struct MicrophoneBand {
    frequency: u16,
    decibel: i8,
}

impl MicrophoneEqualizer {
    fn into_saved(self, model: SavedHeadsetModel) -> Option<SavedMicrophoneEqualizer> {
        fn bands(rows: Vec<MicrophoneBand>) -> Option<Option<[i8; 10]>> {
            if rows.is_empty() {
                return Some(None);
            }
            if rows.len() != 10 {
                return None;
            }
            let mut gains = [0; 10];
            for (index, row) in rows.into_iter().enumerate() {
                if row.frequency != HEADSET_EQ_FREQUENCIES_HZ[index]
                    || !crate::workspace::HEADSET_EQ_GAIN_DB.contains(&row.decibel)
                {
                    return None;
                }
                gains[index] = row.decibel;
            }
            Some(Some(gains))
        }
        if !SavedMicrophoneEqMode::choices(model).contains(&self.mode) {
            return None;
        }
        Some(SavedMicrophoneEqualizer {
            selected_mode: self.mode,
            custom_db: bands(self.custom_bands)?,
            current_db: bands(self.current_bands)?,
        })
    }
}
