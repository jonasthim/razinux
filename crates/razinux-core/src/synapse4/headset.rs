use super::{Record, Synapse4File, naga::invalid};
use crate::workspace::{
    HEADSET_EQ_FREQUENCIES_HZ, ImportedHeadsetProfile, ProfileBundle, SavedAudioLevel,
    SavedHeadsetEnhancements, SavedHeadsetEqBank, SavedHeadsetEqMode, SavedHeadsetEqPreset,
    SavedHeadsetEqualizer, SavedHeadsetModel, SavedMicrophoneEqMode, SavedMicrophoneEqualizer,
    SavedMicrophoneSettings, SavedSpatialAudioMode,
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
        let game_chat_balance = if model.supports_saved_game_chat_balance() {
            payload
                .get("gameChatBalance")
                .map(GameChatBalance::deserialize)
                .transpose()
                .map_err(invalid)?
                .map(|balance| balance.balance_mode)
        } else {
            None
        };
        let spatial = if model.supports_saved_spatial_audio() {
            payload
                .get("thxSpatialAudio")
                .map(SpatialAudio::deserialize)
                .transpose()
                .map_err(invalid)?
        } else {
            None
        };
        let spatial_audio = spatial.as_ref().map(|settings| settings.is_enabled);
        let spatial_audio_mode = if model.retains_saved_spatial_mode() {
            spatial.and_then(|settings| settings.mode)
        } else {
            None
        };
        let center_focus = if model.supports_saved_center_focus() {
            payload
                .get("voiceClarity")
                .map(Enhancement::deserialize)
                .transpose()
                .map_err(invalid)?
                .map(Enhancement::into_saved)
        } else {
            None
        };
        let subwoofer = if model.subwoofer_level_range().is_some() {
            payload
                .get("subWoofer")
                .map(Subwoofer::deserialize)
                .transpose()
                .map_err(invalid)?
                .map(|setting| SavedAudioLevel {
                    enabled: setting.is_enabled,
                    level: setting.level,
                })
        } else {
            None
        };
        let playback_equalizer = if model.supports_saved_playback_equalizer() {
            Some(
                Equalizer::deserialize(&payload["audioEqualizer"])
                    .map_err(invalid)?
                    .into_saved()?,
            )
        } else {
            None
        };
        let playback_enhancements = if model.supports_saved_playback_enhancements() {
            match (
                payload.get("bassBoost"),
                payload.get("soundNormalization"),
                payload.get("voiceClarity"),
            ) {
                (Some(bass), Some(normalisation), voice)
                    if voice.is_some() || model.may_omit_saved_voice_clarity() =>
                {
                    Some(SavedHeadsetEnhancements {
                        bass_boost: Enhancement::deserialize(bass)
                            .map_err(invalid)?
                            .into_saved(),
                        sound_normalisation: Enhancement::deserialize(normalisation)
                            .map_err(invalid)?
                            .into_saved(),
                        voice_clarity: voice
                            .map(Enhancement::deserialize)
                            .transpose()
                            .map_err(invalid)?
                            .map(Enhancement::into_saved),
                    })
                }
                (None, None, None) => None,
                _ => return Err(invalid("Incomplete saved playback enhancements")),
            }
        } else {
            None
        };
        let exclusive = model.microphone_enhancements_exclusive();
        let extra = if exclusive {
            payload.get("micSensitivity")
        } else {
            payload.get("micSideTone")
        };
        let additional_sidetone = if exclusive && model.supports_saved_sidetone() {
            payload
                .get("micSideTone")
                .map(Enhancement::deserialize)
                .transpose()
                .map_err(invalid)?
                .map(Enhancement::into_saved)
        } else {
            None
        };
        let microphone = if model.supports_saved_microphone_volume() {
            match (payload.get("micVolume"), payload.get("micSideTone")) {
                (Some(volume), Some(sidetone)) => Some(SavedMicrophoneSettings {
                    volume: Some(
                        Enhancement::deserialize(volume)
                            .map_err(invalid)?
                            .into_saved(),
                    ),
                    sidetone: Some(
                        Enhancement::deserialize(sidetone)
                            .map_err(invalid)?
                            .into_saved(),
                    ),
                    volume_normalisation: None,
                    voice_clarity: None,
                    noise_reduction: payload
                        .get("micAmbientNoiseReduction")
                        .map(Enhancement::deserialize)
                        .transpose()
                        .map_err(invalid)?
                        .map(Enhancement::into_saved),
                    legacy_noise_reduction: payload
                        .get("ambientNoiseReduction")
                        .map(Enhancement::deserialize)
                        .transpose()
                        .map_err(invalid)?
                        .map(Enhancement::into_saved),
                    sensitivity: None,
                }),
                _ => None,
            }
        } else if model.supports_saved_microphone_enhancements() {
            match (
                extra,
                payload.get("micVolumeNormalization"),
                payload.get("micVoiceClarity"),
                payload
                    .get("ambientNoiseReduction")
                    .or_else(|| payload.get("micAmbientNoiseReduction")),
            ) {
                (Some(extra), Some(normalisation), Some(voice), Some(noise))
                    if !exclusive
                        || !model.supports_saved_sidetone()
                        || additional_sidetone.is_some() =>
                {
                    let extra = Enhancement::deserialize(extra)
                        .map_err(invalid)?
                        .into_saved();
                    Some(SavedMicrophoneSettings {
                        volume: None,
                        legacy_noise_reduction: None,
                        sidetone: additional_sidetone.or_else(|| (!exclusive).then_some(extra)),
                        sensitivity: exclusive.then_some(extra),
                        volume_normalisation: Some(
                            Enhancement::deserialize(normalisation)
                                .map_err(invalid)?
                                .into_saved(),
                        ),
                        voice_clarity: Some(
                            Enhancement::deserialize(voice)
                                .map_err(invalid)?
                                .into_saved(),
                        ),
                        noise_reduction: Some(
                            Enhancement::deserialize(noise)
                                .map_err(invalid)?
                                .into_saved(),
                        ),
                    })
                }
                _ => None,
            }
        } else {
            None
        };
        let microphone_equalizer = payload
            .get("micEqualizer")
            .and_then(|value| MicrophoneEqualizer::deserialize(value).ok())
            .and_then(|eq| eq.into_saved(model));
        let bundle = ProfileBundle::unbound_headset(
            name.clone(),
            ImportedHeadsetProfile {
                model,
                game_chat_balance,
                spatial_audio,
                spatial_audio_mode,
                subwoofer,
                center_focus,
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
struct GameChatBalance {
    balance_mode: u16,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Subwoofer {
    is_enabled: bool,
    level: u16,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SpatialAudio {
    is_enabled: bool,
    mode: Option<SavedSpatialAudioMode>,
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
        fn bands(model: SavedHeadsetModel, rows: Vec<MicrophoneBand>) -> Option<Option<[i8; 10]>> {
            if rows.is_empty() {
                return Some(None);
            }
            if rows.len() != 10 {
                return None;
            }
            let mut gains = [0; 10];
            for (index, row) in rows.into_iter().enumerate() {
                if row.frequency != HEADSET_EQ_FREQUENCIES_HZ[index]
                    || !model.microphone_eq_gain_db().contains(&row.decibel)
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
            custom_db: bands(model, self.custom_bands)?,
            current_db: bands(model, self.current_bands)?,
        })
    }
}
