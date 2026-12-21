use super::*;
use crate::ui::icons::Icon;
use razinux_core::{
    synapse4::{saved_keyboard_name, saved_keyboard_usage},
    workspace::{
        AnalogKeyboardModel, MacroBindingPlayback, SavedKeyActuation, SavedKeyRapidTriggerEdit,
        SavedKeyboardAction, SavedKeyboardLayer, SavedSnapTap, SavedStageChange, SavedStageEdit,
    },
};
use std::collections::BTreeMap;

mod chord_editor;
mod macro_editor;
pub(crate) use chord_editor::SavedChordEditor;
pub(crate) use macro_editor::SavedMacroEditor;

#[cfg(feature = "keyboard-onboard-key-write-lab")]
pub(crate) type TapOptions = [BTreeMap<String, Vec<Assignment>>; 2];

type SavedStageLayers = [BTreeMap<String, [Option<SavedStageView>; 2]>; 2];

pub(crate) struct SavedKeysOptions {
    pub inputs: BTreeSet<String>,
    pub summaries: [BTreeMap<String, String>; 2],
    pub analog: Option<SavedAnalogOptions>,
    pub digital: Option<[BTreeMap<String, SavedKeyboardAction>; 2]>,
}

pub(crate) struct SavedAnalogOptions {
    pub family: AnalogKeyboardModel,
    pub layers: SavedStageLayers,
    pub keys: Vec<SavedKeyActuation>,
    pub continuous_rapid_trigger: bool,
    pub snap_tap: Option<SavedSnapTap>,
}

pub(crate) struct SavedStageView {
    pub action: SavedKeyboardAction,
    pub summary: String,
    pub remove_deeper: Option<SavedStageEdit>,
    pub restore_default: Option<SavedStageEdit>,
}

#[derive(Clone, Copy)]
pub(super) enum KeyScope<'a> {
    Device,
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    Observed(&'a TapOptions),
    Saved(&'a SavedKeysOptions),
}

impl<'a> KeyScope<'a> {
    fn is_device(self) -> bool {
        matches!(self, Self::Device)
    }

    fn is_saved(self) -> bool {
        matches!(self, Self::Saved(_))
    }

    fn has_actuation_controls(self) -> bool {
        matches!(self, Self::Saved(options) if options.analog.is_some())
    }

    fn digital(self) -> Option<&'a [BTreeMap<String, SavedKeyboardAction>; 2]> {
        match self {
            Self::Saved(options) => options.digital.as_ref(),
            _ => None,
        }
    }

    fn summary(self, layer: usize, input: &str) -> Option<String> {
        match self {
            Self::Saved(options) => options.summaries[layer].get(input).cloned(),
            _ => None,
        }
    }

    fn reset(self, layer: usize, input: &str, label: &str) -> Option<(String, PageAction)> {
        match self {
            Self::Saved(options) if options.analog.is_some() => {
                let view = options.analog.as_ref()?.layers.get(layer)?.get(input)?[1].as_ref()?;
                let edit = view.remove_deeper.clone()?;
                Some((
                    format!("Remove Stage 2 assignment for {label}"),
                    PageAction::SavedKeyboardStage(edit),
                ))
            }
            #[cfg(feature = "keyboard-onboard-key-write-lab")]
            Self::Observed(options)
                if !options[layer].get(input).is_some_and(|choices| {
                    choices.contains(&Assignment::Key(input.to_owned()))
                }) =>
            {
                None
            }
            _ => Some((
                format!("Reset {label}"),
                PageAction::Keyboard(KeyboardEdit::Reset {
                    layer,
                    key: input.into(),
                }),
            )),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Key,
    Macro,
    Media,
    Layer,
    Off,
    Other,
}
fn kind(value: &Assignment) -> Kind {
    match value {
        Assignment::Key(_) => Kind::Key,
        Assignment::Macro(_) => Kind::Macro,
        Assignment::Media(_) => Kind::Media,
        Assignment::HoldLayer => Kind::Layer,
        Assignment::Disabled => Kind::Off,
        _ => Kind::Other,
    }
}
fn name(value: &Assignment, data: &PageData<'_>) -> String {
    match value {
        Assignment::Key(code) => data
            .device
            .limits
            .keys
            .iter()
            .find(|k| k.code == *code)
            .map_or_else(|| code.clone(), |k| k.name.clone()),
        Assignment::Macro(id) => format!(
            "Macro: {}",
            data.macros
                .iter()
                .find(|m| m.id == *id)
                .map_or("Unavailable", |m| m.name.as_str())
        ),
        Assignment::Media(key) => format!("Media: {}", key.label()),
        Assignment::HoldLayer => "Fn layer".into(),
        Assignment::Disabled => "Disabled".into(),
        Assignment::CycleStage => "Cycle sensitivity stage".into(),
        Assignment::Mouse(action) => format!("Mouse: {action:?}"),
    }
}
fn key_choices(data: &PageData<'_>) -> Vec<Assignment> {
    data.device
        .limits
        .keys
        .iter()
        .map(|k| Assignment::Key(k.code.clone()))
        .collect()
}
fn media_choices() -> Vec<Assignment> {
    [
        MediaKey::PlayPause,
        MediaKey::Next,
        MediaKey::Previous,
        MediaKey::VolumeUp,
        MediaKey::VolumeDown,
        MediaKey::Mute,
    ]
    .map(Assignment::Media)
    .into()
}
fn choose_unassigned_stage_output(
    ui: &mut Ui,
    bounds: Rect,
    id: Id,
    data: &PageData<'_>,
    caption: &str,
    resting: &str,
    details: Option<&str>,
) -> Option<SavedKeyboardAction> {
    let mut choices = vec![
        (None, resting),
        (Some(SavedKeyboardAction::Disabled), "Disabled"),
    ];
    choices.extend(data.device.limits.keys.iter().filter_map(|key| {
        let usage = key.code.parse().ok()?;
        saved_keyboard_name(usage)?;
        let action = SavedKeyboardAction::Key {
            usage,
            modifiers: Vec::new(),
            repeat_per_second: None,
        };
        Some((Some(action), key.name.as_str()))
    }));
    let mut output = None;
    scope(ui, bounds, id, |ui| {
        ui.add_enabled_ui(data.interactive, |ui| {
            let response = w::dropdown(
                ui,
                id.with("choice"),
                caption,
                &mut output,
                &choices,
                bounds.width(),
            );
            if let Some(details) = details {
                w::describe(ui, &response, details);
                response.on_hover_text(details);
            }
        });
    });
    output
}

fn show_saved_stages(
    ui: &mut Ui,
    bounds: Rect,
    id: Id,
    key: &razinux_core::device::KeyDefinition,
    data: &PageData<'_>,
    layer: usize,
    analog: &SavedAnalogOptions,
) -> Vec<PageAction> {
    let mut actions = Vec::new();
    let stages = analog.layers[layer].get(&key.code);
    let layer = [SavedKeyboardLayer::Base, SavedKeyboardLayer::Second][layer];
    let Some(input) = key.code.parse::<u8>().ok().and_then(saved_keyboard_name) else {
        return actions;
    };
    let layout = ["Stage 1", "Stage 2"];
    let width = (bounds.width() - m::CARD_GAP) / 2.;
    for (stage, caption) in layout.into_iter().enumerate() {
        let x = bounds.left() + stage as f32 * (width + m::CARD_GAP);
        hint(
            ui,
            id.with(("stage-label", stage)),
            Pos2::new(x, bounds.top() + k::KEY_ASSIGN_Y),
            caption,
        );
        let pos = Pos2::new(x, bounds.top() + k::KEY_ASSIGN_CONTROL_Y);
        if let Some(control) =
            SavedStageEdit::actuation_control_for(analog.family, &analog.keys, input, layer, stage)
        {
            let top = pos.y + theme::CONTROL_HEIGHT + m::CARD_GAP;
            hint(
                ui,
                id.with(("actuation-label", stage)),
                Pos2::new(x, top),
                "Actuation",
            );
            let field = Rect::from_min_size(
                Pos2::new(x, top + k::KEY_ASSIGN_CONTROL_Y - k::KEY_ASSIGN_Y),
                Vec2::new(width, theme::CONTROL_HEIGHT),
            );
            let mut points = (control.min..=control.max).collect::<Vec<_>>();
            if !points.contains(&control.tenths) {
                points.push(control.tenths);
                points.sort_unstable();
            }
            let names = points
                .iter()
                .map(|&point| {
                    let display = analog.family.actuation_display_tenths(point);
                    let value = format!("{}.{} mm", display / 10, display % 10);
                    if control.clears_deeper_at(point) {
                        format!("{value} · Clears Stage 2")
                    } else {
                        value
                    }
                })
                .collect::<Vec<_>>();
            let options = points
                .into_iter()
                .zip(names.iter().map(String::as_str))
                .collect::<Vec<_>>();
            let label = format!("{caption} actuation");
            let mut selected = control.tenths;
            let changed = scope(ui, field, id.with(("actuation-scope", stage)), |ui| {
                ui.add_enabled_ui(data.interactive, |ui| {
                    w::dropdown(
                        ui,
                        id.with(("actuation", stage)),
                        &label,
                        &mut selected,
                        &options,
                        width,
                    )
                })
                .inner
                .changed()
            });
            if changed
                && let Some(edit) = SavedStageEdit::set_actuation_for(
                    analog.family,
                    &analog.keys,
                    input,
                    layer,
                    stage,
                    selected,
                )
            {
                actions.push(PageAction::SavedKeyboardStage(edit));
            }
        }
        let Some(view) = stages.and_then(|slots| slots[stage].as_ref()) else {
            let field = Rect::from_min_size(pos, Vec2::new(width, theme::CONTROL_HEIGHT));
            if stage == 0 && SavedStageEdit::can_assign_first(&analog.keys, input, layer) {
                if let Some(output) = choose_unassigned_stage_output(
                    ui,
                    field,
                    id.with("first-stage"),
                    data,
                    caption,
                    "Default",
                    None,
                ) && let Some(edit) =
                    SavedStageEdit::assign_first(&analog.keys, input, layer, output)
                {
                    actions.push(PageAction::SavedKeyboardStage(edit));
                }
            } else if stage == 1
                && let Some(effects) = SavedStageEdit::deeper_assignment_effects_for(
                    analog.family,
                    &analog.keys,
                    input,
                    layer,
                )
            {
                let details = match (effects.clears_rapid_trigger, effects.adds_other_layer) {
                    (true, true) => {
                        Some("Adds Stage 2 to both layers and clears Rapid Trigger on this layer.")
                    }
                    (true, false) => Some("Clears Rapid Trigger on this layer."),
                    (false, true) => Some("Adds Stage 2 to both layers."),
                    (false, false) => None,
                };
                if let Some(output) = choose_unassigned_stage_output(
                    ui,
                    field,
                    id.with("deeper-stage"),
                    data,
                    caption,
                    "Nothing",
                    details,
                ) && let Some(edit) = SavedStageEdit::assign_deeper_for(
                    analog.family,
                    &analog.keys,
                    input,
                    layer,
                    output,
                ) {
                    actions.push(PageAction::SavedKeyboardStage(edit));
                }
            } else {
                hint(
                    ui,
                    id.with(("unavailable-stage", stage)),
                    pos,
                    "Not mapped yet",
                );
            }
            continue;
        };
        let key_output = |usage| {
            let (modifiers, repeat_per_second) = match &view.action {
                SavedKeyboardAction::Key {
                    modifiers,
                    repeat_per_second,
                    ..
                } => (modifiers.clone(), *repeat_per_second),
                _ => (Vec::new(), None),
            };
            SavedKeyboardAction::Key {
                usage,
                modifiers,
                repeat_per_second,
            }
        };
        let edit = |action| {
            PageAction::SavedKeyboardStage(SavedStageEdit {
                input_id: input.into(),
                layer,
                stage,
                expected: Some(view.action.clone()),
                change: SavedStageChange::Assign(action),
            })
        };
        if stage == 0 {
            let mut types = vec![(Some(Kind::Key), "Key"), (Some(Kind::Off), "Off")];
            if let Some(reset) = &view.restore_default {
                let label = if reset.resets_both_layers() {
                    "Default (both layers)"
                } else {
                    "Default"
                };
                types.push((None, label));
            }
            let mut selected = Some(match view.action {
                SavedKeyboardAction::Key { .. } => Kind::Key,
                SavedKeyboardAction::Disabled => Kind::Off,
                SavedKeyboardAction::Macro { .. } => {
                    types.insert(1, (Some(Kind::Macro), "Macro"));
                    Kind::Macro
                }
            });
            hint(
                ui,
                id.with("stage-type-label"),
                bounds.min + Vec2::new(s::ZERO, k::KEY_TYPE_Y),
                "Type",
            );
            let type_rect = Rect::from_min_size(
                bounds.min + Vec2::new(s::ZERO, k::KEY_TYPE_CONTROL_Y),
                Vec2::new(bounds.width(), theme::CONTROL_HEIGHT),
            );
            if scope(ui, type_rect, id.with("stage-type-scope"), |ui| {
                ui.add_enabled_ui(data.interactive, |ui| {
                    w::segmented(ui, id.with("stage-type"), &mut selected, &types)
                })
                .inner
            })
            .changed()
            {
                let selected = match selected {
                    Some(Kind::Key) => saved_keyboard_usage(input).map(key_output),
                    Some(Kind::Off) => Some(SavedKeyboardAction::Disabled),
                    None => {
                        actions.extend(
                            view.restore_default
                                .clone()
                                .map(PageAction::SavedKeyboardStage),
                        );
                        None
                    }
                    _ => None,
                };
                if let Some(action) = selected {
                    actions.push(edit(action));
                }
            }
        }
        let mut choices = vec![(view.action.clone(), view.summary.as_str())];
        choices.extend(data.device.limits.keys.iter().filter_map(|choice| {
            let usage = choice.code.parse::<u8>().ok()?;
            saved_keyboard_name(usage)?;
            let output = key_output(usage);
            (output != view.action).then_some((output, choice.name.as_str()))
        }));
        if view.action != SavedKeyboardAction::Disabled {
            choices.push((SavedKeyboardAction::Disabled, "Disabled"));
        }
        let mut value = view.action.clone();
        let field = Rect::from_min_size(pos, Vec2::new(width, theme::CONTROL_HEIGHT));
        if scope(ui, field, id.with(("stage-scope", stage)), |ui| {
            ui.add_enabled_ui(data.interactive, |ui| {
                w::dropdown(
                    ui,
                    id.with(("stage-output", stage)),
                    caption,
                    &mut value,
                    &choices,
                    width,
                )
            })
            .inner
        })
        .changed()
        {
            actions.push(edit(value));
        }
    }
    actions
}

pub(super) fn show(
    ui: &mut Ui,
    rect: Rect,
    data: &PageData<'_>,
    settings: &KeyboardSettings,
    state: &mut PageState,
    mode: KeyScope<'_>,
) -> Vec<PageAction> {
    let d = data.device;
    let id = Id::unique(("keyboard-key-editor", d.id));
    let mut actions = vec![];
    let mut choices = vec![(0, "Base layer")];
    if d.level(Capability::FnLayer) != CapLevel::Absent {
        choices.push((1, "Fn layer"))
    } else {
        state.layer = 0;
    }
    let width = w::segmented_width(ui, &choices.iter().map(|(_, n)| *n).collect::<Vec<_>>());
    let tab = Rect::from_min_size(
        Pos2::new(rect.right() - width, rect.top() + m::CARD_PADDING),
        Vec2::new(width, theme::CONTROL_HEIGHT),
    );
    if let KeyScope::Saved(options) = mode
        && let Some(analog) = &options.analog
        && analog.family.supports_continuous_rapid_trigger()
    {
        let label = "Continuous Rapid Trigger";
        let width = m::TOGGLE_WIDTH
            + s::BRAND_GAP
            + w::galley(ui, label, FontRole::BodyStrong, theme::TEXT)
                .size()
                .x;
        let field = Rect::from_min_size(
            Pos2::new(tab.left() - theme::GAP - width, tab.top()),
            Vec2::new(width, theme::CONTROL_HEIGHT),
        );
        let mut enabled = analog.continuous_rapid_trigger;
        let changed = scope(ui, field, id.with("continuous-rapid-trigger"), |ui| {
            ui.add_enabled_ui(data.interactive, |ui| {
                w::toggle(ui, id.with("rapid-trigger-switch"), label, &mut enabled)
            })
            .inner
            .changed()
        });
        if changed {
            actions.push(PageAction::SavedContinuousRapidTrigger(enabled));
        }
    }
    let layer_changed = scope(ui, tab, id.with("tabs"), |ui| {
        w::segmented(
            ui,
            Id::unique(("key-layer", d.id)),
            &mut state.layer,
            &choices,
        )
    })
    .changed();
    if layer_changed {
        state.rapid_trigger_targets.clear();
    }
    let cap = if state.layer == 1 {
        Capability::FnLayer
    } else {
        Capability::Keys
    };
    if mode.is_device() && !mapped(d, cap) {
        return super::super::device::not_mapped(
            ui,
            rect,
            data,
            if state.layer == 1 { "Fn layer" } else { "Keys" },
            cap,
        );
    }
    header(
        ui,
        rect,
        id,
        "Keys",
        "Select a key to change what it does. A dot marks remapped keys.",
        !d.connected,
    );

    if state
        .selected_key
        .as_ref()
        .is_none_or(|code| !d.limits.keys.iter().any(|k| &k.code == code))
    {
        state.selected_key = settings.keymap[state.layer]
            .first()
            .map(|r| r.key.clone())
            .or_else(|| d.limits.keys.first().map(|k| k.code.clone()));
    }
    let stage = Rect::from_min_size(
        rect.min + Vec2::new(s::ZERO, p::HEADER_HEIGHT),
        Vec2::new(rect.width(), m::KEYBOARD_STAGE_HEIGHT),
    );
    w::stage_at(ui, stage, theme::RADIUS_STAGE, theme::BASE);
    let saved_analog = match mode {
        KeyScope::Saved(options) => options.analog.as_ref(),
        _ => None,
    };
    let analog = saved_analog.filter(|_| state.saved_keys_panel == SavedKeysPanel::RapidTrigger);
    let snap_tap_open = saved_analog.is_some() && state.saved_keys_panel == SavedKeysPanel::SnapTap;
    let layer = if state.layer == 0 {
        SavedKeyboardLayer::Base
    } else {
        SavedKeyboardLayer::Second
    };
    let mut selected: BTreeSet<_> = state.selected_key.iter().cloned().collect();
    if let Some(analog) = saved_analog.filter(|_| snap_tap_open) {
        let pair = analog.snap_tap.clone().unwrap_or_default();
        selected = [&pair.first_key, &pair.second_key]
            .into_iter()
            .filter_map(|input| saved_keyboard_usage(input))
            .map(|usage| usage.to_string())
            .collect();
    }
    if analog.is_some() {
        selected.extend(state.rapid_trigger_targets.iter().cloned());
    }
    let remapped = settings.keymap[state.layer]
        .iter()
        .map(|r| r.key.clone())
        .collect();
    if let Some((_, responses)) = keyboard_at(
        ui,
        Rect::from_center_size(stage.center(), k::EDITOR_ART.into()),
        Id::unique(("keyboard-keys", d.id)),
        data,
        settings,
        &selected,
        &remapped,
        false,
        true,
    ) {
        for (key, response) in responses {
            if response.clicked() && !snap_tap_open {
                if let Some(analog) = analog
                    && ui.input(|input| input.modifiers.command)
                {
                    if state.selected_key.as_deref() != Some(key.as_str())
                        && key
                            .parse::<u8>()
                            .ok()
                            .and_then(saved_keyboard_name)
                            .is_some_and(|input| {
                                SavedKeyRapidTriggerEdit::can_edit_for(
                                    analog.family,
                                    &analog.keys,
                                    input,
                                    layer,
                                )
                            })
                    {
                        if let Some(at) = state
                            .rapid_trigger_targets
                            .iter()
                            .position(|target| target == &key)
                        {
                            state.rapid_trigger_targets.remove(at);
                        } else {
                            state.rapid_trigger_targets.push(key);
                        }
                    }
                } else {
                    state.selected_key = Some(key);
                    state.rapid_trigger_targets.clear();
                }
            }
        }
    }
    let top = stage.bottom() + theme::GAP;
    let card_height = if mode.has_actuation_controls() {
        k::KEY_CARD_HEIGHT + theme::CONTROL_HEIGHT + m::CARD_PADDING
    } else {
        k::KEY_CARD_HEIGHT
    };
    let card = Rect::from_min_size(
        Pos2::new(rect.left(), top),
        Vec2::new(k::RIGHT_CARD, card_height),
    );
    panel(ui, card);
    let inner = card.shrink(m::CARD_PADDING);
    if let Some(key) = state
        .selected_key
        .as_ref()
        .and_then(|code| d.limits.keys.iter().find(|k| &k.code == code))
    {
        let remap = settings.keymap[state.layer]
            .iter()
            .find(|r| r.key == key.code);
        let tap = remap.map_or_else(|| Assignment::Key(key.code.clone()), |r| r.on_tap.clone());
        let hold = remap.and_then(|r| r.on_hold.clone());
        if !snap_tap_open {
            label(
                ui,
                id.with("selected-key"),
                inner.min,
                &key.name,
                FontRole::SectionHeading,
            );
        }
        if let KeyScope::Saved(options) = mode
            && let Some(analog) = &options.analog
        {
            let choices = [
                (SavedKeysPanel::Assignments, "Assignments"),
                (SavedKeysPanel::RapidTrigger, "Rapid Trigger"),
                (SavedKeysPanel::SnapTap, "Key priority"),
            ];
            let width = w::segmented_width(ui, &choices.map(|(_, label)| label));
            let bounds = Rect::from_min_size(
                Pos2::new(inner.right() - width, inner.top()),
                Vec2::new(width, theme::CONTROL_HEIGHT),
            );
            if scope(ui, bounds, id.with("saved-key-panels"), |ui| {
                ui.add_enabled_ui(data.interactive, |ui| {
                    w::segmented(ui, id.with("panels"), &mut state.saved_keys_panel, &choices)
                })
                .inner
                .changed()
            }) {
                state.rapid_trigger_targets.clear();
            }
            match state.saved_keys_panel {
                SavedKeysPanel::Assignments => actions.extend(show_saved_stages(
                    ui,
                    inner,
                    id,
                    key,
                    data,
                    state.layer,
                    analog,
                )),
                SavedKeysPanel::RapidTrigger => {
                    let input = key.code.parse::<u8>().ok().and_then(saved_keyboard_name);
                    actions.extend(super::rapid_trigger::show(
                        ui,
                        inner,
                        id,
                        input,
                        state,
                        analog,
                        data.interactive,
                    ));
                }
                SavedKeysPanel::SnapTap => actions.extend(super::snap_tap::show(
                    ui,
                    inner,
                    id,
                    analog.snap_tap.as_ref(),
                    &d.limits.keys,
                    data.interactive,
                )),
            }
        } else {
            let badge_width = w::galley(ui, "Selected key", FontRole::Badge, theme::TEXT)
                .size()
                .x
                + m::BADGE_PAD_X * 2.;
            w::badge_at(
                ui,
                id.with("selected"),
                Pos2::new(inner.right() - badge_width, inner.top()),
                "Selected key",
                w::BadgeKind::Accent,
            );
            hint(
                ui,
                id.with("type-label"),
                inner.min + Vec2::new(s::ZERO, k::KEY_TYPE_Y),
                "Type",
            );
            let editable = match mode {
                KeyScope::Device => true,
                #[cfg(feature = "keyboard-onboard-key-write-lab")]
                KeyScope::Observed(options) => options[state.layer].contains_key(&key.code),
                KeyScope::Saved(options) => options.inputs.contains(&key.code),
            };
            let digital = mode.digital().filter(|_| editable);
            let digital_action = digital.and_then(|rows| rows[state.layer].get(&key.code));
            let can_edit_macro = digital.is_some() && !data.macros.is_empty();
            let mut types = vec![(Kind::Key, "Key")];
            if mode.is_device() {
                if mapped(d, Capability::Macros) && !data.macros.is_empty() {
                    types.push((Kind::Macro, "Macro"));
                }
                types.push((Kind::Media, "Media"));
                if mapped(d, Capability::FnLayer) {
                    types.push((Kind::Layer, "Layer"));
                }
            }
            if can_edit_macro || mode.is_saved() && matches!(tap, Assignment::Macro(_)) {
                types.push((Kind::Macro, "Macro"));
            }
            if mode.is_device() || mode.is_saved() {
                types.push((Kind::Off, "Off"));
            }
            let mut selected = kind(&tap);
            let r = Rect::from_min_size(
                inner.min + Vec2::new(s::ZERO, k::KEY_TYPE_CONTROL_Y),
                Vec2::new(inner.width(), theme::CONTROL_HEIGHT),
            );
            let type_changed = if editable {
                scope(ui, r, id.with("type-scope"), |ui| {
                    ui.add_enabled_ui(
                        mode.is_device() || mode.is_saved() && data.interactive,
                        |ui| {
                            w::segmented(ui, Id::unique(("key-type", d.id)), &mut selected, &types)
                        },
                    )
                    .inner
                    .changed()
                })
            } else {
                hint(ui, id.with("unmapped-key"), r.min, "Not mapped yet");
                false
            };
            if type_changed && selected == Kind::Macro && can_edit_macro {
                state.saved_macro_editor =
                    SavedMacroEditor::new(state.layer, &key.code, &tap, None, data.macros);
            } else if type_changed {
                let value = match selected {
                    Kind::Key => Assignment::Key(key.code.clone()),
                    Kind::Macro if mode.is_device() => Assignment::Macro(data.macros[0].id),
                    Kind::Macro => tap.clone(),
                    Kind::Media => Assignment::Media(MediaKey::PlayPause),
                    Kind::Layer => Assignment::HoldLayer,
                    Kind::Off => Assignment::Disabled,
                    Kind::Other => tap.clone(),
                };
                actions.push(PageAction::Keyboard(KeyboardEdit::Remap {
                    layer: state.layer,
                    key: key.code.clone(),
                    tap: value,
                    hold: if selected == Kind::Off {
                        None
                    } else {
                        hold.clone()
                    },
                }));
            }
            let width = (inner.width() - m::CARD_GAP) / 2.;
            let tap_r = Rect::from_min_size(
                inner.min + Vec2::new(s::ZERO, k::KEY_ASSIGN_CONTROL_Y),
                Vec2::new(width, theme::CONTROL_HEIGHT),
            );
            let hold_r = tap_r.translate(Vec2::new(width + m::CARD_GAP, s::ZERO));
            hint(
                ui,
                id.with("tap-label"),
                inner.min + Vec2::new(s::ZERO, k::KEY_ASSIGN_Y),
                "When tapped",
            );
            hint(
                ui,
                id.with("hold-label"),
                Pos2::new(hold_r.left(), inner.top() + k::KEY_ASSIGN_Y),
                "When held",
            );
            let mut available = match mode {
                #[cfg(feature = "keyboard-onboard-key-write-lab")]
                KeyScope::Observed(options) => options[state.layer]
                    .get(&key.code)
                    .cloned()
                    .unwrap_or_default(),
                KeyScope::Saved(options) => match kind(&tap) {
                    Kind::Key => d
                        .limits
                        .keys
                        .iter()
                        .filter(|key| options.inputs.contains(&key.code))
                        .map(|key| Assignment::Key(key.code.clone()))
                        .collect(),
                    Kind::Off => vec![Assignment::Disabled],
                    _ => vec![],
                },
                KeyScope::Device => match kind(&tap) {
                    Kind::Key => key_choices(data),
                    Kind::Macro => {
                        if mapped(d, Capability::Macros) {
                            data.macros
                                .iter()
                                .map(|m| Assignment::Macro(m.id))
                                .collect()
                        } else {
                            vec![]
                        }
                    }
                    Kind::Media => media_choices(),
                    Kind::Layer => vec![Assignment::HoldLayer],
                    Kind::Off => vec![Assignment::Disabled],
                    Kind::Other => vec![],
                },
            };
            if !available.contains(&tap) {
                available.insert(0, tap.clone());
            }
            let names: Vec<_> = available
                .iter()
                .map(|v| {
                    if editable {
                        if v == &tap {
                            mode.summary(state.layer, &key.code)
                                .unwrap_or_else(|| name(v, data))
                        } else {
                            name(v, data)
                        }
                    } else {
                        "Not mapped yet".into()
                    }
                })
                .collect();
            let mut choices: Vec<_> = available
                .iter()
                .cloned()
                .map(Some)
                .zip(names.iter().map(String::as_str))
                .collect();
            if digital.is_some() && matches!(tap, Assignment::Key(_)) {
                choices.insert(0, (None, "Modifiers and repeat…"));
            }
            let mut value = Some(tap.clone());
            if digital.is_some() && matches!(tap, Assignment::Macro(_)) {
                let edit = w::button(
                    ui,
                    id.with("edit-macro"),
                    tap_r,
                    "Edit macro…",
                    w::ButtonKind::Normal,
                    data.interactive && can_edit_macro,
                );
                if edit.clicked() {
                    state.saved_macro_editor = SavedMacroEditor::new(
                        state.layer,
                        &key.code,
                        &tap,
                        match digital_action {
                            Some(SavedKeyboardAction::Macro { playback, .. }) => Some(*playback),
                            _ => None,
                        },
                        data.macros,
                    );
                }
            } else if scope(ui, tap_r, id.with("tap-scope"), |ui| {
                ui.add_enabled_ui(editable && (mode.is_device() || data.interactive), |ui| {
                    w::dropdown(
                        ui,
                        id.with("tap"),
                        "When tapped",
                        &mut value,
                        &choices,
                        width,
                    )
                })
                .inner
            })
            .changed()
            {
                if let Some(tap) = value {
                    actions.push(PageAction::Keyboard(KeyboardEdit::Remap {
                        layer: state.layer,
                        key: key.code.clone(),
                        tap,
                        hold: hold.clone(),
                    }));
                } else {
                    state.saved_chord_editor =
                        SavedChordEditor::new(state.layer, &key.code, &tap, digital_action);
                }
            }
            let mut available = vec![None];
            if mode.is_device() {
                available.extend(key_choices(data).into_iter().map(Some));
                available.extend(media_choices().into_iter().map(Some));
                if mapped(d, Capability::FnLayer) {
                    available.push(Some(Assignment::HoldLayer));
                }
                if mapped(d, Capability::Macros) {
                    available.extend(data.macros.iter().map(|m| Some(Assignment::Macro(m.id))))
                }
            }
            if !available.contains(&hold) {
                available.insert(0, hold.clone());
            }
            let names: Vec<_> = available
                .iter()
                .map(|v| {
                    v.as_ref().map_or_else(
                        || {
                            if !mode.is_device() {
                                "Not mapped yet".into()
                            } else {
                                "Nothing".into()
                            }
                        },
                        |v| name(v, data),
                    )
                })
                .collect();
            let choices: Vec<_> = available
                .iter()
                .cloned()
                .zip(names.iter().map(String::as_str))
                .collect();
            let mut value = hold.clone();
            if scope(ui, hold_r, id.with("hold-scope"), |ui| {
                ui.add_enabled_ui(mode.is_device(), |ui| {
                    w::dropdown(
                        ui,
                        id.with("hold"),
                        "When held",
                        &mut value,
                        &choices,
                        width,
                    )
                })
                .inner
            })
            .changed()
            {
                actions.push(PageAction::Keyboard(KeyboardEdit::Remap {
                    layer: state.layer,
                    key: key.code.clone(),
                    tap: tap.clone(),
                    hold: value,
                }));
            }
        }
    } else {
        hint(ui, id.with("no-key"), inner.min, "No key layout reported.");
    }
    let table = Rect::from_min_size(
        Pos2::new(card.right() + theme::GAP, top),
        Vec2::new(rect.right() - card.right() - theme::GAP, card_height),
    );
    panel(ui, table);
    let inner = Rect::from_min_max(
        table.min + Vec2::new(p::TABLE_PAD_X, m::CARD_GAP),
        table.max - Vec2::new(p::TABLE_PAD_X, p::TABLE_PAD_Y),
    );
    label(
        ui,
        id.with("table-title"),
        inner.min + Vec2::new(m::TABLE_CELL_PAD, s::ZERO),
        "Remapped keys",
        FontRole::SectionHeading,
    );
    let count = format!("{} on this layer", settings.keymap[state.layer].len());
    let g = w::galley(ui, &count, FontRole::Hint, theme::MUTED);
    w::accessible_galley(
        ui,
        id.with("count"),
        Pos2::new(inner.right() - m::TABLE_CELL_PAD - g.size().x, inner.top()),
        g,
        theme::MUTED,
    );
    let header = inner.top() + k::REMAP_TITLE_HEIGHT;
    for (text, x) in [
        ("KEY", inner.left() + m::TABLE_CELL_PAD),
        (
            "DOES",
            inner.left() + k::REMAP_KEY_COLUMN + m::TABLE_CELL_PAD,
        ),
    ] {
        w::label_at(
            ui,
            id.with(("column", text)),
            Pos2::new(x, header + (m::TABLE_HEADER - FontRole::Caps.size()) / 2.),
            text,
            FontRole::Caps,
            theme::FAINT,
        );
    }
    let list = Rect::from_min_max(Pos2::new(inner.left(), header + m::TABLE_HEADER), inner.max);
    scope(ui, list, id.with("remaps"), |ui| {
        egui::ScrollArea::vertical()
            .id_salt(id.with("scroll"))
            .show(ui, |ui| {
                let origin = ui.cursor().min;
                ui.set_min_height(settings.keymap[state.layer].len() as f32 * m::TABLE_ROW);
                for (i, remap) in settings.keymap[state.layer].iter().enumerate() {
                    let row = Rect::from_min_size(
                        origin + Vec2::new(s::ZERO, i as f32 * m::TABLE_ROW),
                        Vec2::new(list.width(), m::TABLE_ROW),
                    );
                    ui.painter().line_segment(
                        [row.left_top(), row.right_top()],
                        egui::Stroke::new(m::HAIRLINE, theme::LINE),
                    );
                    let key = d.limits.keys.iter().find(|k| k.code == remap.key);
                    let key_label = key.map_or(remap.key.as_str(), |k| {
                        if k.label.is_empty() {
                            k.name.as_str()
                        } else {
                            k.label.as_str()
                        }
                    });
                    w::key_badge(
                        ui,
                        id.with(("key", &remap.key)),
                        row.min
                            + Vec2::new(
                                m::TABLE_CELL_PAD,
                                (m::TABLE_ROW - s::KEY_HINT_HEIGHT) / 2.,
                            ),
                        key_label,
                    );
                    let description = if let Some(hold) = &remap.on_hold {
                        format!(
                            "{}, or {} while held",
                            name(&remap.on_tap, data),
                            name(hold, data)
                        )
                    } else {
                        mode.summary(state.layer, &remap.key)
                            .unwrap_or_else(|| name(&remap.on_tap, data))
                    };
                    let reset = mode.reset(state.layer, &remap.key, key_label);
                    let right_padding = if reset.is_some() {
                        k::REMAP_RESET_COLUMN
                    } else {
                        m::TABLE_CELL_PAD
                    };
                    let text = Rect::from_min_max(
                        row.min + Vec2::new(k::REMAP_KEY_COLUMN + m::TABLE_CELL_PAD, s::ZERO),
                        row.max - Vec2::new(right_padding, s::ZERO),
                    );
                    w::elided_label(
                        ui,
                        id.with(("does", &remap.key)),
                        text,
                        &description,
                        FontRole::Body,
                        theme::TEXT,
                    );
                    let button = Rect::from_center_size(
                        Pos2::new(row.right() - k::REMAP_RESET_COLUMN / 2., row.center().y),
                        Vec2::splat(m::ICON_BUTTON),
                    );
                    if let Some((label, action)) = reset
                        && (!mode.is_saved() || data.interactive)
                        && w::icon_button(
                            ui,
                            Id::unique(("reset-key", d.id, remap.key.as_str())),
                            button,
                            &label,
                            Icon::Trash,
                            m::BUTTON_PAD_X,
                        )
                        .clicked()
                    {
                        actions.push(action);
                    }
                }
            });
    });
    actions.extend(macro_editor::show(
        ui,
        id.with("saved-macro-dialog"),
        data,
        &mut state.saved_macro_editor,
    ));
    actions.extend(chord_editor::show(
        ui,
        id.with("saved-chord-dialog"),
        data.interactive,
        &mut state.saved_chord_editor,
    ));
    actions
}
