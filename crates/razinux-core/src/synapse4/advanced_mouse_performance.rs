use super::{mouse_performance::dual_rate_profile, naga::invalid};
use crate::{
    device::DeviceId,
    workspace::{
        ProfileBundle, SavedDynamicSensitivity, SavedMouseGamePolling, SavedMouseModel,
        SavedMouseRotation, SensitivityCurveMode, SensitivityCurvePoint,
    },
};
use serde::Deserialize;
use serde_json::{Number, Value};
use std::io;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AdvancedMouseSettings {
    in_game_polling_rate: Option<InGamePollingRate>,
    rotation: Option<RotationSettings>,
    dynamic_sensitivity: Option<DynamicSensitivitySettings>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RotationSettings {
    is_enabled: bool,
    value: i8,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DynamicSensitivitySettings {
    state: u8,
    mode: u8,
    template_id: Option<u8>,
    #[serde(default)]
    points: Vec<SensitivityCurvePoint>,
    #[serde(default)]
    custom_sensor_accelerations: Vec<Number>,
}

impl TryFrom<DynamicSensitivitySettings> for SavedDynamicSensitivity {
    type Error = io::Error;

    fn try_from(settings: DynamicSensitivitySettings) -> io::Result<Self> {
        let enabled = match settings.state {
            0 => false,
            1 => true,
            _ => return Err(invalid("Unsupported dynamic sensitivity state")),
        };
        Ok(Self {
            enabled,
            mode: sensitivity_curve_mode(settings.mode)?,
            template: settings
                .template_id
                .map(sensitivity_curve_mode)
                .transpose()?,
            points: settings.points,
            samples: settings.custom_sensor_accelerations,
        })
    }
}

fn sensitivity_curve_mode(code: u8) -> io::Result<SensitivityCurveMode> {
    match code {
        0 => Ok(SensitivityCurveMode::Classic),
        1 => Ok(SensitivityCurveMode::Natural),
        2 => Ok(SensitivityCurveMode::Jump),
        3 => Ok(SensitivityCurveMode::Custom),
        _ => Err(invalid("Unsupported dynamic sensitivity curve")),
    }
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

pub(super) fn advanced_dual_rate_profile(
    payload: &Value,
    name: String,
    model: SavedMouseModel,
) -> io::Result<(ProfileBundle, DeviceId)> {
    let settings = AdvancedMouseSettings::deserialize(payload)?;
    let (mut bundle, entry) = dual_rate_profile(payload, name, model, None)?;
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
    performance.dynamic_sensitivity = settings
        .dynamic_sensitivity
        .map(TryInto::try_into)
        .transpose()?;
    Ok((bundle, entry))
}
