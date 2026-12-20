//! Keyboard pages share reported geometry and the same draft boundary as mice.
use super::{common::*, keyboard_edit::*};
use crate::ui::{
    keyboard as diagram,
    state::DeviceSection,
    theme::{self, FontRole, keyboard as k, metrics as m, mouse as p, shell as s},
    widgets as w,
};
use eframe::egui::{self, Id, Pos2, Rect, Ui, Vec2};
use razinux_core::{device::*, settings::*};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum SavedKeysPanel {
    #[default]
    Assignments,
    RapidTrigger,
    SnapTap,
}

#[derive(Default)]
pub struct PageState {
    pub layer: usize,
    pub selected_key: Option<String>,
    pub(crate) saved_keys_panel: SavedKeysPanel,
    pub(crate) saved_macro_editor: Option<keys::SavedMacroEditor>,
    pub(crate) saved_chord_editor: Option<keys::SavedChordEditor>,
    pub rapid_trigger_targets: Vec<String>,
    pub selected_layer: Option<LayerId>,
    pub select_newest: bool,
    pub edit_saved: bool,
    pub stroke: Option<diagram::SelectionStroke>,
    pub dragged_layer: Option<LayerId>,
    pub name_source: Option<(LayerId, String)>,
    pub name_text: String,
    pub hex_source: Option<(LayerId, Rgb)>,
    pub hex: String,
}
pub fn show(
    ui: &mut Ui,
    content: Rect,
    data: &PageData<'_>,
    section: DeviceSection,
    state: &mut PageState,
) -> Vec<PageAction> {
    if !data.device.connected && !state.edit_saved {
        return super::device::disconnected(ui, content, data);
    }
    let DeviceSettings::Keyboard(settings) = data.settings else {
        return vec![];
    };
    let rect = body_rect(content);
    if section != DeviceSection::Lighting || !data.interactive || !ui.input(|i| i.focused) {
        state.stroke = None;
    }
    match section {
        DeviceSection::Overview => overview::show(ui, rect, data, settings),
        DeviceSection::Lighting => lighting::show(ui, rect, data, settings, state),
        DeviceSection::Keys => keys::show(ui, rect, data, settings, state, keys::KeyScope::Device),
        DeviceSection::Device => super::device::show(ui, rect, data),
        _ => vec![],
    }
}
#[cfg(feature = "keyboard-onboard-key-write-lab")]
pub(crate) fn show_observed_keys(
    ui: &mut Ui,
    content: Rect,
    data: &PageData<'_>,
    settings: &KeyboardSettings,
    state: &mut PageState,
    options: &keys::TapOptions,
) -> Vec<PageAction> {
    keys::show(
        ui,
        body_rect(content),
        data,
        settings,
        state,
        keys::KeyScope::Observed(options),
    )
}

pub(crate) fn show_saved_keys(
    ui: &mut Ui,
    content: Rect,
    data: &PageData<'_>,
    state: &mut PageState,
    options: &SavedKeysOptions,
) -> Vec<PageAction> {
    let DeviceSettings::Keyboard(settings) = data.settings else {
        return vec![];
    };
    keys::show(
        ui,
        body_rect(content),
        data,
        settings,
        state,
        keys::KeyScope::Saved(options),
    )
}

pub(crate) fn show_saved_lighting(
    ui: &mut Ui,
    content: Rect,
    data: &PageData<'_>,
    brightness: Option<&mut razinux_core::workspace::SavedBrightness>,
    effect: Option<&mut razinux_core::workspace::SavedLightingEffect>,
    effects: &mut super::lighting::SavedEffectControls,
) {
    let DeviceSettings::Keyboard(settings) = data.settings else {
        return;
    };
    lighting::show_saved_lighting(
        ui,
        body_rect(content),
        data,
        settings,
        brightness,
        effect,
        effects,
    );
}

pub(crate) fn show_saved_overview(
    ui: &mut Ui,
    content: Rect,
    data: &PageData<'_>,
    game_mode: razinux_core::workspace::SavedGameMode,
) -> Vec<PageAction> {
    let DeviceSettings::Keyboard(settings) = data.settings else {
        return vec![];
    };
    overview::show_saved(ui, body_rect(content), data, settings, game_mode)
}

pub(crate) use keys::{SavedAnalogOptions, SavedKeysOptions, SavedStageView};

mod rapid_trigger;
mod snap_tap;

#[cfg(feature = "keyboard-onboard-key-write-lab")]
pub(crate) use keys::TapOptions;
#[allow(clippy::too_many_arguments)] // A diagram combines data, selection, markers and input mode.
fn keyboard_at(
    ui: &Ui,
    bounds: Rect,
    id: Id,
    data: &PageData<'_>,
    settings: &KeyboardSettings,
    selected: &BTreeSet<String>,
    remapped: &BTreeSet<String>,
    lit: bool,
    interactive: bool,
) -> Option<(diagram::KeyboardLayout, Vec<(String, egui::Response)>)> {
    match diagram::layout(&data.device.limits.keys, bounds) {
        Ok(layout) => {
            let colours = configured_colours(data.device, &settings.lighting.layers);
            let responses = w::keyboard_diagram(
                ui,
                id,
                &layout,
                &w::KeyboardVisual {
                    colours: lit.then_some(&colours),
                    selected,
                    show_selection_outline: !lit || selected.len() != layout.keys.len(),
                    remapped,
                    interactive: interactive && data.interactive,
                },
            );
            Some((layout, responses))
        }
        Err(_) => {
            paragraph(
                ui,
                id.with("no-layout"),
                bounds,
                "No valid key layout reported.",
            );
            None
        }
    }
}
mod keys;
mod lighting;
mod overview;

mod layer_form;
