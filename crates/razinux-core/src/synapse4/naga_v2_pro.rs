use super::{
    Record, Synapse4File,
    mouse_performance::{dual_rate_profile, profile_brightness},
    naga::invalid,
};
use crate::workspace::{
    NagaV2WheelMode, ProfileBundle, SavedMouseModel, SavedNagaV2Wheel, SavedNagaV2WheelApp,
    SavedNagaV2WheelCustom, SavedNagaV2WheelDirection, SavedNagaV2WheelStage,
};
use serde::Deserialize;
use serde_json::Value;
use std::io;

pub const NAGA_V2_PRO_PROFILE_PRODUCT: u32 = 167;

pub struct NagaV2ProProfileImport {
    pub bundle: ProfileBundle,
    pub skipped_button_assignments: usize,
}

impl Synapse4File {
    /// Import the software profile without binding it to a local device.
    pub fn draft_naga_v2_pro_profile(&self, index: usize) -> io::Result<NagaV2ProProfileImport> {
        if self.product_id != NAGA_V2_PRO_PROFILE_PRODUCT || self.category != "MOUSE" {
            return Err(invalid("Expected a Naga V2 Pro profile file"));
        }
        let Some(Record::Decoded { name, payload, .. }) = self.profiles.get(index) else {
            return Err(invalid("Choose an existing, decoded profile record"));
        };
        let wheel = payload
            .get("scrollWheelStages")
            .map(Wheel::deserialize)
            .transpose()?
            .map(Wheel::into_saved)
            .transpose()?;
        let (mut bundle, entry) = dual_rate_profile(
            payload,
            name.clone(),
            SavedMouseModel::NagaV2Pro,
            profile_brightness(payload, "brightness")?,
        )?;
        bundle
            .profile
            .imported_mice
            .get_mut(&entry)
            .unwrap()
            .naga_v2_wheel = wheel;
        bundle.validate().map_err(invalid)?;
        let skipped_button_assignments = unmapped_assignment_count(payload);
        Ok(NagaV2ProProfileImport {
            bundle,
            skipped_button_assignments,
        })
    }
}

pub(super) fn unmapped_assignment_count(payload: &Value) -> usize {
    assignment_count(payload.get("mappings"))
        + payload
            .get("sidePanelMappings")
            .and_then(Value::as_object)
            .map_or(0, |plates| {
                plates
                    .values()
                    .map(|rows| assignment_count(Some(rows)))
                    .sum()
            })
}

fn assignment_count(rows: Option<&Value>) -> usize {
    rows.and_then(Value::as_array).map_or(0, Vec::len)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Wheel {
    active_stage: NagaV2WheelMode,
    scroll_wheel_stages: Vec<WheelStage>,
    scroll_acceleration_enabled: bool,
    browsing_mode_enabled: bool,
    is_high_resolution_scrolling: bool,
    #[serde(default)]
    browsing_mode_application_list: Vec<SavedNagaV2WheelApp>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WheelStage {
    id: NagaV2WheelMode,
    is_active: bool,
    is_linked_curves: Option<bool>,
    up_direction: Option<SavedNagaV2WheelDirection>,
    down_direction: Option<SavedNagaV2WheelDirection>,
}

impl Wheel {
    fn into_saved(self) -> io::Result<SavedNagaV2Wheel> {
        let mut custom = None;
        let mut modes = Vec::with_capacity(self.scroll_wheel_stages.len());
        for stage in self.scroll_wheel_stages {
            match (
                stage.id,
                stage.is_linked_curves,
                stage.up_direction,
                stage.down_direction,
            ) {
                (NagaV2WheelMode::Custom, Some(linked), Some(up), Some(down)) => {
                    custom = Some(SavedNagaV2WheelCustom { linked, up, down });
                }
                (mode, None, None, None) if mode != NagaV2WheelMode::Custom => {}
                _ => return Err(invalid("Unexpected Naga V2 Pro wheel stage settings")),
            }
            modes.push(SavedNagaV2WheelStage {
                mode: stage.id,
                enabled: stage.is_active,
            });
        }
        Ok(SavedNagaV2Wheel {
            active_mode: self.active_stage,
            modes,
            acceleration: self.scroll_acceleration_enabled,
            browser_detection: self.browsing_mode_enabled,
            high_resolution: self.is_high_resolution_scrolling,
            browsing_apps: self.browsing_mode_application_list,
            browsing_window_classes: Vec::new(),
            custom: custom.ok_or_else(|| invalid("Missing Naga V2 Pro custom wheel stage"))?,
        })
    }
}
