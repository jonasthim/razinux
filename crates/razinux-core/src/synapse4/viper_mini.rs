use super::{
    Record, Synapse4File, mouse_performance::wired_performance, naga::invalid,
    naga_bindings::import_bindings,
};
use crate::{
    device::Range,
    workspace::{ProfileBundle, SavedMouseBrightness, VIPER_MINI_MODEL},
};
use serde::Deserialize;
use std::io;

pub const VIPER_MINI_PROFILE_PRODUCT: u32 = 138;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfileBrightness {
    is_enabled: bool,
    value: u8,
}

impl Synapse4File {
    /// Import measured Viper Mini settings and button defaults into an unassigned entry.
    pub fn draft_viper_mini_profile(&self, index: usize) -> io::Result<ProfileBundle> {
        if self.product_id != VIPER_MINI_PROFILE_PRODUCT || self.category != "MOUSE" {
            return Err(invalid("Expected a Viper Mini product 138 profile file"));
        }
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        // Product 138 declares one coupled axis with up to five stages.
        let range = Range {
            min: 200,
            max: 8_500,
            step: 100,
        };
        let (sensitivity, polling_hz) = wired_performance(payload, range, 5, false)?;
        let brightness = payload
            .get("brightness")
            .filter(|value| !value.is_null())
            .map(ProfileBrightness::deserialize)
            .transpose()?
            .map(|source| SavedMouseBrightness {
                enabled: source.is_enabled,
                percent: source.value,
            });
        let (mut bundle, entry) = ProfileBundle::unbound_mouse(
            VIPER_MINI_MODEL,
            name.clone(),
            sensitivity,
            polling_hz,
            brightness,
        );
        import_bindings(payload, entry, &mut bundle.profile)?;
        bundle.validate().map_err(invalid)?;
        Ok(bundle)
    }
}
