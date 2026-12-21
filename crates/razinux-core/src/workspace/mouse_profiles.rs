use super::{
    BASILISK_V3_MODEL, ImportedMouseProfile, MouseBindingInput, MouseButtonAction,
    MouseButtonBinding, MouseButtonLayer, MouseButtonTurbo, MouseKeyBinding,
    MouseProfileNavigation, MouseScrollDirection, MouseScrollMode, MouseSensitivityAction,
    MouseSensitivityBinding, MouseSideplate, NAGA_PRO_MODEL, ProfileBundle, SavedBrightness,
    SavedLightingEffect, SavedMouseAssignment, SavedMouseModel, SavedMousePerformance,
    SavedMouseScrollWheel, VIPER_MINI_MODEL,
};
use crate::{device::DeviceId, settings::Sensitivity};
use serde::Deserialize;
use std::{collections::BTreeMap, num::NonZeroU32, sync::LazyLock};

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct MeasuredMouseStock {
    mouse: ImportedMouseProfile,
    #[serde(default)]
    keys: Vec<MouseKeyBinding>,
    #[serde(default)]
    buttons: Vec<MouseButtonBinding>,
    #[serde(default)]
    layer_triggers: Vec<MouseBindingInput>,
}

static MEASURED_MOUSE_STOCK: LazyLock<BTreeMap<u32, MeasuredMouseStock>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("mouse_stock_profiles.json"))
        .expect("embedded measured mouse profiles are valid")
});

fn stock_mouse_identity(product: u32) -> Option<(&'static str, Option<u32>)> {
    if let Some(stock) = MEASURED_MOUSE_STOCK.get(&product) {
        return Some((stock.mouse.model.as_str(), stock.mouse.source_product_id));
    }
    let model = match product {
        153 => BASILISK_V3_MODEL,
        175 => SavedMouseModel::CobraPro.name(),
        182 => SavedMouseModel::DeathAdderV3Pro.name(),
        194 => SavedMouseModel::DeathAdderV3ProHyperPolling.name(),
        _ => return None,
    };
    Some((model, None))
}

impl ImportedMouseProfile {
    /// Whether a saved entry matches a measured stock product's model identity.
    /// Catalogue variants with an explicit source ID must retain that exact ID.
    pub fn matches_stock_product(&self, product: u32) -> bool {
        stock_mouse_identity(product).is_some_and(|(model, source)| {
            self.model.eq_ignore_ascii_case(model) && self.source_product_id == source
        })
    }
}

impl ProfileBundle {
    /// Local profile selection for a USB identity from the recovered reference catalogue.
    pub fn mouse_stock_for_usb(vendor: u16, product: u16) -> Option<(u32, &'static str)> {
        let identity = crate::catalogue::reference_usb_model(vendor, product)?;
        let canonical = u32::from(identity.catalogue_product_id);
        let (model, _) = stock_mouse_identity(canonical)?;
        Some((canonical, model))
    }

    /// Models with independently imported stock software-profile settings.
    pub fn measured_mouse_stock_models() -> impl Iterator<Item = (u32, &'static str)> {
        MEASURED_MOUSE_STOCK
            .iter()
            .map(|(&product, profile)| (product, profile.mouse.model.as_str()))
    }

    /// The display label keeps catalogue variants with identical model names distinguishable.
    pub fn measured_mouse_stock_label(product: u32) -> Option<String> {
        let stock = MEASURED_MOUSE_STOCK.get(&product)?;
        let name = &stock.mouse.model;
        let duplicated = MEASURED_MOUSE_STOCK
            .values()
            .filter(|candidate| candidate.mouse.model == *name)
            .count()
            > 1;
        Some(if duplicated {
            format!("{name} ({product})")
        } else {
            name.clone()
        })
    }

    /// Create a fresh unbound software profile, with the original mapped settings.
    pub fn mouse_default_profile(name: String, product: u32) -> Option<Self> {
        let stock = MEASURED_MOUSE_STOCK.get(&product)?.clone();
        let entry = DeviceId::new_v4();
        let mut bundle = Self::empty(name);
        bundle.profile.imported_mice.insert(entry, stock.mouse);
        if !stock.keys.is_empty() {
            bundle.profile.mouse_keys.insert(entry, stock.keys);
        }
        if !stock.buttons.is_empty() {
            bundle.profile.mouse_buttons.insert(entry, stock.buttons);
        }
        if !stock.layer_triggers.is_empty() {
            bundle
                .profile
                .mouse_layer_triggers
                .insert(entry, stock.layer_triggers);
        }
        Some(bundle)
    }

    /// An editable offline starter for the three Naga Pro sideplates.
    /// Sideplate actions and wired performance defaults are from the pinned
    /// product 143 task and export replay in docs/research/synapse4-profile-files.md.
    pub fn naga_sideplate_profile(name: String) -> Self {
        Self::naga_sideplate_profile_entry(name).0
    }

    /// The reference's main buttons and all three sideplates in an offline preset.
    pub fn naga_default_profile(name: String) -> Self {
        let (mut bundle, entry) = mouse_profile_defaults(NAGA_PRO_MODEL, name);
        let (keys, buttons) = naga_default_bindings();
        bundle.profile.mouse_keys.insert(entry, keys);
        bundle.profile.mouse_buttons.insert(entry, buttons);
        bundle
    }

    /// The reference's initial DPI stages, polling rate and both button layers.
    pub fn viper_mini_default_profile(name: String) -> Self {
        let (mut bundle, entry) = mouse_profile_defaults(VIPER_MINI_MODEL, name);
        let buttons = [MouseButtonLayer::Base, MouseButtonLayer::Second]
            .into_iter()
            .flat_map(|layer| {
                MouseBindingInput::STANDARD_MOUSE_PROFILE_INPUTS
                    .into_iter()
                    .filter_map(move |input| input.standard_mouse_default_button(layer))
            })
            .collect();
        bundle.profile.mouse_buttons.insert(entry, buttons);
        bundle
    }

    /// The supported fields of the pinned Basilisk V3 software stock profile.
    pub fn basilisk_v3_default_profile(name: String) -> Self {
        let (mut bundle, entry) = mouse_profile_defaults(BASILISK_V3_MODEL, name);
        let mouse = bundle.profile.imported_mice.get_mut(&entry).unwrap();
        mouse.brightness = Some(SavedBrightness {
            enabled: true,
            percent: 70,
        });
        mouse.scroll_wheel = Some(SavedMouseScrollWheel {
            mode: MouseScrollMode::Tactile,
            acceleration: false,
            auto_switch: false,
        });
        let mut buttons: Vec<_> = [MouseButtonLayer::Base, MouseButtonLayer::Second]
            .into_iter()
            .flat_map(|layer| {
                MouseBindingInput::BASILISK_V3_PROFILE_INPUTS
                    .into_iter()
                    .filter_map(move |input| input.basilisk_v3_default_button(layer))
            })
            .collect();
        buttons.sort_unstable_by_key(|binding| (binding.input, binding.layer));
        bundle.profile.mouse_buttons.insert(entry, buttons);
        bundle
    }

    /// The supported fields of the pinned Cobra Pro software stock profile.
    pub fn cobra_pro_default_profile(name: String) -> Self {
        dual_rate_mouse_default_profile(SavedMouseModel::CobraPro, name)
    }

    /// The supported fields of the pinned DeathAdder V3 Pro software stock profile.
    pub fn deathadder_v3_pro_default_profile(name: String) -> Self {
        dual_rate_mouse_default_profile(SavedMouseModel::DeathAdderV3Pro, name)
    }

    /// The HyperPolling edition's exported stock profile, including its stored wireless rate.
    pub fn deathadder_v3_pro_hyperpolling_default_profile(name: String) -> Self {
        dual_rate_mouse_default_profile(SavedMouseModel::DeathAdderV3ProHyperPolling, name)
    }

    fn naga_sideplate_profile_entry(name: String) -> (Self, DeviceId) {
        let (mut bundle, entry) = mouse_profile_defaults(NAGA_PRO_MODEL, name);
        let (keys, buttons) = naga_sideplate_bindings();
        bundle.profile.mouse_keys.insert(entry, keys);
        bundle.profile.mouse_buttons.insert(entry, buttons);
        (bundle, entry)
    }
}

impl SavedMouseAssignment {
    /// Restore the stock Naga Pro assignment for one input on one layer.
    pub fn naga_default(input: MouseBindingInput, layer: MouseButtonLayer) -> Option<Self> {
        static STOCK: LazyLock<(Vec<MouseKeyBinding>, Vec<MouseButtonBinding>)> =
            LazyLock::new(naga_default_bindings);
        let (keys, buttons) = &*STOCK;
        keys.iter()
            .find(|binding| (binding.input, binding.layer) == (input, layer))
            .cloned()
            .map(Self::Key)
            .or_else(|| {
                buttons
                    .iter()
                    .find(|binding| (binding.input, binding.layer) == (input, layer))
                    .cloned()
                    .map(Self::Button)
            })
    }
}

/// Stock assignments observed in both layers of the pinned Naga editor and export.
pub(crate) fn naga_default_bindings() -> (Vec<MouseKeyBinding>, Vec<MouseButtonBinding>) {
    use MouseBindingInput::*;
    use MouseButtonAction as Action;
    use MouseScrollDirection::{Down, Up};
    use MouseSensitivityAction::{StageDown, StageUp};
    let tilt_repeat = Some(MouseButtonTurbo {
        enabled: true,
        keys_per_second: NonZeroU32::new(50),
    });
    let defaults = [
        (PrimaryClick, Action::LeftClick, None),
        (SecondaryClick, Action::RightClick, None),
        (WheelClick, Action::MiddleClick, None),
        (WheelUp, Action::Scroll(Up), None),
        (WheelDown, Action::Scroll(Down), None),
        (WheelLeft, Action::Scroll(Up), tilt_repeat),
        (WheelRight, Action::Scroll(Down), tilt_repeat),
        (
            SensitivityUp,
            Action::Sensitivity(MouseSensitivityBinding::naga_default(StageUp)),
            None,
        ),
        (
            SensitivityDown,
            Action::Sensitivity(MouseSensitivityBinding::naga_default(StageDown)),
            None,
        ),
        (
            ProfileCycle,
            Action::SwitchProfile(MouseProfileNavigation::CycleUp),
            None,
        ),
    ];
    let (keys, mut buttons) = naga_sideplate_bindings();
    for layer in [MouseButtonLayer::Base, MouseButtonLayer::Second] {
        buttons.extend(
            defaults
                .iter()
                .map(|(input, action, turbo)| MouseButtonBinding {
                    input: *input,
                    layer,
                    action: action.clone(),
                    turbo: *turbo,
                }),
        );
    }
    (keys, buttons)
}

fn naga_sideplate_bindings() -> (Vec<MouseKeyBinding>, Vec<MouseButtonBinding>) {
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
    (keys, buttons)
}

fn dual_rate_mouse_default_profile(model: SavedMouseModel, name: String) -> ProfileBundle {
    let (mut bundle, entry) = mouse_profile_defaults(model.name(), name);
    let mouse = bundle.profile.imported_mice.get_mut(&entry).unwrap();
    mouse.performance = Some(SavedMousePerformance {
        wireless_polling_hz: Some(1000),
        dpi: [800; 2],
        dpi_stages_enabled: true,
        visible_dpi_stages: vec![
            true;
            mouse
                .sensitivity
                .as_ref()
                .expect("new mouse profile has sensitivity")
                .stages
                .len()
        ],
        independent_dpi_stages: None,
        in_game_polling: None,
        rotation: None,
        dynamic_sensitivity: None,
    });
    if matches!(model, SavedMouseModel::CobraPro) {
        mouse.brightness = Some(SavedBrightness {
            enabled: true,
            percent: 33,
        });
        mouse.smart_dimming = Some(SavedBrightness {
            enabled: true,
            percent: 25,
        });
    }
    let Some(layout) = model.paired_layer_hold_layout() else {
        return bundle;
    };
    let mut buttons: Vec<_> = layout
        .inputs()
        .iter()
        .flat_map(|&input| {
            [MouseButtonLayer::Base, MouseButtonLayer::Second]
                .into_iter()
                .filter_map(move |layer| layout.default_button(input, layer))
        })
        .collect();
    buttons.sort_unstable_by_key(|binding| (binding.input, binding.layer));
    bundle.profile.mouse_buttons.insert(entry, buttons);
    bundle
}

// The pinned stock exports for these models select the third stage at 1,000 Hz.
fn mouse_profile_defaults(model: &str, name: String) -> (ProfileBundle, DeviceId) {
    let sensitivity = Sensitivity {
        stages: [400, 800, 1600, 3200, 6400].map(|dpi| [dpi; 2]).to_vec(),
        active: 2,
        separate_xy: false,
    };
    let brightness = match model {
        NAGA_PRO_MODEL => Some(33),
        VIPER_MINI_MODEL => Some(100),
        _ => None,
    };
    let (mut bundle, entry) = ProfileBundle::unbound_mouse(
        model,
        name,
        sensitivity,
        1000,
        brightness.map(|percent| SavedBrightness {
            enabled: true,
            percent,
        }),
    );
    if model == NAGA_PRO_MODEL {
        bundle
            .profile
            .imported_mice
            .get_mut(&entry)
            .expect("unbound mouse has just been inserted")
            .quick_effect = Some(SavedLightingEffect::Spectrum);
    }
    (bundle, entry)
}
