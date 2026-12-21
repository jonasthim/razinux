use super::*;
use crate::settings::Assignment;
use std::collections::BTreeSet;

impl Workspace {
    /// Validate a complete candidate before publishing any change to the caller.
    pub fn edit(&mut self, edit: WorkspaceEdit) -> Result<EditResult, WorkspaceError> {
        self.validate()?;
        let mut next = self.clone();
        let result = next.change(edit)?;
        next.validate()?;
        *self = next;
        Ok(result)
    }
    fn change(&mut self, edit: WorkspaceEdit) -> Result<EditResult, WorkspaceError> {
        let mut result = EditResult::default();
        match edit {
            WorkspaceEdit::CreateProfile {
                name,
                description,
                devices,
                device_names,
                imported_mice,
                imported_keyboards,
                imported_headsets,
                imported_mats,
                mouse_macros,
                mouse_keys,
                mouse_buttons,
                mouse_layer_triggers,
            } => {
                let id = uuid::Uuid::new_v4();
                self.profiles.push(SavedProfile {
                    id,
                    name: name.trim().into(),
                    description,
                    devices,
                    device_names,
                    imported_mice,
                    imported_keyboards,
                    imported_headsets,
                    imported_mats,
                    mouse_macros,
                    mouse_keys,
                    mouse_buttons,
                    mouse_layer_triggers,
                });
                if self.active_profile.is_none() {
                    self.active_profile = Some(id);
                    self.fallback_profile = Some(id);
                }
                result.profile = Some(id);
            }
            WorkspaceEdit::RenameProfile {
                id,
                name,
                description,
            } => {
                let p = self.profile_mut(id)?;
                p.name = name.trim().into();
                p.description = description;
                result.profile = Some(id);
            }
            WorkspaceEdit::DuplicateProfile { id, name } => {
                let mut p = self
                    .profiles
                    .iter()
                    .find(|p| p.id == id)
                    .ok_or(WorkspaceError::Missing)?
                    .clone();
                p.id = uuid::Uuid::new_v4();
                p.name = name.trim().into();
                result.profile = Some(p.id);
                self.profiles.push(p);
            }
            WorkspaceEdit::DeleteProfile(id) => {
                let index = self
                    .profiles
                    .iter()
                    .position(|p| p.id == id)
                    .ok_or(WorkspaceError::Missing)?;
                self.profiles.remove(index);
                if self.fallback_profile == Some(id) {
                    self.fallback_profile = self.profiles.first().map(|p| p.id);
                }
                if self.active_profile == Some(id) {
                    self.active_profile = self.fallback_profile;
                }
                if let Some(fallback) = self.fallback_profile {
                    for r in &mut self.rules {
                        if r.profile == id {
                            r.profile = fallback;
                        }
                    }
                } else {
                    self.rules.clear();
                }
                result.profile = self.active_profile;
            }
            WorkspaceEdit::ActivateProfile(id) => {
                self.profile_mut(id)?;
                self.active_profile = Some(id);
                result.profile = Some(id);
            }
            WorkspaceEdit::SaveDevice {
                profile,
                device,
                settings,
                model,
            } => {
                let p = self.profile_mut(profile)?;
                p.devices.insert(device, settings);
                if let Some(model) = model {
                    p.device_names.insert(device, model);
                }
                result.profile = Some(profile);
            }
            WorkspaceEdit::AssignImportedNaga {
                profile,
                entry,
                target,
            } => {
                let profile = self.profile_mut(profile)?;
                let mouse = profile
                    .imported_mice
                    .get_mut(&entry)
                    .filter(|mouse| mouse.is_naga())
                    .ok_or(WorkspaceError::Missing)?;
                mouse.target = Some(target);
                result.profile = Some(profile.id);
            }
            WorkspaceEdit::SaveBoundNagaKey {
                profile,
                target,
                binding,
            } => {
                if self.active_profile != Some(profile) {
                    return Err(WorkspaceError::Conflict);
                }
                let saved = self.profile_mut(profile)?;
                let device = saved
                    .bound_naga_entry(target)
                    .ok_or(WorkspaceError::Missing)?;
                let (input, layer) = (binding.input, binding.layer);
                let matches =
                    |saved_input, saved_layer| saved_input == input && saved_layer == layer;
                let keys = saved.mouse_keys.entry(device).or_default();
                if let Some(key) = keys.iter_mut().find(|key| matches(key.input, key.layer)) {
                    *key = binding;
                } else {
                    keys.push(binding);
                }
                if let Some(macros) = saved.mouse_macros.get_mut(&device) {
                    macros.retain(|entry| !matches(entry.input, entry.layer));
                    if macros.is_empty() {
                        saved.mouse_macros.remove(&device);
                    }
                }
                if let Some(buttons) = saved.mouse_buttons.get_mut(&device) {
                    let removed_left_click = buttons
                        .iter()
                        .find(|entry| {
                            matches(entry.input, entry.layer)
                                && entry.action == MouseButtonAction::LeftClick
                        })
                        .cloned();
                    buttons.retain(|entry| !matches(entry.input, entry.layer));
                    preserve_saved_left_clicks(buttons, removed_left_click, true)?;
                    if buttons.is_empty() {
                        saved.mouse_buttons.remove(&device);
                    }
                }
                if let Some(triggers) = saved.mouse_layer_triggers.get_mut(&device) {
                    triggers.retain(|&input| !matches(input, MouseButtonLayer::Base));
                    if triggers.is_empty() {
                        saved.mouse_layer_triggers.remove(&device);
                    }
                }
                result.profile = Some(profile);
            }
            WorkspaceEdit::EditHuntsmanSettings {
                profile,
                device,
                changes,
                continuous_rapid_trigger,
                snap_tap,
                game_mode,
                brightness,
                quick_effect,
            } => {
                let profile = self.profile_mut(profile)?;
                let keyboard = profile
                    .imported_keyboards
                    .get_mut(&device)
                    .ok_or(WorkspaceError::Missing)?;
                let ImportedKeyboardProfile::HuntsmanV3Pro {
                    family,
                    actuation,
                    snap_tap: saved,
                    game_mode: saved_game_mode,
                    ..
                } = keyboard
                else {
                    return Err(WorkspaceError::Missing);
                };
                if let Some(change) = continuous_rapid_trigger {
                    if !family.supports_continuous_rapid_trigger() {
                        return Err(WorkspaceError::Invalid(
                            "Continuous Rapid Trigger is unavailable for this model".into(),
                        ));
                    }
                    if actuation.continuous_rapid_trigger != change.expected {
                        return Err(WorkspaceError::Conflict);
                    }
                    actuation.continuous_rapid_trigger = Some(change.enabled);
                }
                for change in &changes {
                    change.apply_for(*family, &mut actuation.keys)?;
                }
                if let Some(edit) = snap_tap {
                    edit.apply(saved)?;
                }
                if let Some(edit) = game_mode {
                    edit.apply_for(saved_game_mode, family.supports_global_game_mode())?;
                }
                if let Some(edit) = brightness {
                    let saved = keyboard.brightness_mut().ok_or_else(|| {
                        WorkspaceError::Invalid("Saved keyboard brightness is unavailable".into())
                    })?;
                    if *saved != edit.expected {
                        return Err(WorkspaceError::Conflict);
                    }
                    *saved = edit.edited;
                }
                if let Some(edit) = quick_effect {
                    let saved = keyboard.quick_effect_mut();
                    if *saved != edit.expected {
                        return Err(WorkspaceError::Conflict);
                    }
                    *saved = Some(edit.edited);
                }
                result.profile = Some(profile.id);
            }
            WorkspaceEdit::EditBlackWidowSettings {
                profile,
                device,
                expected,
                assignments,
                game_mode,
                brightness,
                quick_effect,
            } => {
                let profile = self.profile_mut(profile)?;
                let keyboard = profile
                    .imported_keyboards
                    .get_mut(&device)
                    .ok_or(WorkspaceError::Missing)?;
                let (ImportedKeyboardProfile::BlackWidowV4 {
                    assignments: saved,
                    game_mode: saved_game_mode,
                    ..
                }
                | ImportedKeyboardProfile::Digital {
                    assignments: saved,
                    game_mode: saved_game_mode,
                    ..
                }) = keyboard
                else {
                    return Err(WorkspaceError::Missing);
                };
                if *saved != expected {
                    return Err(WorkspaceError::Conflict);
                }
                if let Some(edit) = game_mode {
                    edit.apply(saved_game_mode)?;
                }
                *saved = assignments;
                if let Some(edit) = brightness {
                    let saved = keyboard.brightness_mut().ok_or_else(|| {
                        WorkspaceError::Invalid("Saved keyboard brightness is unavailable".into())
                    })?;
                    if *saved != edit.expected {
                        return Err(WorkspaceError::Conflict);
                    }
                    *saved = edit.edited;
                }
                if let Some(edit) = quick_effect {
                    let saved = keyboard.quick_effect_mut();
                    if *saved != edit.expected {
                        return Err(WorkspaceError::Conflict);
                    }
                    *saved = Some(edit.edited);
                }
                result.profile = Some(profile.id);
            }
            WorkspaceEdit::EditSavedMousePerformance {
                profile,
                device,
                expected,
                edited,
            } => {
                let (limits, current) = self
                    .editable_mouse_performance(profile, device)
                    .ok_or_else(|| {
                        WorkspaceError::Invalid("Saved performance is unavailable".into())
                    })?;
                if current != expected {
                    return Err(WorkspaceError::Conflict);
                }
                if !current.permits_edit(&edited, limits) {
                    return Err(WorkspaceError::Invalid(
                        "Saved performance is outside the profile limits".into(),
                    ));
                }
                if let Some(product) = self.application_mouse_product(profile, device) {
                    let settings = edited.dual_rate.ok_or_else(|| {
                        WorkspaceError::Invalid("Missing device-level performance".into())
                    })?;
                    let new_wireless = settings.wireless_polling_hz;
                    let previous_wireless = current
                        .dual_rate
                        .as_ref()
                        .and_then(|settings| settings.wireless_polling_hz);
                    let defaults = self.mouse_device_defaults.entry(product).or_default();
                    defaults.performance = Some(SavedMouseDevicePerformance {
                        sensitivity: edited.sensitivity,
                        polling_hz: edited.polling_hz,
                        settings,
                    });
                    let mouse = self
                        .profile_mut(profile)?
                        .imported_mice
                        .get_mut(&device)
                        .ok_or(WorkspaceError::Missing)?;
                    if current.polling_hz != edited.polling_hz {
                        mouse.polling_hz = Some(edited.polling_hz);
                    }
                    if previous_wireless != new_wireless
                        && let Some(application) = &mut mouse.application_profile
                    {
                        application.wireless_polling_hz = new_wireless;
                    }
                } else {
                    let mouse = self
                        .profile_mut(profile)?
                        .imported_mice
                        .get_mut(&device)
                        .ok_or(WorkspaceError::Missing)?;
                    mouse.sensitivity = Some(edited.sensitivity);
                    mouse.polling_hz = Some(edited.polling_hz);
                    mouse.performance = edited.dual_rate;
                    mouse.scroll_wheel = edited.scroll_wheel;
                    mouse.naga_v2_wheel = edited.naga_v2_wheel.map(|wheel| *wheel);
                    mouse.sensor = edited.sensor;
                }
                result.profile = Some(profile);
            }
            WorkspaceEdit::EditSavedHeadsetAudio {
                profile,
                device,
                expected,
                edited,
            } => {
                let saved = self.profile_mut(profile)?;
                let headset = saved
                    .imported_headsets
                    .get_mut(&device)
                    .ok_or(WorkspaceError::Missing)?;
                if *headset != expected {
                    return Err(WorkspaceError::Conflict);
                }
                if !expected.permits_edit(&edited) {
                    return Err(WorkspaceError::Invalid(
                        "Saved audio settings are outside the profile limits".into(),
                    ));
                }
                *headset = edited;
                result.profile = Some(saved.id);
            }
            WorkspaceEdit::EditSavedMatLighting {
                profile,
                device,
                expected,
                edited,
            } => {
                let saved = self.profile_mut(profile)?;
                let mat = saved
                    .imported_mats
                    .get_mut(&device)
                    .ok_or(WorkspaceError::Missing)?;
                if *mat != expected {
                    return Err(WorkspaceError::Conflict);
                }
                if !expected.permits_edit(&edited) {
                    return Err(WorkspaceError::Invalid(
                        "Saved mouse mat lighting is outside the profile limits".into(),
                    ));
                }
                *mat = edited;
                result.profile = Some(saved.id);
            }
            WorkspaceEdit::EditSavedMouseLighting {
                profile,
                device,
                expected,
                edited,
            } => {
                let (_, current) =
                    self.editable_mouse_lighting(profile, device)
                        .ok_or_else(|| {
                            WorkspaceError::Invalid("Saved lighting is unavailable".into())
                        })?;
                if current != expected {
                    return Err(WorkspaceError::Conflict);
                }
                if !current.permits_edit(edited) {
                    return Err(WorkspaceError::Invalid(
                        "Saved lighting is outside the profile limits".into(),
                    ));
                }
                let application_product = self.application_mouse_product(profile, device);
                if let Some(product) = application_product
                    && edited.brightness != current.brightness
                {
                    self.mouse_device_defaults
                        .entry(product)
                        .or_default()
                        .brightness = edited.brightness.ok_or_else(|| {
                        WorkspaceError::Invalid("Missing device brightness".into())
                    })?;
                }
                let saved = self.profile_mut(profile)?;
                let mouse = saved
                    .imported_mice
                    .get_mut(&device)
                    .ok_or(WorkspaceError::Missing)?;
                if application_product.is_none() {
                    mouse.brightness = edited.brightness;
                    mouse.smart_dimming = edited.smart_dimming;
                }
                if edited.quick_effect != current.quick_effect {
                    mouse.quick_effect = edited.quick_effect;
                }
                result.profile = Some(saved.id);
            }
            WorkspaceEdit::EditMouseBindings {
                profile,
                device,
                changes,
            } => {
                let saved = self.profile_mut(profile)?;
                let mut edited = BTreeSet::new();
                let mut removed_left_clicks = Vec::new();
                let supports_button_conversion = saved.is_saved_naga(device)
                    || saved.uses_paired_layer_holds(device)
                    || saved.is_saved_basilisk_v3(device);
                for change in changes {
                    if !edited.insert(change.input_and_layer()) {
                        return Err(WorkspaceError::Conflict);
                    }
                    if let MouseBindingEdit::PairedLayerHold(edit) = &change
                        && !edited.insert((edit.input(), MouseButtonLayer::Second))
                    {
                        return Err(WorkspaceError::Conflict);
                    }
                    match change {
                        MouseBindingEdit::Key {
                            original,
                            hid_usage,
                            modifiers,
                        } => {
                            let binding = saved
                                .mouse_keys
                                .get_mut(&device)
                                .ok_or(WorkspaceError::Missing)?
                                .iter_mut()
                                .find(|binding| **binding == original)
                                .ok_or(WorkspaceError::Conflict)?;
                            binding.hid_usage = hid_usage;
                            binding.modifiers = modifiers;
                        }
                        MouseBindingEdit::Macro {
                            original,
                            macro_id,
                            playback,
                        } => {
                            if playback != original.playback
                                && !saved.supports_saved_macro_assignment(
                                    device,
                                    original.input,
                                    playback,
                                )
                            {
                                return Err(unsupported_macro_playback());
                            }
                            let binding = saved
                                .mouse_macros
                                .get_mut(&device)
                                .ok_or(WorkspaceError::Missing)?
                                .iter_mut()
                                .find(|binding| **binding == original)
                                .ok_or(WorkspaceError::Conflict)?;
                            binding.macro_id = macro_id;
                            binding.playback = playback;
                        }
                        MouseBindingEdit::ReplaceMacro {
                            original,
                            replacement,
                        } => {
                            if !supports_button_conversion {
                                return Err(WorkspaceError::Invalid(
                                    "Replacing a macro requires a supported saved mouse assignment"
                                        .into(),
                                ));
                            }
                            if replacement.input_and_layer() != (original.input, original.layer) {
                                return Err(WorkspaceError::Conflict);
                            }
                            let macros = saved
                                .mouse_macros
                                .get_mut(&device)
                                .ok_or(WorkspaceError::Missing)?;
                            let index = macros
                                .iter()
                                .position(|binding| *binding == original)
                                .ok_or(WorkspaceError::Conflict)?;
                            macros.remove(index);
                            if macros.is_empty() {
                                saved.mouse_macros.remove(&device);
                            }
                            add_saved_mouse_assignment(saved, device, replacement);
                        }
                        MouseBindingEdit::Button {
                            original,
                            action,
                            turbo,
                        } => {
                            let binding = saved
                                .mouse_buttons
                                .get_mut(&device)
                                .ok_or(WorkspaceError::Missing)?
                                .iter_mut()
                                .find(|binding| **binding == original)
                                .ok_or(WorkspaceError::Conflict)?;
                            if original.action == MouseButtonAction::LeftClick
                                && action != MouseButtonAction::LeftClick
                            {
                                removed_left_clicks.push(original);
                            }
                            binding.action = action;
                            binding.turbo = turbo;
                        }
                        MouseBindingEdit::KeyToButton {
                            original,
                            action,
                            turbo,
                        } => {
                            if !supports_button_conversion {
                                return Err(WorkspaceError::Invalid(
                                    "Changing a key to a mouse button action requires a supported saved mouse key"
                                        .into(),
                                ));
                            }
                            remove_saved_mouse_key(saved, device, &original)?;
                            saved.mouse_buttons.entry(device).or_default().push(
                                MouseButtonBinding {
                                    input: original.input,
                                    layer: original.layer,
                                    action,
                                    turbo,
                                },
                            );
                        }
                        MouseBindingEdit::ButtonToKey {
                            original,
                            hid_usage,
                            modifiers,
                        } => {
                            if !supports_button_conversion {
                                return Err(WorkspaceError::Invalid(
                                    "Changing a mouse action to a key requires a supported saved mouse assignment"
                                        .into(),
                                ));
                            }
                            remove_saved_mouse_button(
                                saved,
                                device,
                                &original,
                                &mut removed_left_clicks,
                            )?;
                            saved
                                .mouse_keys
                                .entry(device)
                                .or_default()
                                .push(MouseKeyBinding {
                                    input: original.input,
                                    layer: original.layer,
                                    hid_usage,
                                    modifiers,
                                });
                        }
                        MouseBindingEdit::KeyToMacro {
                            original,
                            macro_id,
                            playback,
                        } => {
                            if !saved.supports_saved_macro_assignment(
                                device,
                                original.input,
                                playback,
                            ) {
                                return Err(unsupported_macro_playback());
                            }
                            remove_saved_mouse_key(saved, device, &original)?;
                            add_saved_mouse_macro(
                                saved,
                                device,
                                original.input,
                                original.layer,
                                macro_id,
                                playback,
                            );
                        }
                        MouseBindingEdit::ButtonToMacro {
                            original,
                            macro_id,
                            playback,
                        } => {
                            if !saved.supports_saved_macro_assignment(
                                device,
                                original.input,
                                playback,
                            ) {
                                return Err(unsupported_macro_playback());
                            }
                            remove_saved_mouse_button(
                                saved,
                                device,
                                &original,
                                &mut removed_left_clicks,
                            )?;
                            add_saved_mouse_macro(
                                saved,
                                device,
                                original.input,
                                original.layer,
                                macro_id,
                                playback,
                            );
                        }
                        MouseBindingEdit::KeyToLayerTrigger(original) => {
                            if !saved.is_saved_naga(device) || !original.can_hold_second_layer() {
                                return Err(WorkspaceError::Invalid(
                                    "A new layer hold requires a saved Naga Pro Base-layer sideplate key"
                                        .into(),
                                ));
                            }
                            remove_saved_mouse_key(saved, device, &original)?;
                            saved
                                .mouse_layer_triggers
                                .entry(device)
                                .or_default()
                                .push(original.input);
                        }
                        MouseBindingEdit::LayerTriggerToKey(binding) => {
                            if saved.uses_paired_layer_holds(device) {
                                return Err(WorkspaceError::Invalid(
                                    "A paired hold must be changed on both layers".into(),
                                ));
                            }
                            if binding.layer != MouseButtonLayer::Base {
                                return Err(WorkspaceError::Invalid(
                                    "A saved layer hold belongs to the Base layer".into(),
                                ));
                            }
                            remove_saved_mouse_trigger(saved, device, binding.input)?;
                            saved.mouse_keys.entry(device).or_default().push(binding);
                        }
                        MouseBindingEdit::PairedLayerHold(edit) => {
                            apply_paired_layer_hold(saved, device, edit, &mut removed_left_clicks)?;
                        }
                    }
                }
                let buttons = saved
                    .mouse_buttons
                    .get(&device)
                    .map_or(&[][..], Vec::as_slice);
                let interchangeable_sideplates = !matches!(
                    saved.paired_layer_hold_layout(device),
                    Some(
                        PairedLayerHoldLayout::NagaV2HyperSpeed
                            | PairedLayerHoldLayout::LegacyWired(80 | 83 | 141 | 150)
                    )
                );
                preserve_saved_left_clicks(
                    buttons,
                    removed_left_clicks,
                    interchangeable_sideplates,
                )?;
                result.profile = Some(profile);
            }
            WorkspaceEdit::PutRule(rule) => {
                if let Some(r) = self.rules.iter_mut().find(|r| r.id == rule.id) {
                    *r = rule;
                } else {
                    self.rules.push(rule);
                }
            }
            WorkspaceEdit::MoveRule { id, index } => {
                let from = self
                    .rules
                    .iter()
                    .position(|r| r.id == id)
                    .ok_or(WorkspaceError::Missing)?;
                if index >= self.rules.len() {
                    return Err(WorkspaceError::Invalid(
                        "Rule position is out of bounds".into(),
                    ));
                }
                let rule = self.rules.remove(from);
                self.rules.insert(index, rule);
            }
            WorkspaceEdit::RemoveRule(id) => {
                let from = self
                    .rules
                    .iter()
                    .position(|r| r.id == id)
                    .ok_or(WorkspaceError::Missing)?;
                self.rules.remove(from);
            }
            WorkspaceEdit::SetFallback(id) => {
                self.profile_mut(id)?;
                self.fallback_profile = Some(id);
            }
            WorkspaceEdit::SetAppSwitching(value) => self.app_switching = value,
            WorkspaceEdit::PutMacro(m) => {
                result.macro_id = Some(m.id);
                if let Some(old) = self.macros.iter_mut().find(|v| v.id == m.id) {
                    *old = m;
                } else {
                    self.macros.push(m);
                }
            }
            WorkspaceEdit::DeleteMacro { id, unassign } => {
                let from = self
                    .macros
                    .iter()
                    .position(|m| m.id == id)
                    .ok_or(WorkspaceError::Missing)?;
                let used = self
                    .profiles
                    .iter()
                    .flat_map(SavedProfile::macro_ids)
                    .any(|macro_id| macro_id == id);
                if used && !unassign {
                    return Err(WorkspaceError::InUse);
                }
                if used {
                    for profile in &mut self.profiles {
                        for settings in profile.devices.values_mut() {
                            visit_assignments(settings, |assignment| {
                                if *assignment == Assignment::Macro(id) {
                                    *assignment = Assignment::Disabled;
                                }
                            });
                        }
                        profile.mouse_macros.retain(|_, bindings| {
                            bindings.retain(|binding| binding.macro_id != id);
                            !bindings.is_empty()
                        });
                        for keyboard in profile.imported_keyboards.values_mut() {
                            keyboard
                                .rewrite_macro_ids(|assigned| (assigned != id).then_some(assigned));
                        }
                    }
                }
                self.macros.remove(from);
                result.macro_id = self.macros.first().map(|m| m.id);
            }
        }
        Ok(result)
    }
    fn profile_mut(&mut self, id: uuid::Uuid) -> Result<&mut SavedProfile, WorkspaceError> {
        self.profiles
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or(WorkspaceError::Missing)
    }
}
fn remove_saved_mouse_key(
    saved: &mut SavedProfile,
    device: DeviceId,
    original: &MouseKeyBinding,
) -> Result<(), WorkspaceError> {
    let keys = saved
        .mouse_keys
        .get_mut(&device)
        .ok_or(WorkspaceError::Missing)?;
    let index = keys
        .iter()
        .position(|key| key == original)
        .ok_or(WorkspaceError::Conflict)?;
    keys.remove(index);
    if keys.is_empty() {
        saved.mouse_keys.remove(&device);
    }
    Ok(())
}

fn remove_saved_mouse_button(
    saved: &mut SavedProfile,
    device: DeviceId,
    original: &MouseButtonBinding,
    removed_left_clicks: &mut Vec<MouseButtonBinding>,
) -> Result<(), WorkspaceError> {
    let buttons = saved
        .mouse_buttons
        .get_mut(&device)
        .ok_or(WorkspaceError::Missing)?;
    let index = buttons
        .iter()
        .position(|button| button == original)
        .ok_or(WorkspaceError::Conflict)?;
    let removed = buttons.remove(index);
    if buttons.is_empty() {
        saved.mouse_buttons.remove(&device);
    }
    if removed.action == MouseButtonAction::LeftClick {
        removed_left_clicks.push(removed);
    }
    Ok(())
}

fn add_saved_mouse_assignment(
    saved: &mut SavedProfile,
    device: DeviceId,
    assignment: SavedMouseAssignment,
) {
    match assignment {
        SavedMouseAssignment::Key(binding) => {
            saved.mouse_keys.entry(device).or_default().push(binding);
        }
        SavedMouseAssignment::Button(binding) => {
            saved.mouse_buttons.entry(device).or_default().push(binding);
        }
    }
}

fn unsupported_macro_playback() -> WorkspaceError {
    WorkspaceError::Invalid(
        "This saved mouse input does not support the selected macro playback".into(),
    )
}

fn add_saved_mouse_macro(
    saved: &mut SavedProfile,
    device: DeviceId,
    input: MouseBindingInput,
    layer: MouseButtonLayer,
    macro_id: uuid::Uuid,
    playback: MacroBindingPlayback,
) {
    saved
        .mouse_macros
        .entry(device)
        .or_default()
        .push(MouseMacroBinding {
            input,
            layer,
            macro_id,
            playback,
        });
}

fn remove_saved_mouse_trigger(
    saved: &mut SavedProfile,
    device: DeviceId,
    input: MouseBindingInput,
) -> Result<(), WorkspaceError> {
    let triggers = saved
        .mouse_layer_triggers
        .get_mut(&device)
        .ok_or(WorkspaceError::Missing)?;
    let index = triggers
        .iter()
        .position(|&trigger| trigger == input)
        .ok_or(WorkspaceError::Conflict)?;
    triggers.remove(index);
    if triggers.is_empty() {
        saved.mouse_layer_triggers.remove(&device);
    }
    Ok(())
}

fn apply_paired_layer_hold(
    saved: &mut SavedProfile,
    device: DeviceId,
    edit: PairedLayerHoldEdit,
    removed_left_clicks: &mut Vec<MouseButtonBinding>,
) -> Result<(), WorkspaceError> {
    use MouseButtonLayer::{Base, Second};
    let input = edit.input();
    let Some(layout) = saved
        .paired_layer_hold_layout(device)
        .filter(|layout| layout.supports(input))
    else {
        return Err(WorkspaceError::Invalid(
            "A paired layer hold requires a supported mouse button".into(),
        ));
    };
    match edit {
        PairedLayerHoldEdit::Set { base, second } => {
            if base.input_and_layer() != (input, Base)
                || second.input_and_layer() != (input, Second)
            {
                return Err(WorkspaceError::Conflict);
            }
            for original in [base, second] {
                match original {
                    SavedMouseAssignment::Key(binding) => {
                        remove_saved_mouse_key(saved, device, &binding)?
                    }
                    SavedMouseAssignment::Button(binding) => {
                        remove_saved_mouse_button(saved, device, &binding, removed_left_clicks)?;
                    }
                }
            }
            saved
                .mouse_layer_triggers
                .entry(device)
                .or_default()
                .push(input);
        }
        PairedLayerHoldEdit::Remove { base, .. } => {
            let default = |layer| {
                layout.default_assignment(input, layer).ok_or_else(|| {
                    WorkspaceError::Invalid(
                        "A paired layer hold requires a default for both layers".into(),
                    )
                })
            };
            let base = match base {
                Some(binding) => binding,
                None => default(Base)?,
            };
            if base.input_and_layer() != (input, Base) {
                return Err(WorkspaceError::Conflict);
            }
            remove_saved_mouse_trigger(saved, device, input)?;
            add_saved_mouse_assignment(saved, device, default(Second)?);
            add_saved_mouse_assignment(saved, device, base);
        }
    }
    Ok(())
}

fn preserve_saved_left_clicks(
    buttons: &[MouseButtonBinding],
    removed: impl IntoIterator<Item = MouseButtonBinding>,
    interchangeable_sideplates: bool,
) -> Result<(), WorkspaceError> {
    if removed.into_iter().any(|original| {
        !matches!(
            original.input,
            MouseBindingInput::WheelUp | MouseBindingInput::WheelDown
        ) && !buttons
            .iter()
            .any(|binding| binding.has_left_click_on(&original, interchangeable_sideplates))
    }) {
        return Err(WorkspaceError::Invalid(
            "Keep a saved left-click assignment available on this layer".into(),
        ));
    }
    Ok(())
}

pub(super) fn visit_assignments(
    settings: &mut DeviceSettings,
    mut visit: impl FnMut(&mut Assignment),
) {
    match settings {
        DeviceSettings::Mouse(s) => {
            for a in s.buttons.iter_mut().flatten() {
                visit(a);
            }
        }
        DeviceSettings::Keyboard(s) => {
            for r in s.keymap.iter_mut().flatten() {
                visit(&mut r.on_tap);
                if let Some(a) = &mut r.on_hold {
                    visit(a);
                }
            }
        }
        _ => {}
    }
}
