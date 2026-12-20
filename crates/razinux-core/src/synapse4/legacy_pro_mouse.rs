use super::{
    Record, Synapse4File,
    advanced_mouse_performance::advanced_dual_rate_profile,
    mouse_performance::{dual_rate_profile, profile_brightness},
    naga::invalid,
    naga_bindings::{Layout, import_bindings},
    naga_v2_pro::unmapped_assignment_count,
};
use crate::workspace::{ProfileBundle, SavedMouseModel, StandardMouseMacroLayout};
use std::io;

pub const LEGACY_PRO_MOUSE_PROFILE_PRODUCTS: [u32; 12] =
    [103, 122, 124, 145, 163, 165, 170, 178, 184, 185, 190, 229];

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
            _ => return Err(invalid("Expected a supported legacy or Pro mouse profile")),
        };
        if self.category != "MOUSE" {
            return Err(invalid("Expected a mouse profile file"));
        }
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        let brightness = profile_brightness(payload, "brightness")?;
        if matches!(self.product_id, 165 | 178 | 184 | 190 | 229) && brightness.is_some() {
            return Err(invalid("This mouse has no supported profile brightness"));
        }
        let (mut bundle, entry) = if model.supports_saved_rotation_and_game_polling() {
            advanced_dual_rate_profile(payload, name.clone(), model)?
        } else {
            dual_rate_profile(payload, name.clone(), model, brightness)?
        };
        let macro_layout = match model {
            SavedMouseModel::NagaTrinity => Some(StandardMouseMacroLayout::NagaTrinity),
            SavedMouseModel::ViperUltimate => Some(StandardMouseMacroLayout::ViperUltimate),
            SavedMouseModel::DeathAdderV2Pro => Some(StandardMouseMacroLayout::DeathAdderV2Pro),
            SavedMouseModel::ViperV2Pro => Some(StandardMouseMacroLayout::ViperV2Pro),
            SavedMouseModel::BasiliskV3Pro => Some(StandardMouseMacroLayout::BasiliskV3Pro),
            SavedMouseModel::BasiliskV3XHyperSpeed => {
                Some(StandardMouseMacroLayout::BasiliskV3XHyperSpeed)
            }
            _ => None,
        };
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
}
