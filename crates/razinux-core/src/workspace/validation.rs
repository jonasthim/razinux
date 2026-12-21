use super::*;
use crate::settings::{Assignment, DeviceSettings};
use std::collections::BTreeSet;
pub const MAX_PROFILES: usize = 1024;
pub const MAX_MACROS: usize = 1024;
pub const MAX_RULES: usize = 1024;
pub const MAX_STEPS: usize = 65_536;
pub const MAX_HELD_INPUTS: usize = 256;
pub const MAX_DURATION_US: u64 = 86_400_000_000;
pub const MIN_SPEED: u16 = 10;
pub const MAX_SPEED: u16 = 1000;
pub(super) fn text(value: &str, max: usize, empty: bool) -> bool {
    (empty || !value.trim().is_empty())
        && value.chars().count() <= max
        && !value.chars().any(char::is_control)
}
pub(super) fn name(value: &str) -> bool {
    text(value, 128, false) && value.trim() == value
}
pub(super) fn normalized(value: &str) -> String {
    value.trim().to_lowercase()
}
fn bad(reason: &str) -> WorkspaceError {
    WorkspaceError::Invalid(reason.into())
}
impl Macro {
    pub fn validate(&self) -> Result<(), WorkspaceError> {
        if self.id.is_nil() || !name(&self.name) {
            return Err(bad("Invalid macro identity or name"));
        }
        if self.steps.len() > MAX_STEPS || !(MIN_SPEED..=MAX_SPEED).contains(&self.speed_pct) {
            return Err(WorkspaceError::Limit);
        }
        let mut next = 0;
        let mut keys = BTreeSet::new();
        let mut buttons = vec![];
        let mut input_samples = 0usize;
        for step in &self.steps {
            if step.at_us < next || step.at_us > MAX_DURATION_US {
                return Err(bad(
                    "Macro timestamps must follow the previous event or delay",
                ));
            }
            let previous = next;
            next = step.at_us;
            input_samples = input_samples
                .checked_add(match &step.action {
                    StepAction::LinuxInputFrame(frame) => frame.samples.len(),
                    _ => 1,
                })
                .filter(|count| *count <= MAX_INPUT_SAMPLES)
                .ok_or(WorkspaceError::Limit)?;
            match &step.action {
                StepAction::KeyDown(code) | StepAction::KeyUp(code) if code.validate().is_err() => {
                    return Err(bad("Invalid macro key code"));
                }
                StepAction::MouseDown(MouseAction::ScrollUp | MouseAction::ScrollDown)
                | StepAction::MouseUp(MouseAction::ScrollUp | MouseAction::ScrollDown) => {
                    return Err(bad("A wheel movement is not a held mouse button"));
                }
                StepAction::DelayUs(us) => {
                    next = next
                        .checked_add(*us)
                        .filter(|v| *v <= MAX_DURATION_US)
                        .ok_or_else(|| bad("Macro delay exceeds the duration limit"))?;
                }
                StepAction::KeyDown(code) => {
                    keys.insert(code.clone());
                }
                StepAction::KeyUp(code) => {
                    keys.remove(code);
                }
                StepAction::MouseDown(button) => {
                    if !buttons.contains(button) {
                        buttons.push(*button);
                    }
                }
                StepAction::MouseUp(button) => {
                    buttons.retain(|b| b != button);
                }
                StepAction::LinuxInputFrame(frame) => {
                    frame.validate(step.at_us, previous)?;
                    for sample in &frame.samples {
                        if let LinuxInputEvent::Key { code, down } = sample.event {
                            let key = MacroKey::LinuxEvdev(code);
                            let owned = if down {
                                keys.insert(key)
                            } else {
                                keys.remove(&key)
                            };
                            if !owned {
                                return Err(bad("Linux frame key ownership is invalid"));
                            }
                            if keys.len() + buttons.len() > MAX_HELD_INPUTS {
                                return Err(WorkspaceError::Limit);
                            }
                        }
                    }
                }
            }
            if keys.len() + buttons.len() > MAX_HELD_INPUTS {
                return Err(WorkspaceError::Limit);
            }
        }
        Ok(())
    }
}
impl Workspace {
    pub fn validate(&self) -> Result<(), WorkspaceError> {
        if self
            .mouse_device_defaults
            .iter()
            .any(|(product, defaults)| {
                SavedMouseModel::application_profile_product(*product).is_none()
                    || !SAVED_BRIGHTNESS_RANGE.contains(u16::from(defaults.brightness.percent))
                    || defaults
                        .performance
                        .as_ref()
                        .is_some_and(|settings| settings.editable(*product).is_none())
            })
        {
            return Err(bad("Invalid saved device-level defaults"));
        }

        if self.profiles.len() > MAX_PROFILES
            || self.macros.len() > MAX_MACROS
            || self.rules.len() > MAX_RULES
        {
            return Err(WorkspaceError::Limit);
        }
        let mut macro_ids = BTreeSet::new();
        let mut macro_names = BTreeSet::new();
        for m in &self.macros {
            m.validate()?;
            if !macro_ids.insert(m.id) || !macro_names.insert(normalized(&m.name)) {
                return Err(WorkspaceError::Conflict);
            }
        }
        let mut profile_ids = BTreeSet::new();
        let mut profile_names = BTreeSet::new();
        for profile in &self.profiles {
            if profile.id.is_nil()
                || !name(&profile.name)
                || !text(&profile.description, 1024, true)
            {
                return Err(bad("Invalid profile identity, name or description"));
            }
            if !profile_ids.insert(profile.id) || !profile_names.insert(normalized(&profile.name)) {
                return Err(WorkspaceError::Conflict);
            }
            if profile
                .devices
                .len()
                .saturating_add(profile.imported_mice.len())
                .saturating_add(profile.imported_keyboards.len())
                .saturating_add(profile.imported_headsets.len())
                .saturating_add(profile.imported_mats.len())
                > 512
            {
                return Err(WorkspaceError::Limit);
            }
            if profile
                .device_names
                .iter()
                .any(|(id, model)| !profile.devices.contains_key(id) || !text(model, 256, false))
            {
                return Err(bad("Invalid saved device name"));
            }
            let mut naga_targets = BTreeSet::new();
            for (id, mouse) in &profile.imported_mice {
                if id.is_nil()
                    || profile.devices.contains_key(id)
                    || !text(&mouse.model, 256, false)
                    || !valid_imported_mouse_settings(mouse)
                    || mouse.brightness.is_some_and(|brightness| {
                        !super::SAVED_BRIGHTNESS_RANGE.contains(u16::from(brightness.percent))
                    })
                    || mouse.smart_dimming.is_some_and(|setting| {
                        !mouse
                            .model
                            .eq_ignore_ascii_case(super::SavedMouseModel::CobraPro.name())
                            || !super::COBRA_PRO_DIMMING_LEVELS.contains(&setting.percent)
                    })
                    || mouse
                        .performance
                        .as_ref()
                        .is_some_and(|performance| !valid_saved_performance(mouse, performance))
                    || (mouse.scroll_wheel.is_some()
                        && !mouse.model.eq_ignore_ascii_case(super::BASILISK_V3_MODEL))
                    || mouse.naga_v2_wheel.as_ref().is_some_and(|wheel| {
                        !mouse
                            .model
                            .eq_ignore_ascii_case(super::SavedMouseModel::NagaV2Pro.name())
                            || !wheel.is_valid()
                    })
                    || mouse
                        .quick_effect
                        .is_some_and(|effect| !mouse.saved_effect_limits().permits(effect))
                    || ((mouse.target.is_some() || mouse.sensor.is_some()) && !mouse.is_naga())
                {
                    return Err(bad("Invalid imported mouse settings or identity"));
                }
                if let Some(target) = mouse.target
                    && !naga_targets.insert(target)
                {
                    return Err(WorkspaceError::Conflict);
                }
            }
            for (id, keyboard) in &profile.imported_keyboards {
                if id.is_nil()
                    || profile.devices.contains_key(id)
                    || profile.imported_mice.contains_key(id)
                {
                    return Err(bad("Invalid imported keyboard identity"));
                }
                keyboard.validate()?;
            }
            for (id, headset) in &profile.imported_headsets {
                if id.is_nil()
                    || profile.devices.contains_key(id)
                    || profile.imported_mice.contains_key(id)
                    || profile.imported_keyboards.contains_key(id)
                {
                    return Err(bad("Invalid imported headset identity"));
                }
                headset.validate()?;
            }
            for (id, mat) in &profile.imported_mats {
                if id.is_nil()
                    || profile.devices.contains_key(id)
                    || profile.imported_mice.contains_key(id)
                    || profile.imported_keyboards.contains_key(id)
                    || profile.imported_headsets.contains_key(id)
                {
                    return Err(bad("Invalid imported mouse mat identity"));
                }
                mat.validate()?;
            }
            let is_saved_mouse = |device| {
                matches!(profile.devices.get(device), Some(DeviceSettings::Mouse(_)))
                    || profile.imported_mice.contains_key(device)
            };
            let mut inputs = BTreeSet::new();
            for (device, bindings) in &profile.mouse_macros {
                if !is_saved_mouse(device) {
                    return Err(bad("Mouse macro bindings require a saved mouse"));
                }
                let standard_macro_layout = profile.standard_mouse_macro_layout(*device);
                for binding in bindings {
                    if !binding.input.valid_position() {
                        return Err(bad("Invalid mouse sideplate button position"));
                    }
                    if profile.is_saved_basilisk_v3(*device)
                        && !binding.input.supports_basilisk_v3_macro(binding.playback)
                    {
                        return Err(bad("Unsupported saved Basilisk V3 macro assignment"));
                    }
                    if standard_macro_layout.is_some_and(|layout| {
                        !layout.supports(binding.input, binding.playback)
                            || !layout
                                .paired_hold_layout()
                                .supports_stored_slot(binding.input, binding.layer)
                    }) {
                        return Err(bad(
                            "Unsupported macro assignment for this saved mouse model",
                        ));
                    }
                    if !inputs.insert((*device, binding.input, binding.layer)) {
                        return Err(bad("A mouse input has duplicate bindings on one layer"));
                    }
                }
            }
            for (device, bindings) in &profile.mouse_keys {
                if !is_saved_mouse(device) {
                    return Err(bad("Mouse key bindings require a saved mouse"));
                }
                for binding in bindings {
                    if !binding.is_valid()
                        || profile
                            .paired_layer_hold_layout(*device)
                            .is_some_and(|layout| {
                                !layout.supports_stored_slot(binding.input, binding.layer)
                                    || !layout.supports_key_assignment(binding.input)
                            })
                    {
                        return Err(bad("Invalid mouse key binding"));
                    }
                    if !inputs.insert((*device, binding.input, binding.layer)) {
                        return Err(bad("A mouse input has duplicate bindings on one layer"));
                    }
                }
            }
            for (device, bindings) in &profile.mouse_buttons {
                if !is_saved_mouse(device) {
                    return Err(bad("Mouse button bindings require a saved mouse"));
                }
                for binding in bindings {
                    if !binding.is_valid()
                        || profile
                            .paired_layer_hold_layout(*device)
                            .is_some_and(|layout| !layout.supports_stored_button(binding))
                        || (binding.action == super::MouseButtonAction::DefaultLayerHold
                            && !profile
                                .paired_layer_hold_layout(*device)
                                .is_some_and(|layout| {
                                    layout.supports_default_layer_hold(binding.input)
                                }))
                        || (binding.action == super::MouseButtonAction::ToggleWheelMode
                            && !profile.is_saved_basilisk_v3(*device)
                            && !profile
                                .paired_layer_hold_layout(*device)
                                .is_some_and(|layout| {
                                    layout.supports_wheel_mode(binding.input)
                                        || layout.fixed_wheel_mode(binding.input)
                                }))
                        || (matches!(
                            binding.action,
                            super::MouseButtonAction::AiPromptComposer { .. }
                        ) && !profile
                            .paired_layer_hold_layout(*device)
                            .is_some_and(|layout| layout.supports_ai_prompt(binding.input)))
                    {
                        return Err(bad("Invalid mouse button binding"));
                    }
                    if !inputs.insert((*device, binding.input, binding.layer)) {
                        return Err(bad("A mouse input has duplicate bindings on one layer"));
                    }
                }
            }
            for (device, triggers) in &profile.mouse_layer_triggers {
                if !is_saved_mouse(device) {
                    return Err(bad("Mouse layer triggers require a saved mouse"));
                }
                let paired_layout = profile.paired_layer_hold_layout(*device);
                for &input in triggers {
                    if !input.valid_position()
                        || paired_layout.is_some_and(|layout| !layout.supports_stored_hold(input))
                    {
                        return Err(bad("Invalid mouse layer trigger"));
                    }
                    if !inputs.insert((*device, input, MouseButtonLayer::Base))
                        || (paired_layout.is_some()
                            && !inputs.insert((*device, input, MouseButtonLayer::Second)))
                    {
                        return Err(bad("A mouse input has duplicate bindings on one layer"));
                    }
                }
            }
            for (id, settings) in &profile.devices {
                if id.is_nil() {
                    return Err(bad("Invalid device identity"));
                }
                settings
                    .validate_stored()
                    .map_err(|e| bad(&e.to_string()))?;
            }
            if profile.macro_ids().any(|id| !macro_ids.contains(&id)) {
                return Err(bad("A saved assignment refers to a missing macro"));
            }
        }
        if self.profiles.is_empty() {
            if self.active_profile.is_some()
                || self.fallback_profile.is_some()
                || !self.rules.is_empty()
            {
                return Err(bad("An empty workspace cannot retain profile references"));
            }
        } else if !self
            .active_profile
            .is_some_and(|id| profile_ids.contains(&id))
            || !self
                .fallback_profile
                .is_some_and(|id| profile_ids.contains(&id))
        {
            return Err(bad("Active and fallback profiles must exist"));
        }
        let mut rule_ids = BTreeSet::new();
        for rule in &self.rules {
            if rule.id.is_nil()
                || !rule_ids.insert(rule.id)
                || !text(&rule.label, 128, false)
                || !text(&rule.window_class, 256, false)
                || !profile_ids.contains(&rule.profile)
            {
                return Err(bad("Invalid application rule or profile reference"));
            }
        }
        Ok(())
    }
    /// Call when foreground-window metadata changes, rather than once per paint frame.
    pub fn profile_for_window(
        &self,
        window_class: &str,
    ) -> Result<Option<uuid::Uuid>, WorkspaceError> {
        self.validate()?;
        if !text(window_class, 512, true) {
            return Err(bad("Invalid window class"));
        }
        if !self.app_switching {
            return Ok(None);
        }
        Ok(self
            .rules
            .iter()
            .find(|r| r.enabled && glob(&r.window_class, window_class))
            .map(|r| r.profile)
            .or(self.fallback_profile))
    }

    /// Resolve a live foreground observation without changing the saved
    /// active profile. An empty observation takes the fallback directly.
    pub fn profile_for_foreground(
        &self,
        window_class: Option<&str>,
    ) -> Result<Option<uuid::Uuid>, WorkspaceError> {
        if let Some(window_class) = window_class.filter(|class| !class.trim().is_empty()) {
            return self
                .profile_for_window(window_class)
                .map(|profile| profile.or(self.active_profile));
        }
        self.validate()?;
        Ok(if self.app_switching {
            self.fallback_profile.or(self.active_profile)
        } else {
            self.active_profile
        })
    }
}
impl SavedProfile {
    pub(super) fn macro_ids(&self) -> impl Iterator<Item = uuid::Uuid> + '_ {
        self.devices
            .values()
            .flat_map(assignments)
            .filter_map(|assignment| match assignment {
                Assignment::Macro(id) => Some(*id),
                _ => None,
            })
            .chain(
                self.mouse_macros
                    .values()
                    .flatten()
                    .map(|binding| binding.macro_id),
            )
            .chain(
                self.imported_keyboards
                    .values()
                    .flat_map(ImportedKeyboardProfile::macro_ids),
            )
    }
}

fn assignments(settings: &DeviceSettings) -> Box<dyn Iterator<Item = &Assignment> + '_> {
    match settings {
        DeviceSettings::Mouse(s) => Box::new(s.buttons.iter().flatten()),
        DeviceSettings::Keyboard(s) => Box::new(
            s.keymap
                .iter()
                .flatten()
                .flat_map(|r| std::iter::once(&r.on_tap).chain(r.on_hold.iter())),
        ),
        _ => Box::new(std::iter::empty()),
    }
}
fn glob(pattern: &str, value: &str) -> bool {
    let chars: Vec<_> = value.chars().collect();
    let mut previous = vec![false; chars.len() + 1];
    previous[0] = true;
    for p in pattern.chars() {
        let mut next = vec![false; chars.len() + 1];
        if p == '*' {
            next[0] = previous[0];
        }
        for (i, c) in chars.iter().enumerate() {
            next[i + 1] = if p == '*' {
                previous[i + 1] || next[i]
            } else {
                previous[i] && (p == '?' || p == *c)
            };
        }
        previous = next;
    }
    previous[chars.len()]
}

fn valid_imported_mouse_settings(mouse: &super::ImportedMouseProfile) -> bool {
    use super::SavedMouseModel;
    if let Some(application) = &mouse.application_profile {
        let Some(model) = mouse
            .source_product_id
            .and_then(SavedMouseModel::application_profile_product)
        else {
            return false;
        };
        return SavedMouseModel::from_profile(mouse).is_some()
            && text(&application.short_name, 256, false)
            && mouse.sensitivity.is_none()
            && mouse.performance.is_none()
            && mouse.brightness.is_none()
            && mouse.smart_dimming.is_none()
            && mouse.scroll_wheel.is_none()
            && mouse.naga_v2_wheel.is_none()
            && mouse.sensor.is_none()
            && mouse.target.is_none()
            && mouse
                .polling_hz
                .is_none_or(|rate| model.wired_profile_rates().contains(&rate))
            && application
                .wireless_polling_hz
                .is_none_or(|rate| model.wireless_profile_rates().contains(&rate));
    }
    mouse
        .sensitivity
        .as_ref()
        .is_some_and(crate::settings::Sensitivity::valid_stored)
        && mouse.polling_hz.is_some_and(|rate| rate != 0)
        && mouse.source_product_id.is_none_or(|product| {
            SavedMouseModel::application_profile_product(product).is_none()
                && mouse.performance.is_some()
                && SavedMouseModel::from_profile(mouse).is_some()
        })
}

fn valid_saved_performance(
    mouse: &super::ImportedMouseProfile,
    performance: &super::SavedMousePerformance,
) -> bool {
    use super::{DUAL_RATE_MOUSE_MAX_STAGES, SavedMouseModel};
    let Some(model) = SavedMouseModel::from_profile(mouse) else {
        return false;
    };
    let (Some(sensitivity), Some(polling_hz)) = (&mouse.sensitivity, mouse.polling_hz) else {
        return false;
    };
    model.accepts_wireless_rate(performance.wireless_polling_hz)
        && (model.supports_separate_xy()
            || (!sensitivity.separate_xy && performance.dpi[0] == performance.dpi[1]))
        && model.wired_profile_rates().contains(&polling_hz)
        && sensitivity.stages.len() <= DUAL_RATE_MOUSE_MAX_STAGES
        && (performance.independent_dpi_stages.is_none() || model.supports_per_stage_axes())
        && performance.valid_dpi_bank(sensitivity, model.dpi_range())
        && performance.rotation.is_none_or(|rotation| {
            model.supports_saved_rotation_and_game_polling() && rotation.is_valid()
        })
        && performance
            .dynamic_sensitivity
            .as_ref()
            .is_none_or(|curve| model.supports_saved_advanced_performance() && curve.is_valid())
        && performance.in_game_polling.is_none_or(|game| {
            model.supports_saved_rotation_and_game_polling()
                && game.valid_for(model.wired_profile_rates(), model.wireless_profile_rates())
        })
        && sensitivity
            .stages
            .iter()
            .flatten()
            .all(|&value| model.dpi_range().contains(value))
}
