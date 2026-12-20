use super::{
    Record, Synapse4File,
    advanced_mouse_performance::advanced_dual_rate_profile,
    mouse_performance::{dual_rate_profile, profile_brightness},
    naga::invalid,
    naga_bindings::{Layout, import_bindings},
    naga_effect::profile_effect_for,
    naga_v2_pro::unmapped_assignment_count,
};
use crate::workspace::{
    ProfileBundle, SavedLightingEffectKind, SavedMouseApplicationProfile, SavedMouseModel,
};
use std::io;

pub const LEGACY_PRO_MOUSE_PROFILE_PRODUCTS: [u32; 63] = [
    70, 80, 83, 89, 92, 96, 98, 99, 100, 101, 103, 106, 107, 108, 110, 112, 113, 115, 116, 117,
    120, 122, 124, 128, 131, 132, 133, 134, 140, 141, 145, 147, 150, 152, 154, 156, 158, 161, 163,
    165, 170, 178, 184, 185, 190, 199, 203, 204, 208, 211, 214, 218, 221, 222, 226, 229, 231, 235,
    239, 2594, 45061, 45063, 45066,
];

pub struct LegacyProMouseProfileImport {
    pub bundle: ProfileBundle,
    pub skipped_button_assignments: usize,
    pub skipped_macro_assignments: usize,
}

impl Synapse4File {
    /// Import measured saved performance and brightness as an unassigned profile.
    pub fn draft_legacy_pro_mouse_profile(
        &self,
        index: usize,
    ) -> io::Result<LegacyProMouseProfileImport> {
        if let Some(model) = SavedMouseModel::application_profile_product(self.product_id) {
            return self.draft_application_mouse_profile(index, model);
        }
        let model = match self.product_id {
            103 => SavedMouseModel::NagaTrinity,
            122 => SavedMouseModel::ViperUltimate,
            124 => SavedMouseModel::DeathAdderV2Pro,
            165 => SavedMouseModel::ViperV2Pro,
            170 => SavedMouseModel::BasiliskV3Pro,
            185 => SavedMouseModel::BasiliskV3XHyperSpeed,
            145 => SavedMouseModel::Viper8Khz,
            163 => SavedMouseModel::Cobra,
            178 => SavedMouseModel::DeathAdderV3,
            184 => SavedMouseModel::ViperV3HyperSpeed,
            190 => SavedMouseModel::DeathAdderV4Pro,
            229 => SavedMouseModel::ViperV4Pro,
            _ => SavedMouseModel::legacy_wired_product(self.product_id)
                .or_else(|| SavedMouseModel::performance_only_product(self.product_id))
                .ok_or_else(|| invalid("Expected a supported legacy or Pro mouse profile"))?,
        };
        if self.category != "MOUSE" {
            return Err(invalid("Expected a mouse profile file"));
        }
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        let brightness = if SavedMouseModel::performance_only_product(self.product_id).is_some()
            && SavedLightingEffectKind::for_legacy_wired_product(self.product_id).is_empty()
        {
            None
        } else {
            profile_brightness(payload, "brightness")?
        };
        if matches!(self.product_id, 165 | 178 | 184 | 190 | 229) && brightness.is_some() {
            return Err(invalid("This mouse has no supported profile brightness"));
        }
        let (mut bundle, entry) = if model.supports_saved_rotation_and_game_polling() {
            advanced_dual_rate_profile(payload, name.clone(), model)?
        } else {
            dual_rate_profile(payload, name.clone(), model, brightness)?
        };
        let mouse = bundle.profile.imported_mice.get_mut(&entry).unwrap();
        if SavedMouseModel::legacy_wired_product(self.product_id).is_some()
            || SavedMouseModel::performance_only_product(self.product_id).is_some()
        {
            mouse.source_product_id = Some(self.product_id);
        }
        mouse.quick_effect = profile_effect_for(payload, mouse.saved_effect_limits());
        let macro_layout = bundle.profile.standard_mouse_macro_layout(entry);
        let (skipped_button_assignments, skipped_macro_assignments) =
            if let Some(layout) = macro_layout {
                let skipped = import_bindings(payload, entry, &mut bundle.profile)?;
                let skipped_macros = self.import_mouse_macro_links(
                    payload,
                    entry,
                    &mut bundle,
                    Layout::StandardMacroMouse(layout),
                )?;
                (skipped, skipped_macros)
            } else {
                (unmapped_assignment_count(payload), 0)
            };
        bundle.validate().map_err(invalid)?;
        Ok(LegacyProMouseProfileImport {
            bundle,
            skipped_button_assignments,
            skipped_macro_assignments,
        })
    }

    fn draft_application_mouse_profile(
        &self,
        index: usize,
        model: SavedMouseModel,
    ) -> io::Result<LegacyProMouseProfileImport> {
        if self.category != "MOUSE" {
            return Err(invalid("Expected a mouse application profile file"));
        }
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        if ["dpi", "dpiStages", "brightness", "smartDimming"]
            .iter()
            .any(|field| payload.get(field).is_some())
        {
            return Err(invalid(
                "The application profile contains device-level settings",
            ));
        }
        let short_name = payload
            .get("shortName")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| invalid("Missing application profile short name"))?
            .to_owned();
        let rate = |field: &str, allowed: &[u16]| -> io::Result<Option<u16>> {
            let Some(value) = payload.get(field) else {
                return Ok(None);
            };
            let rate = value
                .as_u64()
                .and_then(|value| u16::try_from(value).ok())
                .filter(|rate| allowed.contains(rate))
                .ok_or_else(|| invalid("Unsupported application polling rate"))?;
            Ok(Some(rate))
        };
        let polling_hz = rate("pollingRate", model.wired_profile_rates())?;
        let wireless_polling_hz = rate("pollingRateWireless", model.wireless_profile_rates())?;
        let (mut bundle, entry) = ProfileBundle::unbound_application_mouse(
            model,
            self.product_id,
            name.clone(),
            SavedMouseApplicationProfile {
                short_name,
                wireless_polling_hz,
            },
            polling_hz,
        );
        let mouse = bundle.profile.imported_mice.get_mut(&entry).unwrap();
        if let Some(effects) = payload.get("quickEffects")
            && !effects.as_object().is_some_and(|fields| fields.is_empty())
        {
            mouse.quick_effect = Some(
                profile_effect_for(payload, mouse.saved_effect_limits())
                    .ok_or_else(|| invalid("Unsupported application profile quick effect"))?,
            );
        }
        let layout = bundle
            .profile
            .standard_mouse_macro_layout(entry)
            .ok_or_else(|| invalid("Missing application profile button layout"))?;
        let skipped_button_assignments = import_bindings(payload, entry, &mut bundle.profile)?;
        let skipped_macro_assignments = self.import_mouse_macro_links(
            payload,
            entry,
            &mut bundle,
            Layout::StandardMacroMouse(layout),
        )?;
        bundle.validate().map_err(invalid)?;
        Ok(LegacyProMouseProfileImport {
            bundle,
            skipped_button_assignments,
            skipped_macro_assignments,
        })
    }
}
