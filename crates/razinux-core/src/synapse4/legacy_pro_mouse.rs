use super::{
    Record, Synapse4File,
    mouse_performance::{dual_rate_profile, profile_brightness},
    naga::invalid,
    naga_v2_pro::unmapped_assignment_count,
};
use crate::workspace::{ProfileBundle, SavedMouseModel};
use std::io;

pub const LEGACY_PRO_MOUSE_PROFILE_PRODUCTS: [u32; 6] = [103, 122, 124, 165, 170, 185];

pub struct LegacyProMouseProfileImport {
    pub bundle: ProfileBundle,
    pub skipped_button_assignments: usize,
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
            _ => return Err(invalid("Expected a supported legacy or Pro mouse profile")),
        };
        if self.category != "MOUSE" {
            return Err(invalid("Expected a mouse profile file"));
        }
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        let brightness = profile_brightness(payload, "brightness")?;
        if self.product_id == 165 && brightness.is_some() {
            return Err(invalid("Viper V2 Pro has no supported profile brightness"));
        }
        let (bundle, _) = dual_rate_profile(payload, name.clone(), model, brightness)?;
        bundle.validate().map_err(invalid)?;
        Ok(LegacyProMouseProfileImport {
            bundle,
            skipped_button_assignments: unmapped_assignment_count(payload),
        })
    }
}
