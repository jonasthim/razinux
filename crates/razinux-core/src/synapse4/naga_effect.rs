use crate::{
    settings::Rgb,
    workspace::{
        SavedAmbientScreen, SavedAudioGain, SavedCynosaColour, SavedCynosaEffectMode,
        SavedEffectColor, SavedEffectLimits, SavedLightingEffect, SavedLightingEffectKind,
        SavedReactiveDuration, SavedTidalDirection, SavedWaveDirection, SavedWheelDirection,
    },
};
use serde::Deserialize;
use serde_json::{Map, Value};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Selection {
    selected_effect_id: u8,
    selected_effect_setting: Option<Map<String, Value>>,
    region_id: Option<u8>,
    is_global_quick_effect: Option<bool>,
}

/// Unknown selections leave the independent performance and assignment import intact.
pub(super) fn profile_effect(payload: &Value) -> Option<SavedLightingEffect> {
    profile_effect_for(
        payload,
        SavedEffectLimits::new(&SavedLightingEffectKind::NAGA_PRO, &[]),
    )
}

pub(super) fn profile_effect_for(
    payload: &Value,
    limits: SavedEffectLimits,
) -> Option<SavedLightingEffect> {
    if limits.cynosa_pro {
        return cynosa_pro_effect(payload);
    }
    let Selection {
        selected_effect_id: id,
        selected_effect_setting: settings,
        region_id,
        is_global_quick_effect,
    } = Selection::deserialize(payload.get("quickEffects")?).ok()?;
    if region_id.is_some_and(|region| region != 0) || is_global_quick_effect == Some(true) {
        return None;
    }
    let mut settings = settings.unwrap_or_default();
    if let Some(redundant_id) = settings.remove("effectId")
        && redundant_id.as_u64() != Some(u64::from(id))
    {
        return None;
    }

    let effect = match id {
        1 => SavedLightingEffect::Static {
            color: take_rgb(&mut settings, "color1")?,
        },
        2 => SavedLightingEffect::Breathing {
            first: take_color(&mut settings, "color1")?,
            second: take_color(&mut settings, "color2")?,
            random: settings.remove("isRandom")?.as_bool()?,
        },
        3 => SavedLightingEffect::Spectrum,
        4 => SavedLightingEffect::Wave {
            direction: match settings.remove("direction")?.as_u64()? {
                1 => SavedWaveDirection::Left,
                2 => SavedWaveDirection::Right,
                3 => SavedWaveDirection::Up,
                4 => SavedWaveDirection::Down,
                11 => SavedWaveDirection::Clockwise,
                12 => SavedWaveDirection::Anticlockwise,
                _ => return None,
            },
        },
        6 => SavedLightingEffect::Ripple {
            color: take_rgb(&mut settings, "color1")?,
        },
        11 => SavedLightingEffect::Ambient {
            screen: match settings.remove("screen")?.as_str()? {
                "full" => SavedAmbientScreen::Full,
                "left" => SavedAmbientScreen::Left,
                "top" => SavedAmbientScreen::Top,
                "right" => SavedAmbientScreen::Right,
                "bottom" => SavedAmbientScreen::Bottom,
                _ => return None,
            },
        },
        13 => SavedLightingEffect::Wheel {
            direction: match settings.remove("direction")?.as_u64()? {
                1 => SavedWheelDirection::Clockwise,
                2 => SavedWheelDirection::Anticlockwise,
                _ => return None,
            },
        },
        7 => SavedLightingEffect::Starlight {
            first: take_color(&mut settings, "color1")?,
            second: take_color(&mut settings, "color2")?,
            random: settings.remove("isRandom")?.as_bool()?,
            duration: take_duration(&mut settings)?,
        },
        8 => SavedLightingEffect::Fire,
        5 => SavedLightingEffect::Reactive {
            color: take_rgb(&mut settings, "color1")?,
            duration: take_duration(&mut settings)?,
        },
        12 => {
            let gain = match settings.remove("colorBoost")?.as_f64()? * 4.0 {
                quarters if (1.0..=16.0).contains(&quarters) && quarters.fract() == 0.0 => {
                    SavedAudioGain::try_from(quarters as u8).ok()?
                }
                _ => return None,
            };
            let color = match settings.remove("color1") {
                Some(value) => Some(rgb(value.as_str()?)?),
                None => None,
            };
            SavedLightingEffect::Audio { color, gain }
        }
        17 => SavedLightingEffect::Radiate {
            color: take_rgb(&mut settings, "color")?,
            gradient: match settings.remove("type")?.as_str()? {
                "static" => false,
                "gradient pattern" => true,
                _ => return None,
            },
        },
        19 => SavedLightingEffect::Tidal {
            first: take_color(&mut settings, "color1")?,
            second: take_color(&mut settings, "color2")?,
            random: settings.remove("isRandom")?.as_bool()?,
            direction: match settings.remove("direction")?.as_u64()? {
                0 => SavedTidalDirection::In,
                1 => SavedTidalDirection::Out,
                _ => return None,
            },
        },
        _ => return None,
    };
    (settings.is_empty() && limits.permits(effect)).then_some(effect)
}

fn take_duration(settings: &mut Map<String, Value>) -> Option<SavedReactiveDuration> {
    match settings.remove("duration")?.as_u64()? {
        1 => Some(SavedReactiveDuration::Short),
        2 => Some(SavedReactiveDuration::Medium),
        3 => Some(SavedReactiveDuration::Long),
        _ => None,
    }
}

fn take_rgb(settings: &mut Map<String, Value>, key: &str) -> Option<Rgb> {
    rgb(settings.remove(key)?.as_str()?)
}

fn take_color(settings: &mut Map<String, Value>, key: &str) -> Option<SavedEffectColor> {
    let value = settings.remove(key)?;
    match value.as_str()? {
        "no-color" => Some(SavedEffectColor::Blank),
        color => rgb(color).map(SavedEffectColor::Rgb),
    }
}

fn rgb(text: &str) -> Option<Rgb> {
    let hex = text.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let [_, red, green, blue] = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
    Some([red, green, blue])
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct InactiveSelection {
    #[serde(rename = "inActiveEffectId")]
    id: u8,
    #[serde(rename = "inActiveEffectSetting")]
    setting: Map<String, Value>,
}

fn cynosa_pro_effect(payload: &Value) -> Option<SavedLightingEffect> {
    let active = Selection::deserialize(payload.get("quickEffects")?).ok()?;
    if active.region_id.is_some_and(|region| region != 0)
        || active.is_global_quick_effect == Some(true)
    {
        return None;
    }
    let inactive = InactiveSelection::deserialize(payload.get("inActiveQuickEffect")?).ok()?;
    let (active_mode, active_colour) =
        cynosa_pro_colour(active.selected_effect_id, active.selected_effect_setting?)?;
    let (inactive_mode, inactive_colour) = cynosa_pro_colour(inactive.id, inactive.setting)?;
    let (static_colour, breathing_colour) = match (active_mode, inactive_mode) {
        (SavedCynosaEffectMode::Static, SavedCynosaEffectMode::Breathing) => {
            (active_colour, inactive_colour)
        }
        (SavedCynosaEffectMode::Breathing, SavedCynosaEffectMode::Static) => {
            (inactive_colour, active_colour)
        }
        _ => return None,
    };
    let effect = SavedLightingEffect::CynosaPro {
        active: active_mode,
        static_colour,
        breathing_colour,
    };
    SavedEffectLimits::CYNOSA_PRO
        .permits(effect)
        .then_some(effect)
}

fn cynosa_pro_colour(
    id: u8,
    mut settings: Map<String, Value>,
) -> Option<(SavedCynosaEffectMode, SavedCynosaColour)> {
    let colour_value = settings.remove("color1")?;
    let colour = match colour_value.as_str()? {
        "linear-gradient(90deg,#00ff00,#0000ff,#00ffff)" => SavedCynosaColour::Gradient,
        value => match rgb(value)? {
            [0, 255, 0] => SavedCynosaColour::Green,
            [0, 0, 255] => SavedCynosaColour::Blue,
            [0, 255, 255] => SavedCynosaColour::Cyan,
            _ => return None,
        },
    };
    let mode = match id {
        1 if colour != SavedCynosaColour::Gradient => SavedCynosaEffectMode::Static,
        2 | 194 if (id == 194) == (colour == SavedCynosaColour::Gradient) => {
            if settings.remove("color2")?.as_str()? != "no-color"
                || settings.remove("isRandom")?.as_bool()?
            {
                return None;
            }
            SavedCynosaEffectMode::Breathing
        }
        _ => return None,
    };
    settings.is_empty().then_some((mode, colour))
}
