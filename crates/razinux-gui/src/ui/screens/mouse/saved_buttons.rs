use super::{
    native_buttons::{
        DISABLED, HOLD_SECOND_LAYER, LEFT_CLICK, MIDDLE_CLICK, RIGHT_CLICK, key_label,
    },
    *,
};
use razinux_core::{
    ProfileId,
    workspace::{
        Macro, MacroBindingPlayback, MouseAiPromptKind, MouseBindingEdit, MouseBindingInput,
        MouseButtonAction, MouseButtonBinding, MouseButtonLayer, MouseButtonTurbo,
        MouseInterDeviceAction, MouseInterDeviceBinding, MouseKeyBinding, MouseKeyModifier,
        MouseMacroBinding, MouseProfileNavigation, MouseScrollDirection, MouseSensitivityAction,
        MouseSensitivityBinding, MouseSideplate, MouseWindowsShortcut, PairedLayerHoldEdit,
        PairedLayerHoldLayout, SavedMouseAssignment, StandardMouseMacroLayout,
    },
};
use std::{borrow::Cow, collections::BTreeMap, num::NonZeroU32};

mod inter_device;

const BUTTON_ACTIONS: [(MouseButtonAction, &str); 6] = [
    (MouseButtonAction::LeftClick, LEFT_CLICK),
    (MouseButtonAction::RightClick, RIGHT_CLICK),
    (MouseButtonAction::MiddleClick, MIDDLE_CLICK),
    (MouseButtonAction::Forward, "Forward"),
    (MouseButtonAction::Back, "Back"),
    (MouseButtonAction::Disabled, DISABLED),
];
const SCROLL_AND_CLICK_ACTIONS: [(MouseButtonAction, &str); 9] = [
    (MouseButtonAction::DoubleClick, "Double click"),
    (
        MouseButtonAction::Scroll(MouseScrollDirection::Up),
        "Scroll up",
    ),
    (
        MouseButtonAction::Scroll(MouseScrollDirection::Down),
        "Scroll down",
    ),
    (
        MouseButtonAction::Scroll(MouseScrollDirection::Left),
        "Scroll left",
    ),
    (
        MouseButtonAction::Scroll(MouseScrollDirection::Right),
        "Scroll right",
    ),
    (
        MouseButtonAction::RepeatScroll(MouseScrollDirection::Up),
        "Repeat scroll up",
    ),
    (
        MouseButtonAction::RepeatScroll(MouseScrollDirection::Down),
        "Repeat scroll down",
    ),
    (
        MouseButtonAction::RepeatScroll(MouseScrollDirection::Left),
        "Repeat scroll left",
    ),
    (
        MouseButtonAction::RepeatScroll(MouseScrollDirection::Right),
        "Repeat scroll right",
    ),
];
const MEDIA_KEYS: [MediaKey; 10] = [
    MediaKey::PlayPause,
    MediaKey::Previous,
    MediaKey::Next,
    MediaKey::VolumeDown,
    MediaKey::VolumeUp,
    MediaKey::Mute,
    MediaKey::MicVolumeDown,
    MediaKey::MicVolumeUp,
    MediaKey::MuteMic,
    MediaKey::MuteAll,
];
const SENSITIVITY_ACTIONS: [(MouseSensitivityAction, &str); 6] = [
    (MouseSensitivityAction::Clutch, "Hold sensitivity"),
    (MouseSensitivityAction::StageUp, "Sensitivity up"),
    (MouseSensitivityAction::StageDown, "Sensitivity down"),
    (
        MouseSensitivityAction::OnTheFly,
        "Adjust sensitivity on the fly",
    ),
    (MouseSensitivityAction::CycleUp, "Cycle sensitivity stage"),
    (
        MouseSensitivityAction::CycleDown,
        "Cycle sensitivity stage backwards",
    ),
];
const PROFILE_NAVIGATION: [MouseProfileNavigation; 4] = [
    MouseProfileNavigation::Next,
    MouseProfileNavigation::Previous,
    MouseProfileNavigation::CycleUp,
    MouseProfileNavigation::CycleDown,
];
const KEEP_LEFT_CLICK: &str =
    "Left click stays assigned to at least one button so the mouse is always usable.";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Bindings<'a> {
    pub keys: &'a [MouseKeyBinding],
    pub macros: &'a [MouseMacroBinding],
    pub buttons: &'a [MouseButtonBinding],
    pub holds: &'a [MouseBindingInput],
    pub is_saved_naga: bool,
    pub is_saved_basilisk_v3: bool,
    pub standard_macro_layout: Option<StandardMouseMacroLayout>,
    pub paired_layer_hold_layout: Option<PairedLayerHoldLayout>,
}

pub(crate) struct Draft {
    original_keys: Vec<MouseKeyBinding>,
    original_macros: Vec<MouseMacroBinding>,
    original_buttons: Vec<MouseButtonBinding>,
    original_holds: Vec<MouseBindingInput>,
    is_saved_naga: bool,
    is_saved_basilisk_v3: bool,
    standard_macro_layout: Option<StandardMouseMacroLayout>,
    paired_layer_hold_layout: Option<PairedLayerHoldLayout>,
    edited_keys: BTreeMap<Row, KeyEdit>,
    edited_macros: BTreeMap<usize, MacroEdit>,
    edited_buttons: BTreeMap<usize, ButtonEdit>,
    paired_holds: BTreeMap<MouseBindingInput, PairedLayerHoldEdit>,
    keyboard_editor: Option<(Row, MouseKeyBinding)>,
    turbo_editor: Option<TurboEditor>,
    macro_playback_editor: Option<(Row, w::MacroPlaybackDraft)>,
    sensitivity_editor: Option<SensitivityEditor>,
    windows_shortcut_editor: Option<(Row, MouseWindowsShortcut)>,
    profile_switch_editor: Option<ProfileSwitchEditor>,
    text_editor: Option<(Row, String)>,
    inter_device_editor: Option<inter_device::Editor>,
    layer: MouseButtonLayer,
}

#[derive(Clone, PartialEq, Eq)]
enum AssignmentChoice {
    Key(u8),
    EditChord,
    EditTurbo,
    EditMacroPlayback,
    EditSensitivity,
    EditWindowsShortcut,
    EditProfileSwitch,
    EditText,
    EditInterDevice,
    Hold,
    RestoreDefaults,
    Button(MouseButtonAction),
    Macro(ProfileId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Row {
    Key(usize),
    Macro(usize),
    Button(usize),
    Hold(usize),
}

enum KeyEdit {
    Key(MouseKeyBinding),
    Hold,
    Button(MouseButtonBinding),
    Macro(MouseMacroBinding),
}

enum ButtonEdit {
    Action(MouseButtonBinding),
    Key(MouseKeyBinding),
    Macro(MouseMacroBinding),
}

enum MacroEdit {
    Macro(MouseMacroBinding),
    Replacement(SavedMouseAssignment),
}

struct TurboEditor {
    index: usize,
    original: MouseButtonBinding,
    enabled: bool,
    rate: Option<NonZeroU32>,
}

struct SensitivityEditor {
    row: Row,
    layer: MouseButtonLayer,
    binding: MouseSensitivityBinding,
}

struct ProfileSwitchEditor {
    row: Row,
    original: MouseProfileNavigation,
    selection: MouseProfileNavigation,
}

struct AssignmentOptions<'a> {
    macros: &'a [(ProfileId, &'a str)],
    profiles: &'a [(ProfileId, &'a str)],
}

impl TurboEditor {
    fn new(index: usize, original: &MouseButtonBinding) -> Self {
        Self {
            index,
            original: original.clone(),
            enabled: original.turbo.is_some_and(|turbo| turbo.enabled),
            rate: original
                .turbo
                .map_or(Some(MouseButtonTurbo::NAGA_EDITOR_DEFAULT_RATE), |turbo| {
                    turbo.keys_per_second
                }),
        }
    }

    fn binding(&self) -> MouseButtonBinding {
        let turbo = if self.enabled {
            Some(MouseButtonTurbo {
                enabled: true,
                keys_per_second: self.rate,
            })
        } else {
            self.original.turbo.filter(|turbo| !turbo.enabled)
        };
        MouseButtonBinding {
            turbo,
            ..self.original.clone()
        }
    }
}

impl Draft {
    pub fn new(bindings: Bindings<'_>) -> Self {
        Self {
            original_keys: bindings.keys.to_vec(),
            original_macros: bindings.macros.to_vec(),
            original_buttons: bindings.buttons.to_vec(),
            original_holds: bindings.holds.to_vec(),
            is_saved_naga: bindings.is_saved_naga,
            is_saved_basilisk_v3: bindings.is_saved_basilisk_v3,
            standard_macro_layout: bindings.standard_macro_layout,
            paired_layer_hold_layout: bindings.paired_layer_hold_layout,
            edited_keys: BTreeMap::new(),
            edited_macros: BTreeMap::new(),
            edited_buttons: BTreeMap::new(),
            paired_holds: BTreeMap::new(),
            keyboard_editor: None,
            turbo_editor: None,
            macro_playback_editor: None,
            sensitivity_editor: None,
            windows_shortcut_editor: None,
            profile_switch_editor: None,
            text_editor: None,
            inter_device_editor: None,
            layer: if !bindings.holds.is_empty()
                || bindings
                    .keys
                    .iter()
                    .map(|key| key.layer)
                    .chain(bindings.macros.iter().map(|link| link.layer))
                    .chain(bindings.buttons.iter().map(|button| button.layer))
                    .any(|layer| layer == MouseButtonLayer::Base)
            {
                MouseButtonLayer::Base
            } else {
                MouseButtonLayer::Second
            },
        }
    }

    pub fn discard(&mut self) {
        self.edited_keys.clear();
        self.edited_macros.clear();
        self.edited_buttons.clear();
        self.paired_holds.clear();
        self.dismiss_editor();
    }

    pub fn editor_open(&self) -> bool {
        self.keyboard_editor.is_some()
            || self.turbo_editor.is_some()
            || self.macro_playback_editor.is_some()
            || self.sensitivity_editor.is_some()
            || self.windows_shortcut_editor.is_some()
            || self.profile_switch_editor.is_some()
            || self.text_editor.is_some()
            || self.inter_device_editor.is_some()
    }

    pub fn dismiss_editor(&mut self) {
        self.keyboard_editor = None;
        self.turbo_editor = None;
        self.macro_playback_editor = None;
        self.sensitivity_editor = None;
        self.windows_shortcut_editor = None;
        self.profile_switch_editor = None;
        self.text_editor = None;
        self.inter_device_editor = None;
    }

    pub fn sync_clean(&mut self, bindings: Bindings<'_>) {
        if self.change_count() == 0
            && (self.original_keys != bindings.keys
                || self.original_macros != bindings.macros
                || self.original_buttons != bindings.buttons
                || self.original_holds != bindings.holds
                || self.is_saved_naga != bindings.is_saved_naga
                || self.is_saved_basilisk_v3 != bindings.is_saved_basilisk_v3
                || self.standard_macro_layout != bindings.standard_macro_layout
                || self.paired_layer_hold_layout != bindings.paired_layer_hold_layout)
        {
            *self = Self::new(bindings);
        }
    }

    pub fn change_count(&self) -> usize {
        self.edited_keys.len()
            + self.edited_macros.len()
            + self.edited_buttons.len()
            + self.paired_holds.len()
    }

    pub fn staged_macro_targets(&self) -> impl Iterator<Item = ProfileId> + '_ {
        self.edited_macros
            .values()
            .filter_map(|edit| match edit {
                MacroEdit::Macro(binding) => Some(binding.macro_id),
                MacroEdit::Replacement(_) => None,
            })
            .chain(
                self.edited_keys
                    .keys()
                    .copied()
                    .chain(self.edited_buttons.keys().copied().map(Row::Button))
                    .filter_map(|row| self.macro_binding(row).map(|binding| binding.macro_id)),
            )
    }

    pub fn changes(&self) -> Vec<MouseBindingEdit> {
        self.edited_keys
            .iter()
            .filter_map(|(&row, edit)| match (row, edit) {
                (Row::Key(index), KeyEdit::Key(binding)) => Some(MouseBindingEdit::Key {
                    original: self.original_keys[index].clone(),
                    hid_usage: binding.hid_usage,
                    modifiers: binding.modifiers.clone(),
                }),
                (Row::Key(index), KeyEdit::Button(binding)) => {
                    let binding = binding.clone().without_unused_turbo();
                    Some(MouseBindingEdit::KeyToButton {
                        original: self.original_keys[index].clone(),
                        action: binding.action,
                        turbo: binding.turbo,
                    })
                }
                (Row::Key(index), KeyEdit::Macro(binding)) => Some(MouseBindingEdit::KeyToMacro {
                    original: self.original_keys[index].clone(),
                    macro_id: binding.macro_id,
                    playback: binding.playback,
                }),
                (Row::Key(index), KeyEdit::Hold) => Some(MouseBindingEdit::KeyToLayerTrigger(
                    self.original_keys[index].clone(),
                )),
                (Row::Hold(_), KeyEdit::Key(binding)) => {
                    Some(MouseBindingEdit::LayerTriggerToKey(binding.clone()))
                }
                _ => None,
            })
            .chain(self.edited_macros.iter().map(|(&index, edit)| {
                let original = self.original_macros[index];
                match edit {
                    MacroEdit::Macro(binding) => MouseBindingEdit::Macro {
                        original,
                        macro_id: binding.macro_id,
                        playback: binding.playback,
                    },
                    MacroEdit::Replacement(replacement) => MouseBindingEdit::ReplaceMacro {
                        original,
                        replacement: replacement.clone(),
                    },
                }
            }))
            .chain(self.edited_buttons.iter().map(|(&index, edit)| {
                let original = self.original_buttons[index].clone();
                match edit {
                    ButtonEdit::Action(binding) => {
                        let binding = binding.clone().without_unused_turbo();
                        MouseBindingEdit::Button {
                            original,
                            action: binding.action,
                            turbo: binding.turbo,
                        }
                    }
                    ButtonEdit::Key(binding) => MouseBindingEdit::ButtonToKey {
                        original,
                        hid_usage: binding.hid_usage,
                        modifiers: binding.modifiers.clone(),
                    },
                    ButtonEdit::Macro(binding) => MouseBindingEdit::ButtonToMacro {
                        original,
                        macro_id: binding.macro_id,
                        playback: binding.playback,
                    },
                }
            }))
            .chain(
                self.paired_holds
                    .values()
                    .cloned()
                    .map(MouseBindingEdit::PairedLayerHold),
            )
            .collect()
    }

    fn paired_assignments(
        &self,
        input: MouseBindingInput,
    ) -> Option<[(Row, SavedMouseAssignment); 2]> {
        self.paired_layer_hold_layout
            .filter(|layout| layout.supports(input))?;
        let source = |layer| {
            self.original_buttons
                .iter()
                .enumerate()
                .find(|(_, button)| button.input == input && button.layer == layer)
                .map(|(index, button)| {
                    (
                        Row::Button(index),
                        SavedMouseAssignment::Button(button.clone()),
                    )
                })
                .or_else(|| {
                    self.original_keys
                        .iter()
                        .enumerate()
                        .find(|(_, key)| key.input == input && key.layer == layer)
                        .map(|(index, key)| {
                            (Row::Key(index), SavedMouseAssignment::Key(key.clone()))
                        })
                })
        };
        let base = source(MouseButtonLayer::Base)?;
        let second = source(MouseButtonLayer::Second)?;
        let can_replace = [&base, &second]
            .into_iter()
            .all(|(row, assignment)| match assignment {
                SavedMouseAssignment::Button(binding) => self.can_edit_button(*row, binding),
                SavedMouseAssignment::Key(_) => true,
            });
        can_replace.then_some([base, second])
    }

    fn row_slots(&self) -> impl Iterator<Item = (Row, MouseBindingInput, MouseButtonLayer)> + '_ {
        self.original_keys
            .iter()
            .enumerate()
            .map(|(index, key)| (Row::Key(index), key.input, key.layer))
            .chain(
                self.original_macros
                    .iter()
                    .enumerate()
                    .map(|(index, link)| (Row::Macro(index), link.input, link.layer)),
            )
            .chain(
                self.original_holds
                    .iter()
                    .enumerate()
                    .map(|(index, &input)| {
                        let layer = if self.paired_layer_hold_layout.is_some() {
                            self.layer
                        } else {
                            MouseButtonLayer::Base
                        };
                        (Row::Hold(index), input, layer)
                    }),
            )
            .chain(
                self.original_buttons
                    .iter()
                    .enumerate()
                    .map(|(index, button)| (Row::Button(index), button.input, button.layer)),
            )
    }

    fn row_input(&self, row: Row) -> MouseBindingInput {
        match row {
            Row::Key(index) => self.original_keys[index].input,
            Row::Button(index) => self.original_buttons[index].input,
            Row::Hold(index) => self.original_holds[index],
            Row::Macro(index) => self.original_macros[index].input,
        }
    }

    fn paired_hold_edit(&self, row: Row) -> Option<&PairedLayerHoldEdit> {
        self.paired_holds.get(&self.row_input(row))
    }

    fn original_key(&self, row: Row) -> Option<&MouseKeyBinding> {
        match row {
            Row::Key(index) => Some(&self.original_keys[index]),
            _ => None,
        }
    }

    fn key_binding(&self, row: Row) -> Option<&MouseKeyBinding> {
        if let Some(SavedMouseAssignment::Key(binding)) = self.replacement(row) {
            return Some(binding);
        }
        if self.layer == MouseButtonLayer::Base
            && let Some(PairedLayerHoldEdit::Remove {
                base: Some(SavedMouseAssignment::Key(binding)),
                ..
            }) = self.paired_hold_edit(row)
        {
            return Some(binding);
        }
        if let Row::Button(index) = row {
            return match self.edited_buttons.get(&index) {
                Some(ButtonEdit::Key(binding)) => Some(binding),
                _ => None,
            };
        }
        match self.edited_keys.get(&row) {
            Some(KeyEdit::Key(binding)) => Some(binding),
            Some(KeyEdit::Hold | KeyEdit::Button(_) | KeyEdit::Macro(_)) => None,
            None => self.original_key(row),
        }
    }

    fn stage_key(&mut self, row: Row, binding: MouseKeyBinding) {
        if let Row::Hold(index) = row
            && self.paired_layer_hold_layout.is_some()
        {
            self.stage_paired_hold_removal(index, Some(SavedMouseAssignment::Key(binding)));
            return;
        }
        self.paired_holds.remove(&binding.input);
        if let Row::Macro(index) = row {
            self.edited_macros.insert(
                index,
                MacroEdit::Replacement(SavedMouseAssignment::Key(binding)),
            );
        } else if let Row::Button(index) = row {
            self.edited_buttons.insert(index, ButtonEdit::Key(binding));
        } else if self.original_key(row) == Some(&binding) {
            self.edited_keys.remove(&row);
        } else {
            self.edited_keys.insert(row, KeyEdit::Key(binding));
        }
    }

    fn stage_hold(&mut self, row: Row, input: MouseBindingInput) {
        if self.paired_layer_hold_layout.is_some() {
            if self.layer != MouseButtonLayer::Base {
                return;
            }
            if matches!(row, Row::Hold(_)) {
                self.paired_holds.remove(&input);
            } else if let Some([(base_row, base), (second_row, second)]) =
                self.paired_assignments(input)
            {
                for row in [base_row, second_row] {
                    match row {
                        Row::Button(index) => {
                            self.edited_buttons.remove(&index);
                        }
                        Row::Key(_) => {
                            self.edited_keys.remove(&row);
                        }
                        _ => {}
                    }
                }
                self.paired_holds
                    .insert(input, PairedLayerHoldEdit::Set { base, second });
            }
        } else if matches!(row, Row::Hold(_)) {
            self.edited_keys.remove(&row);
        } else {
            self.edited_keys.insert(row, KeyEdit::Hold);
        }
    }

    fn stage_paired_hold_removal(&mut self, index: usize, base: Option<SavedMouseAssignment>) {
        let input = self.original_holds[index];
        self.paired_holds
            .insert(input, PairedLayerHoldEdit::Remove { input, base });
    }

    fn stage_macro_assignment(&mut self, row: Row, macro_id: ProfileId) {
        let current = self
            .macro_binding(row)
            .or_else(|| match row {
                Row::Macro(index) => Some(self.original_macros[index]),
                _ => None,
            })
            .unwrap_or(MouseMacroBinding {
                input: self.row_input(row),
                layer: self.layer,
                macro_id,
                playback: MacroBindingPlayback::Once,
            });
        self.stage_macro_binding(
            row,
            MouseMacroBinding {
                macro_id,
                ..current
            },
        );
    }

    fn stage_macro_binding(&mut self, row: Row, binding: MouseMacroBinding) {
        self.paired_holds.remove(&binding.input);
        match row {
            Row::Macro(index) if binding == self.original_macros[index] => {
                self.edited_macros.remove(&index);
            }
            Row::Macro(index) => {
                self.edited_macros.insert(index, MacroEdit::Macro(binding));
            }
            Row::Button(index) => {
                self.edited_buttons
                    .insert(index, ButtonEdit::Macro(binding));
            }
            Row::Key(_) => {
                self.edited_keys.insert(row, KeyEdit::Macro(binding));
            }
            Row::Hold(_) => {}
        }
    }

    fn button_binding(&self, index: usize) -> Option<&MouseButtonBinding> {
        if matches!(
            self.paired_hold_edit(Row::Button(index)),
            Some(PairedLayerHoldEdit::Set { .. })
        ) {
            return None;
        }
        match self.edited_buttons.get(&index) {
            Some(ButtonEdit::Action(binding)) => Some(binding),
            Some(ButtonEdit::Key(_) | ButtonEdit::Macro(_)) => None,
            None => Some(&self.original_buttons[index]),
        }
    }

    fn macro_binding(&self, row: Row) -> Option<MouseMacroBinding> {
        match row {
            Row::Macro(index) => match self.edited_macros.get(&index) {
                Some(MacroEdit::Macro(binding)) => Some(*binding),
                Some(MacroEdit::Replacement(_)) => None,
                None => Some(self.original_macros[index]),
            },
            Row::Button(index) => match self.edited_buttons.get(&index) {
                Some(ButtonEdit::Macro(binding)) => Some(*binding),
                _ => None,
            },
            Row::Key(_) => match self.edited_keys.get(&row) {
                Some(KeyEdit::Macro(binding)) => Some(*binding),
                _ => None,
            },
            Row::Hold(_) => None,
        }
    }

    fn replacement(&self, row: Row) -> Option<&SavedMouseAssignment> {
        let Row::Macro(index) = row else {
            return None;
        };
        match self.edited_macros.get(&index) {
            Some(MacroEdit::Replacement(binding)) => Some(binding),
            _ => None,
        }
    }

    fn supports_macro_replacement(&self) -> bool {
        self.is_saved_naga || self.is_saved_basilisk_v3 || self.paired_layer_hold_layout.is_some()
    }

    fn macro_default(&self, input: MouseBindingInput) -> Option<SavedMouseAssignment> {
        if self.is_saved_naga {
            return SavedMouseAssignment::naga_default(input, self.layer);
        }
        if self.is_saved_basilisk_v3 {
            return input
                .basilisk_v3_default_button(self.layer)
                .map(SavedMouseAssignment::Button);
        }
        self.paired_layer_hold_layout?
            .default_assignment(input, self.layer)
    }

    fn stage_restore_defaults(&mut self, row: Row) {
        if let Row::Hold(index) = row {
            self.stage_paired_hold_removal(index, None);
            return;
        }
        let input = self.row_input(row);
        let Some(binding) = self.macro_default(input) else {
            return;
        };
        self.stage_default_assignment(row, binding);
        if !self.is_saved_naga {
            return;
        }

        let opposite = self
            .row_slots()
            .find(|&(_, other_input, layer)| other_input == input && layer != self.layer);
        let Some((other, _, layer)) = opposite else {
            return;
        };
        let disabled = match other {
            Row::Button(index) => self
                .button_binding(index)
                .is_some_and(|binding| binding.action == MouseButtonAction::Disabled),
            _ => self
                .staged_key_button(other)
                .is_some_and(|binding| binding.action == MouseButtonAction::Disabled),
        };
        if disabled && let Some(binding) = SavedMouseAssignment::naga_default(input, layer) {
            self.stage_default_assignment(other, binding);
        }
    }

    fn stage_default_assignment(&mut self, row: Row, binding: SavedMouseAssignment) {
        match (row, binding) {
            (_, SavedMouseAssignment::Key(binding)) => self.stage_key(row, binding),
            (Row::Button(index), SavedMouseAssignment::Button(binding)) => {
                self.stage_button(index, binding);
            }
            (Row::Macro(index), binding @ SavedMouseAssignment::Button(_)) => {
                self.edited_macros
                    .insert(index, MacroEdit::Replacement(binding));
            }
            (Row::Key(_), SavedMouseAssignment::Button(binding)) => {
                self.edited_keys.insert(row, KeyEdit::Button(binding));
            }
            (Row::Hold(_), SavedMouseAssignment::Button(_)) => {}
        }
    }

    fn supports_macro_playback_edit(
        &self,
        input: MouseBindingInput,
        playback: MacroBindingPlayback,
    ) -> bool {
        if let Some(layout) = self.standard_macro_layout {
            return layout.supports(input, playback);
        }
        self.is_saved_basilisk_v3 && input.supports_basilisk_v3_macro(playback)
    }

    fn staged_key_button(&self, row: Row) -> Option<MouseButtonBinding> {
        if let Some(SavedMouseAssignment::Button(binding)) = self.replacement(row) {
            return Some(binding.clone());
        }
        match self.edited_keys.get(&row) {
            Some(KeyEdit::Button(binding)) => Some(binding.clone()),
            _ => None,
        }
    }

    fn can_edit_button(&self, row: Row, button: &MouseButtonBinding) -> bool {
        if self
            .paired_layer_hold_layout
            .is_some_and(|layout| layout.fixed_wheel_mode(button.input))
        {
            return false;
        }
        let interchangeable_sideplates = !matches!(
            self.paired_layer_hold_layout,
            Some(
                PairedLayerHoldLayout::NagaV2HyperSpeed
                    | PairedLayerHoldLayout::LegacyWired(80 | 83 | 141 | 150)
            )
        );
        button.action != MouseButtonAction::LeftClick
            || !self
                .original_buttons
                .iter()
                .any(|original| original.has_left_click_on(button, interchangeable_sideplates))
            || (0..self.original_buttons.len()).any(|other| {
                Row::Button(other) != row
                    && self.button_binding(other).is_some_and(|binding| {
                        binding.has_left_click_on(button, interchangeable_sideplates)
                    })
            })
            || self
                .edited_keys
                .keys()
                .copied()
                .chain(self.edited_macros.keys().copied().map(Row::Macro))
                .any(|other| {
                    other != row
                        && self.staged_key_button(other).is_some_and(|binding| {
                            binding.has_left_click_on(button, interchangeable_sideplates)
                        })
                })
    }

    fn stage_button_action(&mut self, index: usize, action: MouseButtonAction) {
        let original = &self.original_buttons[index];
        let binding = match self.edited_buttons.get(&index) {
            Some(ButtonEdit::Action(binding)) => binding,
            _ => original,
        };
        // Keep the pending click setting if the user switches back before saving.
        self.stage_button(
            index,
            MouseButtonBinding {
                input: binding.input,
                layer: binding.layer,
                action,
                turbo: binding.turbo,
            },
        );
    }

    fn stage_action(&mut self, row: Row, action: MouseButtonAction) {
        let input = self.row_input(row);
        if let Row::Hold(index) = row
            && self.paired_layer_hold_layout.is_some()
        {
            let binding = MouseButtonBinding {
                input,
                layer: MouseButtonLayer::Base,
                action,
                turbo: None,
            };
            self.stage_paired_hold_removal(index, Some(SavedMouseAssignment::Button(binding)));
            return;
        }
        self.paired_holds.remove(&input);
        if let Row::Macro(index) = row {
            self.edited_macros.insert(
                index,
                MacroEdit::Replacement(SavedMouseAssignment::Button(MouseButtonBinding {
                    input,
                    layer: self.original_macros[index].layer,
                    action,
                    turbo: None,
                })),
            );
        } else if let Row::Button(index) = row {
            self.stage_button_action(index, action);
        } else {
            self.edited_keys.insert(
                row,
                KeyEdit::Button(MouseButtonBinding {
                    input,
                    layer: self.layer,
                    action,
                    turbo: None,
                }),
            );
        }
    }

    fn stage_button(&mut self, index: usize, binding: MouseButtonBinding) {
        if binding == self.original_buttons[index] {
            self.edited_buttons.remove(&index);
        } else {
            self.edited_buttons
                .insert(index, ButtonEdit::Action(binding));
        }
    }
}

pub(crate) fn show(
    ui: &mut Ui,
    content: Rect,
    id: Id,
    draft: &mut Draft,
    macros: &[Macro],
    profile_targets: &[(ProfileId, &str)],
    interactive: bool,
) {
    let page_interactive = interactive && !draft.editor_open();
    let rect = body_rect(content);
    header(
        ui,
        rect,
        id,
        "Buttons",
        "Editing saved button assignments.",
        false,
    );
    let layers = ["Base layer", "Second layer"];
    let width = w::segmented_width(ui, &layers);
    let selector = Rect::from_min_size(
        Pos2::new(rect.right() - width, rect.top() + m::CARD_PADDING),
        Vec2::new(width, theme::CONTROL_HEIGHT),
    );
    scope(ui, selector, id.with("layer-scope"), |ui| {
        ui.add_enabled_ui(page_interactive, |ui| {
            w::segmented(
                ui,
                id.with("layer"),
                &mut draft.layer,
                &[
                    (MouseButtonLayer::Base, layers[0]),
                    (MouseButtonLayer::Second, layers[1]),
                ],
            );
        });
    });

    let top = rect.top() + p::HEADER_HEIGHT;
    let right = rect.right() - p::BUTTONS_RIGHT;
    let stage = Rect::from_min_max(
        Pos2::new(rect.left(), top),
        Pos2::new(right - theme::GAP, top + m::DEVICE_STAGE_HEIGHT),
    );
    w::stage_at(ui, stage, theme::RADIUS_STAGE, theme::BASE);
    let mut rows: Vec<_> = draft
        .row_slots()
        .filter(|&(_, _, layer)| layer == draft.layer)
        .collect();
    let fixed_sideplate = matches!(
        draft.paired_layer_hold_layout,
        Some(
            PairedLayerHoldLayout::NagaV2HyperSpeed
                | PairedLayerHoldLayout::LegacyWired(83 | 141 | 150)
        )
    );
    let separate_sideplates = matches!(
        draft.paired_layer_hold_layout,
        Some(
            PairedLayerHoldLayout::NagaTrinity | PairedLayerHoldLayout::LegacyWired(80 | 147 | 231)
        )
    );
    rows.sort_by_key(|&(_, input, _)| match input {
        MouseBindingInput::Side { .. } => (
            true,
            (fixed_sideplate || separate_sideplates).then_some(input),
        ),
        _ => (false, Some(input)),
    });
    if let Some(
        layout @ (PairedLayerHoldLayout::ViperV3Pro
        | PairedLayerHoldLayout::ViperV2Pro
        | PairedLayerHoldLayout::ViperUltimate
        | PairedLayerHoldLayout::DeathAdderV2Pro
        | PairedLayerHoldLayout::BasiliskV3Pro
        | PairedLayerHoldLayout::BasiliskV3XHyperSpeed
        | PairedLayerHoldLayout::Viper8Khz
        | PairedLayerHoldLayout::Cobra
        | PairedLayerHoldLayout::DeathAdderV3
        | PairedLayerHoldLayout::ViperV3HyperSpeed
        | PairedLayerHoldLayout::DeathAdderV4Pro
        | PairedLayerHoldLayout::ViperV4Pro
        | PairedLayerHoldLayout::LegacyWired(_)),
    ) = draft.paired_layer_hold_layout
        && !fixed_sideplate
        && !separate_sideplates
    {
        show_standard_mouse_diagram(ui, stage, id.with("diagram"), &rows, layout);
    } else if fixed_sideplate {
        show_fixed_sideplate_diagram(ui, stage, id.with("diagram"), &rows);
    } else if separate_sideplates {
        show_trinity_diagram(ui, stage, id.with("diagram"), &rows);
    } else {
        art::paint(
            ui,
            id.with("art"),
            Rect::from_center_size(stage.center(), stage.size().min(p::ART_BUTTONS.into())),
            DeviceKind::Mouse,
            theme::MUTED,
        );
    }
    let table = Rect::from_min_size(
        Pos2::new(right, top),
        Vec2::new(p::BUTTONS_RIGHT, m::DEVICE_STAGE_HEIGHT),
    );
    panel(ui, table);
    let inside = table.shrink2(Vec2::new(p::TABLE_PAD_X, p::TABLE_PAD_Y));
    for (heading, x) in [
        ("No.", m::TABLE_CELL_PAD),
        ("Button", p::NUMBER_COLUMN + m::TABLE_CELL_PAD),
        (
            "Assignment",
            p::NUMBER_COLUMN + p::NAME_COLUMN + m::TABLE_CELL_PAD,
        ),
    ] {
        w::label_at(
            ui,
            id.with(heading),
            inside.min + Vec2::new(x, p::TABLE_PAD_Y),
            &heading.to_uppercase(),
            FontRole::Caps,
            theme::FAINT,
        );
    }
    let list = Rect::from_min_max(inside.min + Vec2::new(s::ZERO, m::TABLE_HEADER), inside.max);
    let macro_choices: Vec<_> = macros
        .iter()
        .map(|item| (item.id, format!("Macro: {}", item.name)))
        .collect();
    let macro_choices: Vec<_> = macro_choices
        .iter()
        .map(|(id, name)| (*id, name.as_str()))
        .collect();
    let mut selected = None;
    scope(ui, list, id.with("rows"), |ui| {
        egui::ScrollArea::vertical().id_salt(id).show(ui, |ui| {
            if rows.is_empty() {
                hint(
                    ui,
                    id.with("empty-layer"),
                    ui.cursor().min,
                    "No saved button assignments on this layer.",
                );
            }
            for (position, (source, input, _)) in rows.into_iter().enumerate() {
                let (row, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), m::TABLE_ROW),
                    egui::Sense::hover(),
                );
                let row_id = id.with(source);
                ui.painter().hline(
                    row.x_range(),
                    row.top(),
                    egui::Stroke::new(m::HAIRLINE, theme::LINE),
                );
                let chip = Rect::from_min_size(
                    Pos2::new(
                        row.left() + m::TABLE_CELL_PAD,
                        row.center().y - m::NUMBER_CHIP / 2.,
                    ),
                    Vec2::splat(m::NUMBER_CHIP),
                );
                scope(ui, chip, row_id.with("number"), |ui| {
                    w::chip(ui, &(position + 1).to_string())
                });
                let name = input_name(input);
                let assignment_left =
                    row.left() + p::NUMBER_COLUMN + p::NAME_COLUMN + m::TABLE_CELL_PAD;
                w::elided_label(
                    ui,
                    row_id.with("button"),
                    Rect::from_min_max(
                        Pos2::new(chip.left() + p::NUMBER_COLUMN, row.top()),
                        Pos2::new(assignment_left - m::TABLE_CELL_PAD, row.bottom()),
                    ),
                    &name,
                    FontRole::BodyStrong,
                    theme::TEXT,
                );
                let select = Rect::from_min_max(
                    Pos2::new(assignment_left, row.center().y - theme::CONTROL_HEIGHT / 2.),
                    Pos2::new(row.right() - m::TABLE_CELL_PAD, row.bottom()),
                );
                let change = scope(ui, select, row_id.with("selection"), |ui| {
                    ui.add_enabled_ui(page_interactive, |ui| {
                        let label = format!("Assignment for {name}");
                        let id = row_id.with("assignment");
                        assignment_dropdown(
                            ui,
                            id,
                            &label,
                            draft,
                            source,
                            AssignmentOptions {
                                macros: &macro_choices,
                                profiles: profile_targets,
                            },
                            select.width(),
                        )
                        .map(|choice| (source, input, choice))
                    })
                    .inner
                });
                if change.is_some() {
                    selected = change;
                }
            }
        });
    });
    if let Some((row, input, choice)) = selected {
        let binding = draft
            .key_binding(row)
            .or_else(|| draft.original_key(row))
            .cloned();
        match choice {
            AssignmentChoice::Key(usage) => {
                let mut key = binding.unwrap_or(MouseKeyBinding {
                    input,
                    layer: draft.layer,
                    hid_usage: usage,
                    modifiers: vec![],
                });
                key.hid_usage = usage;
                draft.stage_key(row, key);
            }
            AssignmentChoice::EditChord => {
                let binding = binding.or_else(|| match row {
                    Row::Button(_) | Row::Hold(_) | Row::Macro(_) => Some(MouseKeyBinding {
                        input,
                        layer: draft.layer,
                        hid_usage: 0,
                        modifiers: vec![],
                    }),
                    _ => None,
                });
                draft.keyboard_editor = binding.map(|key| (row, key));
            }
            AssignmentChoice::EditTurbo => {
                if let Row::Button(index) = row
                    && let Some(binding) = draft.button_binding(index)
                {
                    draft.turbo_editor = Some(TurboEditor::new(index, binding));
                }
            }
            AssignmentChoice::EditMacroPlayback => {
                draft.macro_playback_editor = draft
                    .macro_binding(row)
                    .map(|binding| (row, w::MacroPlaybackDraft::new(binding.playback)));
            }
            AssignmentChoice::EditSensitivity => {
                let staged = draft.staged_key_button(row);
                let current = match row {
                    Row::Button(index) => draft.button_binding(index),
                    _ => staged.as_ref(),
                };
                let binding = match current.map(|button| &button.action) {
                    Some(MouseButtonAction::Sensitivity(binding)) => *binding,
                    _ => MouseSensitivityBinding::naga_default(MouseSensitivityAction::Clutch),
                };
                draft.sensitivity_editor = Some(SensitivityEditor {
                    row,
                    layer: draft.layer,
                    binding,
                });
            }
            AssignmentChoice::EditWindowsShortcut => {
                let staged = draft.staged_key_button(row);
                let current = match row {
                    Row::Button(index) => draft.button_binding(index),
                    _ => staged.as_ref(),
                };
                let shortcut = match current.map(|button| &button.action) {
                    Some(MouseButtonAction::WindowsShortcut(shortcut)) => *shortcut,
                    _ => MouseWindowsShortcut::Calculator,
                };
                draft.windows_shortcut_editor = Some((row, shortcut));
            }
            AssignmentChoice::EditProfileSwitch => {
                let staged = draft.staged_key_button(row);
                let current = match row {
                    Row::Button(index) => draft.button_binding(index),
                    _ => staged.as_ref(),
                };
                let selection = match current.map(|button| &button.action) {
                    Some(MouseButtonAction::SwitchProfile(target)) => target.clone(),
                    _ => MouseProfileNavigation::Next,
                };
                draft.profile_switch_editor = Some(ProfileSwitchEditor {
                    row,
                    original: selection.clone(),
                    selection,
                });
            }
            AssignmentChoice::EditText => {
                let staged = draft.staged_key_button(row);
                let current = match row {
                    Row::Button(index) => draft.button_binding(index),
                    _ => staged.as_ref(),
                };
                let text = match current.map(|button| &button.action) {
                    Some(MouseButtonAction::Text(text)) => text.clone(),
                    _ => String::new(),
                };
                draft.text_editor = Some((row, text));
            }
            AssignmentChoice::EditInterDevice => {
                if let Row::Button(index) = row
                    && let Some(binding) = draft.button_binding(index)
                {
                    draft.inter_device_editor = inter_device::Editor::new(index, binding);
                }
            }
            AssignmentChoice::Hold => draft.stage_hold(row, input),
            AssignmentChoice::RestoreDefaults => draft.stage_restore_defaults(row),
            AssignmentChoice::Button(action) => {
                draft.stage_action(row, action);
            }
            AssignmentChoice::Macro(macro_id) => draft.stage_macro_assignment(row, macro_id),
        }
    }
    show_keyboard_editor(ui, id.with("keyboard-key"), draft, interactive);
    show_turbo_editor(ui, id.with("turbo"), draft, interactive);
    show_macro_playback_editor(ui, id.with("macro-playback"), draft, interactive);
    show_sensitivity_editor(ui, id.with("sensitivity"), draft, interactive);
    show_windows_shortcut_editor(ui, id.with("windows-shortcut"), draft, interactive);
    show_profile_switch_editor(
        ui,
        id.with("profile-switch"),
        draft,
        profile_targets,
        interactive,
    );
    show_text_editor(ui, id.with("text-assignment"), draft, interactive);
    inter_device::show(ui, id.with("inter-device"), draft, interactive);
}

fn show_fixed_sideplate_diagram(
    ui: &Ui,
    stage: Rect,
    id: Id,
    rows: &[(Row, MouseBindingInput, MouseButtonLayer)],
) {
    use MouseBindingInput::*;

    let cycle = rows
        .iter()
        .position(|&(_, input, _)| matches!(input, SensitivityCycle | ProfileCycle));
    let side: Vec<_> = rows
        .iter()
        .enumerate()
        .filter_map(|(index, &(_, input, _))| {
            let Side {
                plate: MouseSideplate::TwelveButtons,
                position,
            } = input
            else {
                return None;
            };
            let position = usize::from(position.checked_sub(1)?);
            Some((index, input, position % 3, position / 3))
        })
        .collect();
    let rows_high = side.iter().map(|(_, _, _, row)| row + 1).max().unwrap_or(0);
    let footer = if rows_high == 0 {
        s::ZERO
    } else {
        rows_high as f32 * p::BUTTON_GRID_PITCH + m::CARD_PADDING + m::CARD_GAP
    };
    let top = Rect::from_min_max(stage.min, Pos2::new(stage.right(), stage.bottom() - footer));
    let art_bounds = Rect::from_center_size(top.center(), top.size().min(p::ART_BUTTONS.into()));
    if let Some(bounds) = art::paint(
        ui,
        id.with("art"),
        art_bounds,
        DeviceKind::Mouse,
        theme::MUTED,
    ) {
        for (index, &(_, input, _)) in rows.iter().enumerate() {
            let anchors = match input {
                PrimaryClick => p::TOP_BUTTON_CALLOUTS[0],
                SecondaryClick => p::TOP_BUTTON_CALLOUTS[1],
                WheelClick => p::TOP_BUTTON_CALLOUTS[2],
                SensitivityUp => p::TOP_BUTTON_CALLOUTS[3],
                SensitivityDown => p::TOP_BUTTON_CALLOUTS[4],
                WheelLeft => p::WHEEL_CALLOUTS[0],
                WheelRight => p::WHEEL_CALLOUTS[1],
                WheelUp => p::WHEEL_CALLOUTS[2],
                WheelDown => p::WHEEL_CALLOUTS[3],
                _ => continue,
            };
            w::diagram_callout(
                ui,
                id.with(index),
                bounds,
                anchors,
                index,
                &input_name(input),
            );
        }
    }
    if let Some(columns) = side.iter().map(|(_, _, column, _)| column + 1).max() {
        let title = Pos2::new(
            stage.center().x - cycle.map_or(s::ZERO, |_| p::TRINITY_PLATE_COLUMN_OFFSET / 2.),
            top.bottom() + m::CARD_GAP / 2.,
        );
        w::label_center(
            ui,
            id.with("sideplate"),
            title,
            "Sideplate",
            FontRole::SectionHeading,
            theme::TEXT,
        );
        let origin = Pos2::new(
            title.x - (columns - 1) as f32 * p::BUTTON_GRID_PITCH / 2.,
            title.y + p::BUTTON_GRID_PITCH,
        );
        for (index, input, column, row) in side {
            let centre = origin + Vec2::new(column as f32, row as f32) * p::BUTTON_GRID_PITCH;
            w::diagram_marker(ui, id.with(index), centre, index, &input_name(input));
        }
    }
    if let Some(index) = cycle {
        let title = Pos2::new(
            stage.center().x + p::TRINITY_PLATE_COLUMN_OFFSET / 2.,
            top.bottom() + m::CARD_GAP / 2.,
        );
        w::label_center(
            ui,
            id.with("cycle"),
            title,
            &input_name(rows[index].1),
            FontRole::SectionHeading,
            theme::TEXT,
        );
        w::diagram_marker(
            ui,
            id.with(index),
            title + Vec2::new(s::ZERO, p::BUTTON_GRID_PITCH),
            index,
            &input_name(rows[index].1),
        );
    }
}

fn show_trinity_diagram(
    ui: &Ui,
    stage: Rect,
    id: Id,
    rows: &[(Row, MouseBindingInput, MouseButtonLayer)],
) {
    use MouseBindingInput::*;

    let footer = 4. * p::BUTTON_GRID_PITCH + m::CARD_PADDING + m::CARD_GAP;
    let top = Rect::from_min_max(stage.min, Pos2::new(stage.right(), stage.bottom() - footer));
    let art_bounds = Rect::from_center_size(top.center(), top.size().min(p::ART_BUTTONS.into()));
    if let Some(bounds) = art::paint(
        ui,
        id.with("art"),
        art_bounds,
        DeviceKind::Mouse,
        theme::MUTED,
    ) {
        for (index, &(_, input, _)) in rows.iter().enumerate() {
            let anchors = match input {
                PrimaryClick => p::TOP_BUTTON_CALLOUTS[0],
                SecondaryClick => p::TOP_BUTTON_CALLOUTS[1],
                WheelClick => p::TOP_BUTTON_CALLOUTS[2],
                SensitivityUp => p::TOP_BUTTON_CALLOUTS[3],
                SensitivityDown => p::TOP_BUTTON_CALLOUTS[4],
                WheelLeft => p::WHEEL_CALLOUTS[0],
                WheelRight => p::WHEEL_CALLOUTS[1],
                WheelUp => p::WHEEL_CALLOUTS[2],
                WheelDown => p::WHEEL_CALLOUTS[3],
                WheelModeToggle => p::NAGA_V3_WHEEL_MODE_CALLOUT,
                AiPromptButton => p::AI_PROMPT_LEFT_CALLOUT,
                ProfileCycle => p::NAGA_V3_EXTRA_RIGHT_CALLOUTS[1],
                FunctionButton => p::NAGA_V3_EXTRA_RIGHT_CALLOUTS[0],
                _ => continue,
            };
            w::diagram_callout(
                ui,
                id.with(index),
                bounds,
                anchors,
                index,
                &input_name(input),
            );
        }
    }
    let columns: Vec<_> = [
        MouseSideplate::TwoButtons,
        MouseSideplate::SixButtons,
        MouseSideplate::SevenButtons,
        MouseSideplate::TwelveButtons,
    ].into_iter().filter(|plate| rows.iter().any(|&(_, input, _)| matches!(input, Side { plate: input_plate, .. } if input_plate == *plate))).collect();
    let centre_column = (columns.len().saturating_sub(1)) as f32 / 2.;
    for (column, plate) in columns.into_iter().enumerate() {
        let title = Pos2::new(
            stage.center().x + (column as f32 - centre_column) * p::TRINITY_PLATE_COLUMN_OFFSET,
            top.bottom() + m::CARD_GAP / 2.,
        );
        let label = format!("{}-button plate", plate.button_count());
        w::label_center(
            ui,
            id.with(("plate", column)),
            title,
            &label,
            FontRole::SectionHeading,
            theme::TEXT,
        );
        for (index, &(_, input, _)) in rows.iter().enumerate() {
            let Side {
                plate: input_plate,
                position,
            } = input
            else {
                continue;
            };
            if input_plate != plate {
                continue;
            }
            let position = usize::from(position - 1);
            let offset = match plate {
                MouseSideplate::TwoButtons => Vec2::new(s::ZERO, position as f32 + 1.),
                MouseSideplate::SevenButtons => {
                    Vec2::from(p::TRINITY_SEVEN_BUTTON_RING[position])
                        + Vec2::new(s::ZERO, p::TRINITY_SEVEN_BUTTON_RING_CENTER_Y)
                }
                MouseSideplate::TwelveButtons => {
                    Vec2::new(position as f32 % 3. - 1., (position / 3) as f32 + 1.)
                }
                MouseSideplate::SixButtons => {
                    let (column, row) = if position < 3 {
                        (0.5, position + 1)
                    } else {
                        (-0.5, 6 - position)
                    };
                    Vec2::new(column, row as f32)
                }
            };
            w::diagram_marker(
                ui,
                id.with(index),
                title + offset * p::BUTTON_GRID_PITCH,
                index,
                &input_name(input),
            );
        }
    }
}

fn show_standard_mouse_diagram(
    ui: &Ui,
    stage: Rect,
    id: Id,
    rows: &[(Row, MouseBindingInput, MouseButtonLayer)],
    layout: PairedLayerHoldLayout,
) {
    use MouseBindingInput::{
        AiPromptButton, FunctionButton, PrimaryClick, ProfileCycle, RightSideBack, RightSideFront,
        SecondaryClick, SensitivityClutch, SensitivityCycle, SensitivityDown, SensitivityUp,
        SideBack, SideFront, WheelClick, WheelDown, WheelLeft, WheelModeToggle, WheelRight,
        WheelUp,
    };

    let underside_input = if matches!(
        layout,
        PairedLayerHoldLayout::DeathAdderV2Pro
            | PairedLayerHoldLayout::BasiliskV3Pro
            | PairedLayerHoldLayout::LegacyWired(
                108 | 132 | 133 | 134 | 203 | 204 | 214 | 218 | 226 | 235 | 45066
            )
    ) {
        ProfileCycle
    } else {
        SensitivityCycle
    };
    let underside = if matches!(
        layout,
        PairedLayerHoldLayout::BasiliskV3XHyperSpeed
            | PairedLayerHoldLayout::LegacyWired(98 | 101 | 128 | 131 | 140 | 161 | 199)
    ) {
        None
    } else {
        rows.iter()
            .position(|&(_, input, _)| input == underside_input)
    };
    let footer = underside.map_or(s::ZERO, |_| {
        p::BUTTON_GRID_PITCH + m::CARD_PADDING + m::CARD_GAP
    });
    let top = Rect::from_min_max(stage.min, Pos2::new(stage.right(), stage.bottom() - footer));
    let art_bounds = Rect::from_center_size(top.center(), top.size().min(p::ART_BUTTONS.into()));
    let art_id = id.with("art");
    let bounds = match layout {
        PairedLayerHoldLayout::ViperUltimate
        | PairedLayerHoldLayout::Viper8Khz
        | PairedLayerHoldLayout::LegacyWired(89 | 96 | 112 | 120) => {
            art::paint_ambidextrous_mouse(ui, art_id, art_bounds, theme::MUTED)
        }
        PairedLayerHoldLayout::DeathAdderV2Pro
        | PairedLayerHoldLayout::BasiliskV3Pro
        | PairedLayerHoldLayout::BasiliskV3XHyperSpeed
        | PairedLayerHoldLayout::LegacyWired(
            70 | 92 | 98 | 100 | 101 | 108 | 115 | 117 | 128 | 131 | 132 | 133 | 134 | 140 | 156
            | 161 | 199 | 203 | 204 | 208 | 211 | 214 | 226 | 235 | 2594 | 45066,
        ) => art::paint(ui, art_id, art_bounds, DeviceKind::Mouse, theme::MUTED),
        _ => art::paint_mouse_without_top_button(ui, art_id, art_bounds, theme::MUTED),
    };
    if let Some(bounds) = bounds {
        for (index, &(_, input, _)) in rows.iter().enumerate() {
            let anchors = match input {
                PrimaryClick => p::TOP_BUTTON_CALLOUTS[0],
                SecondaryClick => p::TOP_BUTTON_CALLOUTS[1],
                WheelClick => p::TOP_BUTTON_CALLOUTS[2],
                WheelUp => p::WHEEL_CALLOUTS[2],
                WheelDown => p::WHEEL_CALLOUTS[3],
                SideFront => p::SIDE_BUTTON_CALLOUTS[0],
                SideBack => p::SIDE_BUTTON_CALLOUTS[1],
                RightSideFront => p::RIGHT_SIDE_BUTTON_CALLOUTS[0],
                RightSideBack => p::RIGHT_SIDE_BUTTON_CALLOUTS[1],
                WheelLeft => p::WHEEL_CALLOUTS[0],
                WheelRight => p::WHEEL_CALLOUTS[1],
                WheelModeToggle => p::TOP_BUTTON_CALLOUTS[3],
                SensitivityCycle
                    if matches!(
                        layout,
                        PairedLayerHoldLayout::BasiliskV3Pro
                            | PairedLayerHoldLayout::LegacyWired(
                                203 | 204 | 214 | 218 | 226 | 45066
                            )
                    ) =>
                {
                    p::TOP_BUTTON_CALLOUTS[4]
                }
                SensitivityClutch | FunctionButton => p::CLUTCH_CALLOUT,
                AiPromptButton if layout == PairedLayerHoldLayout::LegacyWired(218) => {
                    p::AI_PROMPT_RIGHT_CALLOUT
                }
                AiPromptButton => p::AI_PROMPT_LEFT_CALLOUT,
                SensitivityCycle
                    if matches!(
                        layout,
                        PairedLayerHoldLayout::BasiliskV3XHyperSpeed
                            | PairedLayerHoldLayout::LegacyWired(
                                98 | 101 | 128 | 131 | 140 | 161 | 199
                            )
                    ) =>
                {
                    p::TOP_BUTTON_CALLOUTS[3]
                }
                SensitivityUp => p::TOP_BUTTON_CALLOUTS[3],
                SensitivityDown => p::TOP_BUTTON_CALLOUTS[4],
                _ => continue,
            };
            w::diagram_callout(
                ui,
                id.with(index),
                bounds,
                anchors,
                index,
                &input_name(input),
            );
        }
    }

    if let Some(index) = underside {
        let label = Pos2::new(stage.center().x, top.bottom() + m::CARD_GAP / 2.);
        let label_text = if matches!(
            layout,
            PairedLayerHoldLayout::Viper8Khz
                | PairedLayerHoldLayout::Cobra
                | PairedLayerHoldLayout::DeathAdderV3
                | PairedLayerHoldLayout::ViperV3HyperSpeed
                | PairedLayerHoldLayout::DeathAdderV4Pro
                | PairedLayerHoldLayout::ViperV4Pro
                | PairedLayerHoldLayout::LegacyWired(_)
        ) {
            input_name(underside_input)
        } else {
            "Underside".into()
        };
        w::label_center(
            ui,
            id.with("underside"),
            label,
            &label_text,
            FontRole::SectionHeading,
            theme::TEXT,
        );
        w::diagram_marker(
            ui,
            id.with(index),
            label + Vec2::new(s::ZERO, p::BUTTON_GRID_PITCH),
            index,
            &input_name(underside_input),
        );
    }
}

fn assignment_dropdown(
    ui: &mut Ui,
    id: Id,
    label: &str,
    draft: &Draft,
    row: Row,
    options: AssignmentOptions<'_>,
    width: f32,
) -> Option<AssignmentChoice> {
    let input = draft.row_input(row);
    let current = draft.key_binding(row);
    let original = draft.original_key(row);
    let hold_edit = draft.paired_hold_edit(row);
    let staged_hold = matches!(hold_edit, Some(PairedLayerHoldEdit::Set { .. }));
    let paired_hold = draft.paired_layer_hold_layout.is_some() && matches!(row, Row::Hold(_));
    let staged = match hold_edit {
        Some(PairedLayerHoldEdit::Remove { base, .. }) => match (draft.layer, base) {
            (MouseButtonLayer::Second, _) | (MouseButtonLayer::Base, None) => draft
                .paired_layer_hold_layout
                .and_then(|layout| layout.default_button(input, draft.layer)),
            (MouseButtonLayer::Base, Some(SavedMouseAssignment::Button(binding))) => {
                Some(binding.clone())
            }
            (MouseButtonLayer::Base, Some(SavedMouseAssignment::Key(_))) => None,
        },
        _ => draft.staged_key_button(row),
    };
    let button = match row {
        Row::Button(index) => draft.button_binding(index),
        _ => staged.as_ref(),
    };
    let button_action = button.map(|button| &button.action);
    let staged_macro = draft.macro_binding(row);
    let mut value = if staged_hold {
        AssignmentChoice::Hold
    } else if let Some(binding) = staged_macro {
        AssignmentChoice::Macro(binding.macro_id)
    } else if let Some(action) = button_action {
        AssignmentChoice::Button(action.clone())
    } else {
        current.map_or(AssignmentChoice::Hold, |key| {
            AssignmentChoice::Key(key.hid_usage)
        })
    };
    let binding = current.or(original);
    let can_hold = matches!(row, Row::Hold(_))
        || (draft.is_saved_naga && original.is_some_and(MouseKeyBinding::can_hold_second_layer))
        || (draft.layer == MouseButtonLayer::Base && draft.paired_assignments(input).is_some());
    let button_row = matches!(row, Row::Button(_));
    let supported_mouse = draft.is_saved_naga || draft.paired_layer_hold_layout.is_some();
    let supports_key_conversion = supported_mouse || draft.is_saved_basilisk_v3;
    let supports_keyboard_assignment = draft
        .paired_layer_hold_layout
        .is_none_or(|layout| layout.supports_key_assignment(input));
    let macro_row = matches!(row, Row::Macro(_));
    let replaceable_macro = macro_row && draft.supports_macro_replacement();
    let can_assign_button = button_row
        || paired_hold
        || replaceable_macro
        || (supports_key_conversion && original.is_some());
    let mut choices: Vec<(_, Cow<'_, str>)> = Vec::new();
    if let Some(binding) = staged_macro
        && draft.supports_macro_playback_edit(input, binding.playback)
    {
        choices.push((AssignmentChoice::EditMacroPlayback, "Playback…".into()));
    }
    let macro_choices = || {
        options.macros.iter().map(|&(id, name)| {
            let label = match staged_macro {
                Some(binding)
                    if binding.macro_id == id
                        && draft.supports_macro_playback_edit(input, binding.playback) =>
                {
                    format!("{name} · {}", macro_playback_label(binding.playback)).into()
                }
                _ => name.into(),
            };
            (AssignmentChoice::Macro(id), label)
        })
    };
    if macro_row {
        choices.extend(macro_choices());
    }
    if draft.is_saved_naga
        && button_row
        && matches!(button_action, Some(MouseButtonAction::InterDevice(_)))
    {
        choices.push((
            AssignmentChoice::EditInterDevice,
            "Edit inter-device action…".into(),
        ));
    }
    if !button_row && binding.is_some() {
        choices.push((AssignmentChoice::EditChord, "Keyboard key…".into()));
    }
    let main_key = original.is_some_and(|key| !matches!(key.input, MouseBindingInput::Side { .. }));
    let key_choices = || {
        keys().map(|(usage, name)| {
            let name = binding.map_or_else(|| name.into(), |key| assignment_name(key, name).into());
            (AssignmentChoice::Key(usage), name)
        })
    };
    if main_key {
        choices.extend(key_choices());
    }
    if can_hold {
        choices.push((AssignmentChoice::Hold, HOLD_SECOND_LAYER.into()));
    }
    let can_restore_macro = replaceable_macro || (draft.is_saved_naga && staged_macro.is_some());
    if paired_hold || (can_restore_macro && draft.macro_default(input).is_some()) {
        choices.push((AssignmentChoice::RestoreDefaults, "Restore defaults".into()));
    }
    if can_assign_button {
        choices.extend(
            BUTTON_ACTIONS
                .into_iter()
                .map(|(action, label)| (AssignmentChoice::Button(action), label.into())),
        );
    }
    if (button_row && supports_key_conversion && supports_keyboard_assignment)
        || ((paired_hold || replaceable_macro) && supports_keyboard_assignment && binding.is_none())
    {
        choices.push((AssignmentChoice::EditChord, "Keyboard key…".into()));
    }
    if draft.is_saved_naga && can_assign_button {
        choices.push((AssignmentChoice::EditSensitivity, "Sensitivity…".into()));
        choices.push((
            AssignmentChoice::EditWindowsShortcut,
            "Windows shortcut…".into(),
        ));
        choices.push((
            AssignmentChoice::EditProfileSwitch,
            "Switch profile…".into(),
        ));
        choices.push((AssignmentChoice::EditText, "Text function…".into()));
        if let Some(action @ MouseButtonAction::Text(_)) = button_action {
            choices.push((
                AssignmentChoice::Button(action.clone()),
                "Text function".into(),
            ));
        }
        if let Some(action @ MouseButtonAction::SwitchProfile(target)) = button_action {
            choices.push((
                AssignmentChoice::Button(action.clone()),
                profile_switch_label(target, options.profiles),
            ));
        }
        if let Some(action @ MouseButtonAction::WindowsShortcut(shortcut)) = button_action {
            choices.push((
                AssignmentChoice::Button(action.clone()),
                format!("Windows shortcut · {}", shortcut.label()).into(),
            ));
        }
        if let Some(action @ MouseButtonAction::Sensitivity(binding)) = button_action
            && let Some((_, name)) = SENSITIVITY_ACTIONS
                .iter()
                .find(|(action, _)| *action == binding.action)
        {
            choices.push((AssignmentChoice::Button(action.clone()), (*name).into()));
        }
        if let Some(action @ MouseButtonAction::InterDevice(binding)) = button_action {
            choices.push((
                AssignmentChoice::Button(action.clone()),
                inter_device::assignment_label(binding).into(),
            ));
        }
    }
    let supports_macro_assignment = draft.is_saved_naga
        || (draft.is_saved_basilisk_v3
            && input.supports_basilisk_v3_macro(MacroBindingPlayback::Once))
        || (!matches!(row, Row::Hold(_))
            && if let Some(layout) = draft.standard_macro_layout {
                layout.supports(input, MacroBindingPlayback::Once)
            } else {
                draft
                    .paired_layer_hold_layout
                    .is_some_and(|layout| layout.supports_macro_assignment(input))
            });
    if !macro_row && can_assign_button && supports_macro_assignment {
        choices.extend(macro_choices());
    }
    if can_assign_button
        && draft
            .paired_layer_hold_layout
            .is_some_and(|layout| layout.supports_default_layer_hold(input))
    {
        choices.push((
            AssignmentChoice::Button(MouseButtonAction::DefaultLayerHold),
            if draft.paired_layer_hold_layout == Some(PairedLayerHoldLayout::BasiliskV3XHyperSpeed)
            {
                HOLD_SECOND_LAYER.into()
            } else {
                "Default second layer hold".into()
            },
        ));
    }
    if can_assign_button && let Some(layout) = draft.paired_layer_hold_layout {
        for target in layout.profile_navigation_choices(input) {
            let label = profile_switch_label(target, options.profiles);
            choices.push((
                AssignmentChoice::Button(MouseButtonAction::SwitchProfile(target.clone())),
                label,
            ));
        }
    }
    if can_assign_button
        && draft
            .paired_layer_hold_layout
            .is_some_and(|layout| layout.supports_sensitivity(input))
    {
        for (action, label) in SENSITIVITY_ACTIONS.into_iter().filter(|(action, _)| {
            matches!(
                action,
                MouseSensitivityAction::CycleUp | MouseSensitivityAction::CycleDown
            )
        }) {
            let binding = match button_action {
                Some(MouseButtonAction::Sensitivity(binding)) if binding.action == action => {
                    *binding
                }
                _ => MouseSensitivityBinding::naga_default(action),
            };
            choices.push((
                AssignmentChoice::Button(MouseButtonAction::Sensitivity(binding)),
                label.into(),
            ));
        }
        if let Some(action @ MouseButtonAction::Sensitivity(binding)) = button_action
            && !matches!(
                binding.action,
                MouseSensitivityAction::CycleUp | MouseSensitivityAction::CycleDown
            )
            && let Some((_, name)) = SENSITIVITY_ACTIONS
                .iter()
                .find(|(kind, _)| *kind == binding.action)
        {
            choices.push((AssignmentChoice::Button(action.clone()), (*name).into()));
        }
    }
    if can_assign_button
        && draft.paired_layer_hold_layout.is_some_and(|layout| {
            layout.supports_wheel_mode(input) || layout.fixed_wheel_mode(input)
        })
    {
        choices.push((
            AssignmentChoice::Button(MouseButtonAction::ToggleWheelMode),
            "Toggle wheel mode".into(),
        ));
    }
    if can_assign_button
        && draft
            .paired_layer_hold_layout
            .is_some_and(|layout| layout.supports_ai_prompt(input))
    {
        let use_voice_input = matches!(
            button_action,
            Some(MouseButtonAction::AiPromptComposer {
                use_voice_input: true,
                ..
            })
        );
        let voice = if use_voice_input {
            " · Voice input"
        } else {
            ""
        };
        for (kind, kind_label) in [
            (MouseAiPromptKind::Text, "Text"),
            (MouseAiPromptKind::Image, "Image"),
        ] {
            let action = MouseButtonAction::AiPromptComposer {
                kind,
                use_voice_input,
            };
            choices.push((
                AssignmentChoice::Button(action),
                format!("AI prompt · {kind_label}{voice}").into(),
            ));
        }
    }
    if (draft.is_saved_basilisk_v3
        || draft.paired_layer_hold_layout == Some(PairedLayerHoldLayout::BasiliskV3Pro))
        && can_assign_button
    {
        let stock = input.basilisk_v3_default_button(draft.layer);
        for action in button_action
            .into_iter()
            .chain(stock.as_ref().map(|binding| &binding.action))
        {
            let label: Cow<'_, str> = match action {
                MouseButtonAction::ToggleWheelMode => "Toggle wheel mode".into(),
                MouseButtonAction::Sensitivity(binding) => {
                    match SENSITIVITY_ACTIONS
                        .iter()
                        .find(|(kind, _)| *kind == binding.action)
                    {
                        Some((_, name)) => (*name).into(),
                        None => continue,
                    }
                }
                MouseButtonAction::SwitchProfile(target) => {
                    profile_switch_label(target, options.profiles)
                }
                _ => continue,
            };
            let choice = AssignmentChoice::Button(action.clone());
            if !choices.iter().any(|(existing, _)| *existing == choice) {
                choices.push((choice, label));
            }
        }
    }
    if supported_mouse && can_assign_button {
        choices.extend(MEDIA_KEYS.into_iter().map(|key| {
            // An imported action can carry an explicit value different from the editor default.
            let action = match button_action {
                Some(action @ MouseButtonAction::Media { key: current, .. }) if *current == key => {
                    action.clone()
                }
                _ => MouseButtonAction::naga_media(key),
            };
            (
                AssignmentChoice::Button(action),
                format!("Media: {}", key.label()).into(),
            )
        }));
    }
    if supports_key_conversion && can_assign_button {
        choices.extend(
            SCROLL_AND_CLICK_ACTIONS
                .into_iter()
                .map(|(action, label)| (AssignmentChoice::Button(action), label.into())),
        );
    }
    if button_row {
        if let Some(key) = current
            && let Some(name) = key_label(key.hid_usage)
        {
            choices.push((
                AssignmentChoice::Key(key.hid_usage),
                assignment_name(key, name).into(),
            ));
        }
    } else if !main_key && (!macro_row || replaceable_macro) && supports_keyboard_assignment {
        choices.extend(key_choices());
    }
    let locked_hold = (paired_hold || staged_hold) && draft.layer == MouseButtonLayer::Second
        || paired_hold
            && !draft
                .paired_layer_hold_layout
                .is_some_and(|layout| layout.supports(input));
    let can_change_action =
        !locked_hold && button.is_none_or(|button| draft.can_edit_button(row, button));
    let can_edit_turbo = !staged_hold
        && supported_mouse
        && button_row
        && draft
            .paired_layer_hold_layout
            .is_none_or(|layout| layout.supports_mouse_turbo(input))
        && button.is_some_and(|button| button.action.allows_turbo());
    if !can_change_action {
        choices.retain(|(choice, _)| choice == &value);
    }
    if can_edit_turbo {
        choices.push((AssignmentChoice::EditTurbo, "Turbo…".into()));
    }
    let choices: Vec<_> = choices
        .iter()
        .map(|(choice, label)| (choice.clone(), label.as_ref()))
        .collect();
    ui.add_enabled_ui(can_change_action || can_edit_turbo, |ui| {
        let response = w::dropdown(ui, id, label, &mut value, &choices, width);
        let response = if draft
            .paired_layer_hold_layout
            .is_some_and(|layout| layout.fixed_wheel_mode(input))
        {
            response.on_hover_text("Fixed wheel-mode control")
        } else if !can_change_action && !locked_hold {
            response.on_hover_text(KEEP_LEFT_CLICK)
        } else {
            response
        };
        response.changed().then_some(value)
    })
    .inner
}

fn keys() -> impl Iterator<Item = (u8, &'static str)> {
    (0x04..=0x2e).filter_map(|usage| key_label(usage).map(|name| (usage, name)))
}

fn show_keyboard_editor(ui: &Ui, id: Id, draft: &mut Draft, interactive: bool) {
    let Some((_, binding)) = &mut draft.keyboard_editor else {
        return;
    };
    let modal = keyboard_key_dialog(ui.ctx(), id, |ui| {
        let choices: Vec<_> = keys().collect();
        w::dropdown(
            ui,
            id.with("key"),
            "Key code",
            &mut binding.hid_usage,
            &choices,
            ui.available_width(),
        );
        ui.add_space(m::CARD_GAP);
        use MouseKeyModifier::*;
        let modifiers: [&[_]; 2] = [
            &[LeftControl, LeftShift, LeftAlt, LeftMeta],
            &[RightControl, RightShift, RightAlt],
        ];
        ui.columns(modifiers.len(), |columns| {
            for (column, modifiers) in columns.iter_mut().zip(modifiers) {
                for &modifier in modifiers {
                    let mut enabled = binding.modifiers.contains(&modifier);
                    if w::toggle(
                        column,
                        id.with(modifier.label()),
                        modifier.label(),
                        &mut enabled,
                    )
                    .changed()
                    {
                        if enabled {
                            binding.modifiers.push(modifier);
                        } else {
                            binding.modifiers.retain(|&current| current != modifier);
                        }
                    }
                }
            }
        });
        let selected = key_label(binding.hid_usage);
        if let Some(name) = selected {
            ui.add_space(m::CARD_GAP);
            ui.label(assignment_name(binding, name));
        }
        keyboard_key_actions(ui, id, interactive && selected.is_some())
    });
    if modal.inner == Some(KeyboardKeyAction::Choose) {
        if let Some((row, binding)) = draft.keyboard_editor.take() {
            draft.stage_key(row, binding);
        }
    } else if modal.inner == Some(KeyboardKeyAction::Cancel) || modal.should_close() {
        draft.keyboard_editor = None;
    }
}

fn show_turbo_editor(ui: &Ui, id: Id, draft: &mut Draft, interactive: bool) {
    let Some(editor) = &mut draft.turbo_editor else {
        return;
    };
    let modal = assignment_dialog(ui.ctx(), id, "Turbo", |ui| {
        w::toggle(
            ui,
            id.with("enabled"),
            "Repeat while held",
            &mut editor.enabled,
        );
        if editor.enabled {
            ui.add_space(m::CARD_GAP);
            let range = MouseButtonTurbo::NAGA_EDITOR_RATE_RANGE;
            let mut rates: Vec<_> = range
                .clone()
                .map(|rate| (NonZeroU32::new(rate), format!("{rate} per second")))
                .collect();
            match editor.rate {
                None => rates.insert(0, (None, "Unspecified".into())),
                Some(rate) if !range.contains(&rate.get()) => {
                    rates.insert(0, (Some(rate), format!("{rate} per second")));
                }
                Some(_) => {}
            }
            let choices: Vec<_> = rates
                .iter()
                .map(|(rate, label)| (*rate, label.as_str()))
                .collect();
            let label = match editor.original.action {
                MouseButtonAction::Scroll(_) => "Scroll steps per second",
                MouseButtonAction::DoubleClick => "Double clicks per second",
                _ => "Clicks per second",
            };
            w::dropdown(
                ui,
                id.with("rate"),
                label,
                &mut editor.rate,
                &choices,
                ui.available_width(),
            );
        }
        assignment_dialog_actions(ui, id, "Done", interactive)
    });
    if modal.inner == Some(KeyboardKeyAction::Choose) {
        let binding = editor.binding();
        let index = editor.index;
        draft.turbo_editor = None;
        draft.stage_button(index, binding);
    } else if modal.inner == Some(KeyboardKeyAction::Cancel) || modal.should_close() {
        draft.turbo_editor = None;
    }
}

fn show_macro_playback_editor(ui: &Ui, id: Id, draft: &mut Draft, interactive: bool) {
    let Some((row, mut playback)) = draft.macro_playback_editor.take() else {
        return;
    };
    let Some(binding) = draft.macro_binding(row) else {
        return;
    };
    let supports = |mode| draft.supports_macro_playback_edit(binding.input, mode);
    let modal = assignment_dialog(ui.ctx(), id, "Macro playback", |ui| {
        playback.show(ui, id, supports);
        assignment_dialog_actions(ui, id, "Done", interactive && supports(playback.playback()))
    });
    match modal.inner {
        Some(KeyboardKeyAction::Choose) => {
            draft.stage_macro_binding(
                row,
                MouseMacroBinding {
                    playback: playback.playback(),
                    ..binding
                },
            );
        }
        Some(KeyboardKeyAction::Cancel) => {}
        None if !modal.should_close() => draft.macro_playback_editor = Some((row, playback)),
        None => {}
    }
}

fn show_windows_shortcut_editor(ui: &Ui, id: Id, draft: &mut Draft, interactive: bool) {
    let Some((_, shortcut)) = &mut draft.windows_shortcut_editor else {
        return;
    };
    let modal = assignment_dialog(ui.ctx(), id, "Windows shortcut", |ui| {
        w::dropdown(
            ui,
            id.with("shortcut"),
            "Shortcut",
            shortcut,
            &MouseWindowsShortcut::OPTIONS,
            ui.available_width(),
        );
        assignment_dialog_actions(ui, id, "Done", interactive)
    });
    if modal.inner == Some(KeyboardKeyAction::Choose) {
        if let Some((row, shortcut)) = draft.windows_shortcut_editor.take() {
            draft.stage_action(row, MouseButtonAction::WindowsShortcut(shortcut));
        }
    } else if modal.inner == Some(KeyboardKeyAction::Cancel) || modal.should_close() {
        draft.windows_shortcut_editor = None;
    }
}

fn show_text_editor(ui: &Ui, id: Id, draft: &mut Draft, interactive: bool) {
    let Some((_, text)) = &mut draft.text_editor else {
        return;
    };
    let modal = assignment_dialog(ui.ctx(), id, "Text function", |ui| {
        w::assignment_text_field(ui, id.with("text"), "Assignment text", text);
        ui.label(format!(
            "{} / {}",
            text.encode_utf16().count(),
            MouseButtonAction::NAGA_TEXT_LIMIT
        ));
        assignment_dialog_actions(
            ui,
            id,
            "Done",
            interactive && MouseButtonAction::naga_text_is_valid(text),
        )
    });
    if modal.inner == Some(KeyboardKeyAction::Choose) {
        if let Some((row, text)) = draft.text_editor.take() {
            draft.stage_action(row, MouseButtonAction::Text(text));
        }
    } else if modal.inner == Some(KeyboardKeyAction::Cancel) || modal.should_close() {
        draft.text_editor = None;
    }
}

fn profile_switch_label(
    target: &MouseProfileNavigation,
    profiles: &[(ProfileId, &str)],
) -> Cow<'static, str> {
    match target {
        MouseProfileNavigation::Next => "Next profile".into(),
        MouseProfileNavigation::Previous => "Previous profile".into(),
        MouseProfileNavigation::CycleUp => "Cycle profiles forwards".into(),
        MouseProfileNavigation::CycleDown => "Cycle profiles backwards".into(),
        MouseProfileNavigation::Specific { guid, name, .. } => {
            format!("Synapse profile · {}", name.as_deref().unwrap_or(guid)).into()
        }
        MouseProfileNavigation::SavedProfile(id) => profiles
            .iter()
            .find(|(candidate, _)| candidate == id)
            .map_or_else(
                || "Saved profile unavailable".into(),
                |(_, name)| format!("Switch to {name}").into(),
            ),
    }
}

fn show_profile_switch_editor(
    ui: &Ui,
    id: Id,
    draft: &mut Draft,
    profiles: &[(ProfileId, &str)],
    interactive: bool,
) {
    let Some(editor) = &mut draft.profile_switch_editor else {
        return;
    };
    let modal = assignment_dialog(ui.ctx(), id, "Switch profile", |ui| {
        let mut targets = Vec::from(PROFILE_NAVIGATION);
        targets.extend(
            profiles
                .iter()
                .map(|(id, _)| MouseProfileNavigation::SavedProfile(*id)),
        );
        if !targets.contains(&editor.original) {
            targets.push(editor.original.clone());
        }
        let labels: Vec<_> = targets
            .iter()
            .map(|target| profile_switch_label(target, profiles))
            .collect();
        let choices: Vec<_> = targets
            .into_iter()
            .zip(labels.iter().map(|label| label.as_ref()))
            .collect();
        w::dropdown(
            ui,
            id.with("target"),
            "Profile action",
            &mut editor.selection,
            &choices,
            ui.available_width(),
        );
        assignment_dialog_actions(ui, id, "Done", interactive)
    });
    if modal.inner == Some(KeyboardKeyAction::Choose) {
        if let Some(editor) = draft.profile_switch_editor.take() {
            draft.stage_action(
                editor.row,
                MouseButtonAction::SwitchProfile(editor.selection),
            );
        }
    } else if modal.inner == Some(KeyboardKeyAction::Cancel) || modal.should_close() {
        draft.profile_switch_editor = None;
    }
}

fn show_sensitivity_editor(ui: &Ui, id: Id, draft: &mut Draft, interactive: bool) {
    let range = draft.paired_layer_hold_layout.map_or(
        MouseSensitivityBinding::NAGA_EDITOR_RANGE,
        PairedLayerHoldLayout::sensitivity_editor_range,
    );
    let Some(editor) = &mut draft.sensitivity_editor else {
        return;
    };
    let modal = assignment_dialog(ui.ctx(), id, "Sensitivity", |ui| {
        let binding = &mut editor.binding;
        let choices: Vec<_> = SENSITIVITY_ACTIONS
            .into_iter()
            .filter(|(action, _)| action.allows_layer(editor.layer))
            .collect();
        w::dropdown(
            ui,
            id.with("action"),
            "Sensitivity action",
            &mut binding.action,
            &choices,
            ui.available_width(),
        );
        if binding.action == MouseSensitivityAction::Clutch {
            ui.add_space(m::CARD_GAP);
            if w::toggle(
                ui,
                id.with("independent"),
                "Separate X and Y",
                &mut binding.independent,
            )
            .changed()
                && !binding.independent
            {
                binding.y = binding.x;
            }
            let width = ui.available_width();
            let label = if binding.independent {
                "X sensitivity"
            } else {
                "Sensitivity"
            };
            ui.add_space(m::CARD_GAP);
            ui.label(label);
            if w::number_field(ui, id.with("x"), label, &mut binding.x, range, "DPI", width)
                .changed()
                && !binding.independent
            {
                binding.y = binding.x;
            }
            if binding.independent {
                ui.add_space(m::CARD_GAP);
                ui.label("Y sensitivity");
                w::number_field(
                    ui,
                    id.with("y"),
                    "Y sensitivity",
                    &mut binding.y,
                    range,
                    "DPI",
                    width,
                );
            }
        }
        assignment_dialog_actions(ui, id, "Done", interactive)
    });
    if modal.inner == Some(KeyboardKeyAction::Choose) {
        if let Some(editor) = draft.sensitivity_editor.take() {
            draft.stage_action(editor.row, MouseButtonAction::Sensitivity(editor.binding));
        }
    } else if modal.inner == Some(KeyboardKeyAction::Cancel) || modal.should_close() {
        draft.sensitivity_editor = None;
    }
}

fn assignment_name(binding: &MouseKeyBinding, label: &str) -> String {
    if binding.modifiers.is_empty() {
        return label.into();
    }
    binding
        .modifiers
        .iter()
        .map(|modifier| modifier.label())
        .chain(std::iter::once(label.strip_prefix("Key ").unwrap_or(label)))
        .collect::<Vec<_>>()
        .join(" + ")
}

fn input_name(input: MouseBindingInput) -> String {
    match input {
        MouseBindingInput::PrimaryClick => "Primary click",
        MouseBindingInput::SecondaryClick => "Secondary click",
        MouseBindingInput::WheelClick => "Wheel click",
        MouseBindingInput::WheelUp => "Wheel up",
        MouseBindingInput::WheelDown => "Wheel down",
        MouseBindingInput::WheelLeft => "Wheel left",
        MouseBindingInput::WheelRight => "Wheel right",
        MouseBindingInput::SensitivityUp => "Sensitivity up",
        MouseBindingInput::SensitivityDown => "Sensitivity down",
        MouseBindingInput::ProfileCycle => "Cycle profile",
        MouseBindingInput::SideFront => "Side front",
        MouseBindingInput::SideBack => "Side back",
        MouseBindingInput::RightSideFront => "Right side front",
        MouseBindingInput::RightSideBack => "Right side back",
        MouseBindingInput::SensitivityCycle => "Sensitivity cycle",
        MouseBindingInput::SensitivityClutch => "Sensitivity clutch",
        MouseBindingInput::WheelModeToggle => "Wheel mode button",
        MouseBindingInput::FunctionButton => "Second layer button",
        MouseBindingInput::AiPromptButton => "AI prompt button",
        MouseBindingInput::Side { plate, position } => {
            let plate = match plate {
                MouseSideplate::TwoButtons => "2-button plate",
                MouseSideplate::SixButtons => "6-button plate",
                MouseSideplate::SevenButtons => "7-button plate",
                MouseSideplate::TwelveButtons => "12-button plate",
            };
            return format!("Side {position} · {plate}");
        }
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restoring_a_naga_macro_recovers_the_opposite_default_repeat_from_a_pending_disable() {
        use MouseButtonLayer::{Base, Second};
        let input = MouseBindingInput::WheelLeft;
        let original_key = MouseKeyBinding {
            input,
            layer: Second,
            hid_usage: 4,
            modifiers: Vec::new(),
        };
        let original_macro = MouseMacroBinding {
            input,
            layer: Base,
            macro_id: ProfileId::new_v4(),
            playback: MacroBindingPlayback::Once,
        };
        let mut draft = Draft::new(Bindings {
            keys: std::slice::from_ref(&original_key),
            macros: &[original_macro],
            buttons: &[],
            holds: &[],
            is_saved_naga: true,
            is_saved_basilisk_v3: false,
            standard_macro_layout: None,
            paired_layer_hold_layout: None,
        });
        draft.layer = Second;
        draft.stage_action(Row::Key(0), MouseButtonAction::Disabled);
        draft.layer = Base;
        draft.stage_restore_defaults(Row::Macro(0));

        let changes = draft.changes();
        let [
            MouseBindingEdit::KeyToButton {
                original,
                action,
                turbo,
            },
            MouseBindingEdit::ReplaceMacro {
                original: link,
                replacement: SavedMouseAssignment::Button(binding),
            },
        ] = changes.as_slice()
        else {
            panic!("expected one restored action per layer, got {changes:?}");
        };
        assert_eq!(original, &original_key);
        assert_eq!(*link, original_macro);
        assert_eq!(*action, MouseButtonAction::Scroll(MouseScrollDirection::Up));
        assert_eq!(binding.action, *action);
        assert_eq!(binding.layer, Base);
        assert_eq!(binding.turbo, *turbo);
        assert_eq!(
            turbo.and_then(|repeat| repeat.keys_per_second),
            NonZeroU32::new(50)
        );
    }

    #[test]
    fn viper_mini_macro_replaces_a_pending_paired_hold() {
        let input = MouseBindingInput::SideFront;
        let layout = PairedLayerHoldLayout::StandardMouse;
        let buttons = [MouseButtonLayer::Base, MouseButtonLayer::Second]
            .map(|layer| layout.default_button(input, layer).unwrap());
        let mut draft = Draft::new(Bindings {
            keys: &[],
            macros: &[],
            buttons: &buttons,
            holds: &[],
            is_saved_naga: false,
            is_saved_basilisk_v3: false,
            standard_macro_layout: Some(StandardMouseMacroLayout::ViperMini),
            paired_layer_hold_layout: Some(layout),
        });
        let row = Row::Button(0);
        let macro_id = ProfileId::new_v4();
        draft.stage_hold(row, input);
        assert!(matches!(
            &draft.changes()[..],
            [MouseBindingEdit::PairedLayerHold(
                PairedLayerHoldEdit::Set { .. }
            )]
        ));

        draft.stage_macro_assignment(row, macro_id);
        assert_eq!(draft.change_count(), 1);
        assert!(matches!(
            &draft.changes()[..],
            [MouseBindingEdit::ButtonToMacro { original, macro_id: staged, .. }]
                if original == &buttons[0] && *staged == macro_id
        ));
        assert_eq!(draft.button_binding(1), Some(&buttons[1]));

        draft.stage_hold(row, input);
        assert_eq!(draft.change_count(), 1);
        assert!(matches!(
            &draft.changes()[..],
            [MouseBindingEdit::PairedLayerHold(
                PairedLayerHoldEdit::Set { .. }
            )]
        ));
    }

    #[test]
    fn button_draft_preserves_repeat_when_switching_to_disabled_and_back() {
        let repeat = |rate| MouseButtonTurbo {
            enabled: true,
            keys_per_second: NonZeroU32::new(rate),
        };
        let original = MouseButtonBinding {
            input: MouseBindingInput::Side {
                plate: MouseSideplate::SixButtons,
                position: 2,
            },
            layer: MouseButtonLayer::Base,
            action: MouseButtonAction::RightClick,
            turbo: Some(repeat(9)),
        };
        for turbo in [None, Some(repeat(4))] {
            let mut draft = Draft::new(Bindings {
                keys: &[],
                macros: &[],
                buttons: std::slice::from_ref(&original),
                holds: &[],
                is_saved_naga: true,
                is_saved_basilisk_v3: false,
                standard_macro_layout: None,
                paired_layer_hold_layout: None,
            });
            let edited = MouseButtonBinding {
                turbo,
                ..original.clone()
            };
            draft.stage_button(0, edited.clone());
            draft.stage_button_action(0, MouseButtonAction::Disabled);
            assert!(matches!(
                &draft.changes()[..],
                [MouseBindingEdit::Button {
                    action: MouseButtonAction::Disabled,
                    turbo: None,
                    ..
                }]
            ));
            draft.stage_button_action(0, MouseButtonAction::RightClick);
            assert_eq!(draft.button_binding(0), Some(&edited));
            assert_eq!(draft.change_count(), 1);
            assert!(matches!(&draft.changes()[..], [MouseBindingEdit::Button {
                action: MouseButtonAction::RightClick, turbo: saved, ..
            }] if *saved == turbo));
        }
    }
}
