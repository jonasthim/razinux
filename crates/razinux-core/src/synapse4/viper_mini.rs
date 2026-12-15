use super::{
    MouseProfileImport, Record, Synapse4File,
    mouse_performance::{profile_brightness, wired_performance},
    naga::invalid,
    naga_bindings::{Layout, import_bindings},
};
use crate::workspace::{
    ProfileBundle, StandardMouseMacroLayout, VIPER_MINI_MODEL, VIPER_MINI_WIRED_PROFILE_LIMITS,
};
use std::io;

pub const VIPER_MINI_PROFILE_PRODUCT: u32 = 138;

impl Synapse4File {
    /// Import measured Viper Mini settings and button defaults into an unassigned entry.
    pub fn draft_viper_mini_profile(&self, index: usize) -> io::Result<ProfileBundle> {
        self.draft_viper_mini_profile_report(index)
            .map(|report| report.bundle)
    }

    pub fn draft_viper_mini_profile_report(&self, index: usize) -> io::Result<MouseProfileImport> {
        if self.product_id != VIPER_MINI_PROFILE_PRODUCT || self.category != "MOUSE" {
            return Err(invalid("Expected a Viper Mini product 138 profile file"));
        }
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        // Product 138 declares one coupled axis with up to five stages.
        let limits = VIPER_MINI_WIRED_PROFILE_LIMITS;
        let (sensitivity, polling_hz) =
            wired_performance(payload, limits.dpi, limits.max_stages, limits.separate_xy)?;
        let (mut bundle, entry) = ProfileBundle::unbound_mouse(
            VIPER_MINI_MODEL,
            name.clone(),
            sensitivity,
            polling_hz,
            profile_brightness(payload, "brightness")?,
        );
        import_bindings(payload, entry, &mut bundle.profile)?;
        let skipped_macro_assignments = self.import_mouse_macro_links(
            payload,
            entry,
            &mut bundle,
            Layout::StandardMacroMouse(StandardMouseMacroLayout::ViperMini),
        )?;
        bundle.validate().map_err(invalid)?;
        Ok(MouseProfileImport {
            bundle,
            skipped_macro_assignments,
        })
    }
}
