use super::{
    Record, Synapse4File, mouse_performance::profile_brightness, naga::invalid,
    naga_effect::profile_effect_for,
};
use crate::workspace::{ImportedMatProfile, ProfileBundle, SavedMatEffect, SavedMatModel};
use serde_json::json;
use std::io;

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
        let bundle = ProfileBundle::unbound_mat(
            name.clone(),
            ImportedMatProfile {
                model,
                brightness,
                quick_effect,
            },
        );
        bundle.validate().map_err(invalid)?;
        Ok(bundle)
    }
}
