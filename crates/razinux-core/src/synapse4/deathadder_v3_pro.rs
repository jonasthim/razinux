use super::{
    Record, Synapse4File, mouse_performance::dual_rate_profile, naga::invalid,
    naga_bindings::import_bindings,
};
use crate::workspace::{ProfileBundle, SavedMouseModel};
use std::io;

pub const DEATHADDER_V3_PRO_PROFILE_PRODUCT: u32 = 182;
pub const DEATHADDER_V3_PRO_HYPERPOLLING_PROFILE_PRODUCT: u32 = 194;

impl Synapse4File {
    /// Import stored performance and button assignments without binding a mouse.
    pub fn draft_deathadder_v3_pro_profile(&self, index: usize) -> io::Result<ProfileBundle> {
        let model = match (self.product_id, self.category.as_str()) {
            (DEATHADDER_V3_PRO_PROFILE_PRODUCT, "MOUSE") => SavedMouseModel::DeathAdderV3Pro,
            (DEATHADDER_V3_PRO_HYPERPOLLING_PROFILE_PRODUCT, "MOUSE") => {
                SavedMouseModel::DeathAdderV3ProHyperPolling
            }
            _ => {
                return Err(invalid(
                    "Expected a DeathAdder V3 Pro or HyperPolling profile file",
                ));
            }
        };
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        let (mut bundle, entry) = dual_rate_profile(payload, name.clone(), model, None)?;
        import_bindings(payload, entry, &mut bundle.profile)?;
        bundle.validate().map_err(invalid)?;
        Ok(bundle)
    }
}
