//! Keyboard draft mutations have no backend access or implicit writes.
use razinux_core::{device::*, settings::*};
use std::collections::BTreeSet;
#[derive(Debug, Clone)]
pub enum KeyboardEdit {
    Remap {
        layer: usize,
        key: String,
        tap: Assignment,
        hold: Option<Assignment>,
    },
    Reset {
        layer: usize,
        key: String,
    },
    GameMode(bool),
    Polling(u16),
    Layout(String),
}
#[derive(Debug, Clone)]
pub enum LayerEdit {
    Add,
    Duplicate(LayerId),
    Remove(LayerId),
    Move {
        id: LayerId,
        to: usize,
    },
    Name {
        id: LayerId,
        value: String,
    },
    Enabled {
        id: LayerId,
        value: bool,
    },
    Effect {
        id: LayerId,
        value: Effect,
    },
    Keys {
        id: LayerId,
        value: BTreeSet<String>,
    },
    Colour {
        id: LayerId,
        value: Rgb,
    },
    Speed {
        id: LayerId,
        value: u8,
    },
    Brightness {
        id: LayerId,
        value: u8,
    },
    Direction {
        id: LayerId,
        value: Direction,
    },
}
fn bad(cap: Capability, message: &str) -> SettingsError {
    SettingsError::Invalid(cap, message.into())
}
pub fn edit_keyboard(
    device: &Device,
    settings: &mut DeviceSettings,
    edit: KeyboardEdit,
) -> Result<bool, SettingsError> {
    if device.kind != DeviceKind::Keyboard {
        return Err(SettingsError::WrongKind);
    }
    let mut next = settings.clone();
    let DeviceSettings::Keyboard(s) = &mut next else {
        return Err(SettingsError::WrongKind);
    };
    let cap = match &edit {
        KeyboardEdit::Remap { layer: 1, .. } | KeyboardEdit::Reset { layer: 1, .. } => {
            Capability::FnLayer
        }
        KeyboardEdit::Remap { .. } | KeyboardEdit::Reset { .. } => Capability::Keys,
        KeyboardEdit::GameMode(_) => Capability::GameMode,
        KeyboardEdit::Polling(_) => Capability::PollingRate,
        KeyboardEdit::Layout(_) => Capability::Layout,
    };
    if device.level(cap) != CapLevel::Full {
        return Err(bad(cap, "This capability is not fully mapped"));
    }
    let valid_key = |key: &str| device.limits.keys.iter().any(|k| k.code == key);
    let supported = |a: &Assignment| match a {
        Assignment::Macro(_) => device.level(Capability::Macros) == CapLevel::Full,
        Assignment::HoldLayer => device.level(Capability::FnLayer) == CapLevel::Full,
        _ => true,
    };
    match edit {
        KeyboardEdit::Remap {
            layer,
            key,
            tap,
            hold,
        } => {
            if layer >= s.keymap.len()
                || !valid_key(&key)
                || !supported(&tap)
                || !hold.as_ref().is_none_or(supported)
            {
                return Err(bad(cap, "Key, layer or assignment unavailable"));
            }
            let map = &mut s.keymap[layer];
            let index = map.iter().position(|r| r.key == key);
            if tap == Assignment::Key(key.clone()) && hold.is_none() {
                if let Some(index) = index {
                    map.remove(index);
                }
            } else {
                let remap = KeyRemap {
                    key,
                    on_tap: tap,
                    on_hold: hold,
                };
                if let Some(index) = index {
                    map[index] = remap
                } else {
                    map.push(remap)
                }
            }
        }
        KeyboardEdit::Reset { layer, key } => {
            if layer >= s.keymap.len() || !valid_key(&key) {
                return Err(bad(cap, "Key or layer unavailable"));
            }
            s.keymap[layer].retain(|r| r.key != key);
        }
        KeyboardEdit::GameMode(v) => s.game_mode = v,
        KeyboardEdit::Polling(v) => s.polling_hz = v,
        KeyboardEdit::Layout(v) => s.layout = v,
    }
    next.validate_capability(device, cap)?;
    let changed = next != *settings;
    *settings = next;
    Ok(changed)
}
pub fn edit_layer(
    device: &Device,
    settings: &mut DeviceSettings,
    edit: LayerEdit,
) -> Result<bool, SettingsError> {
    let cap = Capability::Lighting;
    if device.kind != DeviceKind::Keyboard || !matches!(settings, DeviceSettings::Keyboard(_)) {
        return Err(SettingsError::WrongKind);
    }
    if device.level(cap) != CapLevel::Full {
        return Err(bad(cap, "Lighting is not fully mapped"));
    }
    let mut next = settings.clone();
    let layers = &mut next.lighting_mut().layers;
    let find = |id: LayerId, layers: &Vec<LightLayer>| {
        layers
            .iter()
            .position(|l| l.id == id)
            .ok_or_else(|| bad(cap, "Layer unavailable"))
    };
    match edit {
        LayerEdit::Add => {
            let effect = device
                .limits
                .per_key_effects
                .iter()
                .copied()
                .find(|e| *e == Effect::Static)
                .or_else(|| device.limits.per_key_effects.first().copied())
                .ok_or_else(|| bad(cap, "No advertised effect"))?;
            layers.push(LightLayer {
                id: LayerId::new_v4(),
                name: "New layer".into(),
                effect,
                keys: device.limits.keys.iter().map(|k| k.code.clone()).collect(),
                color: [255; 3],
                speed_pct: 50,
                brightness_pct: 100,
                direction: Direction::Left,
                enabled: true,
            });
        }
        LayerEdit::Duplicate(id) => {
            let mut layer = layers[find(id, layers)?].clone();
            layer.id = LayerId::new_v4();
            layer.name = format!("{} copy", layer.name.chars().take(123).collect::<String>());
            layers.push(layer);
        }
        LayerEdit::Remove(id) => {
            let index = find(id, layers)?;
            layers.remove(index);
        }
        LayerEdit::Move { id, to } => {
            let index = find(id, layers)?;
            if to >= layers.len() {
                return Err(bad(cap, "Layer position unavailable"));
            }
            let layer = layers.remove(index);
            layers.insert(to, layer);
        }
        edit => {
            let id = match &edit {
                LayerEdit::Name { id, .. }
                | LayerEdit::Enabled { id, .. }
                | LayerEdit::Effect { id, .. }
                | LayerEdit::Keys { id, .. }
                | LayerEdit::Colour { id, .. }
                | LayerEdit::Speed { id, .. }
                | LayerEdit::Brightness { id, .. }
                | LayerEdit::Direction { id, .. } => *id,
                _ => unreachable!(),
            };
            let index = find(id, layers)?;
            let layer = &mut layers[index];
            match edit {
                LayerEdit::Name { value, .. } => layer.name = value,
                LayerEdit::Enabled { value, .. } => layer.enabled = value,
                LayerEdit::Effect { value, .. } => {
                    layer.effect = value;
                    if value == Effect::Wave
                        && !device.limits.layer_directions.contains(&layer.direction)
                    {
                        layer.direction = *device
                            .limits
                            .layer_directions
                            .first()
                            .ok_or_else(|| bad(cap, "No advertised wave direction"))?;
                    }
                }
                LayerEdit::Keys { value, .. } => layer.keys = value,
                LayerEdit::Colour { value, .. } => layer.color = value,
                LayerEdit::Speed { value, .. } => layer.speed_pct = value,
                LayerEdit::Brightness { value, .. } => layer.brightness_pct = value,
                LayerEdit::Direction { value, .. } => layer.direction = value,
                _ => unreachable!(),
            }
        }
    }
    next.validate_capability(device, cap)?;
    let changed = next != *settings;
    *settings = next;
    Ok(changed)
}
/// Configured colour snapshot; external/reactive/animated effect evaluation is separate.
pub fn configured_colours(
    device: &Device,
    layers: &[LightLayer],
) -> std::collections::BTreeMap<String, Rgb> {
    device
        .limits
        .keys
        .iter()
        .map(|key| {
            let colour = layers
                .iter()
                .rev()
                .find(|l| l.enabled && l.keys.contains(&key.code))
                .map_or([0; 3], |layer| {
                    if layer.effect == Effect::Off {
                        [0; 3]
                    } else {
                        layer.color.map(|channel| {
                            ((u16::from(channel) * u16::from(layer.brightness_pct.min(100)) + 50)
                                / 100) as u8
                        })
                    }
                });
            (key.code.clone(), colour)
        })
        .collect()
}
