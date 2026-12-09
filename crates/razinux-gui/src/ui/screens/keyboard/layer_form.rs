use super::*;
pub(super) fn show(
    ui: &mut Ui,
    card: Rect,
    data: &PageData<'_>,
    layer: &LightLayer,
    state: &mut PageState,
) -> Vec<PageAction> {
    let id = Id::unique(("layer-form", data.device.id));
    let mut actions = vec![];
    let inside = card.shrink(m::CARD_PADDING);
    let source = (layer.id, layer.name.clone());
    if state.name_source.as_ref() != Some(&source) {
        state.name_text = layer.name.clone();
        state.name_source = Some(source);
    }
    let badge_width = w::galley(ui, "Selected layer", FontRole::Badge, theme::TEXT)
        .size()
        .x
        + m::BADGE_PAD_X * 2.;
    let name = Rect::from_min_size(
        inside.min,
        Vec2::new(inside.width() - badge_width - m::CARD_GAP, m::BADGE_HEIGHT),
    );
    let response = scope(ui, name, id.with("name-scope"), |ui| {
        ui.add(
            egui::TextEdit::singleline(&mut state.name_text)
                .hint_text("Layer name")
                .id(id.with("name"))
                .frame(egui::Frame::NONE)
                .font(FontRole::SectionHeading.id())
                .desired_width(name.width())
                .char_limit(128),
        )
    });
    if response.changed()
        && !state.name_text.trim().is_empty()
        && !state.name_text.chars().any(char::is_control)
    {
        actions.push(PageAction::Layer(LayerEdit::Name {
            id: layer.id,
            value: state.name_text.clone(),
        }));
    }
    w::badge_at(
        ui,
        id.with("selected"),
        Pos2::new(inside.right() - badge_width, inside.top()),
        "Selected layer",
        w::BadgeKind::Accent,
    );
    let form = Rect::from_min_max(
        inside.min + Vec2::new(s::ZERO, m::BADGE_HEIGHT + m::CARD_GAP),
        inside.max,
    );
    scope(ui, form, id.with("fields"), |ui| {
        egui::ScrollArea::vertical()
            .id_salt(id.with("scroll"))
            .show(ui, |ui| {
                let origin = ui.cursor().min;
                let offset = k::EDITOR_EFFECT_Y - (m::BADGE_HEIGHT + m::CARD_GAP);
                let direction = layer.effect == Effect::Wave;
                let direction_names: Vec<_> = data
                    .device
                    .limits
                    .layer_directions
                    .iter()
                    .map(|d| match d {
                        Direction::Left => "Left",
                        Direction::Right => "Right",
                        Direction::Up => "Up",
                        Direction::Down => "Down",
                    })
                    .collect();
                let dirwidth = if direction {
                    w::segmented_width(ui, &direction_names)
                } else {
                    s::ZERO
                };
                let effect_width = form.width()
                    - if direction {
                        dirwidth + m::CARD_GAP
                    } else {
                        s::ZERO
                    };
                hint(
                    ui,
                    id.with("effect-label"),
                    origin + Vec2::new(s::ZERO, offset),
                    "Effect",
                );
                let names: Vec<_> = data
                    .device
                    .limits
                    .per_key_effects
                    .iter()
                    .map(|e| super::super::home::effect_label(*e))
                    .collect();
                let choices: Vec<_> = data
                    .device
                    .limits
                    .per_key_effects
                    .iter()
                    .copied()
                    .zip(names.iter().copied())
                    .collect();
                let mut effect = layer.effect;
                let r = Rect::from_min_size(
                    origin
                        + Vec2::new(
                            s::ZERO,
                            k::EDITOR_SELECT_Y - (m::BADGE_HEIGHT + m::CARD_GAP),
                        ),
                    Vec2::new(effect_width, theme::CONTROL_HEIGHT),
                );
                if scope(ui, r, id.with("effect-scope"), |ui| {
                    w::dropdown(
                        ui,
                        id.with("effect"),
                        "Effect",
                        &mut effect,
                        &choices,
                        r.width(),
                    )
                })
                .changed()
                {
                    actions.push(PageAction::Layer(LayerEdit::Effect {
                        id: layer.id,
                        value: effect,
                    }));
                }
                if direction {
                    let x = origin.x + effect_width + m::CARD_GAP;
                    hint(
                        ui,
                        id.with("direction-label"),
                        Pos2::new(x, origin.y + offset),
                        "Direction",
                    );
                    let r = Rect::from_min_size(
                        Pos2::new(x, r.top()),
                        Vec2::new(dirwidth, theme::CONTROL_HEIGHT),
                    );
                    let choices: Vec<_> = data
                        .device
                        .limits
                        .layer_directions
                        .iter()
                        .copied()
                        .zip(direction_names.iter().copied())
                        .collect();
                    let mut value = layer.direction;
                    if scope(ui, r, id.with("direction-scope"), |ui| {
                        w::segmented(ui, id.with("direction"), &mut value, &choices)
                    })
                    .changed()
                    {
                        actions.push(PageAction::Layer(LayerEdit::Direction {
                            id: layer.id,
                            value,
                        }));
                    }
                }
                let fields = super::super::mouse_edit::effect_fields(layer.effect);
                let mut y = origin.y + k::EDITOR_FIELD_Y - (m::BADGE_HEIGHT + m::CARD_GAP);
                if fields.colour {
                    hint(
                        ui,
                        id.with("colour-label"),
                        Pos2::new(origin.x, y),
                        "Colour",
                    );
                    let top = y + k::COLOUR_GAP;
                    for (i, color) in theme::LIGHTING_SWATCHES.iter().enumerate() {
                        let r = Rect::from_min_size(
                            Pos2::new(
                                origin.x + i as f32 * (m::SWATCH_SIZE + p::LIGHTING_EFFECT_GAP),
                                top,
                            ),
                            Vec2::splat(m::SWATCH_SIZE),
                        );
                        let rgb = [color.r(), color.g(), color.b()];
                        if scope(ui, r, id.with(("swatch-scope", i)), |ui| {
                            w::swatch(ui, id.with(("swatch", i)), *color, rgb == layer.color)
                        })
                        .clicked()
                        {
                            actions.push(PageAction::Layer(LayerEdit::Colour {
                                id: layer.id,
                                value: rgb,
                            }));
                        }
                    }
                    let source = (layer.id, layer.color);
                    if state.hex_source.as_ref() != Some(&source) {
                        state.hex = format!(
                            "{:02X}{:02X}{:02X}",
                            layer.color[0], layer.color[1], layer.color[2]
                        );
                        state.hex_source = Some(source);
                    }
                    let r = Rect::from_min_size(
                        Pos2::new(origin.x + form.width() - p::HEX_WIDTH, top),
                        Vec2::new(p::HEX_WIDTH, theme::CONTROL_HEIGHT),
                    );
                    if scope(ui, r, id.with("hex-scope"), |ui| {
                        w::hex_field(ui, id.with("hex"), &mut state.hex, p::HEX_WIDTH)
                    })
                    .changed()
                        && let Some(value) = w::parse_hex_rgb(&state.hex)
                    {
                        actions.push(PageAction::Layer(LayerEdit::Colour {
                            id: layer.id,
                            value,
                        }));
                    }
                    y += k::EDITOR_FIELD_STEP;
                }
                if fields.period {
                    if let Some(value) = field(
                        ui,
                        Pos2::new(origin.x, y),
                        form.width(),
                        id.with("speed"),
                        "Speed",
                        layer.speed_pct,
                    ) {
                        actions.push(PageAction::Layer(LayerEdit::Speed {
                            id: layer.id,
                            value,
                        }));
                    }
                    y += k::EDITOR_FIELD_STEP;
                }
                if layer.effect != Effect::Off {
                    if let Some(value) = field(
                        ui,
                        Pos2::new(origin.x, y),
                        form.width(),
                        id.with("brightness"),
                        "Brightness",
                        layer.brightness_pct,
                    ) {
                        actions.push(PageAction::Layer(LayerEdit::Brightness {
                            id: layer.id,
                            value,
                        }));
                    }
                    y += k::EDITOR_FIELD_STEP;
                }
                ui.set_min_height(
                    (y - origin.y - k::EDITOR_FIELD_STEP
                        + k::FIELD_SLIDER_GAP
                        + theme::CONTROL_HEIGHT)
                        .max(s::ZERO),
                );
            });
    });
    actions
}
fn field(ui: &mut Ui, pos: Pos2, width: f32, id: Id, text: &str, value: u8) -> Option<u8> {
    hint(ui, id.with("label"), pos, text);
    let r = Rect::from_min_size(
        pos + Vec2::new(s::ZERO, k::FIELD_SLIDER_GAP),
        Vec2::new(width, theme::CONTROL_HEIGHT),
    );
    let mut value = u16::from(value);
    scope(ui, r, id, |ui| {
        w::slider_number(
            ui,
            id,
            text,
            &mut value,
            Range {
                min: 0,
                max: 100,
                step: 1,
            },
            "%",
            w::SliderNumberWidth {
                total: width,
                number: p::VALUE_WIDTH,
            },
        )
    })
    .changed()
    .then_some(value as u8)
}
