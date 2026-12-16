use super::{
    MouseProfileImport, Record, Synapse4File,
    mouse_performance::dual_rate_profile,
    naga::invalid,
    naga_bindings::{Layout, import_bindings},
};
use crate::workspace::{
    ProfileBundle, SavedMouseGamePolling, SavedMouseModel, SavedMouseRotation,
    StandardMouseMacroLayout,
};
use serde::Deserialize;
use std::io;

pub const VIPER_V3_PRO_PROFILE_PRODUCT: u32 = 192;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ViperV3ProSettings {
    in_game_polling_rate: Option<InGamePollingRate>,
    rotation: Option<RotationSettings>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RotationSettings {
    is_enabled: bool,
    value: i8,
}

#[derive(Deserialize)]
struct InGamePollingRate {
    state: u8,
    wired: u16,
    wireless: u16,
}

impl TryFrom<InGamePollingRate> for SavedMouseGamePolling {
    type Error = io::Error;

    fn try_from(rate: InGamePollingRate) -> io::Result<Self> {
        let enabled = match rate.state {
            0 => false,
            1 => true,
            _ => return Err(invalid("Unsupported in-game polling state")),
        };
        Ok(Self {
            enabled,
            wired_hz: rate.wired,
            wireless_hz: rate.wireless,
        })
    }
}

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
        let settings = ViperV3ProSettings::deserialize(payload)?;
        let (mut bundle, entry) =
            dual_rate_profile(payload, name.clone(), SavedMouseModel::ViperV3Pro, None)?;
        let performance = bundle
            .profile
            .imported_mice
            .get_mut(&entry)
            .unwrap()
            .performance
            .as_mut()
            .unwrap();
        performance.in_game_polling = settings
            .in_game_polling_rate
            .map(TryInto::try_into)
            .transpose()?;
        performance.rotation = settings.rotation.map(|rotation| SavedMouseRotation {
            enabled: rotation.is_enabled,
            angle_degrees: rotation.value,
        });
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
