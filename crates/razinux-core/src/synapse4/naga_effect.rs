use crate::{
    settings::Rgb,
    workspace::{
        SavedAmbientScreen, SavedAudioGain, SavedEffectColor, SavedEffectLimits,
        SavedLightingEffect, SavedLightingEffectKind, SavedReactiveDuration, SavedTidalDirection,
        SavedWaveDirection, SavedWheelDirection,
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
