//! Explicit demonstration backend. Samples are fictional support data from the UI handoff.
//! No device discovery, OS access or real hardware commands are reachable here.
use crate::{backend::*, device::*, settings::*, workspace::*};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;
pub const MOUSE_ID: DeviceId = Uuid::from_u128(0x15a20000_0000_4000_8000_000000000001);
pub const KEYBOARD_ID: DeviceId = Uuid::from_u128(0x15a20000_0000_4000_8000_000000000002);
pub const HEADSET_ID: DeviceId = Uuid::from_u128(0x15a20000_0000_4000_8000_000000000003);
const QUICK_BUY: Uuid = Uuid::from_u128(0x15a20000_0000_4000_8000_000000000101);
const SCREENSHOT: Uuid = Uuid::from_u128(0x15a20000_0000_4000_8000_000000000102);
struct Entry {
    device: Device,
    settings: DeviceSettings,
    preview: Option<LightingSettings>,
}
struct MockCapture {
    handle: crate::capture::CaptureHandle,
    next: usize,
    last_poll: u64,
}
pub struct MockBackend {
    capture: Option<MockCapture>,
    entries: Vec<Entry>,
    profiles: Vec<SavedProfile>,
    macros: Vec<Macro>,
    rules: Vec<AppRule>,
    pub active_profile: Uuid,
}
impl Default for MockBackend {
    fn default() -> Self {
        Self::new()
    }
}
impl MockBackend {
    pub fn new() -> Self {
        let entries = sample_devices();
        for entry in &entries {
            debug_assert!(
                entry.settings.validate(&entry.device).is_ok(),
                "Invalid sample settings for {}",
                entry.device.model
            );
        }
        let profiles = sample_profiles(&entries);
        let active_profile = profiles[0].id;
        let rules = vec![
            AppRule {
                id: Uuid::from_u128(501),
                label: "Steam games".into(),
                window_class: "steam_app_*".into(),
                profile: profiles[1].id,
                enabled: true,
            },
            AppRule {
                id: Uuid::from_u128(502),
                label: "Kdenlive".into(),
                window_class: "org.kde.kdenlive".into(),
                profile: profiles[2].id,
                enabled: true,
            },
            AppRule {
                id: Uuid::from_u128(503),
                label: "Blender".into(),
                window_class: "blender".into(),
                profile: profiles[2].id,
                enabled: true,
            },
        ];
        Self {
            capture: None,
            entries,
            profiles,
            macros: sample_macros(),
            rules,
            active_profile,
        }
    }
    pub fn profiles(&self) -> &[SavedProfile] {
        &self.profiles
    }
    pub fn macros(&self) -> &[Macro] {
        &self.macros
    }
    pub fn app_rules(&self) -> &[AppRule] {
        &self.rules
    }
    /// Demo connectivity control, used by disconnected-state workflows without hardware.
    pub fn set_connected(&mut self, id: DeviceId, connected: bool) -> Result<(), BackendError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.device.id == id)
            .ok_or(BackendError::NotFound)?;
        entry.device.connected = connected;
        if !connected {
            entry.preview = None;
        }
        Ok(())
    }
    fn entry(&self, id: DeviceId) -> Result<&Entry, BackendError> {
        let entry = self
            .entries
            .iter()
            .find(|e| e.device.id == id)
            .ok_or(BackendError::NotFound)?;
        if !entry.device.connected {
            return Err(BackendError::Disconnected);
        }
        Ok(entry)
    }
    fn entry_mut(&mut self, id: DeviceId) -> Result<&mut Entry, BackendError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.device.id == id)
            .ok_or(BackendError::NotFound)?;
        if !entry.device.connected {
            return Err(BackendError::Disconnected);
        }
        Ok(entry)
    }
}
impl DeviceBackend for MockBackend {
    fn capture_available(&self, device: DeviceId) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.device.id == device && entry.device.connected)
    }
    fn start_capture(
        &mut self,
        device: DeviceId,
    ) -> Result<crate::capture::CaptureHandle, BackendError> {
        if self.capture.is_some() {
            return Err(BackendError::Busy);
        }
        self.entry(device)?;
        let handle = crate::capture::CaptureHandle {
            id: Uuid::new_v4(),
            device,
            origin: crate::capture::CaptureOrigin::Demonstration,
        };
        self.capture = Some(MockCapture {
            handle,
            next: 0,
            last_poll: 0,
        });
        Ok(handle)
    }
    fn poll_capture(
        &mut self,
        handle: crate::capture::CaptureHandle,
        now_ms: u64,
        limit: usize,
    ) -> Result<Vec<Report>, BackendError> {
        let capture = self
            .capture
            .as_ref()
            .filter(|capture| capture.handle == handle)
            .ok_or(BackendError::Stale)?;
        if now_ms < capture.last_poll {
            return Err(BackendError::Stale);
        }
        self.entry(handle.device)?;
        let capture = self.capture.as_mut().expect("capture checked above");
        let mut reports = Vec::new();
        // Authored finite sample traffic from the supplied handoff, never sent to hardware.
        while capture.next < 10 && reports.len() < limit.min(crate::capture::MAX_CAPTURE_POLL) {
            let at_ms = capture.next as u64 * 70;
            if at_ms > now_ms {
                break;
            }
            reports.push(Report {
                at_ms,
                direction: if capture.next.is_multiple_of(2) {
                    ReportDirection::ToDevice
                } else {
                    ReportDirection::FromDevice
                },
                bytes: vec![
                    if capture.next.is_multiple_of(2) {
                        0x00
                    } else {
                        0x02
                    },
                    0x1f,
                    0x00,
                    0x00,
                    0x00,
                    0x02,
                    0x07,
                    0x80,
                    0x00,
                    0xc0 + capture.next as u8,
                    0x00,
                    0x00,
                ],
            });
            capture.next += 1;
        }
        capture.last_poll = now_ms;
        Ok(reports)
    }
    fn stop_capture(&mut self, handle: crate::capture::CaptureHandle) -> Result<(), BackendError> {
        if self
            .capture
            .as_ref()
            .is_none_or(|capture| capture.handle != handle)
        {
            return Err(BackendError::Stale);
        }
        self.capture = None;
        Ok(())
    }

    fn catalogue(&self) -> crate::catalogue::Catalogue {
        crate::catalogue::Catalogue {
            demonstration: true,
            models: self
                .entries
                .iter()
                .map(|entry| (&entry.device).into())
                .collect(),
        }
    }
    fn setup_checks(&mut self) -> Result<SetupReport, BackendError> {
        Ok(SetupReport {
            demonstration: true,
            checks: vec![
                SetupCheck {
                    kind: SetupKind::UsbPolicy,
                    state: CheckState::Done,
                    detail: "Sample result. Native packages install device access automatically."
                        .into(),
                    command: Some("razinux-setup check-access".into()),
                },
                SetupCheck {
                    kind: SetupKind::InputAccess,
                    state: CheckState::NotYet,
                    detail:
                        "Session input access for macros and key remapping is not implemented yet."
                            .into(),
                    command: None,
                },
                SetupCheck {
                    kind: SetupKind::SessionService,
                    state: CheckState::NotYet,
                    detail: "Device/input service integration not implemented. Device controls use demonstration data."
                        .into(),
                    command: None,
                },
            ],
        })
    }
    fn devices(&self) -> Vec<Device> {
        self.entries.iter().map(|e| e.device.clone()).collect()
    }
    fn read(&self, id: DeviceId) -> Result<DeviceSettings, BackendError> {
        let entry = self.entry(id)?;
        let mut settings = entry.settings.clone();
        if let Some(preview) = &entry.preview {
            *settings.lighting_mut() = preview.clone();
        }
        Ok(settings)
    }
    fn apply(
        &mut self,
        id: DeviceId,
        settings: &DeviceSettings,
    ) -> Result<ApplyReport, BackendError> {
        let entry = self.entry_mut(id)?;
        if !settings.kind_matches(entry.device.kind) {
            return Err(BackendError::WrongKind);
        }
        let changed = entry
            .settings
            .changed_capabilities(settings)
            .map_err(BackendError::Invalid)?;
        let mut outcomes = vec![];
        for capability in changed {
            let outcome = if entry.device.level(capability) != CapLevel::Full {
                ApplyOutcome::NotMapped
            } else if let Err(error) = settings.validate_capability(&entry.device, capability) {
                ApplyOutcome::Failed(error.to_string())
            } else {
                entry
                    .settings
                    .copy_capability_from(settings, capability)
                    .map_err(BackendError::Invalid)?;
                ApplyOutcome::Applied
            };
            outcomes.push(CapabilityOutcome {
                capability,
                outcome,
            });
        }
        // Preview is an overlay, never the committed baseline. Explicit apply ends it.
        entry.preview = None;
        Ok(ApplyReport {
            device: id,
            capabilities: outcomes,
        })
    }
    fn preview_lighting(
        &mut self,
        id: DeviceId,
        lighting: &LightingSettings,
    ) -> Result<(), BackendError> {
        let entry = self.entry_mut(id)?;
        if entry.device.level(Capability::Lighting) != CapLevel::Full {
            return Err(BackendError::PreviewUnavailable);
        }
        let mut draft = entry.settings.clone();
        *draft.lighting_mut() = lighting.clone();
        draft
            .validate_capability(&entry.device, Capability::Lighting)
            .map_err(BackendError::Invalid)?;
        entry.preview = Some(lighting.clone());
        Ok(())
    }
    fn restore_lighting(&mut self, id: DeviceId) -> Result<(), BackendError> {
        self.entry_mut(id)?.preview = None;
        Ok(())
    }
}
fn effects() -> Vec<Effect> {
    vec![
        Effect::Static,
        Effect::Breathing,
        Effect::Spectrum,
        Effect::Wave,
        Effect::Reactive,
        Effect::Starlight,
        Effect::Audio,
        Effect::Screen,
        Effect::Off,
    ]
}
fn zones(names: &[(&str, &str)]) -> Vec<LightingZone> {
    names
        .iter()
        .map(|(id, label)| LightingZone {
            id: (*id).into(),
            label: (*label).into(),
            effects: effects(),
        })
        .collect()
}
fn zone_settings(zones: &[LightingZone], color: Rgb, brightness_pct: u8) -> LightingSettings {
    LightingSettings {
        zones: zones
            .iter()
            .map(|z| ZoneLighting {
                zone: z.id.clone(),
                effect: Effect::Static,
                color,
                brightness_pct,
                period_ms: 2000,
            })
            .collect(),
        layers: vec![],
    }
}
fn sample_devices() -> Vec<Entry> {
    use Capability::*;
    let mouse_zones = zones(&[("logo", "Logo"), ("wheel", "Wheel")]);
    let buttons = vec![
        Assignment::Mouse(MouseAction::LeftClick),
        Assignment::Mouse(MouseAction::RightClick),
        Assignment::Mouse(MouseAction::MiddleClick),
        Assignment::CycleStage,
        Assignment::Mouse(MouseAction::Forward),
        Assignment::Macro(QUICK_BUY),
    ];
    let mouse = Entry {
        device: Device {
            id: MOUSE_ID,
            model: "DeathAdder V3 Pro".into(),
            kind: DeviceKind::Mouse,
            connection: Connection::Dongle,
            connected: true,
            battery_pct: Some(76),
            firmware: Some("1.02".into()),
            receiver_firmware: Some("1.01".into()),
            gaps: BTreeMap::new(),
            capabilities: [
                (Sensitivity, CapLevel::Full),
                (PollingRate, CapLevel::Full),
                (LiftOff, CapLevel::Full),
                (Power, CapLevel::Full),
                (Buttons, CapLevel::Full),
                (Macros, CapLevel::Full),
                (Lighting, CapLevel::Full),
                (Battery, CapLevel::Full),
                (OnboardProfiles, CapLevel::Partial),
            ]
            .into(),
            limits: Limits {
                sensitivity: Some(Range {
                    min: 100,
                    max: 32000,
                    step: 50,
                }),
                max_stages: 5,
                polling_hz: vec![125, 500, 1000, 4000, 8000],
                lift_off: vec![
                    crate::settings::LiftOff::Low,
                    crate::settings::LiftOff::Medium,
                    crate::settings::LiftOff::High,
                ],
                asymmetric_cutoff: true,
                buttons: [
                    "Left click",
                    "Right click",
                    "Wheel click",
                    "Top button",
                    "Side front",
                    "Side back",
                ]
                .into_iter()
                .enumerate()
                .map(|(i, s)| ButtonDefinition {
                    label: s.into(),
                    default_assignment: if i == 5 {
                        Assignment::Mouse(MouseAction::Back)
                    } else {
                        buttons[i].clone()
                    },
                    diagram_anchor: Some(
                        [
                            [240, 271],
                            [760, 271],
                            [760, 153],
                            [760, 385],
                            [210, 485],
                            [210, 585],
                        ][i],
                    ),
                })
                .collect(),
                zones: mouse_zones.clone(),
                onboard_slots: 5,
                sleep_minutes: Some(Range {
                    min: 1,
                    max: 15,
                    step: 1,
                }),
                low_battery_pct: Some(Range {
                    min: 5,
                    max: 50,
                    step: 1,
                }),
                period_ms: Some(Range {
                    min: 100,
                    max: 10000,
                    step: 100,
                }),
                ..Default::default()
            },
        },
        settings: DeviceSettings::Mouse(MouseSettings {
            sensitivity: crate::settings::Sensitivity {
                stages: vec![
                    [400, 400],
                    [800, 800],
                    [1600, 1600],
                    [3200, 3200],
                    [6400, 6400],
                ],
                active: 2,
                separate_xy: false,
            },
            polling_hz: 1000,
            sensor: Sensor {
                lift_off: crate::settings::LiftOff::Low,
                asymmetric_cutoff: false,
            },
            power: Some(crate::settings::Power {
                sleep_after_min: 5,
                low_battery_pct: 15,
            }),
            buttons: [buttons.clone(), buttons],
            lighting: zone_settings(&mouse_zones, [92, 225, 230], 80),
        }),
        preview: None,
    };
    let keys = keyboard_keys();
    let all_keys: BTreeSet<_> = keys.iter().map(|k| k.code.clone()).collect();
    let layers = vec![
        LightLayer {
            id: Uuid::from_u128(201),
            name: "Static white".into(),
            effect: Effect::Static,
            keys: ["KeyW", "KeyA", "KeyS", "KeyD"].map(String::from).into(),
            color: [243, 243, 246],
            speed_pct: 60,
            brightness_pct: 90,
            direction: Direction::Left,
            enabled: false,
        },
        LightLayer {
            id: Uuid::from_u128(202),
            name: "Wave".into(),
            effect: Effect::Wave,
            keys: all_keys.clone(),
            color: [127, 178, 255],
            speed_pct: 60,
            brightness_pct: 90,
            direction: Direction::Right,
            enabled: true,
        },
        LightLayer {
            id: Uuid::from_u128(203),
            name: "Reactive".into(),
            effect: Effect::Reactive,
            keys: all_keys,
            color: [165, 148, 255],
            speed_pct: 60,
            brightness_pct: 90,
            direction: Direction::Left,
            enabled: true,
        },
    ];
    let keyboard = Entry {
        device: Device {
            id: KEYBOARD_ID,
            model: "BlackWidow V4 75%".into(),
            kind: DeviceKind::Keyboard,
            connection: Connection::Usb,
            connected: true,
            battery_pct: None,
            firmware: Some("1.04".into()),
            receiver_firmware: None,
            gaps: BTreeMap::new(),
            capabilities: [
                (Lighting, CapLevel::Full),
                (Keys, CapLevel::Full),
                (FnLayer, CapLevel::Full),
                (Macros, CapLevel::Full),
                (VolumeDial, CapLevel::Full),
                (GameMode, CapLevel::Full),
                (PollingRate, CapLevel::Full),
                (Layout, CapLevel::Full),
            ]
            .into(),
            limits: Limits {
                keys,
                polling_hz: vec![125, 500, 1000],
                layouts: ["ISO Nordic", "ANSI US", "ISO UK", "ISO German"]
                    .map(String::from)
                    .into(),
                per_key_effects: effects(),
                max_light_layers: 64,
                layer_directions: vec![Direction::Left, Direction::Right],
                ..Default::default()
            },
        },
        settings: DeviceSettings::Keyboard(KeyboardSettings {
            lighting: LightingSettings {
                zones: vec![],
                layers,
            },
            keymap: [
                vec![
                    KeyRemap {
                        key: "CapsLock".into(),
                        on_tap: Assignment::Key("Escape".into()),
                        on_hold: Some(Assignment::Key("ControlLeft".into())),
                    },
                    KeyRemap {
                        key: "PrintScreen".into(),
                        on_tap: Assignment::Macro(SCREENSHOT),
                        on_hold: None,
                    },
                    KeyRemap {
                        key: "Home".into(),
                        on_tap: Assignment::Media(MediaKey::PlayPause),
                        on_hold: None,
                    },
                ],
                vec![],
            ],
            game_mode: false,
            polling_hz: 1000,
            layout: "ISO Nordic".into(),
        }),
        preview: None,
    };
    let headset_zones = zones(&[("left", "Left"), ("right", "Right")]);
    let headset = Entry {
        device: Device {
            id: HEADSET_ID,
            model: "Kraken V3".into(),
            kind: DeviceKind::Headset,
            connection: Connection::Usb,
            connected: true,
            battery_pct: None,
            firmware: None,
            receiver_firmware: None,
            gaps:[(Audio,CapabilityGap{
                description:"Sample compatibility information. Audio controls are not mapped yet.".into(),
                summary:"Equalizer, haptics, sidetone".into(),
                overview_hint:"Sound uses standard USB audio.".into(),
                features:vec![
                    MissingFeature{label:"Equalizer".into(),state:GapState::NoProtocolData},
                    MissingFeature{label:"Haptic intensity".into(),state:GapState::NoProtocolData},
                    MissingFeature{label:"Sidetone".into(),state:GapState::ObservedNotDecoded},
                ],
                still_works:Some("Sound and the microphone use standard USB audio. Extra device-specific settings are not mapped yet.".into()),
                demonstration:true,
            })].into(),
            capabilities: [(Lighting, CapLevel::Full), (Audio, CapLevel::NotYet)].into(),
            limits: Limits {
                zones: headset_zones.clone(),
                period_ms: Some(Range {
                    min: 100,
                    max: 10000,
                    step: 100,
                }),
                ..Default::default()
            },
        },
        settings: DeviceSettings::Headset(HeadsetSettings {
            lighting: zone_settings(&headset_zones, [243, 243, 246], 60),
            audio: None,
        }),
        preview: None,
    };
    vec![mouse, keyboard, headset]
}
fn keyboard_keys() -> Vec<KeyDefinition> {
    let rows: Vec<Vec<(&str, &str, f32)>> = vec![
        vec![
            ("Escape", "Esc", 1.),
            ("F1", "F1", 1.),
            ("F2", "F2", 1.),
            ("F3", "F3", 1.),
            ("F4", "F4", 1.),
            ("F5", "F5", 1.),
            ("F6", "F6", 1.),
            ("F7", "F7", 1.),
            ("F8", "F8", 1.),
            ("F9", "F9", 1.),
            ("F10", "F10", 1.),
            ("F11", "F11", 1.),
            ("F12", "F12", 1.),
            ("PrintScreen", "PrtSc", 1.),
            ("Delete", "Del", 1.),
            ("Volume", "Vol", 1.),
        ],
        vec![
            ("Backquote", "`", 1.),
            ("Digit1", "1", 1.),
            ("Digit2", "2", 1.),
            ("Digit3", "3", 1.),
            ("Digit4", "4", 1.),
            ("Digit5", "5", 1.),
            ("Digit6", "6", 1.),
            ("Digit7", "7", 1.),
            ("Digit8", "8", 1.),
            ("Digit9", "9", 1.),
            ("Digit0", "0", 1.),
            ("Minus", "-", 1.),
            ("Equal", "=", 1.),
            ("Backspace", "Backspace", 2.),
            ("Home", "Home", 1.),
        ],
        vec![
            ("Tab", "Tab", 1.5),
            ("KeyQ", "Q", 1.),
            ("KeyW", "W", 1.),
            ("KeyE", "E", 1.),
            ("KeyR", "R", 1.),
            ("KeyT", "T", 1.),
            ("KeyY", "Y", 1.),
            ("KeyU", "U", 1.),
            ("KeyI", "I", 1.),
            ("KeyO", "O", 1.),
            ("KeyP", "P", 1.),
            ("BracketLeft", "[", 1.),
            ("BracketRight", "]", 1.),
            ("Backslash", "\\", 1.5),
            ("PageUp", "PgUp", 1.),
        ],
        vec![
            ("CapsLock", "Caps", 1.75),
            ("KeyA", "A", 1.),
            ("KeyS", "S", 1.),
            ("KeyD", "D", 1.),
            ("KeyF", "F", 1.),
            ("KeyG", "G", 1.),
            ("KeyH", "H", 1.),
            ("KeyJ", "J", 1.),
            ("KeyK", "K", 1.),
            ("KeyL", "L", 1.),
            ("Semicolon", ";", 1.),
            ("Quote", "'", 1.),
            ("Enter", "Enter", 2.25),
            ("PageDown", "PgDn", 1.),
        ],
        vec![
            ("ShiftLeft", "Shift", 2.25),
            ("KeyZ", "Z", 1.),
            ("KeyX", "X", 1.),
            ("KeyC", "C", 1.),
            ("KeyV", "V", 1.),
            ("KeyB", "B", 1.),
            ("KeyN", "N", 1.),
            ("KeyM", "M", 1.),
            ("Comma", ",", 1.),
            ("Period", ".", 1.),
            ("Slash", "/", 1.),
            ("ShiftRight", "Shift", 1.75),
            ("ArrowUp", "Up", 1.),
            ("End", "End", 1.),
        ],
        vec![
            ("ControlLeft", "Ctrl", 1.25),
            ("SuperLeft", "Super", 1.25),
            ("AltLeft", "Alt", 1.25),
            ("Space", "", 6.25),
            ("AltRight", "Alt", 1.),
            ("Fn", "Fn", 1.),
            ("ControlRight", "Ctrl", 1.),
            ("ArrowLeft", "Left", 1.),
            ("ArrowDown", "Down", 1.),
            ("ArrowRight", "Right", 1.),
        ],
    ];
    let mut keys = vec![];
    for (y, row) in rows.into_iter().enumerate() {
        let mut x = 0.;
        for (code, label, width) in row {
            keys.push(KeyDefinition {
                code: code.into(),
                name: match code {
                    "CapsLock" => "Caps Lock",
                    "ControlLeft" => "Left Ctrl",
                    "ControlRight" => "Right Ctrl",
                    "SuperLeft" => "Super",
                    "AltLeft" => "Left Alt",
                    "AltRight" => "Right Alt",
                    "ShiftLeft" => "Left Shift",
                    "ShiftRight" => "Right Shift",
                    "Escape" => "Escape",
                    "Space" => "Space",
                    "PrintScreen" => "Print Screen",
                    _ => {
                        if label.is_empty() {
                            code
                        } else {
                            label
                        }
                    }
                }
                .into(),
                label: label.into(),
                x,
                y: y as f32,
                width,
                height: 1.,
                top_overhang: None,
            });
            x += width;
        }
    }
    keys
}
fn sample_profiles(entries: &[Entry]) -> Vec<SavedProfile> {
    [
        ("Desktop", "Default when nothing else matches", 1600, 1000),
        ("Shooter", "When a Steam game is focused", 800, 4000),
        ("Editing", "When Kdenlive or Blender is focused", 3200, 1000),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (name, description, dpi, rate))| {
        let mut devices: BTreeMap<_, _> = entries
            .iter()
            .map(|e| (e.device.id, e.settings.clone()))
            .collect();
        if let Some(DeviceSettings::Mouse(s)) = devices.get_mut(&MOUSE_ID) {
            s.sensitivity.stages[s.sensitivity.active] = [dpi, dpi];
            s.polling_hz = rate;
        }
        if i > 0
            && let Some(s) = devices.get_mut(&HEADSET_ID)
        {
            for zone in &mut s.lighting_mut().zones {
                zone.effect = Effect::Off;
            }
        }
        SavedProfile {
            id: Uuid::from_u128(301 + i as u128),
            name: name.into(),
            description: description.into(),
            device_names: entries
                .iter()
                .map(|e| (e.device.id, e.device.model.clone()))
                .collect(),
            devices,
            imported_keyboards: Default::default(),
            imported_headsets: Default::default(),
            imported_mats: Default::default(),
            imported_mice: Default::default(),
            mouse_macros: Default::default(),
            mouse_keys: Default::default(),
            mouse_buttons: Default::default(),
            mouse_layer_triggers: Default::default(),
        }
    })
    .collect()
}
fn sample_macros() -> Vec<Macro> {
    let quick = vec![
        MacroStep {
            at_us: 0,
            action: StepAction::KeyDown(crate::workspace::MacroKey::DesktopPhysical("KeyB".into())),
        },
        MacroStep {
            at_us: 40_000,
            action: StepAction::KeyUp(crate::workspace::MacroKey::DesktopPhysical("KeyB".into())),
        },
        MacroStep {
            at_us: 40_000,
            action: StepAction::DelayUs(120_000),
        },
        MacroStep {
            at_us: 160_000,
            action: StepAction::KeyDown(crate::workspace::MacroKey::DesktopPhysical(
                "Digit4".into(),
            )),
        },
        MacroStep {
            at_us: 200_000,
            action: StepAction::KeyUp(crate::workspace::MacroKey::DesktopPhysical("Digit4".into())),
        },
        MacroStep {
            at_us: 260_000,
            action: StepAction::KeyDown(crate::workspace::MacroKey::DesktopPhysical(
                "Digit2".into(),
            )),
        },
    ];
    [
        (QUICK_BUY, "Quick buy", quick),
        (
            SCREENSHOT,
            "Screenshot region",
            vec![
                MacroStep {
                    at_us: 0,
                    action: StepAction::KeyDown(crate::workspace::MacroKey::DesktopPhysical(
                        "PrintScreen".into(),
                    )),
                },
                MacroStep {
                    at_us: 40_000,
                    action: StepAction::KeyUp(crate::workspace::MacroKey::DesktopPhysical(
                        "PrintScreen".into(),
                    )),
                },
                MacroStep {
                    at_us: 80_000,
                    action: StepAction::DelayUs(40_000),
                },
            ],
        ),
    ]
    .into_iter()
    .map(|(id, name, steps)| Macro {
        id,
        name: name.into(),
        steps,
        run: RunMode::Once,
        speed_pct: 100,
        keep_delays: true,
    })
    .collect()
}
