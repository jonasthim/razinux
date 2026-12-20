use super::{
    Record, Synapse4File,
    mouse_performance::dual_rate_profile,
    naga::invalid,
    naga_bindings::{Layout, import_bindings},
};
use crate::workspace::{ProfileBundle, SavedMouseModel, StandardMouseMacroLayout};
use std::io;

pub const NAGA_V2_HYPERSPEED_PROFILE_PRODUCT: u32 = 180;
pub const OROCHI_V2_PROFILE_PRODUCTS: [u32; 2] = [148, 224];

pub struct HyperSpeedMouseProfileImport {
    pub bundle: ProfileBundle,
    pub skipped_button_assignments: usize,
    pub skipped_macro_assignments: usize,
}

impl Synapse4File {
    /// Import the measured saved performance fields, leaving the mouse unassigned.
    pub fn draft_hyperspeed_mouse_profile(
        &self,
        index: usize,
    ) -> io::Result<HyperSpeedMouseProfileImport> {
        let model = match self.product_id {
            NAGA_V2_HYPERSPEED_PROFILE_PRODUCT => SavedMouseModel::NagaV2HyperSpeed,
            product if OROCHI_V2_PROFILE_PRODUCTS.contains(&product) => SavedMouseModel::OrochiV2,
            _ => {
                return Err(invalid(
                    "Expected a Naga V2 HyperSpeed or Orochi V2 profile file",
                ));
            }
        };
        if self.category != "MOUSE" {
            return Err(invalid("Expected a mouse profile file"));
        }
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        let (mut bundle, entry) = dual_rate_profile(payload, name.clone(), model, None)?;
        let macro_layout = match model {
            SavedMouseModel::OrochiV2 => StandardMouseMacroLayout::OrochiV2,
            SavedMouseModel::NagaV2HyperSpeed => StandardMouseMacroLayout::NagaV2HyperSpeed,
            _ => unreachable!("product selected above"),
        };
        let skipped_button_assignments = import_bindings(payload, entry, &mut bundle.profile)?;
        let skipped_macro_assignments = self.import_mouse_macro_links(
            payload,
            entry,
            &mut bundle,
            Layout::StandardMacroMouse(macro_layout),
        )?;
        bundle.validate().map_err(invalid)?;
        Ok(HyperSpeedMouseProfileImport {
            bundle,
            skipped_button_assignments,
            skipped_macro_assignments,
        })
    }
}
