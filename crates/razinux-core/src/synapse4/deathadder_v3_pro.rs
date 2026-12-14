use super::{
    Record, Synapse4File,
    mouse_performance::{Performance, polling_rate},
    naga::invalid,
    naga_bindings::import_bindings,
};
use crate::workspace::{
    DEATHADDER_V3_PRO_DPI, DEATHADDER_V3_PRO_MAX_STAGES, DEATHADDER_V3_PRO_MODEL, ProfileBundle,
    SavedMousePerformance,
};
use serde::Deserialize;
use std::io;

pub const DEATHADDER_V3_PRO_PROFILE_PRODUCT: u32 = 182;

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
        if self.product_id != DEATHADDER_V3_PRO_PROFILE_PRODUCT || self.category != "MOUSE" {
            return Err(invalid(
                "Expected a DeathAdder V3 Pro product 182 profile file",
            ));
        }
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        let standard = Performance::deserialize(payload)?;
        let source = ProfilePerformance::deserialize(payload)?;
        let (dpi_stages_enabled, visible_dpi_stages) = standard.dpi_stages.visibility()?;
        let performance = SavedMousePerformance {
            wireless_polling_hz: polling_rate(source.polling_rate_wireless, "wireless")?,
            dpi: [source.dpi.x, source.dpi.y],
            dpi_stages_enabled,
            visible_dpi_stages,
        };
        let (mut bundle, entry) = ProfileBundle::unbound_mouse(
            DEATHADDER_V3_PRO_MODEL,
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
