use super::{
    Record, Synapse4File,
    mouse_performance::{profile_brightness, wired_performance},
    naga::invalid,
    naga_bindings::{Layout, import_bindings},
};
use crate::{
    device::Range,
    workspace::{BASILISK_V3_MODEL, MouseScrollMode, ProfileBundle, SavedMouseScrollWheel},
};
use serde::Deserialize;
use std::io;

pub const BASILISK_V3_PROFILE_PRODUCT: u32 = 153;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfileScrollWheel {
    scroll_mode: MouseScrollMode,
    acceleration_enabled: bool,
    smart_reel_enabled: bool,
}

pub struct BasiliskProfileImport {
    pub bundle: ProfileBundle,
    pub skipped_macro_assignments: usize,
}

impl Synapse4File {
    /// Import the measured software profile fields without binding a mouse.
    pub fn draft_basilisk_v3_profile(&self, index: usize) -> io::Result<ProfileBundle> {
        self.draft_basilisk_v3_profile_report(index)
            .map(|result| result.bundle)
    }

    pub fn draft_basilisk_v3_profile_report(
        &self,
        index: usize,
    ) -> io::Result<BasiliskProfileImport> {
        if self.product_id != BASILISK_V3_PROFILE_PRODUCT || self.category != "MOUSE" {
            return Err(invalid("Expected a Basilisk V3 product 153 profile file"));
        }
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        let range = Range {
            min: 100,
            max: 26_000,
            step: 50,
        };
        let (sensitivity, polling_hz) = wired_performance(payload, range, 5, true)?;
        let scroll_wheel = payload
            .get("scrollWheel")
            .map(ProfileScrollWheel::deserialize)
            .transpose()?
            .map(|value| SavedMouseScrollWheel {
                mode: value.scroll_mode,
                acceleration: value.acceleration_enabled,
                auto_switch: value.smart_reel_enabled,
            });
        let (mut bundle, entry) = ProfileBundle::unbound_mouse(
            BASILISK_V3_MODEL,
            name.clone(),
            sensitivity,
            polling_hz,
            profile_brightness(payload, "brightness")?,
        );
        bundle
            .profile
            .imported_mice
            .get_mut(&entry)
            .unwrap()
            .scroll_wheel = scroll_wheel;
        import_bindings(payload, entry, &mut bundle.profile)?;
        let skipped_macro_assignments =
            self.import_mouse_macro_links(payload, entry, &mut bundle, Layout::BasiliskV3)?;
        bundle.validate().map_err(invalid)?;
        Ok(BasiliskProfileImport {
            bundle,
            skipped_macro_assignments,
        })
    }
}
