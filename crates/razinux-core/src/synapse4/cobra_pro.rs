use super::{
    Record, Synapse4File,
    mouse_performance::{dual_rate_profile, profile_brightness},
    naga::invalid,
    naga_bindings::{Layout, import_bindings},
};
use crate::workspace::{PairedLayerHoldLayout, ProfileBundle, SavedMouseModel};
use std::io;

pub const COBRA_PRO_PROFILE_PRODUCT: u32 = 175;

impl Synapse4File {
    /// Import stored performance, light levels and assignments without binding a mouse.
    pub fn draft_cobra_pro_profile(&self, index: usize) -> io::Result<ProfileBundle> {
        self.draft_cobra_pro(index, false)
    }

    /// Keep direct button-to-macro assignments and their included macro records.
    pub fn draft_cobra_pro_profile_with_macros(&self, index: usize) -> io::Result<ProfileBundle> {
        self.draft_cobra_pro(index, true)
    }

    fn draft_cobra_pro(&self, index: usize, with_macros: bool) -> io::Result<ProfileBundle> {
        if self.product_id != COBRA_PRO_PROFILE_PRODUCT || self.category != "MOUSE" {
            return Err(invalid("Expected a Cobra Pro profile file"));
        }
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        let (mut bundle, entry) = dual_rate_profile(
            payload,
            name.clone(),
            SavedMouseModel::CobraPro,
            profile_brightness(payload, "brightness")?,
        )?;
        bundle
            .profile
            .imported_mice
            .get_mut(&entry)
            .unwrap()
            .smart_dimming = profile_brightness(payload, "smartDimming")?;
        import_bindings(payload, entry, &mut bundle.profile)?;
        if with_macros {
            self.import_mouse_macro_links(
                payload,
                entry,
                &mut bundle,
                Layout::PairedMouse(PairedLayerHoldLayout::CobraPro),
            )?;
        }
        bundle.validate().map_err(invalid)?;
        Ok(bundle)
    }
}
