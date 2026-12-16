use super::{
    Record, Synapse4File,
    advanced_mouse_performance::advanced_dual_rate_profile,
    naga::invalid,
    naga_bindings::{Layout, import_bindings},
};
use crate::workspace::{ProfileBundle, SavedMouseModel, StandardMouseMacroLayout};
use std::io;

pub const DEATHADDER_V3_HYPERSPEED_PROFILE_PRODUCT: u32 = 196;

pub struct DeathAdderV3HyperSpeedProfileImport {
    pub bundle: ProfileBundle,
    pub skipped_assignments: usize,
    pub skipped_macro_assignments: usize,
}

impl Synapse4File {
    /// Import supported saved settings and their macro links into an unassigned profile.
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
        let (mut bundle, entry) = advanced_dual_rate_profile(
            payload,
            name.clone(),
            SavedMouseModel::DeathAdderV3HyperSpeed,
        )?;
        let skipped_assignments = import_bindings(payload, entry, &mut bundle.profile)?;
        let skipped_macro_assignments = self.import_mouse_macro_links(
            payload,
            entry,
            &mut bundle,
            Layout::StandardMacroMouse(StandardMouseMacroLayout::DeathAdderV3HyperSpeed),
        )?;
        bundle.validate().map_err(invalid)?;
        Ok(DeathAdderV3HyperSpeedProfileImport {
            bundle,
            skipped_assignments,
            skipped_macro_assignments,
        })
    }
}
