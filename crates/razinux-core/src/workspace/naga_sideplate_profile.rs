use super::{
    MouseBindingInput, MouseButtonAction, MouseButtonBinding, MouseButtonLayer, MouseKeyBinding,
    MouseSideplate, NAGA_PRO_MODEL, ProfileBundle,
};
use crate::settings::Sensitivity;

impl ProfileBundle {
    /// An editable offline starter for the three Naga Pro sideplates.
    /// Sideplate actions and wired performance defaults are from the pinned
    /// product 143 task and export replay in docs/research/synapse4-profile-files.md.
    pub fn naga_sideplate_profile(name: String) -> Self {
        let sensitivity = Sensitivity {
            stages: [400, 800, 1600, 3200, 6400].map(|dpi| [dpi; 2]).to_vec(),
            active: 2,
            separate_xy: false,
        };
        let (mut bundle, entry) = Self::unbound_mouse(NAGA_PRO_MODEL, name, sensitivity, 1000);
        let mut keys = Vec::new();
        let mut buttons = Vec::new();
        // USB Keyboard/Keypad page usages for 1–9, 0, hyphen and equals.
        let side_keys = [30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 45, 46];
        for layer in [MouseButtonLayer::Base, MouseButtonLayer::Second] {
            for (position, action) in [
                (1, MouseButtonAction::Forward),
                (2, MouseButtonAction::Back),
            ] {
                buttons.push(MouseButtonBinding {
                    input: MouseBindingInput::Side {
                        plate: MouseSideplate::TwoButtons,
                        position,
                    },
                    layer,
                    action,
                    turbo: None,
                });
            }
            for (plate, usages) in [
                (MouseSideplate::SixButtons, &side_keys[..6]),
                (MouseSideplate::TwelveButtons, &side_keys[..]),
            ] {
                for (position, &hid_usage) in (1..).zip(usages) {
                    keys.push(MouseKeyBinding {
                        input: MouseBindingInput::Side { plate, position },
                        layer,
                        hid_usage,
                        modifiers: Vec::new(),
                    });
                }
            }
        }
        bundle.profile.mouse_keys.insert(entry, keys);
        bundle.profile.mouse_buttons.insert(entry, buttons);
        bundle
    }
}
