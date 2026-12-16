use super::{
    Record, Synapse4File, advanced_mouse_performance::advanced_dual_rate_profile, naga::invalid,
};
use crate::workspace::{ProfileBundle, SavedMouseModel};
use std::io;

pub const DEATHADDER_V3_HYPERSPEED_PROFILE_PRODUCT: u32 = 196;

pub struct DeathAdderV3HyperSpeedProfileImport {
    pub bundle: ProfileBundle,
    pub skipped_assignments: usize,
}

impl Synapse4File {
    /// Import the software performance settings without assigning the profile to hardware.
    pub fn draft_deathadder_v3_hyperspeed_profile(
        &self,
        index: usize,
    ) -> io::Result<DeathAdderV3HyperSpeedProfileImport> {
        if self.product_id != DEATHADDER_V3_HYPERSPEED_PROFILE_PRODUCT || self.category != "MOUSE" {
            return Err(invalid("Expected a DeathAdder V3 HyperSpeed profile file"));
        }
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        let (bundle, _) = advanced_dual_rate_profile(
            payload,
            name.clone(),
            SavedMouseModel::DeathAdderV3HyperSpeed,
        )?;
        let skipped_assignments = payload
            .get("mappings")
            .and_then(serde_json::Value::as_array)
            .map_or(0, Vec::len);
        bundle.validate().map_err(invalid)?;
        Ok(DeathAdderV3HyperSpeedProfileImport {
            bundle,
            skipped_assignments,
        })
    }
}
