use super::{
    Record, Synapse4File, mouse_performance::profile_brightness, naga::invalid,
    naga_effect::profile_effect_for,
};
use crate::workspace::{
    ImportedMatProfile, ProfileBundle, SavedMatEffect, SavedMatModel, SavedMatSwitchOff,
};
use serde::Deserialize;
use serde_json::json;
use std::io;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfileSwitchOff {
    is_display_on: bool,
    is_idle_enabled: bool,
    idle_minutes: u32,
}

impl Synapse4File {
    pub fn draft_mat_profile(&self, index: usize) -> io::Result<ProfileBundle> {
        let model = SavedMatModel::from_product(self.product_id)
            .filter(|_| self.category == "MOUSEMAT")
            .ok_or_else(|| invalid("Expected a supported mouse mat profile"))?;
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        let brightness = profile_brightness(payload, "brightness")?
            .ok_or_else(|| invalid("Missing saved mouse mat brightness"))?;
        let quick_effect = if model == SavedMatModel::StriderChroma
            && payload.get("quickEffects") == Some(&json!({"selectedEffectId": 4}))
        {
            SavedMatEffect::UnconfiguredWave
        } else {
            SavedMatEffect::Configured(
                profile_effect_for(payload, model.effect_limits())
                    .ok_or_else(|| invalid("Unsupported saved mouse mat effect"))?,
            )
        };
        let switch_off: ProfileSwitchOff = serde_json::from_value(
            payload
                .get("switchOffLighting")
                .ok_or_else(|| invalid("Missing saved mouse mat switch-off settings"))?
                .clone(),
        )
        .map_err(invalid)?;
        let bundle = ProfileBundle::unbound_mat(
            name.clone(),
            ImportedMatProfile {
                model,
                brightness,
                quick_effect,
                switch_off: SavedMatSwitchOff {
                    display_off: switch_off.is_display_on,
                    idle_enabled: switch_off.is_idle_enabled,
                    idle_minutes: switch_off.idle_minutes,
                },
            },
        );
        bundle.validate().map_err(invalid)?;
        Ok(bundle)
    }
}
