use super::naga::invalid;
use crate::{device::Range, settings::Sensitivity, workspace::SavedMouseBrightness};
use serde::Deserialize;
use serde_json::Value;
use std::io;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Performance {
    dpi_stages: StageBank,
    polling_rate: u16,
}

#[derive(Deserialize)]
struct StageBank {
    stages: Vec<Stage>,
    active: usize,
    enable: bool,
    count: usize,
}

#[derive(Deserialize)]
struct Stage {
    x: u16,
    y: u16,
    independent: bool,
    visible: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfileBrightness {
    is_enabled: bool,
    value: u8,
}

pub(super) fn profile_brightness(payload: &Value) -> io::Result<Option<SavedMouseBrightness>> {
    Ok(payload
        .get("brightness")
        .filter(|value| !value.is_null())
        .map(ProfileBrightness::deserialize)
        .transpose()?
        .map(|source| SavedMouseBrightness {
            enabled: source.is_enabled,
            percent: source.value,
        }))
}

pub(super) fn wired_performance(
    payload: &Value,
    range: Range,
    max_stages: usize,
    allow_separate_xy: bool,
) -> io::Result<(Sensitivity, u16)> {
    let performance = Performance::deserialize(payload)?;
    let rate = performance.polling_rate;
    if ![125, 500, 1000].contains(&rate) {
        return Err(invalid("Unsupported wired polling rate for this mouse"));
    }
    Ok((
        performance
            .dpi_stages
            .into_sensitivity(range, max_stages, allow_separate_xy)?,
        rate,
    ))
}

impl StageBank {
    fn into_sensitivity(
        self,
        range: Range,
        max_stages: usize,
        allow_separate_xy: bool,
    ) -> io::Result<Sensitivity> {
        if !self.enable || self.stages.iter().any(|stage| !stage.visible) {
            return Err(invalid(
                "The Synapse profile has a disabled or hidden DPI stage",
            ));
        }
        let Some(first) = self.stages.first() else {
            return Err(invalid("The Synapse profile has no DPI stages"));
        };
        if self.count != self.stages.len() || self.count > max_stages {
            return Err(invalid("Unexpected number of DPI stages"));
        }
        let Some(active) = self
            .active
            .checked_sub(1)
            .filter(|&index| index < self.count)
        else {
            return Err(invalid(
                "The Synapse profile has an invalid active DPI stage",
            ));
        };
        let separate_xy = first.independent;
        if (separate_xy && !allow_separate_xy)
            || self.stages.iter().any(|stage| {
                stage.independent != separate_xy
                    || !range.contains(stage.x)
                    || !range.contains(stage.y)
                    || (!separate_xy && stage.x != stage.y)
            })
        {
            return Err(invalid(
                "The Synapse profile has unsupported DPI stage values or axis modes",
            ));
        }
        let stages = self
            .stages
            .into_iter()
            .map(|stage| [stage.x, stage.y])
            .collect();
        Ok(Sensitivity {
            stages,
            active,
            separate_xy,
        })
    }
}
