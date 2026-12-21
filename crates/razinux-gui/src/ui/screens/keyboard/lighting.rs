use super::*;
use crate::ui::icons::Icon;
pub(super) fn show_saved_lighting(
    ui: &mut Ui,
    rect: Rect,
    data: &PageData<'_>,
    settings: &KeyboardSettings,
    profile: &mut razinux_core::workspace::ImportedKeyboardProfile,
    effects: &mut super::super::lighting::SavedEffectControls,
) {
    use razinux_core::workspace::SavedBrightnessSlider;
    let id = Id::unique(("saved-keyboard-lighting", data.device.id));
    let limits = profile.saved_effect_limits();
    let (brightness, effect) = profile.lighting_mut();
    header(
        ui,
        rect,
        id,
        "Lighting",
        "Editing saved profile lighting.",
        false,
    );
    let stage = Rect::from_min_size(
        rect.min + Vec2::new(s::ZERO, p::HEADER_HEIGHT),
        Vec2::new(rect.width(), m::KEYBOARD_STAGE_HEIGHT),
    );
    w::stage_at(ui, stage, theme::RADIUS_STAGE, theme::BASE);
    let empty = BTreeSet::new();
    keyboard_at(
        ui,
        Rect::from_center_size(stage.center(), k::EDITOR_ART.into()),
        id.with("keys"),
        data,
        settings,
        &empty,
        &empty,
        false,
        false,
    );
    let top = stage.bottom() + theme::GAP;
    let right = rect.right() - k::RIGHT_CARD;
    let layers = Rect::from_min_size(
        Pos2::new(rect.left(), top),
        Vec2::new(right - rect.left() - theme::GAP, k::LAYER_CARD_HEIGHT),
    );
    not_mapped_card(ui, layers, id.with("layers"), "Layers");
    let controls = Rect::from_min_size(
        Pos2::new(right, top),
        Vec2::new(k::RIGHT_CARD, k::LAYER_CARD_HEIGHT),
    );
    panel(ui, controls);
    let inner = controls.shrink(m::CARD_PADDING);
    scope(ui, inner, id.with("saved-controls"), |ui| {
        egui::ScrollArea::vertical()
            .id_salt(id.with("scroll"))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if effect.is_some() || !limits.fixed_defaults.is_empty() {
                    effects.show_optional_dropdown(ui, id, effect, limits);
                    ui.add_space(theme::GAP);
                }
                if let Some(brightness) = brightness {
                    let (bounds, _) = ui.allocate_exact_size(
                        Vec2::new(
                            ui.available_width(),
                            super::super::lighting::saved_brightness_height(),
                        ),
                        egui::Sense::hover(),
                    );
                    super::super::lighting::saved_brightness(
                        ui,
                        id,
                        bounds,
                        SavedBrightnessSlider::SetSwitchFromLevel,
                        brightness,
                    );
                }
                ui.add_space(theme::GAP);
                hint(
                    ui,
                    id.with("preview"),
                    ui.cursor().min,
                    "SAVED SETTINGS · PREVIEW UNAVAILABLE",
                );
                ui.add_space(theme::CONTROL_HEIGHT);
            });
    });
}

pub(super) fn show(
    ui: &mut Ui,
    rect: Rect,
    data: &PageData<'_>,
    settings: &KeyboardSettings,
    state: &mut PageState,
) -> Vec<PageAction> {
    let d = data.device;
    let id = Id::unique(("keyboard-lighting", d.id));
    let mut actions = vec![];
    if !mapped(d, Capability::Lighting) {
        return super::super::device::not_mapped(ui, rect, data, "Lighting", Capability::Lighting);
    }
    header(
        ui,
        rect,
        id,
        "Lighting",
        "Stack effects in layers. Click or drag across keys to choose where a layer applies.",
        !d.connected,
    );

    let matching = Rect::from_min_size(
        Pos2::new(
            rect.right() - p::PERF_XY_WIDTH,
            rect.top() + m::CARD_PADDING,
        ),
        Vec2::new(p::PERF_XY_WIDTH, theme::CONTROL_HEIGHT),
    );
    scope(ui, matching, id.with("matching-scope"), |ui| {
        ui.add_enabled_ui(false, |ui| {
            let mut value = false;
            w::toggle(ui, id.with("matching"), "Match mouse", &mut value)
                .on_hover_text("Shared lighting links are not implemented yet.");
        })
    });
    let layers = &settings.lighting.layers;
    if state.select_newest {
        state.selected_layer = layers.last().map(|l| l.id);
        state.select_newest = false;
    }
    if state
        .selected_layer
        .is_none_or(|id| !layers.iter().any(|l| l.id == id))
    {
        state.selected_layer = layers
            .iter()
            .find(|l| l.enabled)
            .or_else(|| layers.first())
            .map(|l| l.id);
        state.stroke = None;
    }
    let selected = layers.iter().find(|l| Some(l.id) == state.selected_layer);
    let stage = Rect::from_min_size(
        rect.min + Vec2::new(s::ZERO, p::HEADER_HEIGHT),
        Vec2::new(rect.width(), m::KEYBOARD_STAGE_HEIGHT),
    );
    w::stage_at(ui, stage, theme::RADIUS_STAGE, theme::BASE);
    let empty = BTreeSet::new();
    let selection = selected.map_or(&empty, |l| &l.keys);
    if let Some((layout, responses)) = keyboard_at(
        ui,
        Rect::from_center_size(stage.center(), k::EDITOR_ART.into()),
        Id::unique(("lighting-keys", d.id)),
        data,
        settings,
        selection,
        &empty,
        true,
        selected.is_some(),
    ) && let Some(layer) = selected
        && data.interactive
    {
        let pressed = ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Primary));
        let down = ui.input(|i| i.pointer.primary_down());
        let released = ui.input(|i| i.pointer.any_released());
        let pointer = ui.input(|i| i.pointer.interact_pos());
        if pressed
            && responses.iter().any(|(_, r)| r.is_pointer_button_down_on())
            && let Some(pos) = pointer
        {
            state.stroke = diagram::SelectionStroke::begin(&layout, pos, &layer.keys);
        }
        if down
            && let Some(stroke) = &mut state.stroke
            && let Some(pos) = pointer
        {
            let crossed = stroke.sweep(&layout, pos);
            if !crossed.is_empty() {
                let mut keys = layer.keys.clone();
                for key in crossed {
                    if stroke.add {
                        keys.insert(key);
                    } else {
                        keys.remove(&key);
                    }
                }
                actions.push(PageAction::Layer(LayerEdit::Keys {
                    id: layer.id,
                    value: keys,
                }));
            }
        }
        if !released {
            for (key, response) in responses {
                if response.clicked() {
                    let mut keys = layer.keys.clone();
                    if !keys.remove(&key) {
                        keys.insert(key);
                    }
                    actions.push(PageAction::Layer(LayerEdit::Keys {
                        id: layer.id,
                        value: keys,
                    }));
                }
            }
        }
        if released || !down {
            state.stroke = None;
        }
    }
    let top = stage.bottom() + theme::GAP;
    let right = rect.right() - k::RIGHT_CARD;
    let left = Rect::from_min_size(
        Pos2::new(rect.left(), top),
        Vec2::new(right - rect.left() - theme::GAP, k::LAYER_CARD_HEIGHT),
    );
    panel(ui, left);
    let inner = left.shrink(m::CARD_PADDING);
    label(
        ui,
        id.with("layers-title"),
        inner.min
            + Vec2::new(
                s::ZERO,
                (theme::CONTROL_HEIGHT - FontRole::SectionHeading.size()) / 2.,
            ),
        "Layers",
        FontRole::SectionHeading,
    );
    let add_width = w::button_width(ui, "Add layer") + m::BUTTON_PAD_X + m::CARD_GAP;
    let add = Rect::from_min_size(
        Pos2::new(inner.right() - add_width, inner.top()),
        Vec2::new(add_width, theme::CONTROL_HEIGHT),
    );
    let can_add =
        layers.len() < d.limits.max_light_layers.min(64) && !d.limits.per_key_effects.is_empty();
    if w::labelled_icon_button(
        ui,
        Id::unique(("keyboard-add-layer", d.id)),
        add,
        "Add layer",
        Icon::Plus,
        false,
        w::ButtonKind::Normal,
        can_add,
    )
    .clicked()
    {
        actions.push(PageAction::Layer(LayerEdit::Add));
        state.select_newest = true;
    }
    let list = Rect::from_min_max(
        inner.min + Vec2::new(s::ZERO, theme::CONTROL_HEIGHT + m::CARD_GAP),
        inner.max,
    );
    if layers.is_empty() {
        hint(ui, id.with("empty"), list.min, "No lighting layers");
    }
    scope(ui, list, id.with("list"), |ui| {
        egui::ScrollArea::vertical()
            .id_salt(id.with("scroll"))
            .show(ui, |ui| {
                let origin = ui.cursor().min;
                ui.set_min_height(layers.len() as f32 * (k::LAYER_ROW + k::LAYER_GAP));
                for (index, layer) in layers.iter().enumerate() {
                    let row = Rect::from_min_size(
                        origin + Vec2::new(s::ZERO, index as f32 * (k::LAYER_ROW + k::LAYER_GAP)),
                        Vec2::new(list.width(), k::LAYER_ROW),
                    );
                    let description = if layer.keys.len() == d.limits.keys.len() {
                        "All keys".into()
                    } else if layer.keys.is_empty() {
                        "No keys".into()
                    } else {
                        let names = d
                            .limits
                            .keys
                            .iter()
                            .filter(|k| layer.keys.contains(&k.code))
                            .map(|k| {
                                if k.label.is_empty() {
                                    k.name.as_str()
                                } else {
                                    k.label.as_str()
                                }
                            })
                            .collect::<Vec<_>>();
                        if names.len() <= 4 {
                            format!("{} keys · {}", names.len(), names.join(" "))
                        } else {
                            format!("{} keys", names.len())
                        }
                    };
                    let description = if layer.effect == Effect::Reactive {
                        format!("{description} · on key press")
                    } else {
                        description
                    };
                    let response = w::layer_row(
                        ui,
                        Id::unique(("layer-row", d.id, layer.id)),
                        row,
                        &layer.name,
                        &description,
                        state.selected_layer == Some(layer.id),
                    );
                    if response.clicked() {
                        state.selected_layer = Some(layer.id);
                        state.stroke = None;
                    }
                    if response.drag_started() {
                        state.dragged_layer = Some(layer.id);
                    }
                    if response.drag_stopped() && state.dragged_layer == Some(layer.id) {
                        if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                            let target = ((pos.y - origin.y) / (k::LAYER_ROW + k::LAYER_GAP))
                                .floor()
                                .max(s::ZERO) as usize;
                            actions.push(PageAction::Layer(LayerEdit::Move {
                                id: layer.id,
                                to: target.min(layers.len() - 1),
                            }));
                        }
                        state.dragged_layer = None;
                    }
                    if response.has_focus() && data.interactive {
                        if ui.input_mut(|i| i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowUp))
                            && index > 0
                        {
                            actions.push(PageAction::Layer(LayerEdit::Move {
                                id: layer.id,
                                to: index - 1,
                            }));
                        }
                        if ui.input_mut(|i| {
                            i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowDown)
                        }) && index + 1 < layers.len()
                        {
                            actions.push(PageAction::Layer(LayerEdit::Move {
                                id: layer.id,
                                to: index + 1,
                            }));
                        }
                        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Delete))
                        {
                            actions.push(PageAction::Layer(LayerEdit::Remove(layer.id)));
                        }
                        if ui.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::D))
                            && can_add
                        {
                            actions.push(PageAction::Layer(LayerEdit::Duplicate(layer.id)));
                            state.select_newest = true;
                        }
                    }
                    response.context_menu(|ui| {
                        for (text, enabled, edit) in [
                            (
                                "Move up",
                                index > 0,
                                LayerEdit::Move {
                                    id: layer.id,
                                    to: index.saturating_sub(1),
                                },
                            ),
                            (
                                "Move down",
                                index + 1 < layers.len(),
                                LayerEdit::Move {
                                    id: layer.id,
                                    to: (index + 1).min(layers.len() - 1),
                                },
                            ),
                            ("Duplicate layer", can_add, LayerEdit::Duplicate(layer.id)),
                            ("Delete layer", true, LayerEdit::Remove(layer.id)),
                        ] {
                            if ui.add_enabled(enabled, egui::Button::new(text)).clicked() {
                                if matches!(edit, LayerEdit::Duplicate(_)) {
                                    state.select_newest = true;
                                }
                                actions.push(PageAction::Layer(edit));
                                ui.close();
                            }
                        }
                    });
                    let toggle = Rect::from_min_size(
                        Pos2::new(
                            row.right() - k::LAYER_ROW_INSET - m::TOGGLE_WIDTH,
                            row.center().y - theme::CONTROL_HEIGHT / 2.,
                        ),
                        Vec2::new(m::TOGGLE_WIDTH, theme::CONTROL_HEIGHT),
                    );
                    let mut enabled = layer.enabled;
                    if scope(ui, toggle, id.with(("toggle-scope", layer.id)), |ui| {
                        w::compact_toggle(
                            ui,
                            Id::unique(("layer-enabled", d.id, layer.id)),
                            &format!("Layer {} enabled", layer.name),
                            &mut enabled,
                        )
                    })
                    .changed()
                    {
                        actions.push(PageAction::Layer(LayerEdit::Enabled {
                            id: layer.id,
                            value: enabled,
                        }));
                    }
                }
            });
    });
    let right = Rect::from_min_size(
        Pos2::new(right, top),
        Vec2::new(k::RIGHT_CARD, k::LAYER_CARD_HEIGHT),
    );
    panel(ui, right);
    if let Some(layer) = layers.iter().find(|l| Some(l.id) == state.selected_layer) {
        actions.extend(super::layer_form::show(ui, right, data, layer, state));
    } else {
        label(
            ui,
            id.with("no-selection"),
            right.min + Vec2::splat(m::CARD_PADDING),
            "Select or add a layer",
            FontRole::SectionHeading,
        );
    }
    actions
}
