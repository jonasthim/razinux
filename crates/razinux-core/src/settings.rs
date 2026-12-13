//! Settings are editable intent; validation uses the device's reported limits.
use crate::device::{Capability, Device, DeviceKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
pub type Rgb = [u8; 3];
pub type LayerId = uuid::Uuid;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    Off,
    Static,
    Breathing,
    Spectrum,
    Wave,
    Reactive,
    Starlight,
    Audio,
    Screen,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LiftOff {
    Low,
    Medium,
    High,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseAction {
    LeftClick,
    RightClick,
    MiddleClick,
    Forward,
    Back,
    ScrollUp,
    ScrollDown,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MediaKey {
    PlayPause,
    Next,
    Previous,
    VolumeUp,
    VolumeDown,
    Mute,
    MicVolumeUp,
    MicVolumeDown,
    MuteMic,
    MuteAll,
}

impl MediaKey {
    pub fn label(self) -> &'static str {
        match self {
            Self::PlayPause => "Play / pause",
            Self::Next => "Next",
            Self::Previous => "Previous",
            Self::VolumeUp => "Volume up",
            Self::VolumeDown => "Volume down",
            Self::Mute => "Mute",
            Self::MicVolumeUp => "Microphone volume up",
            Self::MicVolumeDown => "Microphone volume down",
            Self::MuteMic => "Mute microphone",
            Self::MuteAll => "Mute all audio",
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Assignment {
    Mouse(MouseAction),
    Key(String),
    Macro(uuid::Uuid),
    Media(MediaKey),
    CycleStage,
    HoldLayer,
    Disabled,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneLighting {
    pub zone: String,
    pub effect: Effect,
    pub color: Rgb,
    pub brightness_pct: u8,
    pub period_ms: u16,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LightLayer {
    pub id: uuid::Uuid,
    pub name: String,
    pub effect: Effect,
    pub keys: BTreeSet<String>,
    pub color: Rgb,
    pub speed_pct: u8,
    pub brightness_pct: u8,
    pub direction: Direction,
    pub enabled: bool,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LightingSettings {
    pub zones: Vec<ZoneLighting>,
    pub layers: Vec<LightLayer>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sensitivity {
    pub stages: Vec<[u16; 2]>,
    pub active: usize,
    pub separate_xy: bool,
}
impl Sensitivity {
    pub(crate) fn valid_stored(&self) -> bool {
        !self.stages.is_empty()
            && self.stages.len() <= 64
            && self.active < self.stages.len()
            && self
                .stages
                .iter()
                .all(|v| !v.contains(&0) && (self.separate_xy || v[0] == v[1]))
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sensor {
    pub lift_off: LiftOff,
    pub asymmetric_cutoff: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Power {
    pub sleep_after_min: u16,
    pub low_battery_pct: u16,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MouseSettings {
    pub sensitivity: Sensitivity,
    pub polling_hz: u16,
    pub sensor: Sensor,
    pub power: Option<Power>,
    pub buttons: [Vec<Assignment>; 2],
    pub lighting: LightingSettings,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyRemap {
    pub key: String,
    pub on_tap: Assignment,
    pub on_hold: Option<Assignment>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyboardSettings {
    pub lighting: LightingSettings,
    pub keymap: [Vec<KeyRemap>; 2],
    pub game_mode: bool,
    pub polling_hz: u16,
    pub layout: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AudioSettings {
    pub equalizer: Vec<i8>,
    pub haptics_pct: u8,
    pub sidetone_pct: u8,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeadsetSettings {
    pub lighting: LightingSettings,
    pub audio: Option<AudioSettings>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceSettings {
    Mouse(MouseSettings),
    Keyboard(KeyboardSettings),
    Headset(HeadsetSettings),
    Lighting(LightingSettings),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsError {
    WrongKind,
    Invalid(Capability, String),
}
impl DeviceSettings {
    pub fn kind_matches(&self, kind: DeviceKind) -> bool {
        matches!(
            (self, kind),
            (Self::Mouse(_), DeviceKind::Mouse)
                | (Self::Keyboard(_), DeviceKind::Keyboard)
                | (Self::Headset(_), DeviceKind::Headset)
                | (
                    Self::Lighting(_),
                    DeviceKind::Mat | DeviceKind::Dock | DeviceKind::Other
                )
        )
    }
    pub fn lighting(&self) -> &LightingSettings {
        match self {
            Self::Mouse(s) => &s.lighting,
            Self::Keyboard(s) => &s.lighting,
            Self::Headset(s) => &s.lighting,
            Self::Lighting(s) => s,
        }
    }
    pub fn lighting_mut(&mut self) -> &mut LightingSettings {
        match self {
            Self::Mouse(s) => &mut s.lighting,
            Self::Keyboard(s) => &mut s.lighting,
            Self::Headset(s) => &mut s.lighting,
            Self::Lighting(s) => s,
        }
    }
    pub fn changed_capabilities(&self, other: &Self) -> Result<Vec<Capability>, SettingsError> {
        use Capability::*;
        let mut changed = vec![];
        macro_rules! field {
            ($a:expr,$b:expr,$cap:expr) => {
                if $a != $b {
                    changed.push($cap);
                }
            };
        }
        match (self, other) {
            (Self::Mouse(a), Self::Mouse(b)) => {
                field!(a.sensitivity, b.sensitivity, Sensitivity);
                field!(a.polling_hz, b.polling_hz, PollingRate);
                field!(a.sensor, b.sensor, LiftOff);
                field!(a.power, b.power, Power);
                field!(a.buttons, b.buttons, Buttons);
            }
            (Self::Keyboard(a), Self::Keyboard(b)) => {
                field!(a.keymap[0], b.keymap[0], Keys);
                field!(a.keymap[1], b.keymap[1], FnLayer);
                field!(a.game_mode, b.game_mode, GameMode);
                field!(a.polling_hz, b.polling_hz, PollingRate);
                field!(a.layout, b.layout, Layout);
            }
            (Self::Headset(a), Self::Headset(b)) => {
                field!(a.audio, b.audio, Audio);
            }
            (Self::Lighting(_), Self::Lighting(_)) => {}
            _ => return Err(SettingsError::WrongKind),
        }
        field!(self.lighting(), other.lighting(), Lighting);
        Ok(changed)
    }
    pub fn validate_capability(
        &self,
        device: &Device,
        cap: Capability,
    ) -> Result<(), SettingsError> {
        if !self.kind_matches(device.kind) {
            return Err(SettingsError::WrongKind);
        }
        let bad = |message: &str| SettingsError::Invalid(cap, message.into());
        let limits = &device.limits;
        match (self, cap) {
            (_, Capability::Lighting) => validate_lighting(self.lighting(), device)?,
            (Self::Mouse(s), Capability::Sensitivity) => {
                let range = limits
                    .sensitivity
                    .ok_or_else(|| bad("Sensitivity limits unavailable"))?;
                if s.sensitivity.stages.is_empty()
                    || s.sensitivity.stages.len() > limits.max_stages
                    || s.sensitivity.active >= s.sensitivity.stages.len()
                {
                    return Err(bad("Invalid sensitivity stage selection"));
                }
                for stage in &s.sensitivity.stages {
                    if !stage.iter().all(|v| range.contains(*v))
                        || (!s.sensitivity.separate_xy && stage[0] != stage[1])
                    {
                        return Err(bad("Sensitivity is outside the advertised range or step"));
                    }
                }
            }
            (
                Self::Mouse(MouseSettings { polling_hz, .. })
                | Self::Keyboard(KeyboardSettings { polling_hz, .. }),
                Capability::PollingRate,
            ) if !limits.polling_hz.contains(polling_hz) => {
                return Err(bad("Polling rate unavailable"));
            }
            (Self::Mouse(s), Capability::LiftOff)
                if !limits.lift_off.contains(&s.sensor.lift_off)
                    || (s.sensor.asymmetric_cutoff && !limits.asymmetric_cutoff) =>
            {
                return Err(bad("Lift-off choice unavailable"));
            }
            (Self::Mouse(s), Capability::Power) => {
                let power = s
                    .power
                    .as_ref()
                    .ok_or_else(|| bad("Power settings missing"))?;
                if !limits
                    .sleep_minutes
                    .is_some_and(|r| r.contains(power.sleep_after_min))
                    || !limits
                        .low_battery_pct
                        .is_some_and(|r| r.contains(power.low_battery_pct))
                {
                    return Err(bad("Power setting is outside advertised limits"));
                }
            }
            (Self::Mouse(s), Capability::Buttons) => {
                for layer in &s.buttons {
                    if layer.len() != limits.buttons.len()
                        || !layer.contains(&Assignment::Mouse(MouseAction::LeftClick))
                    {
                        return Err(bad(
                            "Each button layer needs a left click and the advertised button count",
                        ));
                    }
                    if !layer.iter().all(valid_assignment) {
                        return Err(bad("Invalid button assignment"));
                    }
                }
            }
            (Self::Keyboard(s), Capability::Keys | Capability::FnLayer) => {
                let layer = &s.keymap[usize::from(cap == Capability::FnLayer)];
                let mut keys = BTreeSet::new();
                for remap in layer {
                    if !keys.insert(&remap.key)
                        || !limits.keys.iter().any(|k| k.code == remap.key)
                        || !valid_assignment(&remap.on_tap)
                        || !remap.on_hold.as_ref().is_none_or(valid_assignment)
                    {
                        return Err(bad("Invalid or duplicated key remap"));
                    }
                }
            }
            (Self::Keyboard(s), Capability::Layout) if !limits.layouts.contains(&s.layout) => {
                return Err(bad("Keyboard layout unavailable"));
            }
            (Self::Keyboard(_), Capability::GameMode) => {}
            (Self::Headset(s), Capability::Audio) => {
                if let Some(a) = &s.audio
                    && (a.equalizer.len() > 32
                        || a.equalizer.iter().any(|v| !(-12..=12).contains(v))
                        || a.haptics_pct > 100
                        || a.sidetone_pct > 100)
                {
                    return Err(bad("Invalid audio values"));
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub fn copy_capability_from(
        &mut self,
        other: &Self,
        cap: Capability,
    ) -> Result<(), SettingsError> {
        if cap == Capability::Lighting {
            if std::mem::discriminant(self) != std::mem::discriminant(other) {
                return Err(SettingsError::WrongKind);
            }
            *self.lighting_mut() = other.lighting().clone();
            return Ok(());
        }
        match (self, other) {
            (Self::Mouse(a), Self::Mouse(b)) => match cap {
                Capability::Sensitivity => a.sensitivity = b.sensitivity.clone(),
                Capability::PollingRate => a.polling_hz = b.polling_hz,
                Capability::LiftOff => a.sensor = b.sensor.clone(),
                Capability::Power => a.power = b.power.clone(),
                Capability::Buttons => a.buttons = b.buttons.clone(),
                _ => {}
            },
            (Self::Keyboard(a), Self::Keyboard(b)) => match cap {
                Capability::Keys => a.keymap[0] = b.keymap[0].clone(),
                Capability::FnLayer => a.keymap[1] = b.keymap[1].clone(),
                Capability::PollingRate => a.polling_hz = b.polling_hz,
                Capability::Layout => a.layout = b.layout.clone(),
                Capability::GameMode => a.game_mode = b.game_mode,
                _ => {}
            },
            (Self::Headset(a), Self::Headset(b)) => {
                if cap == Capability::Audio {
                    a.audio = b.audio.clone();
                }
            }
            (Self::Lighting(_), Self::Lighting(_)) => {}
            _ => return Err(SettingsError::WrongKind),
        }
        Ok(())
    }
    pub fn validate(&self, device: &Device) -> Result<(), SettingsError> {
        if !self.kind_matches(device.kind) {
            return Err(SettingsError::WrongKind);
        }
        for (&cap, &level) in &device.capabilities {
            if matches!(
                level,
                crate::device::CapLevel::Full | crate::device::CapLevel::Partial
            ) {
                self.validate_capability(device, cap)?;
            }
        }
        Ok(())
    }
}
fn valid_assignment(a: &Assignment) -> bool {
    match a {
        Assignment::Key(code) => {
            !code.is_empty() && code.len() <= 64 && !code.chars().any(char::is_control)
        }
        Assignment::Macro(id) => !id.is_nil(),
        _ => true,
    }
}
fn validate_lighting(light: &LightingSettings, device: &Device) -> Result<(), SettingsError> {
    let bad = |m: &str| SettingsError::Invalid(Capability::Lighting, m.into());
    let limits = &device.limits;
    if light.zones.len() != limits.zones.len()
        || light.layers.len() > limits.max_light_layers.min(64)
    {
        return Err(bad("Lighting shape does not match advertised limits"));
    }
    let mut zones = BTreeSet::new();
    for zone in &light.zones {
        let allowed = limits
            .zones
            .iter()
            .find(|z| z.id == zone.zone)
            .ok_or_else(|| bad("Unknown lighting zone"))?;
        if !zones.insert(&zone.zone)
            || !allowed.effects.contains(&zone.effect)
            || zone.brightness_pct > 100
            || !limits.period_ms.is_some_and(|r| r.contains(zone.period_ms))
        {
            return Err(bad("Invalid zone effect or value"));
        }
    }
    if !light.layers.is_empty() && limits.keys.is_empty() {
        return Err(bad("Per-key lighting unavailable"));
    }
    let mut layer_ids = BTreeSet::new();
    for layer in &light.layers {
        if layer.id.is_nil()
            || !layer_ids.insert(layer.id)
            || layer.name.trim().is_empty()
            || layer.name.chars().count() > 128
            || layer.name.chars().any(char::is_control)
            || !limits.per_key_effects.contains(&layer.effect)
            || (layer.effect == Effect::Wave && !limits.layer_directions.contains(&layer.direction))
            || layer.speed_pct > 100
            || layer.brightness_pct > 100
            || !layer
                .keys
                .iter()
                .all(|key| limits.keys.iter().any(|k| k.code == *key))
        {
            return Err(bad("Invalid lighting layer or selected keys"));
        }
    }
    Ok(())
}

impl std::fmt::Display for SettingsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WrongKind => f.write_str("Settings belong to a different device type"),
            Self::Invalid(_, message) => f.write_str(message),
        }
    }
}
impl std::error::Error for SettingsError {}

impl DeviceSettings {
    /// Structural intent checks for offline/imported settings. These do not imply
    /// hardware support: advertised ranges and choices are checked again on apply.
    pub fn validate_stored(&self) -> Result<(), SettingsError> {
        let light = self.lighting();
        let bad = |cap, message: &str| SettingsError::Invalid(cap, message.into());
        if light.zones.len() > 512 || light.layers.len() > 64 {
            return Err(bad(
                Capability::Lighting,
                "Too many lighting zones or layers",
            ));
        }
        let mut zones = BTreeSet::new();
        let mut layers = BTreeSet::new();
        for z in &light.zones {
            if !stored_text(&z.zone, 128)
                || !zones.insert(&z.zone)
                || z.brightness_pct > 100
                || z.period_ms == 0
            {
                return Err(bad(Capability::Lighting, "Invalid stored lighting zone"));
            }
        }
        for l in &light.layers {
            if l.id.is_nil()
                || !layers.insert(l.id)
                || !stored_text(&l.name, 128)
                || l.keys.len() > 4096
                || l.keys.iter().any(|k| !stored_text(k, 64))
                || l.brightness_pct > 100
                || l.speed_pct > 100
            {
                return Err(bad(Capability::Lighting, "Invalid stored lighting layer"));
            }
        }
        match self {
            Self::Mouse(s) => {
                if !s.sensitivity.valid_stored() {
                    return Err(bad(
                        Capability::Sensitivity,
                        "Invalid stored sensitivity stages",
                    ));
                }
                if s.polling_hz == 0 {
                    return Err(bad(
                        Capability::PollingRate,
                        "Polling rate must be positive",
                    ));
                }
                if s.power.as_ref().is_some_and(|p| p.low_battery_pct > 100) {
                    return Err(bad(Capability::Power, "Invalid low battery threshold"));
                }
                if s.buttons[0].len() != s.buttons[1].len()
                    || s.buttons.iter().any(|l| {
                        l.is_empty()
                            || l.len() > 512
                            || !l.contains(&Assignment::Mouse(MouseAction::LeftClick))
                            || l.iter().any(|a| !valid_assignment(a))
                    })
                {
                    return Err(bad(
                        Capability::Buttons,
                        "Invalid stored assignments or missing left click",
                    ));
                }
            }
            Self::Keyboard(s) => {
                if s.polling_hz == 0 || !stored_text(&s.layout, 256) {
                    return Err(bad(
                        Capability::Layout,
                        "Invalid stored keyboard rate or layout",
                    ));
                }
                for (i, keymap) in s.keymap.iter().enumerate() {
                    let mut keys = BTreeSet::new();
                    if keymap.len() > 4096
                        || keymap.iter().any(|r| {
                            !stored_text(&r.key, 64)
                                || !keys.insert(&r.key)
                                || !valid_assignment(&r.on_tap)
                                || !r.on_hold.as_ref().is_none_or(valid_assignment)
                        })
                    {
                        return Err(bad(
                            if i == 0 {
                                Capability::Keys
                            } else {
                                Capability::FnLayer
                            },
                            "Invalid stored key remaps",
                        ));
                    }
                }
            }
            Self::Headset(s) => {
                if s.audio.as_ref().is_some_and(|a| {
                    a.equalizer.len() > 32
                        || a.equalizer.iter().any(|v| !(-12..=12).contains(v))
                        || a.haptics_pct > 100
                        || a.sidetone_pct > 100
                }) {
                    return Err(bad(Capability::Audio, "Invalid stored audio values"));
                }
            }
            Self::Lighting(_) => {}
        }
        Ok(())
    }
}
fn stored_text(s: &str, max: usize) -> bool {
    !s.trim().is_empty() && s.chars().count() <= max && !s.chars().any(char::is_control)
}
