use super::*;
use razinux_core::workspace::MouseKeymapNavigation;

const KEYMAP_NAVIGATION: [(MouseKeymapNavigation, &str); 4] = [
    (MouseKeymapNavigation::Next, "Next keymap"),
    (MouseKeymapNavigation::Previous, "Previous keymap"),
    (MouseKeymapNavigation::CycleUp, "Cycle keymaps"),
    (MouseKeymapNavigation::CycleDown, "Cycle keymaps backwards"),
];

pub(super) struct Editor {
    index: usize,
    layer: MouseButtonLayer,
    original: MouseInterDeviceAction,
    binding: MouseInterDeviceBinding,
}

impl Editor {
    pub(super) fn new(index: usize, button: &MouseButtonBinding) -> Option<Self> {
        let MouseButtonAction::InterDevice(binding) = &button.action else {
            return None;
        };
        Some(Self {
            index,
            layer: button.layer,
            original: binding.action.clone(),
            binding: binding.clone(),
        })
    }

    fn controls(&mut self, ui: &mut Ui, id: Id) {
        ui.label(target_label(&self.binding));
        ui.add_space(m::CARD_GAP);
        let width = ui.available_width();
        match (&self.original, &mut self.binding.action) {
            (
                MouseInterDeviceAction::Profile(original),
                MouseInterDeviceAction::Profile(action),
            ) => {
                let mut targets = Vec::from(PROFILE_NAVIGATION);
                if !targets.contains(original) {
                    targets.push(original.clone());
                }
                let labels: Vec<_> = targets
                    .iter()
                    .map(|target| profile_switch_label(target, &[]))
                    .collect();
                let choices: Vec<_> = targets
                    .into_iter()
                    .zip(labels.iter().map(|name| name.as_ref()))
                    .collect();
                w::dropdown(ui, id, "Profile action", action, &choices, width);
            }
            (_, MouseInterDeviceAction::Keymap(action)) => {
                w::dropdown(ui, id, "Keymap action", action, &KEYMAP_NAVIGATION, width);
            }
            (
                MouseInterDeviceAction::Sensitivity(original),
                MouseInterDeviceAction::Sensitivity(binding),
            ) => {
                let choices: Vec<_> = SENSITIVITY_ACTIONS
                    .into_iter()
                    .filter(|(action, _)| {
                        can_choose_sensitivity(*action, self.layer, original.action)
                    })
                    .collect();
                w::dropdown(
                    ui,
                    id,
                    "Sensitivity action",
                    &mut binding.action,
                    &choices,
                    width,
                );
            }
            _ => {}
        }
    }

    fn stage(self, draft: &mut Draft) {
        draft.stage_button_action(self.index, MouseButtonAction::InterDevice(self.binding));
    }
}

fn can_choose_sensitivity(
    action: MouseSensitivityAction,
    layer: MouseButtonLayer,
    original: MouseSensitivityAction,
) -> bool {
    // Keep an imported mode that uses target-specific configuration.
    // Stage and cycle actions only need the stored target.
    action.allows_layer(layer)
        && (action == original
            || matches!(
                action,
                MouseSensitivityAction::StageUp
                    | MouseSensitivityAction::StageDown
                    | MouseSensitivityAction::CycleUp
                    | MouseSensitivityAction::CycleDown
            ))
}

pub(super) fn show(ui: &Ui, id: Id, draft: &mut Draft, interactive: bool) {
    let Some(editor) = &mut draft.inter_device_editor else {
        return;
    };
    let modal = assignment_dialog(ui.ctx(), id, "Inter-device action", |ui| {
        editor.controls(ui, id.with("action"));
        assignment_dialog_actions(ui, id, "Done", interactive)
    });
    if modal.inner == Some(KeyboardKeyAction::Choose) {
        if let Some(editor) = draft.inter_device_editor.take() {
            editor.stage(draft);
        }
    } else if modal.inner == Some(KeyboardKeyAction::Cancel) || modal.should_close() {
        draft.inter_device_editor = None;
    }
}

fn target_label(binding: &MouseInterDeviceBinding) -> Cow<'_, str> {
    if binding.target_name.is_empty() {
        format!("Product {}", binding.product_id).into()
    } else {
        binding.target_name.as_str().into()
    }
}

pub(super) fn assignment_label(binding: &MouseInterDeviceBinding) -> String {
    let action = match &binding.action {
        MouseInterDeviceAction::Profile(action) => profile_switch_label(action, &[]),
        MouseInterDeviceAction::Keymap(action) => KEYMAP_NAVIGATION
            .iter()
            .find_map(|(choice, label)| (choice == action).then_some(*label))
            .unwrap_or("Switch keymap")
            .into(),
        MouseInterDeviceAction::Sensitivity(binding) => SENSITIVITY_ACTIONS
            .iter()
            .find_map(|(choice, label)| (*choice == binding.action).then_some(*label))
            .unwrap_or("Adjust sensitivity")
            .into(),
    };
    let target = target_label(binding);
    format!("{action} · {target}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editing_inter_device_sensitivity_preserves_target_axes_and_layer() {
        let imported = MouseInterDeviceBinding {
            product_id: NonZeroU32::new(182).unwrap(),
            target_name: "Secondary mouse".into(),
            action: MouseInterDeviceAction::Sensitivity(MouseSensitivityBinding {
                action: MouseSensitivityAction::Clutch,
                x: 1250,
                y: 2350,
                independent: true,
            }),
        };
        let button = MouseButtonBinding {
            input: MouseBindingInput::Side {
                plate: MouseSideplate::SixButtons,
                position: 1,
            },
            layer: MouseButtonLayer::Second,
            action: MouseButtonAction::InterDevice(imported.clone()),
            turbo: None,
        };
        let mut draft = Draft::new(Bindings {
            keys: &[],
            macros: &[],
            buttons: std::slice::from_ref(&button),
            holds: &[],
            is_saved_naga: true,
            is_saved_basilisk_v3: false,
            standard_macro_layout: None,
            paired_layer_hold_layout: None,
        });

        let mut editor = Editor::new(0, &button).unwrap();
        let MouseInterDeviceAction::Sensitivity(ref mut binding) = editor.binding.action else {
            panic!("Expected saved sensitivity");
        };
        binding.action = MouseSensitivityAction::StageDown;
        editor.stage(&mut draft);
        let changes = draft.changes();
        let [
            MouseBindingEdit::Button {
                original,
                action: MouseButtonAction::InterDevice(staged),
                turbo: None,
            },
        ] = changes.as_slice()
        else {
            panic!("Expected one saved button edit");
        };
        assert_eq!(original, &button);
        assert_eq!(staged.product_id, imported.product_id);
        assert_eq!(staged.target_name, imported.target_name);
        assert_eq!(
            staged.action,
            MouseInterDeviceAction::Sensitivity(MouseSensitivityBinding {
                action: MouseSensitivityAction::StageDown,
                x: 1250,
                y: 2350,
                independent: true,
            })
        );
        draft.discard();
        assert_eq!(draft.button_binding(0), Some(&button));
    }

    #[test]
    fn target_specific_modes_require_an_existing_imported_value() {
        use MouseSensitivityAction::*;
        assert!(can_choose_sensitivity(
            StageUp,
            MouseButtonLayer::Base,
            Clutch
        ));
        assert!(can_choose_sensitivity(
            Clutch,
            MouseButtonLayer::Second,
            Clutch
        ));
        assert!(!can_choose_sensitivity(
            Clutch,
            MouseButtonLayer::Base,
            StageUp
        ));
        assert!(!can_choose_sensitivity(
            OnTheFly,
            MouseButtonLayer::Base,
            StageUp
        ));
        assert!(!can_choose_sensitivity(
            OnTheFly,
            MouseButtonLayer::Second,
            OnTheFly
        ));
    }
}
