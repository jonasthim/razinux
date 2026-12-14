use super::{
    Record, Synapse4File,
    mouse_performance::{Performance, polling_rate},
    naga::invalid,
    naga_bindings::import_bindings,
};
use crate::workspace::{
    DEATHADDER_V3_PRO_DPI, DEATHADDER_V3_PRO_MAX_STAGES, DeathAdderV3ProModel, ProfileBundle,
    SavedMousePerformance,
};
use serde::Deserialize;
use std::io;

pub const DEATHADDER_V3_PRO_PROFILE_PRODUCT: u32 = 182;
pub const DEATHADDER_V3_PRO_HYPERPOLLING_PROFILE_PRODUCT: u32 = 194;

#[derive(Deserialize)]
struct Dpi {
    x: u16,
    y: u16,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfilePerformance {
    dpi: Dpi,
    polling_rate_wireless: u16,
}

impl Synapse4File {
    /// Import stored performance and button assignments without binding a mouse.
    pub fn draft_deathadder_v3_pro_profile(&self, index: usize) -> io::Result<ProfileBundle> {
        let model = match (self.product_id, self.category.as_str()) {
            (DEATHADDER_V3_PRO_PROFILE_PRODUCT, "MOUSE") => DeathAdderV3ProModel::Standard,
            (DEATHADDER_V3_PRO_HYPERPOLLING_PROFILE_PRODUCT, "MOUSE") => {
                DeathAdderV3ProModel::HyperPolling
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
        let standard = Performance::deserialize(payload)?;
        let source = ProfilePerformance::deserialize(payload)?;
        let (dpi_stages_enabled, visible_dpi_stages) = standard.dpi_stages.visibility()?;
        if !model.accepts_wireless_rate(source.polling_rate_wireless) {
            return Err(invalid("Unsupported wireless polling rate for this mouse"));
        }
        let performance = SavedMousePerformance {
            wireless_polling_hz: source.polling_rate_wireless,
            dpi: [source.dpi.x, source.dpi.y],
            dpi_stages_enabled,
            visible_dpi_stages,
        };
        let (mut bundle, entry) = ProfileBundle::unbound_mouse(
            model.name(),
            name.clone(),
            standard.dpi_stages.sensitivity(
                DEATHADDER_V3_PRO_DPI,
                DEATHADDER_V3_PRO_MAX_STAGES,
                true,
            )?,
            polling_rate(standard.polling_rate, "wired")?,
            None,
        );
        bundle
            .profile
            .imported_mice
            .get_mut(&entry)
            .unwrap()
            .performance = Some(performance);
        import_bindings(payload, entry, &mut bundle.profile)?;
        bundle.validate().map_err(invalid)?;
        Ok(bundle)
    }
}
