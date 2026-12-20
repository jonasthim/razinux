//! Validated, atomic draft edits. This module has no backend or OS access.
use razinux_core::{device::*, settings::*};
#[derive(Debug, Clone)]
pub enum MouseEdit {
    SelectStage(usize),
    AddStage,
    RestoreStage(usize),
    RemoveStage(usize),
    Dpi {
        axis: usize,
        value: u16,
    },
    SeparateXY(bool),
    Polling(u16),
    LiftOff(LiftOff),
    Asymmetric(bool),
    Sleep(u16),
    LowBattery(u16),
    Assign {
        layer: usize,
        button: usize,
        value: Assignment,
    },
}
#[derive(Debug, Clone, Copy)]
pub enum LightingEdit {
    Effect(Effect),
    Colour(Rgb),
    Brightness(u8),
    Period(u16),
}
#[derive(Debug, Clone, Copy)]
pub struct EffectFields {
    pub colour: bool,
    pub period: bool,
}
pub fn effect_fields(effect: Effect) -> EffectFields {
    EffectFields {
        colour: matches!(
            effect,
            Effect::Static | Effect::Breathing | Effect::Reactive | Effect::Starlight
        ),
        period: matches!(
            effect,
            Effect::Breathing
                | Effect::Spectrum
                | Effect::Wave
                | Effect::Reactive
                | Effect::Starlight
        ),
    }
}
fn invalid(cap: Capability, message: &str) -> SettingsError {
    SettingsError::Invalid(cap, message.into())
}
pub fn edit_mouse(
    device: &Device,
    settings: &mut DeviceSettings,
    edit: MouseEdit,
) -> Result<bool, SettingsError> {
    let mut next = settings.clone();
    let DeviceSettings::Mouse(s) = &mut next else {
        return Err(SettingsError::WrongKind);
    };
    let cap = match &edit {
        MouseEdit::SelectStage(_)
        | MouseEdit::AddStage
        | MouseEdit::RestoreStage(_)
        | MouseEdit::RemoveStage(_)
        | MouseEdit::Dpi { .. }
        | MouseEdit::SeparateXY(_) => Capability::Sensitivity,
        MouseEdit::Polling(_) => Capability::PollingRate,
        MouseEdit::LiftOff(_) | MouseEdit::Asymmetric(_) => Capability::LiftOff,
        MouseEdit::Sleep(_) | MouseEdit::LowBattery(_) => Capability::Power,
        MouseEdit::Assign { .. } => Capability::Buttons,
    };
    if device.kind != DeviceKind::Mouse {
        return Err(SettingsError::WrongKind);
    }
    if device.level(cap) != CapLevel::Full {
        return Err(invalid(cap, "This capability is not fully mapped"));
    }
    let bad = || invalid(cap, "Choice or index is outside advertised limits");
    match edit {
        edit @ (MouseEdit::SelectStage(_)
        | MouseEdit::AddStage
        | MouseEdit::RestoreStage(_)
        | MouseEdit::RemoveStage(_)
        | MouseEdit::Dpi { .. }
        | MouseEdit::SeparateXY(_)) => {
            if !edit_sensitivity(&mut s.sensitivity, device.limits.max_stages, edit) {
                return Err(bad());
            }
        }
        MouseEdit::Polling(value) => s.polling_hz = value,
        MouseEdit::LiftOff(value) => s.sensor.lift_off = value,
        MouseEdit::Asymmetric(value) => s.sensor.asymmetric_cutoff = value,
        MouseEdit::Sleep(value) => s.power.as_mut().ok_or_else(bad)?.sleep_after_min = value,
        MouseEdit::LowBattery(value) => s.power.as_mut().ok_or_else(bad)?.low_battery_pct = value,
        MouseEdit::Assign {
            layer,
            button,
            value,
        } => {
            *s.buttons
                .get_mut(layer)
                .and_then(|v| v.get_mut(button))
                .ok_or_else(bad)? = value
        }
    }
    next.validate_capability(device, cap)?;
    let changed = next != *settings;
    *settings = next;
    Ok(changed)
}
pub(crate) fn edit_sensitivity(
    sensitivity: &mut Sensitivity,
    max_stages: usize,
    edit: MouseEdit,
) -> bool {
    match edit {
        MouseEdit::SelectStage(index) => {
            if index >= sensitivity.stages.len() {
                return false;
            }
            sensitivity.active = index;
        }
        MouseEdit::AddStage => {
            if sensitivity.stages.len() >= max_stages {
                return false;
            }
            let Some(&value) = sensitivity.stages.get(sensitivity.active) else {
                return false;
            };
            sensitivity.stages.push(value);
            sensitivity.active = sensitivity.stages.len() - 1;
        }
        MouseEdit::RemoveStage(index) => {
            if sensitivity.stages.len() <= 1 || index >= sensitivity.stages.len() {
                return false;
            }
            sensitivity.stages.remove(index);
            sensitivity.active = if index < sensitivity.active {
                sensitivity.active - 1
            } else {
                sensitivity.active.min(sensitivity.stages.len() - 1)
            };
        }
        MouseEdit::Dpi { axis, value } => {
            if axis > 1 {
                return false;
            }
            let Some(stage) = sensitivity.stages.get_mut(sensitivity.active) else {
                return false;
            };
            stage[axis] = value;
            if !sensitivity.separate_xy {
                *stage = [value, value]
            }
        }
        MouseEdit::SeparateXY(value) => {
            sensitivity.separate_xy = value;
            if !value {
                for stage in &mut sensitivity.stages {
                    stage[1] = stage[0]
                }
            }
        }
        _ => return false,
    }
    true
}

fn targets_valid(device: &Device, targets: &[String]) -> bool {
    !targets.is_empty()
        && targets.iter().enumerate().all(|(i, id)| {
            !targets[..i].contains(id) && device.limits.zones.iter().any(|z| &z.id == id)
        })
}
pub fn edit_lighting(
    device: &Device,
    settings: &mut DeviceSettings,
    targets: &[String],
    edit: LightingEdit,
) -> Result<bool, SettingsError> {
    let cap = Capability::Lighting;
    if device.level(cap) != CapLevel::Full || !targets_valid(device, targets) {
        return Err(invalid(
            cap,
            "Lighting zones are unavailable or not fully mapped",
        ));
    }
    if !settings.kind_matches(device.kind) {
        return Err(SettingsError::WrongKind);
    }
    let mut next = settings.clone();
    for id in targets {
        let zone = next
            .lighting_mut()
            .zones
            .iter_mut()
            .find(|z| &z.zone == id)
            .ok_or_else(|| invalid(cap, "Zone settings missing"))?;
        match edit {
            LightingEdit::Effect(v) => zone.effect = v,
            LightingEdit::Colour(v) => zone.color = v,
            LightingEdit::Brightness(v) => zone.brightness_pct = v,
            LightingEdit::Period(v) => zone.period_ms = v,
        }
    }
    next.validate_capability(device, cap)?;
    let changed = next != *settings;
    *settings = next;
    Ok(changed)
}
pub fn zone_effects(device: &Device, targets: &[String]) -> Vec<Effect> {
    if !targets_valid(device, targets) {
        return vec![];
    }
    let Some(first) = device.limits.zones.iter().find(|z| z.id == targets[0]) else {
        return vec![];
    };
    first
        .effects
        .iter()
        .copied()
        .filter(|e| {
            targets.iter().all(|id| {
                device
                    .limits
                    .zones
                    .iter()
                    .any(|z| &z.id == id && z.effects.contains(e))
            })
        })
        .collect()
}
