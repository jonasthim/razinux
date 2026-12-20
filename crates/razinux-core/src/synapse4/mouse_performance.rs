use super::naga::invalid;
use crate::{
    device::Range,
    settings::Sensitivity,
    workspace::{
        DUAL_RATE_MOUSE_MAX_STAGES, MOUSE_STANDARD_POLLING_HZ, ProfileBundle, SavedMouseBrightness,
        SavedMouseModel, SavedMousePerformance,
    },
};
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
struct Dpi {
    x: u16,
    y: u16,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DualRatePerformance {
    dpi: Dpi,
    polling_rate_wireless: Option<u16>,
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

pub(super) fn profile_brightness(
    payload: &Value,
    field: &str,
) -> io::Result<Option<SavedMouseBrightness>> {
    Ok(payload
        .get(field)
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

pub(super) fn dual_rate_profile(
    payload: &Value,
    name: String,
    model: SavedMouseModel,
    brightness: Option<SavedMouseBrightness>,
) -> io::Result<(ProfileBundle, crate::device::DeviceId)> {
    let standard = Performance::deserialize(payload)?;
    let source = DualRatePerformance::deserialize(payload)?;
    let (dpi_stages_enabled, visible_dpi_stages) = standard.dpi_stages.visibility()?;
    let independent_dpi_stages = model.supports_per_stage_axes().then(|| {
        standard
            .dpi_stages
            .stages
            .iter()
            .map(|stage| stage.independent)
            .collect()
    });
    if !model.accepts_wireless_rate(source.polling_rate_wireless) {
        return Err(invalid("Unsupported wireless polling rate for this mouse"));
    }
    if !model.wired_profile_rates().contains(&standard.polling_rate) {
        return Err(invalid("Unsupported wired polling rate for this mouse"));
    }
    let (mut bundle, entry) = ProfileBundle::unbound_mouse(
        model.name(),
        name,
        standard.dpi_stages.sensitivity(
            model.dpi_range(),
            DUAL_RATE_MOUSE_MAX_STAGES,
            model.supports_separate_xy(),
            model.supports_per_stage_axes(),
        )?,
        standard.polling_rate,
        brightness,
    );
    bundle
        .profile
        .imported_mice
        .get_mut(&entry)
        .unwrap()
        .performance = Some(SavedMousePerformance {
        wireless_polling_hz: source.polling_rate_wireless,
        dpi: [source.dpi.x, source.dpi.y],
        dpi_stages_enabled,
        visible_dpi_stages,
        independent_dpi_stages,
        in_game_polling: None,
        rotation: None,
        dynamic_sensitivity: None,
    });
    Ok((bundle, entry))
}

fn polling_rate(rate: u16, transport: &str) -> io::Result<u16> {
    if MOUSE_STANDARD_POLLING_HZ.contains(&rate) {
        Ok(rate)
    } else {
        Err(invalid(format!(
            "Unsupported {transport} polling rate for this mouse"
        )))
    }
}

impl StageBank {
    fn visibility(&self) -> io::Result<(bool, Vec<bool>)> {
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
        self.sensitivity(range, max_stages, allow_separate_xy, false)
    }

    fn sensitivity(
        self,
        range: Range,
        max_stages: usize,
        allow_separate_xy: bool,
        per_stage_axes: bool,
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
        let separate_xy = if per_stage_axes {
            self.stages.iter().any(|stage| stage.independent)
        } else {
            first.independent
        };
        if (separate_xy && !allow_separate_xy)
            || self.stages.iter().any(|stage| {
                (!per_stage_axes && stage.independent != separate_xy)
                    || !range.contains(stage.x)
                    || !range.contains(stage.y)
                    || (!stage.independent && stage.x != stage.y)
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
