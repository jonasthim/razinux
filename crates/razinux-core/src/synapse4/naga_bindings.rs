//! Key, button and layer assignments in supported Synapse mouse profiles.
use super::{
    mouse_macro_links::{decode_direct_macro, decode_input, decode_macro_input},
    naga::invalid,
};
use crate::{
    device::DeviceId,
    settings::MediaKey,
    workspace::{
        MouseAiPromptKind, MouseBindingInput, MouseButtonAction, MouseButtonBinding,
        MouseButtonLayer, MouseButtonTurbo, MouseInterDeviceAction, MouseInterDeviceBinding,
        MouseKeyBinding, MouseKeyModifier, MouseKeymapNavigation, MouseProfileNavigation,
        MouseScrollDirection, MouseSensitivityAction, MouseSensitivityBinding,
        MouseWindowsShortcut, PairedLayerHoldLayout, SavedProfile, StandardMouseMacroLayout,
    },
};
use serde::{Deserialize, Deserializer, de::Error};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    num::NonZeroU32,
};

#[derive(Default)]
pub(super) struct Bindings {
    keys: BTreeMap<(MouseBindingInput, MouseButtonLayer), MouseKeyBinding>,
    buttons: BTreeMap<(MouseBindingInput, MouseButtonLayer), MouseButtonBinding>,
    layer_triggers: BTreeSet<MouseBindingInput>,
}

impl Bindings {
    pub(super) fn contains(&self, input: MouseBindingInput, layer: MouseButtonLayer) -> bool {
        self.keys.contains_key(&(input, layer))
            || self.buttons.contains_key(&(input, layer))
            || (layer == MouseButtonLayer::Base && self.layer_triggers.contains(&input))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Mapping<'a> {
    #[serde(rename = "inputID")]
    input_id: &'a str,
    input_type: &'a str,
    #[serde(default)]
    is_hyper_shift: bool,
    #[serde(borrow)]
    keyboard_group: KeyboardGroup<'a>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeyboardGroup<'a> {
    #[serde(borrow)]
    key: Key<'a>,
    #[serde(borrow)]
    modifiers: Vec<&'a str>,
    #[serde(rename = "keyGroup", default)]
    group: u8,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Key<'a> {
    Name(&'a str),
    #[serde(borrow)]
    Usage(Usage<'a>),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Usage<'a> {
    #[serde(rename = "HID")]
    hid: &'a str,
    #[serde(rename = "pageID")]
    page: &'a str,
    flag: u8,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct MouseGroup<'a> {
    mouse_assignment: &'a str,
    turbo_mode: Option<TurboMode>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct MultimediaGroup<'a> {
    multimedia_assignment: &'a str,
    use_turbo: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WindowsShortcutGroup {
    windows_shortcut_assignment: MouseWindowsShortcut,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SensitivityGroup<'a> {
    sensitivity_assignment: &'a str,
    x: Option<u16>,
    y: Option<u16>,
    independent: Option<bool>,
}

impl SensitivityGroup<'_> {
    fn binding(
        self,
        default_independent: Option<bool>,
        stock_input: Option<MouseBindingInput>,
    ) -> Option<MouseSensitivityBinding> {
        let action = match self.sensitivity_assignment {
            "DPI_Clutch" => MouseSensitivityAction::Clutch,
            "DPI_Up" => MouseSensitivityAction::StageUp,
            "DPI_Down" => MouseSensitivityAction::StageDown,
            "DPI_OnTheFly" => MouseSensitivityAction::OnTheFly,
            "DPI_CycleUp" => MouseSensitivityAction::CycleUp,
            "DPI_CycleDown" => MouseSensitivityAction::CycleDown,
            _ => return None,
        };
        let stock_step = matches!(
            (stock_input, action),
            (
                Some(MouseBindingInput::SensitivityUp | MouseBindingInput::SensitivityDown),
                MouseSensitivityAction::StageUp | MouseSensitivityAction::StageDown
            ) | (
                Some(MouseBindingInput::SensitivityCycle),
                MouseSensitivityAction::CycleUp
            )
        );
        if stock_step && (self.x, self.y, self.independent) == (None, None, None) {
            // Stock sensitivity buttons select a stage without specifying DPI axes.
            return Some(MouseSensitivityBinding::naga_default(action));
        }
        Some(MouseSensitivityBinding {
            action,
            x: self.x?,
            y: self.y?,
            independent: self.independent.or(default_independent)?,
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct InterDeviceGroup<'a> {
    #[serde(rename = "interPID")]
    product_id: NonZeroU32,
    name: String,
    inter_device_type: &'a str,
    profile_navigation_group: Option<ProfileNavigationGroup>,
    #[serde(borrow)]
    keymap_group: Option<KeymapGroup<'a>>,
    #[serde(borrow)]
    sensitivity_group: Option<SensitivityGroup<'a>>,
}

#[derive(Deserialize)]
#[serde(tag = "profileNavigationAssignment", deny_unknown_fields)]
enum ProfileNavigationGroup {
    NextProfile,
    PreviousProfile,
    CycleUp,
    CycleDown,
    Specific {
        guid: String,
        name: Option<String>,
        #[serde(rename = "lightpacId")]
        lighting_effect: Option<String>,
    },
}

impl From<ProfileNavigationGroup> for MouseProfileNavigation {
    fn from(group: ProfileNavigationGroup) -> Self {
        match group {
            ProfileNavigationGroup::NextProfile => Self::Next,
            ProfileNavigationGroup::PreviousProfile => Self::Previous,
            ProfileNavigationGroup::CycleUp => Self::CycleUp,
            ProfileNavigationGroup::CycleDown => Self::CycleDown,
            ProfileNavigationGroup::Specific {
                guid,
                name,
                lighting_effect,
            } => Self::Specific {
                guid,
                name,
                lighting_effect,
            },
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeymapGroup<'a> {
    #[serde(rename = "type")]
    selection: &'a str,
}

impl InterDeviceGroup<'_> {
    fn binding(self) -> Option<MouseInterDeviceBinding> {
        let action = match (
            self.inter_device_type,
            self.profile_navigation_group,
            self.keymap_group,
            self.sensitivity_group,
        ) {
            ("profileNavigationGroup", Some(group), None, None)
                if !matches!(group, ProfileNavigationGroup::Specific { name: None, .. }) =>
            {
                MouseInterDeviceAction::Profile(group.into())
            }
            ("keymapGroup", None, Some(group), None) => {
                MouseInterDeviceAction::Keymap(match group.selection {
                    "nextKeymap" => MouseKeymapNavigation::Next,
                    "previousKeymap" => MouseKeymapNavigation::Previous,
                    "cycleUpKeymap" => MouseKeymapNavigation::CycleUp,
                    "cycleDownKeymap" => MouseKeymapNavigation::CycleDown,
                    _ => return None,
                })
            }
            ("sensitivityGroup", None, None, Some(group)) => {
                // The inter-device editor can omit this flag from a coupled assignment.
                MouseInterDeviceAction::Sensitivity(group.binding(Some(false), None)?)
            }
            _ => return None,
        };
        Some(MouseInterDeviceBinding {
            product_id: self.product_id,
            target_name: self.name,
            action,
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TurboMode {
    is_turbo: bool,
    #[serde(default, deserialize_with = "deserialize_turbo_rate")]
    keys_per_second: Option<NonZeroU32>,
}

fn deserialize_turbo_rate<'de, D>(deserializer: D) -> Result<Option<NonZeroU32>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Rate<'a> {
        Number(NonZeroU32),
        Text(&'a str),
    }

    // Synapse's stepper can supply the rate to its profile writer as text.
    match Option::<Rate>::deserialize(deserializer)? {
        None => Ok(None),
        Some(Rate::Number(rate)) => Ok(Some(rate)),
        Some(Rate::Text(rate)) if rate.bytes().all(|byte| byte.is_ascii_digit()) => {
            rate.parse().map(Some).map_err(D::Error::custom)
        }
        Some(Rate::Text(_)) => Err(D::Error::custom("expected a positive integral turbo rate")),
    }
}

impl KeyboardGroup<'_> {
    fn binding(
        &self,
        input: MouseBindingInput,
        layer: MouseButtonLayer,
    ) -> Option<MouseKeyBinding> {
        if self.group != 0 {
            return None;
        }
        let hid_usage = match self.key {
            Key::Name(name) => named_usage(name)?,
            Key::Usage(Usage {
                hid,
                page: "7",
                flag: 0,
            }) if self.modifiers.is_empty() => {
                let usage = hid.parse::<u8>().ok()?;
                if usage.to_string() != hid {
                    return None;
                }
                usage
            }
            Key::Usage(_) => return None,
        };
        let modifiers = self
            .modifiers
            .iter()
            .map(|name| named_modifier(name))
            .collect::<Option<_>>()?;
        let binding = MouseKeyBinding {
            input,
            layer,
            hid_usage,
            modifiers,
        };
        binding.is_valid().then_some(binding)
    }
}

fn named_modifier(name: &str) -> Option<MouseKeyModifier> {
    use MouseKeyModifier::*;
    match name {
        "KEY_LEFT_CTRL" => Some(LeftControl),
        "KEY_LEFT_SHIFT" => Some(LeftShift),
        "KEY_LEFT_ALT" => Some(LeftAlt),
        "KEY_LEFT_GUI" => Some(LeftMeta),
        "KEY_RIGHT_CTRL" => Some(RightControl),
        "KEY_RIGHT_SHIFT" => Some(RightShift),
        "KEY_RIGHT_ALT" => Some(RightAlt),
        _ => None,
    }
}

fn named_usage(name: &str) -> Option<u8> {
    match name.strip_prefix("KEY_")?.as_bytes() {
        [letter @ b'A'..=b'Z'] => Some(4 + letter - b'A'),
        [digit @ b'1'..=b'9'] => Some(30 + digit - b'1'),
        b"0" => Some(39),
        b"HYPEN" => Some(45),
        b"EQUAL" => Some(46),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Layout {
    BasiliskV3,
    Naga,
    PairedMouse(PairedLayerHoldLayout),
    StandardMacroMouse(StandardMouseMacroLayout),
}

impl Layout {
    pub(super) fn paired_layout(self) -> Option<PairedLayerHoldLayout> {
        match self {
            Self::PairedMouse(layout) => Some(layout),
            Self::StandardMacroMouse(layout) => Some(layout.paired_hold_layout()),
            _ => None,
        }
    }

    pub(super) fn has_side_panel_mappings(self) -> bool {
        self == Self::Naga
            || matches!(
                self.paired_layout(),
                Some(
                    PairedLayerHoldLayout::NagaV2HyperSpeed
                        | PairedLayerHoldLayout::NagaTrinity
                        | PairedLayerHoldLayout::LegacyWired(80 | 83 | 141 | 147 | 150 | 231)
                )
            )
    }

    pub(super) fn allows_partial_macro_import(self) -> bool {
        matches!(self, Self::BasiliskV3 | Self::StandardMacroMouse(_))
    }

    pub(super) fn decode(
        self,
        panel: Option<&str>,
        id: &str,
        kind: &str,
    ) -> Option<MouseBindingInput> {
        use MouseBindingInput::*;
        match (self, panel, id, kind) {
            (Self::Naga, _, _, _) => decode_input(panel, id, kind),
            (Self::StandardMacroMouse(layout), _, _, _) => {
                Self::PairedMouse(layout.paired_hold_layout()).decode(panel, id, kind)
            }
            (Self::BasiliskV3, None, "Button5", "MouseInput") => Some(SideFront),
            (Self::BasiliskV3, None, "Button4", "MouseInput") => Some(SideBack),
            (Self::BasiliskV3, None, "DKM_SB_03", "DKMInput") => Some(SensitivityCycle),
            (Self::BasiliskV3, None, "DKM_SB_02", "DKMInput") => Some(SensitivityClutch),
            (Self::BasiliskV3, None, "DKM_M_106", "DKMInput") => Some(WheelModeToggle),
            (Self::BasiliskV3, None, "RepeatScrollLeft", "MouseInput") => Some(WheelLeft),
            (Self::BasiliskV3, None, "RepeatScrollRight", "MouseInput") => Some(WheelRight),
            (Self::BasiliskV3, None, _, _) => decode_input(None, id, kind)
                .filter(|input| MouseBindingInput::BASILISK_V3_PROFILE_INPUTS.contains(input)),
            (Self::PairedMouse(PairedLayerHoldLayout::NagaTrinity), panel, id, kind) => {
                use crate::workspace::MouseSideplate;
                match (panel, id, kind) {
                    (Some("2ButtonSide"), "Button5", "MouseInput") => Some(Side {
                        plate: MouseSideplate::TwoButtons,
                        position: 1,
                    }),
                    (Some("2ButtonSide"), "Button4", "MouseInput") => Some(Side {
                        plate: MouseSideplate::TwoButtons,
                        position: 2,
                    }),
                    (Some("7ButtonSide" | "12ButtonSide"), _, "KeyInput") => {
                        let plate = if panel == Some("7ButtonSide") {
                            MouseSideplate::SevenButtons
                        } else {
                            MouseSideplate::TwelveButtons
                        };
                        let position = match named_usage(id)? {
                            usage @ 30..=39 => usage - 29,
                            45 => 11,
                            46 => 12,
                            _ => return None,
                        };
                        (position <= plate.button_count()).then_some(Side { plate, position })
                    }
                    (None, "DKM_M_01", "DKMInput") => Some(SensitivityUp),
                    (None, "DKM_M_02", "DKMInput") => Some(SensitivityDown),
                    (None, "RepeatScrollLeft", "MouseInput") => Some(WheelLeft),
                    (None, "RepeatScrollRight", "MouseInput") => Some(WheelRight),
                    (
                        None,
                        "LeftClick" | "RightClick" | "ScrollButton" | "ScrollUp" | "ScrollDown",
                        "MouseInput",
                    ) => decode_input(None, id, kind),
                    _ => None,
                }
            }
            (
                Self::PairedMouse(layout @ PairedLayerHoldLayout::LegacyWired(product)),
                panel,
                id,
                kind,
            ) => {
                let input = match (product, panel, id, kind) {
                    (
                        80 | 83 | 141 | 147 | 150,
                        Some("7ButtonSide" | "12ButtonSide"),
                        _,
                        "KeyInput",
                    ) => {
                        let plate = if panel == Some("7ButtonSide") {
                            crate::workspace::MouseSideplate::SevenButtons
                        } else {
                            crate::workspace::MouseSideplate::TwelveButtons
                        };
                        let position = match named_usage(id)? {
                            usage @ 30..=39 => usage - 29,
                            45 => 11,
                            46 => 12,
                            _ => return None,
                        };
                        (position <= plate.button_count()).then_some(Side { plate, position })
                    }
                    (231, Some("6ButtonSide" | "12ButtonSide"), _, "KeyInput") => {
                        let plate = if panel == Some("6ButtonSide") {
                            crate::workspace::MouseSideplate::SixButtons
                        } else {
                            crate::workspace::MouseSideplate::TwelveButtons
                        };
                        let position = match named_usage(id)? {
                            usage @ 30..=39 => usage - 29,
                            45 => 11,
                            46 => 12,
                            _ => return None,
                        };
                        (position <= plate.button_count()).then_some(Side { plate, position })
                    }
                    (147 | 231, Some("2ButtonSide"), "Button5", "MouseInput") => Some(Side {
                        plate: crate::workspace::MouseSideplate::TwoButtons,
                        position: 1,
                    }),
                    (147 | 231, Some("2ButtonSide"), "Button4", "MouseInput") => Some(Side {
                        plate: crate::workspace::MouseSideplate::TwoButtons,
                        position: 2,
                    }),
                    (80 | 83, None, "Button5", "MouseInput") => Some(SensitivityUp),
                    (80 | 83, None, "Button4", "MouseInput") => Some(SensitivityDown),
                    (80 | 83, None, "RepeatScrollUp", "MouseInput") => Some(WheelLeft),
                    (80 | 83, None, "RepeatScrollDown", "MouseInput") => Some(WheelRight),
                    (70, None, "DKM_M_04", "DKMInput") => Some(WheelLeft),
                    (70, None, "DKM_M_03", "DKMInput") => Some(WheelRight),
                    (89 | 96 | 112 | 120, None, "DKM_M_03", "DKMInput") => Some(RightSideBack),
                    (89 | 96 | 112 | 120, None, "DKM_M_04", "DKMInput") => Some(RightSideFront),
                    (98 | 101, None, "DKM_M_01", "DKMInput") => Some(SensitivityCycle),
                    (_, None, "DKM_M_01", "DKMInput") => Some(SensitivityUp),
                    (_, None, "DKM_M_02", "DKMInput") => Some(SensitivityDown),
                    (_, None, "DKM_SB_01", "DKMInput") => Some(ProfileCycle),
                    (_, None, "DKM_SB_02", "DKMInput") => Some(SensitivityClutch),
                    (_, None, "DKM_SB_03", "DKMInput") => Some(SensitivityCycle),
                    (_, None, "DKM_M_106", "DKMInput") => Some(WheelModeToggle),
                    (199 | 208 | 211 | 218 | 231, None, "DKM_SB_210", "DKMInput")
                    | (226 | 235, None, "DKM_AI_PROMPT", "DKMInput") => Some(AiPromptButton),
                    (226 | 231 | 235, None, "DKM_HYPERSHIFT", "DKMInput") => Some(FunctionButton),
                    (_, None, "RepeatScrollLeft", "MouseInput") => Some(WheelLeft),
                    (_, None, "RepeatScrollRight", "MouseInput") => Some(WheelRight),
                    (_, None, "Button5", "MouseInput") => Some(SideFront),
                    (_, None, "Button4", "MouseInput") => Some(SideBack),
                    (_, None, _, _) => decode_input(None, id, kind),
                    _ => None,
                }?;
                layout.inputs().contains(&input).then_some(input)
            }
            (Self::PairedMouse(PairedLayerHoldLayout::NagaV2HyperSpeed), panel, id, kind) => {
                match (panel, id, kind) {
                    (Some("12ButtonSide"), _, "KeyInput") => {
                        let position = match named_usage(id)? {
                            usage @ 30..=39 => usage - 29,
                            45 => 11,
                            46 => 12,
                            _ => return None,
                        };
                        Some(Side {
                            plate: crate::workspace::MouseSideplate::TwelveButtons,
                            position,
                        })
                    }
                    (None, "DKM_M_01", "DKMInput") => Some(SensitivityUp),
                    (None, "DKM_M_02", "DKMInput") => Some(SensitivityDown),
                    (None, "RepeatScrollLeft", "MouseInput") => Some(WheelLeft),
                    (None, "RepeatScrollRight", "MouseInput") => Some(WheelRight),
                    (
                        None,
                        "LeftClick" | "RightClick" | "ScrollButton" | "ScrollUp" | "ScrollDown",
                        "MouseInput",
                    ) => decode_input(None, id, kind),
                    _ => None,
                }
            }
            (
                Self::PairedMouse(
                    PairedLayerHoldLayout::ViperUltimate | PairedLayerHoldLayout::Viper8Khz,
                ),
                None,
                "DKM_M_03",
                "DKMInput",
            ) => Some(RightSideBack),
            (
                Self::PairedMouse(
                    PairedLayerHoldLayout::ViperUltimate | PairedLayerHoldLayout::Viper8Khz,
                ),
                None,
                "DKM_M_04",
                "DKMInput",
            ) => Some(RightSideFront),
            (
                Self::PairedMouse(PairedLayerHoldLayout::BasiliskV3Pro),
                None,
                "DKM_SB_01",
                "DKMInput",
            ) => Some(ProfileCycle),
            (
                Self::PairedMouse(PairedLayerHoldLayout::BasiliskV3Pro),
                None,
                "ScrollLeft",
                "MouseInput",
            ) => Some(WheelLeft),
            (
                Self::PairedMouse(PairedLayerHoldLayout::BasiliskV3Pro),
                None,
                "ScrollRight",
                "MouseInput",
            ) => Some(WheelRight),
            (Self::PairedMouse(PairedLayerHoldLayout::BasiliskV3Pro), None, id, kind) => {
                Self::BasiliskV3.decode(None, id, kind)
            }
            (
                Self::PairedMouse(PairedLayerHoldLayout::BasiliskV3XHyperSpeed),
                None,
                "DKM_FN",
                "DKMInput",
            ) => Some(FunctionButton),
            (
                Self::PairedMouse(PairedLayerHoldLayout::BasiliskV3XHyperSpeed),
                None,
                "DKM_M_03",
                "DKMInput",
            ) => Some(SideBack),
            (
                Self::PairedMouse(PairedLayerHoldLayout::BasiliskV3XHyperSpeed),
                None,
                "DKM_M_04",
                "DKMInput",
            ) => Some(SideFront),
            (Self::PairedMouse(_), None, "Button5", "MouseInput") => Some(SideFront),
            (Self::PairedMouse(_), None, "Button4", "MouseInput") => Some(SideBack),
            (
                Self::PairedMouse(
                    PairedLayerHoldLayout::StandardMouse
                    | PairedLayerHoldLayout::DeathAdderV3HyperSpeed
                    | PairedLayerHoldLayout::OrochiV2
                    | PairedLayerHoldLayout::BasiliskV3XHyperSpeed
                    | PairedLayerHoldLayout::ViperUltimate
                    | PairedLayerHoldLayout::ViperV2Pro
                    | PairedLayerHoldLayout::ViperV3Pro
                    | PairedLayerHoldLayout::Viper8Khz
                    | PairedLayerHoldLayout::Cobra
                    | PairedLayerHoldLayout::DeathAdderV3
                    | PairedLayerHoldLayout::ViperV3HyperSpeed
                    | PairedLayerHoldLayout::DeathAdderV4Pro
                    | PairedLayerHoldLayout::ViperV4Pro,
                ),
                None,
                "DKM_SB_03",
                "DKMInput",
            ) => Some(SensitivityCycle),
            (
                Self::PairedMouse(
                    PairedLayerHoldLayout::CobraPro | PairedLayerHoldLayout::DeathAdderV2Pro,
                ),
                None,
                "DKM_M_01",
                "DKMInput",
            ) => Some(SensitivityUp),
            (
                Self::PairedMouse(
                    PairedLayerHoldLayout::CobraPro | PairedLayerHoldLayout::DeathAdderV2Pro,
                ),
                None,
                "DKM_M_02",
                "DKMInput",
            ) => Some(SensitivityDown),
            (
                Self::PairedMouse(
                    PairedLayerHoldLayout::CobraPro | PairedLayerHoldLayout::DeathAdderV2Pro,
                ),
                None,
                "DKM_SB_01",
                "DKMInput",
            ) => Some(ProfileCycle),
            (
                Self::PairedMouse(_),
                None,
                "LeftClick" | "RightClick" | "ScrollButton" | "ScrollUp" | "ScrollDown",
                "MouseInput",
            ) => decode_input(None, id, kind),
            _ => None,
        }
    }
}

fn collect_bindings(
    payload: &Value,
    layout: Layout,
    unassigned: bool,
) -> io::Result<(Bindings, usize)> {
    let mut bindings = Bindings::default();
    let mut macro_inputs = BTreeSet::new();
    collect_rows(
        payload.get("mappings"),
        None,
        layout,
        &mut bindings,
        &mut macro_inputs,
    )?;
    if layout.has_side_panel_mappings()
        && let Some(panels) = payload["sidePanelMappings"].as_object()
    {
        for (panel, rows) in panels {
            collect_rows(
                Some(rows),
                Some(panel),
                layout,
                &mut bindings,
                &mut macro_inputs,
            )?;
        }
    }
    let mut paired_sources = Vec::new();
    if let Some(hold_layout) = layout.paired_layout()
        && let Some(rows) = payload["mappings"].as_array()
    {
        paired_sources.push((None, rows.as_slice()));
        if layout.has_side_panel_mappings()
            && let Some(panels) = payload["sidePanelMappings"].as_object()
        {
            for (panel, rows) in panels {
                if let Some(rows) = rows.as_array() {
                    paired_sources.push((Some(panel.as_str()), rows.as_slice()));
                }
            }
        }
        for (panel, rows) in &paired_sources {
            collect_paired_holds(*panel, rows, hold_layout, &mut bindings)?;
        }
    }
    if macro_inputs.into_iter().any(|(input, layer)| {
        bindings.contains(input, layer)
            || (layout.paired_layout().is_some() && bindings.layer_triggers.contains(&input))
    }) {
        return Err(invalid(
            "A mouse macro link overlaps another assignment on the same layer",
        ));
    }
    let mut skipped_assignments = 0;
    if let Some(hold_layout) = layout.paired_layout()
        && !paired_sources.is_empty()
    {
        let explicit_assignments = paired_sources
            .iter()
            .flat_map(|(_, rows)| rows.iter())
            .filter(|row| row["outputType"] != "defaultGroup" && row["outputType"] != "macroGroup")
            .count();
        let imported_assignments =
            bindings.keys.len() + bindings.buttons.len() + 2 * bindings.layer_triggers.len();
        skipped_assignments = explicit_assignments.saturating_sub(imported_assignments);
        add_paired_mouse_defaults(&paired_sources, hold_layout, &mut bindings);
    }
    if layout == Layout::Naga && unassigned {
        add_naga_defaults(payload, &mut bindings);
    }
    if layout == Layout::BasiliskV3
        && let Some(rows) = payload["mappings"].as_array()
    {
        let mut occupied = BTreeSet::new();
        reserve_overrides(rows, None, layout, &mut occupied);
        for input in MouseBindingInput::BASILISK_V3_PROFILE_INPUTS {
            for layer in [MouseButtonLayer::Base, MouseButtonLayer::Second] {
                if !occupied.contains(&(input, layer))
                    && let Some(binding) = input.basilisk_v3_default_button(layer)
                {
                    bindings.buttons.insert((input, layer), binding);
                }
            }
        }
    }
    Ok((bindings, skipped_assignments))
}

fn add_naga_defaults(payload: &Value, bindings: &mut Bindings) {
    use crate::workspace::naga_default_bindings;

    let Some(main) = payload.get("mappings").and_then(Value::as_array) else {
        return;
    };
    let mut occupied = BTreeSet::new();
    reserve_overrides(main, None, Layout::Naga, &mut occupied);
    if let Some(value) = payload.get("sidePanelMappings") {
        let Some(panels) = value.as_object() else {
            return;
        };
        for panel in ["2ButtonSide", "6ButtonSide", "12ButtonSide"] {
            if let Some(value) = panels.get(panel) {
                let Some(rows) = value.as_array() else {
                    return;
                };
                reserve_overrides(rows, Some(panel), Layout::Naga, &mut occupied);
            }
        }
    }
    let (key_defaults, button_defaults) = naga_default_bindings();
    for binding in key_defaults {
        let slot = (binding.input, binding.layer);
        if !occupied.contains(&slot) && !bindings.contains(binding.input, binding.layer) {
            bindings.keys.insert(slot, binding);
        }
    }
    for binding in button_defaults {
        let slot = (binding.input, binding.layer);
        if !occupied.contains(&slot) && !bindings.contains(binding.input, binding.layer) {
            bindings.buttons.insert(slot, binding);
        }
    }
}

fn reserve_overrides(
    rows: &[Value],
    panel: Option<&str>,
    layout: Layout,
    occupied: &mut BTreeSet<(MouseBindingInput, MouseButtonLayer)>,
) {
    for row in rows
        .iter()
        .filter(|row| row["outputType"] != "defaultGroup")
    {
        let Some(input) = row["inputID"]
            .as_str()
            .zip(row["inputType"].as_str())
            .and_then(|(id, kind)| layout.decode(panel, id, kind))
        else {
            continue;
        };
        // A stored action occupies its slot even when its action cannot be edited.
        match button_layer(row) {
            Some(layer) => {
                occupied.insert((input, layer));
            }
            None => {
                occupied.extend(
                    [MouseButtonLayer::Base, MouseButtonLayer::Second].map(|layer| (input, layer)),
                );
            }
        }
    }
}

fn add_paired_mouse_defaults(
    sources: &[(Option<&str>, &[Value])],
    hold_layout: PairedLayerHoldLayout,
    bindings: &mut Bindings,
) {
    use MouseButtonLayer::{Base, Second};

    // Reserve explicitly stored inputs even when their actions are unsupported.
    let mut occupied = BTreeSet::new();
    for (panel, rows) in sources {
        // A malformed input identity can hide an override of a known slot.
        if rows.iter().any(|row| {
            row["inputID"].as_str().is_none()
                || row["inputType"].as_str().is_none()
                || button_layer(row).is_none()
        }) {
            return;
        }
        reserve_overrides(
            rows,
            *panel,
            Layout::PairedMouse(hold_layout),
            &mut occupied,
        );
    }
    for &input in hold_layout.inputs() {
        for layer in [Base, Second] {
            if !occupied.contains(&(input, layer))
                && let Some(binding) = hold_layout.default_assignment(input, layer)
            {
                match binding {
                    crate::workspace::SavedMouseAssignment::Button(binding) => {
                        bindings.buttons.insert((input, layer), binding);
                    }
                    crate::workspace::SavedMouseAssignment::Key(binding) => {
                        bindings.keys.insert((input, layer), binding);
                    }
                }
            }
        }
    }
}

fn collect_paired_holds(
    panel: Option<&str>,
    rows: &[Value],
    hold_layout: PairedLayerHoldLayout,
    bindings: &mut Bindings,
) -> io::Result<()> {
    let mut pairs = BTreeMap::<_, BTreeSet<_>>::new();
    for row in rows
        .iter()
        .filter(|row| row["outputType"] == "hyperShiftGroup")
    {
        let Some(input) = row["inputID"]
            .as_str()
            .zip(row["inputType"].as_str())
            .and_then(|(id, kind)| Layout::PairedMouse(hold_layout).decode(panel, id, kind))
            .filter(|&input| hold_layout.supports_stored_hold(input))
        else {
            continue;
        };
        let Some(layer) = button_layer(row) else {
            continue;
        };
        if !pairs.entry(input).or_default().insert(layer) || bindings.contains(input, layer) {
            return Err(invalid("A mouse input has duplicate bindings on one layer"));
        }
    }
    bindings.layer_triggers.extend(
        pairs
            .into_iter()
            .filter_map(|(input, layers)| (layers.len() == 2).then_some(input)),
    );
    Ok(())
}

fn layer_trigger(panel: Option<&str>, row: &Value) -> Option<MouseBindingInput> {
    if !matches!(panel, Some("2ButtonSide" | "6ButtonSide" | "12ButtonSide"))
        || !matches!(row.get("isHyperShift"), None | Some(Value::Bool(false)))
        || row
            .get("hyperShiftGroup")
            .is_some_and(|group| !group.as_object().is_some_and(|fields| fields.is_empty()))
    {
        return None;
    }
    decode_input(panel, row["inputID"].as_str()?, row["inputType"].as_str()?)
}

fn button_layer(row: &Value) -> Option<MouseButtonLayer> {
    match row.get("isHyperShift") {
        None | Some(Value::Bool(false)) => Some(MouseButtonLayer::Base),
        Some(Value::Bool(true)) => Some(MouseButtonLayer::Second),
        _ => None,
    }
}

fn button_binding(
    layout: Layout,
    input: MouseBindingInput,
    row: &Value,
) -> Option<MouseButtonBinding> {
    let layer = button_layer(row)?;
    let (action, turbo) = match row["outputType"].as_str()? {
        "disableGroup" if row.get("disableGroup").is_none() && row.get("mouseGroup").is_none() => {
            (MouseButtonAction::Disabled, None)
        }
        "mouseGroup" => {
            let group = MouseGroup::deserialize(row.get("mouseGroup")?).ok()?;
            let action = match group.mouse_assignment {
                "Click" => MouseButtonAction::LeftClick,
                "Menu" => MouseButtonAction::RightClick,
                "ScrollButton" => MouseButtonAction::MiddleClick,
                "ScrollClick"
                    if layout.paired_layout().is_some() || layout == Layout::BasiliskV3 =>
                {
                    MouseButtonAction::MiddleClick
                }
                "ScrollModeSwitch"
                    if layout == Layout::BasiliskV3
                        || layout.paired_layout().is_some_and(|layout| {
                            layout.supports_wheel_mode(input) || layout.fixed_wheel_mode(input)
                        }) =>
                {
                    MouseButtonAction::ToggleWheelMode
                }
                "DoubleClick" => MouseButtonAction::DoubleClick,
                "Next" => MouseButtonAction::Forward,
                "Previous" => MouseButtonAction::Back,
                "ScrollUp" => MouseButtonAction::Scroll(MouseScrollDirection::Up),
                "ScrollDown" => MouseButtonAction::Scroll(MouseScrollDirection::Down),
                "ScrollLeft" => MouseButtonAction::Scroll(MouseScrollDirection::Left),
                "ScrollRight" => MouseButtonAction::Scroll(MouseScrollDirection::Right),
                "RepeatScrollUp" => MouseButtonAction::RepeatScroll(MouseScrollDirection::Up),
                "RepeatScrollDown" => MouseButtonAction::RepeatScroll(MouseScrollDirection::Down),
                "RepeatScrollLeft" => MouseButtonAction::RepeatScroll(MouseScrollDirection::Left),
                "RepeatScrollRight" => MouseButtonAction::RepeatScroll(MouseScrollDirection::Right),
                _ => return None,
            };
            let turbo = group.turbo_mode.map(|mode| MouseButtonTurbo {
                enabled: mode.is_turbo,
                keys_per_second: mode.keys_per_second,
            });
            (action, turbo)
        }
        "multimediaGroup" => {
            let group = MultimediaGroup::deserialize(row.get("multimediaGroup")?).ok()?;
            let key = match group.multimedia_assignment {
                "Play" => MediaKey::PlayPause,
                "NextTrack" => MediaKey::Next,
                "PrevTrack" => MediaKey::Previous,
                "VolumeUp" => MediaKey::VolumeUp,
                "VolumeDown" => MediaKey::VolumeDown,
                "MuteVolume" => MediaKey::Mute,
                "MicVolumeUp" => MediaKey::MicVolumeUp,
                "MicVolumeDown" => MediaKey::MicVolumeDown,
                "MuteMic" => MediaKey::MuteMic,
                "MuteAll" => MediaKey::MuteAll,
                _ => return None,
            };
            (
                MouseButtonAction::Media {
                    key,
                    use_turbo: group.use_turbo,
                },
                None,
            )
        }
        "sensitivityGroup"
            if layout
                .paired_layout()
                .is_none_or(|layout| layout.supports_sensitivity(input)) =>
        {
            let group = SensitivityGroup::deserialize(row.get("sensitivityGroup")?).ok()?;
            (
                MouseButtonAction::Sensitivity(group.binding(None, Some(input))?),
                None,
            )
        }
        "win8ShortcutsGroup" => {
            let group = WindowsShortcutGroup::deserialize(row.get("win8ShortcutsGroup")?).ok()?;
            (
                MouseButtonAction::WindowsShortcut(group.windows_shortcut_assignment),
                None,
            )
        }
        "profileNavigationGroup" => {
            let group =
                ProfileNavigationGroup::deserialize(row.get("profileNavigationGroup")?).ok()?;
            (MouseButtonAction::SwitchProfile(group.into()), None)
        }
        "interDeviceGroup" => {
            let group = InterDeviceGroup::deserialize(row.get("interDeviceGroup")?).ok()?;
            (MouseButtonAction::InterDevice(group.binding()?), None)
        }
        "aiLauncherGroup"
            if layout
                .paired_layout()
                .is_some_and(|layout| layout.supports_ai_prompt(input)) =>
        {
            let group = row.get("aiLauncherGroup")?;
            if group.get("assignment")?.as_str()? != "OPEN_PROMPT_COMPOSER" {
                return None;
            }
            let kind = match group.get("param")?.as_str()? {
                "chat" => MouseAiPromptKind::Text,
                "image" => MouseAiPromptKind::Image,
                _ => return None,
            };
            let use_voice_input = match group.get("isUseVoiceInput") {
                Some(value) => value.as_bool()?,
                None => false,
            };
            (
                MouseButtonAction::AiPromptComposer {
                    kind,
                    use_voice_input,
                },
                None,
            )
        }
        "textBlockGroup" => {
            let text = row.get("textBlockGroup")?.get("text")?.as_str()?;
            (MouseButtonAction::Text(text.to_owned()), None)
        }
        _ => return None,
    };
    let binding = MouseButtonBinding {
        input,
        layer,
        action,
        turbo,
    };
    (binding.is_valid()
        && layout
            .paired_layout()
            .is_none_or(|layout| layout.supports_stored_button(&binding)))
    .then_some(binding)
}

fn collect_rows(
    rows: Option<&Value>,
    panel: Option<&str>,
    layout: Layout,
    bindings: &mut Bindings,
    macro_inputs: &mut BTreeSet<(MouseBindingInput, MouseButtonLayer)>,
) -> io::Result<()> {
    for row in rows.and_then(Value::as_array).into_iter().flatten() {
        if row["outputType"] == "macroGroup" {
            if layout.allows_partial_macro_import() {
                if let Ok(input_layer) = decode_macro_input(layout, panel, row) {
                    macro_inputs.insert(input_layer);
                }
            } else if matches!(
                layout,
                Layout::Naga | Layout::PairedMouse(PairedLayerHoldLayout::CobraPro)
            ) && let Ok((input_layer, _)) = decode_direct_macro(layout, panel, row)
            {
                macro_inputs.insert(input_layer);
            }
            continue;
        }
        if row["outputType"] == "hyperShiftGroup" {
            if layout.paired_layout() == Some(PairedLayerHoldLayout::BasiliskV3XHyperSpeed)
                && row["inputID"] == "DKM_FN"
                && row["inputType"] == "DKMInput"
                && button_layer(row) == Some(MouseButtonLayer::Base)
            {
                let binding = PairedLayerHoldLayout::BasiliskV3XHyperSpeed
                    .default_button(MouseBindingInput::FunctionButton, MouseButtonLayer::Base)
                    .expect("function has a mapped factory assignment");
                if bindings.contains(binding.input, binding.layer) {
                    return Err(invalid("A mouse input has duplicate bindings on one layer"));
                }
                bindings
                    .buttons
                    .insert((binding.input, binding.layer), binding);
            }
            if layout == Layout::Naga
                && let Some(input) = layer_trigger(panel, row)
            {
                if bindings.contains(input, MouseButtonLayer::Base) {
                    return Err(invalid(
                        "A mouse input has duplicate base-layer assignments",
                    ));
                }
                bindings.layer_triggers.insert(input);
            }
            continue;
        }
        if row["outputType"] != "keyboardGroup" {
            if let Some(hold_layout) = layout.paired_layout()
                && !(hold_layout.supports_relative_profile_navigation()
                    && row["outputType"] == "profileNavigationGroup")
                && !matches!(
                    row["outputType"].as_str(),
                    Some(
                        "mouseGroup"
                            | "disableGroup"
                            | "sensitivityGroup"
                            | "multimediaGroup"
                            | "aiLauncherGroup"
                    )
                )
            {
                continue;
            }
            let binding = row["inputID"]
                .as_str()
                .zip(row["inputType"].as_str())
                .and_then(|(id, kind)| layout.decode(panel, id, kind))
                .and_then(|input| button_binding(layout, input, row));
            if let Some(binding) = binding {
                if bindings.contains(binding.input, binding.layer) {
                    return Err(invalid("A mouse input has duplicate bindings on one layer"));
                }
                bindings
                    .buttons
                    .insert((binding.input, binding.layer), binding);
            }
            continue;
        }
        let Ok(mapping) = Mapping::deserialize(row) else {
            continue;
        };
        let Some(input) = layout.decode(panel, mapping.input_id, mapping.input_type) else {
            continue;
        };
        let layer = if mapping.is_hyper_shift {
            MouseButtonLayer::Second
        } else {
            MouseButtonLayer::Base
        };
        if layout.paired_layout().is_some_and(|layout| {
            !layout.supports_stored_slot(input, layer) || !layout.supports_key_assignment(input)
        }) {
            continue;
        }
        let Some(binding) = mapping.keyboard_group.binding(input, layer) else {
            continue;
        };
        if bindings.contains(input, layer) {
            return Err(invalid("A mouse input has duplicate bindings on one layer"));
        }
        bindings.keys.insert((input, layer), binding);
    }
    Ok(())
}

pub(super) fn import_bindings(
    payload: &Value,
    device: DeviceId,
    profile: &mut SavedProfile,
) -> io::Result<usize> {
    let layout = if profile.is_saved_basilisk_v3(device) {
        Layout::BasiliskV3
    } else if let Some(layout) = profile.standard_mouse_macro_layout(device) {
        Layout::StandardMacroMouse(layout)
    } else if let Some(hold_layout) = profile.paired_layer_hold_layout(device) {
        Layout::PairedMouse(hold_layout)
    } else {
        Layout::Naga
    };
    let (bindings, skipped_assignments) =
        collect_bindings(payload, layout, profile.imported_mice.contains_key(&device))?;
    if bindings.keys.is_empty() && bindings.buttons.is_empty() && bindings.layer_triggers.is_empty()
    {
        return Ok(skipped_assignments);
    }
    if let Some(macros) = profile.mouse_macros.get_mut(&device) {
        macros.retain(|entry| !bindings.contains(entry.input, entry.layer));
        if macros.is_empty() {
            profile.mouse_macros.remove(&device);
        }
    }
    remove_replaced_layer_triggers(profile, device, |input| {
        bindings.contains(input, MouseButtonLayer::Base)
    });
    remove_replaced_buttons(profile, device, |input, layer| {
        bindings.contains(input, layer)
    });
    if !bindings.buttons.is_empty() {
        profile
            .mouse_buttons
            .entry(device)
            .or_default()
            .extend(bindings.buttons.values().cloned());
    }
    let target = profile.mouse_keys.entry(device).or_default();
    target.retain(|entry| !bindings.contains(entry.input, entry.layer));
    target.extend(bindings.keys.into_values());
    if target.is_empty() {
        profile.mouse_keys.remove(&device);
    }
    if !bindings.layer_triggers.is_empty() {
        profile
            .mouse_layer_triggers
            .entry(device)
            .or_default()
            .extend(bindings.layer_triggers);
    }
    Ok(skipped_assignments)
}

pub(super) fn remove_replaced_buttons(
    profile: &mut SavedProfile,
    device: DeviceId,
    replaced: impl Fn(MouseBindingInput, MouseButtonLayer) -> bool,
) {
    if let Some(buttons) = profile.mouse_buttons.get_mut(&device) {
        buttons.retain(|entry| !replaced(entry.input, entry.layer));
        if buttons.is_empty() {
            profile.mouse_buttons.remove(&device);
        }
    }
}

pub(super) fn remove_replaced_layer_triggers(
    profile: &mut SavedProfile,
    device: DeviceId,
    replaced: impl Fn(MouseBindingInput) -> bool,
) {
    if let Some(triggers) = profile.mouse_layer_triggers.get_mut(&device) {
        triggers.retain(|&input| !replaced(input));
        if triggers.is_empty() {
            profile.mouse_layer_triggers.remove(&device);
        }
    }
}
