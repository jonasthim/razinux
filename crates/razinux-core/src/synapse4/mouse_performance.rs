use super::naga::invalid;
use crate::{
    device::Range,
    settings::Sensitivity,
    workspace::{MOUSE_STANDARD_POLLING_HZ, SavedMouseBrightness},
};
use serde::Deserialize;
use serde_json::Value;
use std::io;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Performance {
    pub(super) dpi_stages: StageBank,
    pub(super) polling_rate: u16,
}

#[derive(Deserialize)]
pub(super) struct StageBank {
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
    let rate = polling_rate(performance.polling_rate, "wired")?;
    Ok((
        performance
            .dpi_stages
            .into_sensitivity(range, max_stages, allow_separate_xy)?,
        rate,
    ))
}

pub(super) fn polling_rate(rate: u16, transport: &str) -> io::Result<u16> {
    if MOUSE_STANDARD_POLLING_HZ.contains(&rate) {
        Ok(rate)
    } else {
        Err(invalid(format!(
            "Unsupported {transport} polling rate for this mouse"
        )))
    }
}

impl StageBank {
    pub(super) fn visibility(&self) -> io::Result<(bool, Vec<bool>)> {
        let visible: Vec<_> = self.stages.iter().map(|stage| stage.visible).collect();
        if self.count != visible.iter().filter(|&&stage| stage).count() {
            return Err(invalid("Unexpected number of visible DPI stages"));
        }
        if self.enable
            && self
                .active
                .checked_sub(1)
                .and_then(|index| visible.get(index))
                != Some(&true)
        {
            return Err(invalid("The active DPI stage must be visible"));
        }
        Ok((self.enable, visible))
    }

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
        if self.count != self.stages.len() {
            return Err(invalid("Unexpected number of DPI stages"));
        }
        self.sensitivity(range, max_stages, allow_separate_xy)
    }

    pub(super) fn sensitivity(
        self,
        range: Range,
        max_stages: usize,
        allow_separate_xy: bool,
    ) -> io::Result<Sensitivity> {
        let Some(first) = self.stages.first() else {
            return Err(invalid("The Synapse profile has no DPI stages"));
        };
        if self.stages.len() > max_stages {
            return Err(invalid("Unexpected number of DPI stages"));
        }
        let Some(active) = self
            .active
            .checked_sub(1)
            .filter(|&index| index < self.stages.len())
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
