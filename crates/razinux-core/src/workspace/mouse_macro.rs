use crate::{ProfileId, device::Range, settings::MediaKey};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MouseButtonLayer {
    Base,
    Second,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MouseSideplate {
    TwoButtons,
    SixButtons,
    SevenButtons,
    TwelveButtons,
}

impl MouseSideplate {
    pub fn button_count(self) -> u8 {
        match self {
            Self::TwoButtons => 2,
            Self::SixButtons => 6,
            Self::SevenButtons => 7,
            Self::TwelveButtons => 12,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MouseBindingInput {
    PrimaryClick,
    SecondaryClick,
    WheelClick,
    WheelUp,
    WheelDown,
    WheelLeft,
    WheelRight,
    SensitivityUp,
    SensitivityDown,
    ProfileCycle,
    SideFront,
    SideBack,
    RightSideFront,
    RightSideBack,
    SensitivityCycle,
    SensitivityClutch,
    WheelModeToggle,
    FunctionButton,
    AiPromptButton,
    Side { plate: MouseSideplate, position: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MacroBindingPlayback {
    Once,
    Repeat(NonZeroU32),
    WhileHeld,
    Toggle,
    Sequence,
    Queue,
    PhasedMacro,
    Phased,
}

impl MacroBindingPlayback {
    pub const REPEAT_COUNT_RANGE: Range = Range {
        min: 1,
        max: 99,
        step: 1,
    };

    pub(crate) fn is_standard_synapse4(self) -> bool {
        match self {
            Self::Once | Self::WhileHeld | Self::Toggle | Self::Queue => true,
            Self::Repeat(count) => count.get() <= u32::from(Self::REPEAT_COUNT_RANGE.max),
            Self::Sequence | Self::PhasedMacro | Self::Phased => false,
        }
    }
}

pub use MacroBindingPlayback as MouseMacroPlayback;

/// A saved profile binding. Device application and input dispatch consume their own
/// capability models, which must admit this input and playback mode independently.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MouseMacroBinding {
    pub input: MouseBindingInput,
    pub layer: MouseButtonLayer,
    pub macro_id: Uuid,
    pub playback: MouseMacroPlayback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MouseKeyModifier {
    LeftControl,
    LeftShift,
    LeftAlt,
    LeftMeta,
    RightControl,
    RightShift,
    RightAlt,
}

impl MouseKeyModifier {
    pub fn label(self) -> &'static str {
        match self {
            Self::LeftControl => "Left Control",
            Self::LeftShift => "Left Shift",
            Self::LeftAlt => "Left Alt",
            Self::LeftMeta => "Left Meta",
            Self::RightControl => "Right Control",
            Self::RightShift => "Right Shift",
            Self::RightAlt => "Right Alt",
        }
    }
}

/// A saved key or chord on the USB Keyboard/Keypad usage page.
/// A matching device or host input path needs its own Apply support.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MouseKeyBinding {
    pub input: MouseBindingInput,
    pub layer: MouseButtonLayer,
    pub hid_usage: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modifiers: Vec<MouseKeyModifier>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseAiPromptKind {
    Text,
    Image,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseButtonAction {
    LeftClick,
    RightClick,
    MiddleClick,
    DoubleClick,
    Forward,
    Back,
    Disabled,
    Scroll(MouseScrollDirection),
    RepeatScroll(MouseScrollDirection),
    ToggleWheelMode,
    DefaultLayerHold,
    AiPromptComposer {
        kind: MouseAiPromptKind,
        use_voice_input: bool,
    },
    Media {
        key: MediaKey,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        use_turbo: Option<bool>,
    },
    Sensitivity(MouseSensitivityBinding),
    InterDevice(MouseInterDeviceBinding),
    WindowsShortcut(MouseWindowsShortcut),
    SwitchProfile(MouseProfileNavigation),
    Text(String),
}

impl MouseButtonAction {
    pub const NAGA_TEXT_LIMIT: usize = 250;

    pub fn naga_text_is_valid(text: &str) -> bool {
        !text.is_empty() && text.encode_utf16().count() <= Self::NAGA_TEXT_LIMIT
    }

    pub fn naga_media(key: MediaKey) -> Self {
        Self::Media {
            key,
            use_turbo: matches!(key, MediaKey::VolumeUp | MediaKey::VolumeDown).then_some(true),
        }
    }

    pub fn allows_turbo(&self) -> bool {
        matches!(
            self,
            Self::LeftClick
                | Self::RightClick
                | Self::MiddleClick
                | Self::DoubleClick
                | Self::Forward
                | Self::Back
                | Self::Scroll(_)
        )
    }
}

/// A shortcut identifier preserved in a Naga Pro saved profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseWindowsShortcut {
    Calculator,
    #[serde(rename = "MSPaint")]
    Paint,
    Notepad,
    #[serde(rename = "Snipping_Tool")]
    SnippingTool,
    #[serde(rename = "LaunchTaskManager")]
    TaskManager,
    #[serde(rename = "MSCopilot")]
    Copilot,
    #[serde(rename = "User_Directory")]
    HomeFolder,
    PowerUserMenu,
    ShowDesktop,
    CycleApps,
    SwitchApps,
    CloseApp,
    Cut,
    Copy,
    Paste,
    Mail,
    #[serde(rename = "ThisPC")]
    ThisPc,
    Refresh,
    DisplayBrightnessUp,
    DisplayBrightnessDown,
    #[serde(rename = "File_Explorer")]
    FileExplorer,
    LockComputer,
    WindowsZoomIn,
    WindowsZoomOut,
    OfficeZoomIn,
    OfficeZoomOut,
}

impl MouseWindowsShortcut {
    pub const OPTIONS: [(Self, &'static str); 26] = [
        (Self::Calculator, "Open Calculator"),
        (Self::Paint, "Open Paint"),
        (Self::Notepad, "Open Notepad"),
        (Self::SnippingTool, "Open Snipping Tool"),
        (Self::TaskManager, "Open Task Manager"),
        (Self::Copilot, "Open Windows Copilot"),
        (Self::HomeFolder, "Open home folder"),
        (Self::PowerUserMenu, "Open system tools menu"),
        (Self::ShowDesktop, "Show desktop"),
        (Self::CycleApps, "Cycle through apps"),
        (Self::SwitchApps, "Switch apps"),
        (Self::CloseApp, "Close app"),
        (Self::Cut, "Cut"),
        (Self::Copy, "Copy"),
        (Self::Paste, "Paste"),
        (Self::Mail, "Open mail"),
        (Self::ThisPc, "Open This PC"),
        (Self::Refresh, "Refresh"),
        (Self::DisplayBrightnessUp, "Increase display brightness"),
        (Self::DisplayBrightnessDown, "Decrease display brightness"),
        (Self::FileExplorer, "Open File Explorer"),
        (Self::LockComputer, "Lock computer"),
        (Self::WindowsZoomIn, "Zoom in on desktop"),
        (Self::WindowsZoomOut, "Zoom out on desktop"),
        (Self::OfficeZoomIn, "Enlarge Office view"),
        (Self::OfficeZoomOut, "Reduce Office view"),
    ];

    pub fn label(self) -> &'static str {
        Self::OPTIONS
            .into_iter()
            .find_map(|(shortcut, label)| (shortcut == self).then_some(label))
            .unwrap_or("Windows shortcut")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseScrollDirection {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseSensitivityAction {
    Clutch,
    StageUp,
    StageDown,
    OnTheFly,
    CycleUp,
    CycleDown,
}

impl MouseSensitivityAction {
    pub fn allows_layer(self, layer: MouseButtonLayer) -> bool {
        self != Self::OnTheFly || layer == MouseButtonLayer::Base
    }
}

/// Sensitivity assignment as stored in a saved profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MouseSensitivityBinding {
    pub action: MouseSensitivityAction,
    pub x: u16,
    pub y: u16,
    pub independent: bool,
}

impl MouseSensitivityBinding {
    pub const NAGA_EDITOR_RANGE: Range = Range {
        min: 100,
        max: 20_000,
        step: 50,
    };

    pub fn naga_default(action: MouseSensitivityAction) -> Self {
        Self {
            action,
            x: 800,
            y: 800,
            independent: false,
        }
    }
}

/// A saved reference to a target product. A physical target is resolved separately.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MouseInterDeviceBinding {
    pub product_id: NonZeroU32,
    pub target_name: String,
    pub action: MouseInterDeviceAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseInterDeviceAction {
    Profile(MouseProfileNavigation),
    Keymap(MouseKeymapNavigation),
    Sensitivity(MouseSensitivityBinding),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseProfileNavigation {
    Next,
    Previous,
    CycleUp,
    CycleDown,
    Specific {
        guid: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lighting_effect: Option<String>,
    },
    SavedProfile(ProfileId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseKeymapNavigation {
    Next,
    Previous,
    CycleUp,
    CycleDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MouseButtonTurbo {
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys_per_second: Option<NonZeroU32>,
}

impl MouseButtonTurbo {
    pub const NAGA_EDITOR_RATE_RANGE: std::ops::RangeInclusive<u32> = 1..=20;
    pub const NAGA_EDITOR_DEFAULT_RATE: NonZeroU32 = NonZeroU32::new(7).unwrap();
}

/// A saved mouse action. Device application has its own capability checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MouseButtonBinding {
    pub input: MouseBindingInput,
    pub layer: MouseButtonLayer,
    pub action: MouseButtonAction,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turbo: Option<MouseButtonTurbo>,
}

impl MouseButtonBinding {
    pub fn with_action(mut self, action: MouseButtonAction) -> Self {
        self.action = action;
        self.without_unused_turbo()
    }

    pub fn without_unused_turbo(mut self) -> Self {
        self.turbo = self.turbo.filter(|_| self.action.allows_turbo());
        self
    }

    pub fn has_left_click_on(&self, other: &Self, interchangeable_sideplates: bool) -> bool {
        self.action == MouseButtonAction::LeftClick
            && self.layer == other.layer
            && match self.input {
                MouseBindingInput::Side { plate, .. } if interchangeable_sideplates => matches!(
                    other.input,
                    MouseBindingInput::Side { plate: other_plate, .. } if plate == other_plate
                ),
                // A wheel rotation is not a left-click button.
                MouseBindingInput::WheelUp | MouseBindingInput::WheelDown => false,
                _ => true,
            }
    }

    pub(crate) fn is_valid(&self) -> bool {
        self.input.valid_position()
            && (self.action.allows_turbo() || self.turbo.is_none())
            && match &self.action {
                MouseButtonAction::Sensitivity(binding)
                | MouseButtonAction::InterDevice(MouseInterDeviceBinding {
                    action: MouseInterDeviceAction::Sensitivity(binding),
                    ..
                }) => binding.action.allows_layer(self.layer),
                MouseButtonAction::Text(text) => MouseButtonAction::naga_text_is_valid(text),
                _ => true,
            }
    }
}

#[derive(Debug, Clone)]
pub enum SavedMouseAssignment {
    Key(MouseKeyBinding),
    Button(MouseButtonBinding),
}

impl SavedMouseAssignment {
    pub fn input_and_layer(&self) -> (MouseBindingInput, MouseButtonLayer) {
        match self {
            Self::Key(binding) => (binding.input, binding.layer),
            Self::Button(binding) => (binding.input, binding.layer),
        }
    }
}

/// A paired hold occupies the same input on both layers.
#[derive(Debug, Clone)]
pub enum PairedLayerHoldEdit {
    Set {
        base: SavedMouseAssignment,
        second: SavedMouseAssignment,
    },
    Remove {
        input: MouseBindingInput,
        base: Option<SavedMouseAssignment>,
    },
}

impl PairedLayerHoldEdit {
    pub fn input(&self) -> MouseBindingInput {
        match self {
            Self::Set { base, .. } => base.input_and_layer().0,
            Self::Remove { input, .. } => *input,
        }
    }
}

#[derive(Debug, Clone)]
pub enum MouseBindingEdit {
    Key {
        original: MouseKeyBinding,
        hid_usage: u8,
        modifiers: Vec<MouseKeyModifier>,
    },
    Macro {
        original: MouseMacroBinding,
        macro_id: Uuid,
        playback: MacroBindingPlayback,
    },
    ReplaceMacro {
        original: MouseMacroBinding,
        replacement: SavedMouseAssignment,
    },
    Button {
        original: MouseButtonBinding,
        action: MouseButtonAction,
        turbo: Option<MouseButtonTurbo>,
    },
    KeyToButton {
        original: MouseKeyBinding,
        action: MouseButtonAction,
        turbo: Option<MouseButtonTurbo>,
    },
    ButtonToKey {
        original: MouseButtonBinding,
        hid_usage: u8,
        modifiers: Vec<MouseKeyModifier>,
    },
    KeyToMacro {
        original: MouseKeyBinding,
        macro_id: Uuid,
        playback: MacroBindingPlayback,
    },
    ButtonToMacro {
        original: MouseButtonBinding,
        macro_id: Uuid,
        playback: MacroBindingPlayback,
    },
    KeyToLayerTrigger(MouseKeyBinding),
    LayerTriggerToKey(MouseKeyBinding),
    PairedLayerHold(PairedLayerHoldEdit),
}

impl MouseBindingEdit {
    pub(super) fn input_and_layer(&self) -> (MouseBindingInput, MouseButtonLayer) {
        match self {
            Self::Key { original, .. }
            | Self::KeyToButton { original, .. }
            | Self::KeyToMacro { original, .. }
            | Self::KeyToLayerTrigger(original)
            | Self::LayerTriggerToKey(original) => (original.input, original.layer),
            Self::Macro { original, .. } | Self::ReplaceMacro { original, .. } => {
                (original.input, original.layer)
            }
            Self::PairedLayerHold(edit) => (edit.input(), MouseButtonLayer::Base),
            Self::Button { original, .. }
            | Self::ButtonToKey { original, .. }
            | Self::ButtonToMacro { original, .. } => (original.input, original.layer),
        }
    }
}

impl MouseKeyBinding {
    pub fn can_hold_second_layer(&self) -> bool {
        self.layer == MouseButtonLayer::Base && matches!(self.input, MouseBindingInput::Side { .. })
    }

    pub(crate) fn is_valid(&self) -> bool {
        self.input.valid_position()
            && matches!(self.hid_usage, 4..=39 | 45..=46)
            && self.modifiers.len() <= 7
            && self
                .modifiers
                .iter()
                .enumerate()
                .all(|(index, modifier)| !self.modifiers[..index].contains(modifier))
    }
}

impl MouseBindingInput {
    pub(crate) const STANDARD_MOUSE_PROFILE_INPUTS: [Self; 8] = [
        Self::PrimaryClick,
        Self::SecondaryClick,
        Self::WheelClick,
        Self::WheelUp,
        Self::WheelDown,
        Self::SideBack,
        Self::SideFront,
        Self::SensitivityCycle,
    ];

    pub(crate) const BASILISK_V3_X_PROFILE_INPUTS: [Self; 9] = [
        Self::PrimaryClick,
        Self::SecondaryClick,
        Self::WheelClick,
        Self::WheelUp,
        Self::WheelDown,
        Self::SideBack,
        Self::SideFront,
        Self::SensitivityCycle,
        Self::FunctionButton,
    ];

    pub(crate) const VIPER_ULTIMATE_PROFILE_INPUTS: [Self; 10] = [
        Self::PrimaryClick,
        Self::SecondaryClick,
        Self::WheelClick,
        Self::WheelUp,
        Self::WheelDown,
        Self::SideBack,
        Self::SideFront,
        Self::RightSideBack,
        Self::RightSideFront,
        Self::SensitivityCycle,
    ];

    pub(crate) const COBRA_PRO_PROFILE_INPUTS: [Self; 10] = [
        Self::PrimaryClick,
        Self::SecondaryClick,
        Self::WheelClick,
        Self::WheelUp,
        Self::WheelDown,
        Self::SideBack,
        Self::SideFront,
        Self::SensitivityDown,
        Self::SensitivityUp,
        Self::ProfileCycle,
    ];

    pub(crate) const NAGA_V2_HYPERSPEED_PROFILE_INPUTS: [Self; 21] = [
        Self::PrimaryClick,
        Self::SecondaryClick,
        Self::WheelClick,
        Self::WheelUp,
        Self::WheelDown,
        Self::WheelLeft,
        Self::WheelRight,
        Self::SensitivityUp,
        Self::SensitivityDown,
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 1,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 2,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 3,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 4,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 5,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 6,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 7,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 8,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 9,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 10,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 11,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 12,
        },
    ];

    pub(crate) const NAGA_TRINITY_PROFILE_INPUTS: [Self; 30] = [
        Self::PrimaryClick,
        Self::SecondaryClick,
        Self::WheelClick,
        Self::WheelUp,
        Self::WheelDown,
        Self::WheelLeft,
        Self::WheelRight,
        Self::SensitivityUp,
        Self::SensitivityDown,
        Self::Side {
            plate: MouseSideplate::TwoButtons,
            position: 1,
        },
        Self::Side {
            plate: MouseSideplate::TwoButtons,
            position: 2,
        },
        Self::Side {
            plate: MouseSideplate::SevenButtons,
            position: 1,
        },
        Self::Side {
            plate: MouseSideplate::SevenButtons,
            position: 2,
        },
        Self::Side {
            plate: MouseSideplate::SevenButtons,
            position: 3,
        },
        Self::Side {
            plate: MouseSideplate::SevenButtons,
            position: 4,
        },
        Self::Side {
            plate: MouseSideplate::SevenButtons,
            position: 5,
        },
        Self::Side {
            plate: MouseSideplate::SevenButtons,
            position: 6,
        },
        Self::Side {
            plate: MouseSideplate::SevenButtons,
            position: 7,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 1,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 2,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 3,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 4,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 5,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 6,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 7,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 8,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 9,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 10,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 11,
        },
        Self::Side {
            plate: MouseSideplate::TwelveButtons,
            position: 12,
        },
    ];

    pub(crate) const BASILISK_V3_PROFILE_INPUTS: [Self; 13] = [
        Self::PrimaryClick,
        Self::SecondaryClick,
        Self::WheelClick,
        Self::WheelUp,
        Self::WheelDown,
        Self::WheelLeft,
        Self::WheelRight,
        Self::SideFront,
        Self::SideBack,
        Self::SensitivityCycle,
        Self::SensitivityClutch,
        Self::WheelModeToggle,
        Self::ProfileCycle,
    ];

    pub fn supports_basilisk_v3_macro(self, playback: MacroBindingPlayback) -> bool {
        Self::BASILISK_V3_PROFILE_INPUTS.contains(&self)
            && self.supports_standard_macro_playback(playback)
    }

    fn supports_standard_macro_playback(self, playback: MacroBindingPlayback) -> bool {
        playback.is_standard_synapse4()
            && !(matches!(self, Self::WheelUp | Self::WheelDown)
                && matches!(
                    playback,
                    MacroBindingPlayback::WhileHeld | MacroBindingPlayback::Toggle
                ))
    }

    pub fn basilisk_v3_default_button(self, layer: MouseButtonLayer) -> Option<MouseButtonBinding> {
        use MouseButtonAction as Action;
        let action = match self {
            Self::WheelLeft => Action::RepeatScroll(MouseScrollDirection::Left),
            Self::WheelRight => Action::RepeatScroll(MouseScrollDirection::Right),
            Self::SensitivityClutch => Action::Sensitivity(MouseSensitivityBinding {
                action: MouseSensitivityAction::Clutch,
                x: 400,
                y: 400,
                independent: false,
            }),
            Self::WheelModeToggle => Action::ToggleWheelMode,
            Self::ProfileCycle => Action::SwitchProfile(MouseProfileNavigation::CycleUp),
            _ => return self.standard_mouse_default_button(layer),
        };
        Some(MouseButtonBinding {
            input: self,
            layer,
            action,
            turbo: None,
        })
    }

    pub fn standard_mouse_default_button(
        self,
        layer: MouseButtonLayer,
    ) -> Option<MouseButtonBinding> {
        use MouseButtonAction as Action;
        let action = match self {
            Self::PrimaryClick => Action::LeftClick,
            Self::SecondaryClick => Action::RightClick,
            Self::WheelClick => Action::MiddleClick,
            Self::WheelUp => Action::Scroll(MouseScrollDirection::Up),
            Self::WheelDown => Action::Scroll(MouseScrollDirection::Down),
            Self::SideBack | Self::RightSideBack => Action::Back,
            Self::SideFront | Self::RightSideFront => Action::Forward,
            Self::SensitivityCycle => Action::Sensitivity(MouseSensitivityBinding::naga_default(
                MouseSensitivityAction::CycleUp,
            )),
            _ => return None,
        };
        Some(MouseButtonBinding {
            input: self,
            layer,
            action,
            turbo: None,
        })
    }

    pub(crate) fn valid_position(self) -> bool {
        match self {
            Self::Side { plate, position } => (1..=plate.button_count()).contains(&position),
            _ => true,
        }
    }
}

/// Models that share eight saved mouse inputs with model-specific macro playback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardMouseMacroLayout {
    ViperMini,
    DeathAdderV3Pro,
    DeathAdderV3ProHyperPolling,
    DeathAdderV3HyperSpeed,
    OrochiV2,
    NagaV2HyperSpeed,
    NagaTrinity,
    ViperUltimate,
    DeathAdderV2Pro,
    ViperV2Pro,
    BasiliskV3Pro,
    BasiliskV3XHyperSpeed,
    ViperV3Pro,
    Viper8Khz,
    Cobra,
    DeathAdderV3,
    ViperV3HyperSpeed,
    DeathAdderV4Pro,
    ViperV4Pro,
    LegacyWired(u32),
}

impl StandardMouseMacroLayout {
    pub fn supports(self, input: MouseBindingInput, playback: MacroBindingPlayback) -> bool {
        self.paired_hold_layout().inputs().contains(&input)
            && !self.paired_hold_layout().fixed_wheel_mode(input)
            && !(matches!(self, Self::LegacyWired(70 | 107))
                && matches!(
                    input,
                    MouseBindingInput::WheelUp | MouseBindingInput::WheelDown
                ))
            && input.supports_standard_macro_playback(playback)
            && !(self == Self::LegacyWired(199)
                && input == MouseBindingInput::SensitivityCycle
                && matches!(
                    playback,
                    MacroBindingPlayback::WhileHeld | MacroBindingPlayback::Toggle
                ))
            && !(matches!(
                self,
                Self::DeathAdderV3Pro
                    | Self::DeathAdderV3HyperSpeed
                    | Self::ViperV3Pro
                    | Self::DeathAdderV4Pro
                    | Self::ViperV4Pro
                    | Self::LegacyWired(158 | 218 | 222 | 239)
            ) && input == MouseBindingInput::SensitivityCycle
                && playback == MacroBindingPlayback::WhileHeld)
    }

    pub(crate) fn paired_hold_layout(self) -> PairedLayerHoldLayout {
        match self {
            Self::LegacyWired(product) => PairedLayerHoldLayout::LegacyWired(product),
            Self::ViperV3Pro => PairedLayerHoldLayout::ViperV3Pro,
            Self::Viper8Khz => PairedLayerHoldLayout::Viper8Khz,
            Self::Cobra => PairedLayerHoldLayout::Cobra,
            Self::DeathAdderV3 => PairedLayerHoldLayout::DeathAdderV3,
            Self::ViperV3HyperSpeed => PairedLayerHoldLayout::ViperV3HyperSpeed,
            Self::DeathAdderV4Pro => PairedLayerHoldLayout::DeathAdderV4Pro,
            Self::ViperV4Pro => PairedLayerHoldLayout::ViperV4Pro,
            Self::DeathAdderV3HyperSpeed => PairedLayerHoldLayout::DeathAdderV3HyperSpeed,
            Self::OrochiV2 => PairedLayerHoldLayout::OrochiV2,
            Self::NagaV2HyperSpeed => PairedLayerHoldLayout::NagaV2HyperSpeed,
            Self::NagaTrinity => PairedLayerHoldLayout::NagaTrinity,
            Self::ViperUltimate => PairedLayerHoldLayout::ViperUltimate,
            Self::DeathAdderV2Pro => PairedLayerHoldLayout::DeathAdderV2Pro,
            Self::ViperV2Pro => PairedLayerHoldLayout::ViperV2Pro,
            Self::BasiliskV3Pro => PairedLayerHoldLayout::BasiliskV3Pro,
            Self::BasiliskV3XHyperSpeed => PairedLayerHoldLayout::BasiliskV3XHyperSpeed,
            _ => PairedLayerHoldLayout::StandardMouse,
        }
    }
}

/// Saved mouse controls whose layer hold occupies both layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairedLayerHoldLayout {
    StandardMouse,
    CobraPro,
    DeathAdderV3HyperSpeed,
    OrochiV2,
    NagaV2HyperSpeed,
    NagaTrinity,
    ViperUltimate,
    DeathAdderV2Pro,
    ViperV2Pro,
    BasiliskV3Pro,
    BasiliskV3XHyperSpeed,
    ViperV3Pro,
    Viper8Khz,
    Cobra,
    DeathAdderV3,
    ViperV3HyperSpeed,
    DeathAdderV4Pro,
    ViperV4Pro,
    LegacyWired(u32),
}

impl PairedLayerHoldLayout {
    fn saved_button_model(self) -> Option<super::SavedMouseModel> {
        use super::SavedMouseModel;
        Some(match self {
            Self::Viper8Khz => SavedMouseModel::Viper8Khz,
            Self::Cobra => SavedMouseModel::Cobra,
            Self::DeathAdderV3 => SavedMouseModel::DeathAdderV3,
            Self::ViperV3HyperSpeed => SavedMouseModel::ViperV3HyperSpeed,
            Self::DeathAdderV4Pro => SavedMouseModel::DeathAdderV4Pro,
            Self::ViperV4Pro => SavedMouseModel::ViperV4Pro,
            Self::LegacyWired(product) => {
                return SavedMouseModel::catalogue_button_product(product);
            }
            _ => return None,
        })
    }

    pub(crate) fn supports_relative_profile_navigation(self) -> bool {
        if matches!(self, Self::LegacyWired(199 | 208)) {
            return false;
        }
        self.saved_button_model().is_some()
            || matches!(
                self,
                Self::CobraPro
                    | Self::ViperUltimate
                    | Self::DeathAdderV2Pro
                    | Self::ViperV2Pro
                    | Self::BasiliskV3Pro
                    | Self::BasiliskV3XHyperSpeed
                    | Self::NagaTrinity
            )
    }

    pub fn supports(self, input: MouseBindingInput) -> bool {
        use MouseBindingInput::*;
        if self.fixed_wheel_mode(input)
            || (matches!(self, Self::LegacyWired(199 | 208 | 218 | 231 | 235))
                && input == AiPromptButton)
        {
            return false;
        }
        if self == Self::LegacyWired(208) && input == WheelClick {
            return false;
        }
        if self.saved_button_model().is_some()
            || matches!(
                self,
                Self::NagaV2HyperSpeed
                    | Self::NagaTrinity
                    | Self::ViperUltimate
                    | Self::DeathAdderV2Pro
                    | Self::ViperV2Pro
                    | Self::BasiliskV3Pro
            )
        {
            return self.inputs().contains(&input)
                && !matches!(input, WheelUp | WheelDown)
                && !(matches!(
                    self,
                    Self::LegacyWired(158 | 199 | 218 | 221 | 222 | 239 | 45061 | 45063)
                ) && input == SensitivityCycle);
        }
        if self == Self::BasiliskV3XHyperSpeed {
            return self.inputs().contains(&input)
                && !matches!(input, WheelUp | WheelDown | FunctionButton);
        }
        match input {
            PrimaryClick | SecondaryClick | WheelClick | SideFront | SideBack => true,
            SensitivityCycle => matches!(self, Self::StandardMouse | Self::OrochiV2),
            SensitivityUp | SensitivityDown | ProfileCycle => self == Self::CobraPro,
            _ => false,
        }
    }

    pub fn supports_macro_assignment(self, input: MouseBindingInput) -> bool {
        self == Self::CobraPro && self.inputs().contains(&input)
    }

    pub(crate) fn supports_stored_hold(self, input: MouseBindingInput) -> bool {
        self == Self::StandardMouse || self.supports(input)
    }

    pub fn supports_mouse_turbo(self, input: MouseBindingInput) -> bool {
        use MouseBindingInput::*;
        match self {
            Self::LegacyWired(199 | 208 | 211 | 218 | 226 | 231 | 235) => {
                let excluded = match (self, input) {
                    (_, WheelUp | WheelDown) => true,
                    (Self::LegacyWired(199 | 218), SensitivityCycle) => true,
                    (Self::LegacyWired(208), WheelClick) => true,
                    _ => self.fixed_wheel_mode(input),
                };
                self.inputs().contains(&input) && !excluded
            }
            Self::LegacyWired(product) => {
                self.supports(input)
                    && !(matches!(
                        product,
                        98 | 101
                            | 120
                            | 128
                            | 131
                            | 140
                            | 150
                            | 158
                            | 161
                            | 203
                            | 204
                            | 214
                            | 45066
                    ) && input == SensitivityCycle)
            }
            Self::NagaV2HyperSpeed | Self::DeathAdderV2Pro | Self::NagaTrinity => {
                self.supports(input)
            }
            Self::ViperUltimate | Self::Viper8Khz | Self::ViperV2Pro | Self::BasiliskV3Pro => {
                self.supports(input) && input != SensitivityCycle
            }
            Self::BasiliskV3XHyperSpeed => matches!(
                input,
                PrimaryClick | SecondaryClick | WheelClick | SideFront | SideBack | FunctionButton
            ),
            Self::ViperV3Pro
            | Self::DeathAdderV3HyperSpeed
            | Self::OrochiV2
            | Self::Cobra
            | Self::DeathAdderV3
            | Self::ViperV3HyperSpeed
            | Self::DeathAdderV4Pro
            | Self::ViperV4Pro => {
                matches!(
                    input,
                    PrimaryClick | SecondaryClick | WheelClick | SideFront | SideBack
                )
            }
            _ => true,
        }
    }

    pub fn supports_wheel_mode(self, input: MouseBindingInput) -> bool {
        matches!(
            self,
            Self::BasiliskV3Pro | Self::LegacyWired(203 | 204 | 214 | 226 | 45066)
        ) && self.supports(input)
            || self == Self::LegacyWired(231)
                && self.inputs().contains(&input)
                && !matches!(
                    input,
                    MouseBindingInput::WheelUp | MouseBindingInput::WheelDown
                )
    }

    pub fn fixed_wheel_mode(self, input: MouseBindingInput) -> bool {
        matches!(self, Self::LegacyWired(208 | 211 | 235))
            && input == MouseBindingInput::WheelModeToggle
    }

    pub fn supports_default_layer_hold(self, input: MouseBindingInput) -> bool {
        matches!(
            self,
            Self::BasiliskV3XHyperSpeed | Self::LegacyWired(226 | 231 | 235)
        ) && input == MouseBindingInput::FunctionButton
    }

    pub fn supports_ai_prompt(self, input: MouseBindingInput) -> bool {
        matches!(
            self,
            Self::LegacyWired(199 | 208 | 211 | 218 | 226 | 231 | 235)
        ) && self.inputs().contains(&input)
            && !self.fixed_wheel_mode(input)
            && !(matches!(self, Self::LegacyWired(199 | 208 | 211 | 226))
                && matches!(
                    input,
                    MouseBindingInput::WheelUp | MouseBindingInput::WheelDown
                ))
    }

    pub fn supports_key_assignment(self, input: MouseBindingInput) -> bool {
        !self.fixed_wheel_mode(input)
    }

    pub fn supports_sensitivity(self, input: MouseBindingInput) -> bool {
        if self.fixed_wheel_mode(input)
            || (matches!(self, Self::LegacyWired(199 | 208 | 218 | 231 | 235))
                && input == MouseBindingInput::AiPromptButton)
        {
            return false;
        }
        !(self.saved_button_model().is_some()
            || matches!(
                self,
                Self::DeathAdderV3HyperSpeed
                    | Self::OrochiV2
                    | Self::NagaV2HyperSpeed
                    | Self::NagaTrinity
                    | Self::ViperUltimate
                    | Self::DeathAdderV2Pro
                    | Self::ViperV2Pro
                    | Self::BasiliskV3Pro
                    | Self::BasiliskV3XHyperSpeed
            ))
            || !matches!(
                input,
                MouseBindingInput::WheelUp | MouseBindingInput::WheelDown
            )
    }

    pub(crate) fn supports_stored_input(self, input: MouseBindingInput) -> bool {
        !(self.saved_button_model().is_some()
            || matches!(
                self,
                Self::OrochiV2
                    | Self::NagaV2HyperSpeed
                    | Self::NagaTrinity
                    | Self::ViperUltimate
                    | Self::DeathAdderV2Pro
                    | Self::ViperV2Pro
                    | Self::BasiliskV3Pro
                    | Self::BasiliskV3XHyperSpeed
            ))
            || self.inputs().contains(&input)
    }

    pub(crate) fn supports_stored_slot(
        self,
        input: MouseBindingInput,
        layer: MouseButtonLayer,
    ) -> bool {
        self.supports_stored_input(input)
            && !(self == Self::BasiliskV3XHyperSpeed
                && input == MouseBindingInput::FunctionButton
                && layer == MouseButtonLayer::Second)
    }

    pub(crate) fn supports_stored_button(self, binding: &MouseButtonBinding) -> bool {
        let model = match self {
            Self::OrochiV2 => super::SavedMouseModel::OrochiV2,
            Self::NagaV2HyperSpeed => super::SavedMouseModel::NagaV2HyperSpeed,
            Self::NagaTrinity => super::SavedMouseModel::NagaTrinity,
            Self::ViperUltimate => super::SavedMouseModel::ViperUltimate,
            Self::DeathAdderV2Pro => super::SavedMouseModel::DeathAdderV2Pro,
            Self::ViperV2Pro => super::SavedMouseModel::ViperV2Pro,
            Self::BasiliskV3Pro => super::SavedMouseModel::BasiliskV3Pro,
            Self::BasiliskV3XHyperSpeed => super::SavedMouseModel::BasiliskV3XHyperSpeed,
            _ => match self.saved_button_model() {
                Some(model) => model,
                None => return true,
            },
        };
        if !self.supports_stored_slot(binding.input, binding.layer) {
            return false;
        }
        if self.fixed_wheel_mode(binding.input) {
            return binding.action == MouseButtonAction::ToggleWheelMode && binding.turbo.is_none();
        }
        if matches!(binding.action, MouseButtonAction::AiPromptComposer { .. }) {
            return self.supports_ai_prompt(binding.input) && binding.turbo.is_none();
        }
        if binding.turbo.is_some_and(|turbo| {
            turbo.enabled
                && (!self.supports_mouse_turbo(binding.input)
                    || !turbo.keys_per_second.is_some_and(|rate| {
                        MouseButtonTurbo::NAGA_EDITOR_RATE_RANGE.contains(&rate.get())
                    }))
        }) {
            return false;
        }
        if let MouseButtonAction::Sensitivity(settings) = binding.action {
            return self.supports_sensitivity(binding.input)
                && (model.supports_separate_xy() || !settings.independent)
                && (settings.independent || settings.x == settings.y)
                && model.dpi_range().contains(settings.x)
                && model.dpi_range().contains(settings.y);
        }
        if self.saved_button_model().is_some()
            || matches!(
                self,
                Self::ViperUltimate
                    | Self::DeathAdderV2Pro
                    | Self::ViperV2Pro
                    | Self::BasiliskV3Pro
                    | Self::BasiliskV3XHyperSpeed
                    | Self::NagaTrinity
            )
        {
            match &binding.action {
                MouseButtonAction::SwitchProfile(target) => {
                    return self
                        .profile_navigation_choices(binding.input)
                        .contains(target);
                }
                MouseButtonAction::DefaultLayerHold => {
                    return self.supports_default_layer_hold(binding.input);
                }
                MouseButtonAction::InterDevice(_)
                | MouseButtonAction::WindowsShortcut(_)
                | MouseButtonAction::Text(_) => return false,
                MouseButtonAction::ToggleWheelMode if !self.supports_wheel_mode(binding.input) => {
                    return false;
                }
                _ => {}
            }
        }
        true
    }

    pub fn profile_navigation_choices(
        self,
        input: MouseBindingInput,
    ) -> &'static [MouseProfileNavigation] {
        use MouseProfileNavigation::*;
        if matches!(self, Self::LegacyWired(199 | 208)) {
            return &[];
        }
        if !(self.supports(input)
            || (matches!(
                self,
                Self::LegacyWired(158 | 218 | 221 | 222 | 239 | 45061 | 45063)
            ) && input == MouseBindingInput::SensitivityCycle)
            || (self == Self::BasiliskV3XHyperSpeed && input == MouseBindingInput::FunctionButton))
        {
            return &[];
        }
        match self {
            Self::CobraPro => &[CycleUp, CycleDown],
            Self::ViperUltimate
            | Self::DeathAdderV2Pro
            | Self::ViperV2Pro
            | Self::BasiliskV3Pro
            | Self::BasiliskV3XHyperSpeed
            | Self::NagaTrinity
            | Self::Viper8Khz
            | Self::Cobra
            | Self::DeathAdderV3
            | Self::ViperV3HyperSpeed
            | Self::DeathAdderV4Pro
            | Self::ViperV4Pro
            | Self::LegacyWired(_) => &[Next, Previous, CycleUp, CycleDown],
            _ => &[],
        }
    }

    pub fn sensitivity_editor_range(self) -> Range {
        if let Some(model) = self.saved_button_model() {
            return model.dpi_range();
        }
        match self {
            Self::ViperUltimate => super::SavedMouseModel::ViperUltimate.dpi_range(),
            Self::DeathAdderV2Pro => super::SavedMouseModel::DeathAdderV2Pro.dpi_range(),
            Self::ViperV2Pro => super::SavedMouseModel::ViperV2Pro.dpi_range(),
            Self::BasiliskV3Pro => super::SavedMouseModel::BasiliskV3Pro.dpi_range(),
            Self::BasiliskV3XHyperSpeed => {
                super::SavedMouseModel::BasiliskV3XHyperSpeed.dpi_range()
            }
            Self::NagaTrinity => super::SavedMouseModel::NagaTrinity.dpi_range(),
            _ => MouseSensitivityBinding::NAGA_EDITOR_RANGE,
        }
    }

    pub(crate) fn inputs(self) -> &'static [MouseBindingInput] {
        match self {
            Self::LegacyWired(product) => legacy_wired_inputs(product),
            Self::StandardMouse
            | Self::DeathAdderV3HyperSpeed
            | Self::ViperV3Pro
            | Self::OrochiV2
            | Self::ViperV2Pro
            | Self::Cobra
            | Self::DeathAdderV3
            | Self::ViperV3HyperSpeed
            | Self::DeathAdderV4Pro
            | Self::ViperV4Pro => &MouseBindingInput::STANDARD_MOUSE_PROFILE_INPUTS,
            Self::CobraPro | Self::DeathAdderV2Pro => &MouseBindingInput::COBRA_PRO_PROFILE_INPUTS,
            Self::ViperUltimate | Self::Viper8Khz => {
                &MouseBindingInput::VIPER_ULTIMATE_PROFILE_INPUTS
            }
            Self::NagaV2HyperSpeed => &MouseBindingInput::NAGA_V2_HYPERSPEED_PROFILE_INPUTS,
            Self::NagaTrinity => &MouseBindingInput::NAGA_TRINITY_PROFILE_INPUTS,
            Self::BasiliskV3Pro => &MouseBindingInput::BASILISK_V3_PROFILE_INPUTS,
            Self::BasiliskV3XHyperSpeed => &MouseBindingInput::BASILISK_V3_X_PROFILE_INPUTS,
        }
    }

    pub fn default_assignment(
        self,
        input: MouseBindingInput,
        layer: MouseButtonLayer,
    ) -> Option<SavedMouseAssignment> {
        if !self.supports_stored_slot(input, layer) {
            return None;
        }
        if matches!(
            self,
            Self::NagaTrinity | Self::LegacyWired(80 | 83 | 141 | 147 | 150 | 231)
        ) && let MouseBindingInput::Side { plate, position } = input
            && plate != MouseSideplate::TwoButtons
        {
            let hid_usage = match position {
                1..=10 => position + 29,
                11 => 45,
                12 => 46,
                _ => return None,
            };
            return Some(SavedMouseAssignment::Key(MouseKeyBinding {
                input,
                layer,
                hid_usage,
                modifiers: Vec::new(),
            }));
        }
        if self == Self::NagaV2HyperSpeed && matches!(input, MouseBindingInput::Side { .. }) {
            return SavedMouseAssignment::naga_default(input, layer);
        }
        self.default_button(input, layer)
            .map(SavedMouseAssignment::Button)
    }

    pub fn default_button(
        self,
        input: MouseBindingInput,
        layer: MouseButtonLayer,
    ) -> Option<MouseButtonBinding> {
        use MouseBindingInput::{ProfileCycle, SensitivityDown, SensitivityUp};
        if self == Self::BasiliskV3Pro {
            let mut binding = input.basilisk_v3_default_button(layer)?;
            if layer == MouseButtonLayer::Second
                && matches!(
                    input,
                    MouseBindingInput::WheelLeft | MouseBindingInput::WheelRight
                )
            {
                binding.action = Action::Scroll(if input == MouseBindingInput::WheelLeft {
                    MouseScrollDirection::Left
                } else {
                    MouseScrollDirection::Right
                });
                binding.turbo = Some(MouseButtonTurbo {
                    enabled: true,
                    keys_per_second: NonZeroU32::new(7),
                });
            }
            return Some(binding);
        }
        use MouseButtonAction as Action;
        let action = match (self, input) {
            (Self::LegacyWired(product), _) => {
                return legacy_wired_default_button(product, input, layer);
            }
            (Self::BasiliskV3XHyperSpeed, MouseBindingInput::FunctionButton)
                if layer == MouseButtonLayer::Base =>
            {
                Action::DefaultLayerHold
            }
            (Self::BasiliskV3XHyperSpeed, MouseBindingInput::FunctionButton) => return None,
            (
                Self::NagaTrinity,
                MouseBindingInput::Side {
                    plate: MouseSideplate::TwoButtons,
                    position: 1,
                },
            ) => Action::Forward,
            (
                Self::NagaTrinity,
                MouseBindingInput::Side {
                    plate: MouseSideplate::TwoButtons,
                    position: 2,
                },
            ) => Action::Back,
            (Self::NagaTrinity, MouseBindingInput::WheelLeft) => {
                Action::RepeatScroll(MouseScrollDirection::Up)
            }
            (Self::NagaTrinity, MouseBindingInput::WheelRight) => {
                Action::RepeatScroll(MouseScrollDirection::Down)
            }
            (Self::NagaV2HyperSpeed, MouseBindingInput::WheelLeft) => {
                Action::RepeatScroll(MouseScrollDirection::Left)
            }
            (Self::NagaV2HyperSpeed, MouseBindingInput::WheelRight) => {
                Action::RepeatScroll(MouseScrollDirection::Right)
            }
            (
                Self::CobraPro | Self::NagaV2HyperSpeed | Self::DeathAdderV2Pro | Self::NagaTrinity,
                SensitivityUp | SensitivityDown,
            ) => {
                let action = if input == SensitivityUp {
                    MouseSensitivityAction::StageUp
                } else {
                    MouseSensitivityAction::StageDown
                };
                Action::Sensitivity(MouseSensitivityBinding {
                    action,
                    x: 800,
                    y: 800,
                    independent: false,
                })
            }
            (Self::CobraPro | Self::DeathAdderV2Pro, ProfileCycle) => {
                Action::SwitchProfile(MouseProfileNavigation::CycleUp)
            }
            (Self::CobraPro, MouseBindingInput::SensitivityCycle) => return None,
            _ => return input.standard_mouse_default_button(layer),
        };
        Some(MouseButtonBinding {
            input,
            layer,
            action,
            turbo: None,
        })
    }
}

const fn naga_fixed_plate_inputs<const N: usize>(
    plate: MouseSideplate,
    profile_cycle: bool,
) -> [MouseBindingInput; N] {
    use MouseBindingInput::*;
    // These fixed-plate renderers share the interchangeable Naga's nine top inputs.
    let mut inputs = [PrimaryClick; N];
    let mut index = 0;
    while index < 9 {
        inputs[index] = MouseBindingInput::NAGA_TRINITY_PROFILE_INPUTS[index];
        index += 1;
    }
    if profile_cycle {
        inputs[index] = ProfileCycle;
        index += 1;
    }
    let side_start = index;
    while index < N {
        inputs[index] = Side {
            plate,
            position: (index - side_start + 1) as u8,
        };
        index += 1;
    }
    inputs
}

fn legacy_wired_inputs(product: u32) -> &'static [MouseBindingInput] {
    use MouseBindingInput::*;
    const PRO_CLICK_V2_VERTICAL: [MouseBindingInput; 9] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        SideFront,
        SideBack,
        SensitivityCycle,
        AiPromptButton,
    ];
    const PRO_CLICK_V2: [MouseBindingInput; 11] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        WheelLeft,
        WheelRight,
        SideFront,
        SideBack,
        WheelModeToggle,
        AiPromptButton,
    ];
    const BASILISK_MOBILE: [MouseBindingInput; 11] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        WheelLeft,
        WheelRight,
        SideBack,
        SideFront,
        WheelModeToggle,
        AiPromptButton,
    ];
    const COBRA_HYPERSPEED: [MouseBindingInput; 10] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        SideBack,
        SideFront,
        ProfileCycle,
        SensitivityCycle,
        AiPromptButton,
    ];
    const BASILISK_V4_PRO: [MouseBindingInput; 14] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        WheelLeft,
        WheelRight,
        SideBack,
        SideFront,
        ProfileCycle,
        SensitivityCycle,
        WheelModeToggle,
        FunctionButton,
        AiPromptButton,
    ];
    const BASILISK_V4_HYPERSPEED: [MouseBindingInput; 13] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        WheelLeft,
        WheelRight,
        SideBack,
        SideFront,
        ProfileCycle,
        WheelModeToggle,
        FunctionButton,
        AiPromptButton,
    ];
    const NAGA_V3_PRO: [MouseBindingInput; 33] = {
        let top = [
            PrimaryClick,
            SecondaryClick,
            WheelClick,
            WheelUp,
            WheelDown,
            WheelLeft,
            WheelRight,
            SensitivityUp,
            SensitivityDown,
            ProfileCycle,
            WheelModeToggle,
            FunctionButton,
            AiPromptButton,
        ];
        let plates = [
            MouseSideplate::TwoButtons,
            MouseSideplate::SixButtons,
            MouseSideplate::TwelveButtons,
        ];
        let mut inputs = [PrimaryClick; 33];
        let mut index = 0;
        while index < top.len() {
            inputs[index] = top[index];
            index += 1;
        }
        let mut plate_index = 0;
        while plate_index < plates.len() {
            let plate = plates[plate_index];
            let mut position = 1;
            let count = [2, 6, 12][plate_index];
            while position <= count {
                inputs[index] = Side { plate, position };
                index += 1;
                position += 1;
            }
            plate_index += 1;
        }
        inputs
    };
    const JUGAN: [MouseBindingInput; 5] =
        [PrimaryClick, SecondaryClick, WheelClick, WheelUp, WheelDown];
    const LANCEHEAD: [MouseBindingInput; 11] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        SideBack,
        SideFront,
        RightSideBack,
        RightSideFront,
        SensitivityUp,
        SensitivityDown,
    ];
    const BASILISK_ORIGINAL: [MouseBindingInput; 10] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        SideBack,
        SideFront,
        SensitivityUp,
        SensitivityDown,
        SensitivityClutch,
    ];
    const BASILISK_ESSENTIAL: [MouseBindingInput; 9] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        SideBack,
        SideFront,
        SensitivityCycle,
        SensitivityClutch,
    ];
    const DEATHADDER_MINI: [MouseBindingInput; 8] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        SideBack,
        SideFront,
        SensitivityCycle,
    ];
    const BASIC: [MouseBindingInput; 7] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        SideBack,
        SideFront,
    ];
    const DPI: [MouseBindingInput; 9] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        SideBack,
        SideFront,
        SensitivityUp,
        SensitivityDown,
    ];
    const MAMBA: [MouseBindingInput; 11] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        WheelLeft,
        WheelRight,
        SideBack,
        SideFront,
        SensitivityUp,
        SensitivityDown,
    ];
    const MAMBA_PROFILE: [MouseBindingInput; 12] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        WheelLeft,
        WheelRight,
        SideBack,
        SideFront,
        SensitivityUp,
        SensitivityDown,
        ProfileCycle,
    ];
    const BASILISK: [MouseBindingInput; 13] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        WheelLeft,
        WheelRight,
        SideBack,
        SideFront,
        SensitivityUp,
        SensitivityDown,
        ProfileCycle,
        SensitivityClutch,
    ];
    const TILT: [MouseBindingInput; 9] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        WheelLeft,
        WheelRight,
        SideBack,
        SideFront,
    ];
    const TILT_CYCLE: [MouseBindingInput; 10] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        WheelLeft,
        WheelRight,
        SideBack,
        SideFront,
        SensitivityCycle,
    ];
    const NAGA_HEX: [MouseBindingInput; 16] =
        naga_fixed_plate_inputs(MouseSideplate::SevenButtons, false);
    const NAGA_CHROMA: [MouseBindingInput; 21] =
        naga_fixed_plate_inputs(MouseSideplate::TwelveButtons, false);
    const NAGA_LEFT_HANDED: [MouseBindingInput; 22] =
        naga_fixed_plate_inputs(MouseSideplate::TwelveButtons, true);
    const NAGA: [MouseBindingInput; 18] = [
        PrimaryClick,
        SecondaryClick,
        WheelClick,
        WheelUp,
        WheelDown,
        SensitivityCycle,
        Side {
            plate: MouseSideplate::TwelveButtons,
            position: 1,
        },
        Side {
            plate: MouseSideplate::TwelveButtons,
            position: 2,
        },
        Side {
            plate: MouseSideplate::TwelveButtons,
            position: 3,
        },
        Side {
            plate: MouseSideplate::TwelveButtons,
            position: 4,
        },
        Side {
            plate: MouseSideplate::TwelveButtons,
            position: 5,
        },
        Side {
            plate: MouseSideplate::TwelveButtons,
            position: 6,
        },
        Side {
            plate: MouseSideplate::TwelveButtons,
            position: 7,
        },
        Side {
            plate: MouseSideplate::TwelveButtons,
            position: 8,
        },
        Side {
            plate: MouseSideplate::TwelveButtons,
            position: 9,
        },
        Side {
            plate: MouseSideplate::TwelveButtons,
            position: 10,
        },
        Side {
            plate: MouseSideplate::TwelveButtons,
            position: 11,
        },
        Side {
            plate: MouseSideplate::TwelveButtons,
            position: 12,
        },
    ];
    match product {
        70 => &MAMBA,
        80 => &NAGA_HEX,
        83 => &NAGA_CHROMA,
        92 | 115 | 117 | 156 | 2594 => &DPI,
        89 | 96 | 112 => &LANCEHEAD,
        99 | 106 | 107 | 116 => &JUGAN,
        100 => &BASILISK_ORIGINAL,
        101 => &BASILISK_ESSENTIAL,
        98 | 131 | 140 | 158 | 161 | 221 | 222 | 239 | 45061 | 45063 => &DEATHADDER_MINI,
        203 | 204 | 214 | 45066 => &MouseBindingInput::BASILISK_V3_PROFILE_INPUTS,
        199 => &PRO_CLICK_V2_VERTICAL,
        208 => &PRO_CLICK_V2,
        211 => &BASILISK_MOBILE,
        218 => &COBRA_HYPERSPEED,
        226 => &BASILISK_V4_PRO,
        231 => &NAGA_V3_PRO,
        235 => &BASILISK_V4_HYPERSPEED,
        128 => &TILT_CYCLE,
        154 => &TILT,
        141 => &NAGA_LEFT_HANDED,
        147 => &MouseBindingInput::NAGA_TRINITY_PROFILE_INPUTS,
        108 => &MAMBA_PROFILE,
        110 | 113 | 152 => &BASIC,
        120 => &MouseBindingInput::VIPER_ULTIMATE_PROFILE_INPUTS,
        132 => &MouseBindingInput::COBRA_PRO_PROFILE_INPUTS,
        133 | 134 => &BASILISK,
        150 => &NAGA,
        _ => &[],
    }
}

fn legacy_wired_default_button(
    product: u32,
    input: MouseBindingInput,
    layer: MouseButtonLayer,
) -> Option<MouseButtonBinding> {
    use MouseBindingInput::*;
    use MouseButtonAction as Action;
    if !legacy_wired_inputs(product).contains(&input) {
        return None;
    }
    if matches!(product, 203 | 204 | 214 | 45066) {
        return input.basilisk_v3_default_button(layer);
    }
    let action = match (product, input) {
        (199 | 208 | 211 | 218 | 226 | 231 | 235, AiPromptButton) => Action::AiPromptComposer {
            kind: MouseAiPromptKind::Text,
            use_voice_input: false,
        },
        (226 | 231 | 235, FunctionButton) => Action::DefaultLayerHold,
        (208 | 211 | 226 | 231 | 235, WheelModeToggle | WheelLeft | WheelRight) => {
            return input.basilisk_v3_default_button(layer);
        }
        (70 | 80 | 83 | 128 | 133 | 134 | 141 | 147, WheelLeft) | (108, WheelRight) => {
            Action::RepeatScroll(MouseScrollDirection::Up)
        }
        (70 | 80 | 83 | 128 | 133 | 134 | 141 | 147, WheelRight) | (108, WheelLeft) => {
            Action::RepeatScroll(MouseScrollDirection::Down)
        }
        (154, WheelLeft) => Action::RepeatScroll(MouseScrollDirection::Left),
        (154, WheelRight) => Action::RepeatScroll(MouseScrollDirection::Right),
        (_, SensitivityUp | SensitivityDown | SensitivityCycle | SensitivityClutch) => {
            let action = match input {
                SensitivityUp => MouseSensitivityAction::StageUp,
                SensitivityDown => MouseSensitivityAction::StageDown,
                SensitivityClutch => MouseSensitivityAction::Clutch,
                _ => MouseSensitivityAction::CycleUp,
            };
            Action::Sensitivity(MouseSensitivityBinding {
                action,
                x: 800,
                y: 800,
                independent: false,
            })
        }
        (_, ProfileCycle) => Action::SwitchProfile(MouseProfileNavigation::CycleUp),
        (
            147 | 231,
            Side {
                plate: MouseSideplate::TwoButtons,
                position: 1,
            },
        ) => Action::Forward,
        (
            147 | 231,
            Side {
                plate: MouseSideplate::TwoButtons,
                position: 2,
            },
        ) => Action::Back,
        _ => return input.standard_mouse_default_button(layer),
    };
    Some(MouseButtonBinding {
        input,
        layer,
        action,
        turbo: None,
    })
}
