use super::{
    MouseProfileImport, Record, Synapse4File,
    advanced_mouse_performance::advanced_dual_rate_profile,
    naga::invalid,
    naga_bindings::{Layout, import_bindings},
};
use crate::workspace::{ProfileBundle, SavedMouseModel, StandardMouseMacroLayout};
use std::io;

pub const VIPER_V3_PRO_PROFILE_PRODUCT: u32 = 192;

impl Synapse4File {
    /// Import stored performance and button assignments without binding to hardware.
    pub fn draft_viper_v3_pro_profile(&self, index: usize) -> io::Result<ProfileBundle> {
        self.draft_viper_v3_pro_profile_report(index)
            .map(|report| report.bundle)
    }

    pub fn draft_viper_v3_pro_profile_report(
        &self,
        index: usize,
    ) -> io::Result<MouseProfileImport> {
        if self.product_id != VIPER_V3_PRO_PROFILE_PRODUCT || self.category != "MOUSE" {
            return Err(invalid("Expected a Viper V3 Pro profile file"));
        }
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        let (mut bundle, entry) =
            advanced_dual_rate_profile(payload, name.clone(), SavedMouseModel::ViperV3Pro)?;
        import_bindings(payload, entry, &mut bundle.profile)?;
        let skipped_macro_assignments = self.import_mouse_macro_links(
            payload,
            entry,
            &mut bundle,
            Layout::StandardMacroMouse(StandardMouseMacroLayout::ViperV3Pro),
        )?;
        bundle.validate().map_err(invalid)?;
        Ok(MouseProfileImport {
            bundle,
            skipped_macro_assignments,
        })
    }
}
