//! Editing controls use advertised limits and contain no device-model data.
use super::{focus, galley, raw_interaction, text_center};
use crate::ui::{
    icons::Icon,
    theme::{self, FontRole, metrics as m, shell as s},
};
use eframe::egui::{
    self, Id, Key, Modifiers, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2,
    WidgetInfo,
};
use razinux_core::{device::Range, settings::Rgb};
pub fn quantise(range: Range, candidate: i64) -> Option<u16> {
    if range.step == 0 || range.min > range.max {
        return None;
    }
    let min = i64::from(range.min);
    let step = i64::from(range.step);
    let last = min + ((i64::from(range.max) - min) / step) * step;
    let candidate = candidate.clamp(min, last);
    Some((min + ((candidate - min + step / 2) / step) * step).min(last) as u16)
}
pub fn value_at_fraction(range: Range, fraction: f32) -> Option<u16> {
    if !fraction.is_finite() {
        return None;
    }
    let max = quantise(range, i64::from(range.max))?;
    quantise(
        range,
        (f64::from(range.min) + f64::from(fraction.clamp(0., 1.)) * f64::from(max - range.min))
            .round() as i64,
    )
}
pub fn parse_hex_rgb(input: &str) -> Option<Rgb> {
    let input = input.trim();
    let digits = input.strip_prefix('#').unwrap_or(input);
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    Some([
        u8::from_str_radix(&digits[0..2], 16).ok()?,
        u8::from_str_radix(&digits[2..4], 16).ok()?,
        u8::from_str_radix(&digits[4..6], 16).ok()?,
    ])
}
pub fn toggle(ui: &mut Ui, id: Id, label: &str, value: &mut bool) -> Response {
    toggle_inner(ui, id, label, value, true)
}
pub fn compact_toggle(ui: &mut Ui, id: Id, label: &str, value: &mut bool) -> Response {
    toggle_inner(ui, id, label, value, false)
}
fn toggle_inner(ui: &mut Ui, id: Id, label: &str, value: &mut bool, show_label: bool) -> Response {
    let label_galley = galley(ui, label, FontRole::BodyStrong, theme::TEXT);
    let width = m::TOGGLE_WIDTH
        + if show_label {
            s::BRAND_GAP + label_galley.size().x
        } else {
            s::ZERO
        };
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, theme::CONTROL_HEIGHT), Sense::hover());
    let mut response = raw_interaction(ui, id, rect, ui.is_enabled(), Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    let track = Rect::from_center_size(
        Pos2::new(rect.left() + m::TOGGLE_WIDTH / 2., rect.center().y),
        Vec2::new(m::TOGGLE_WIDTH, m::TOGGLE_HEIGHT),
    );
    let alpha = if ui.is_enabled() {
        1.
    } else {
        ui.visuals().disabled_alpha
    };
    ui.painter().rect_filled(
        track,
        theme::RADIUS_CONTROL,
        if *value {
            theme::accent(ui)
        } else {
            theme::LINE_STRONG
        }
        .gamma_multiply(alpha),
    );
    let inset = (m::TOGGLE_HEIGHT - m::TOGGLE_KNOB) / 2.;
    let knob_x = if *value {
        track.right() - inset - m::TOGGLE_KNOB / 2.
    } else {
        track.left() + inset + m::TOGGLE_KNOB / 2.
    };
    ui.painter().circle_filled(
        Pos2::new(knob_x, track.center().y),
        m::TOGGLE_KNOB / 2.,
        if *value {
            theme::ACCENT_INK
        } else {
            theme::TEXT
        }
        .gamma_multiply(alpha),
    );
    if show_label {
        ui.painter().galley(
            Pos2::new(
                track.right() + s::BRAND_GAP,
                rect.center().y - label_galley.size().y / 2.,
            ),
            label_galley,
            theme::TEXT.gamma_multiply(alpha),
        );
    }
    focus(ui, &response, track, theme::RADIUS_CONTROL);
    response.widget_info(|| WidgetInfo::selected(Role::Switch, ui.is_enabled(), *value, label));
    response.on_hover_text(label)
}
pub fn slider(
    ui: &mut Ui,
    id: Id,
    label: &str,
    value: &mut u16,
    range: Range,
    width: f32,
) -> Response {
    slider_with_offset(ui, id, label, value, range, width, 0)
}

/// Signed integer slider sharing the same rendering and input path as the ordinary slider.
pub fn signed_slider(
    ui: &mut Ui,
    id: Id,
    label: &str,
    value: &mut i8,
    range: std::ops::RangeInclusive<i8>,
    width: f32,
) -> Response {
    let minimum = i16::from(*range.start());
    let span = (i16::from(*range.end()) - minimum).max(0);
    let mut encoded = (i16::from(*value) - minimum).clamp(0, span) as u16;
    let response = slider_with_offset(
        ui,
        id,
        label,
        &mut encoded,
        Range {
            min: 0,
            max: span as u16,
            step: 1,
        },
        width,
        i64::from(minimum),
    );
    if response.changed() {
        *value = (minimum + encoded as i16) as i8;
    }
    response
}

fn slider_with_offset(
    ui: &mut Ui,
    id: Id,
    label: &str,
    value: &mut u16,
    range: Range,
    width: f32,
    display_offset: i64,
) -> Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, theme::CONTROL_HEIGHT), Sense::hover());
    let valid = quantise(range, i64::from(*value)).is_some();
    let enabled = ui.is_enabled() && valid;
    let mut response = raw_interaction(ui, id, rect, enabled, Sense::click_and_drag());
    let left = rect.left() + m::SLIDER_THUMB / 2.;
    let right = (rect.right() - m::SLIDER_THUMB / 2.).max(left);
    let old = *value;
    if enabled {
        if response.is_pointer_button_down_on()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let fraction = if right > left {
                (pointer.x - left) / (right - left)
            } else {
                0.
            };
            if let Some(new) = value_at_fraction(range, fraction) {
                *value = new;
            }
        }
        use egui::accesskit::{Action, ActionData};
        let (assistive_delta, assistive_value) = ui.input(|input| {
            let delta = (input.num_accesskit_action_requests(id, Action::Increment) as i64
                - input.num_accesskit_action_requests(id, Action::Decrement) as i64)
                * i64::from(range.step);
            let candidate = input
                .accesskit_action_requests(id, Action::SetValue)
                .filter_map(|request| match request.data {
                    Some(ActionData::NumericValue(value)) if value.is_finite() => {
                        Some((value.round() as i64).saturating_sub(display_offset))
                    }
                    _ => None,
                })
                .last();
            (delta, candidate)
        });
        if (assistive_delta != 0 || assistive_value.is_some())
            && let Some(new) = quantise(
                range,
                assistive_value.unwrap_or(i64::from(*value) + assistive_delta),
            )
        {
            *value = new;
        }
        if response.has_focus() {
            let delta = ui.input_mut(|input| {
                let inc = input.count_and_consume_key(Modifiers::NONE, Key::ArrowRight)
                    + input.count_and_consume_key(Modifiers::NONE, Key::ArrowUp);
                let dec = input.count_and_consume_key(Modifiers::NONE, Key::ArrowLeft)
                    + input.count_and_consume_key(Modifiers::NONE, Key::ArrowDown);
                (inc as i64 - dec as i64) * i64::from(range.step)
            });
            let candidate = if ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Home)) {
                Some(i64::from(range.min))
            } else if ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::End)) {
                Some(i64::from(range.max))
            } else {
                (delta != 0).then(|| i64::from(*value) + delta)
            };
            if let Some(new) = candidate.and_then(|candidate| quantise(range, candidate)) {
                *value = new;
            }
        }
    }
    if old != *value {
        response.mark_changed();
    }
    let max = quantise(range, i64::from(range.max)).unwrap_or(range.min);
    let fraction = if max > range.min {
        f32::from(value.saturating_sub(range.min)) / f32::from(max - range.min)
    } else {
        0.
    }
    .clamp(0., 1.);
    let x = left + (right - left) * fraction;
    let alpha = if enabled {
        1.
    } else {
        ui.visuals().disabled_alpha
    };
    let rail = Rect::from_center_size(
        rect.center(),
        Vec2::new((right - left).max(0.), m::SLIDER_RAIL),
    );
    ui.painter().rect_filled(
        rail,
        m::SLIDER_RAIL / 2.,
        theme::LINE_STRONG.gamma_multiply(alpha),
    );
    ui.painter().rect_filled(
        Rect::from_min_max(rail.min, Pos2::new(x, rail.bottom())),
        m::SLIDER_RAIL / 2.,
        theme::accent(ui).gamma_multiply(alpha),
    );
    let center = Pos2::new(x, rect.center().y);
    ui.painter().circle_filled(
        center,
        m::SLIDER_THUMB / 2.,
        theme::TEXT.gamma_multiply(alpha),
    );
    if response.has_focus() {
        ui.painter().circle_stroke(
            center,
            m::SLIDER_THUMB / 2. + m::FOCUS_OFFSET,
            Stroke::new(m::FOCUS_WIDTH, theme::accent(ui)),
        );
    }
    response.widget_info(|| {
        WidgetInfo::slider(enabled, f64::from(*value) + display_offset as f64, label)
    });
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_min_numeric_value(f64::from(range.min) + display_offset as f64);
        node.set_max_numeric_value(f64::from(max) + display_offset as f64);
        node.set_numeric_value_step(f64::from(range.step));
        if enabled {
            node.add_action(egui::accesskit::Action::SetValue);
            if *value < max {
                node.add_action(egui::accesskit::Action::Increment);
            }
            if *value > range.min {
                node.add_action(egui::accesskit::Action::Decrement);
            }
        }
    });
    response.on_hover_text(label)
}
pub fn number_field(
    ui: &mut Ui,
    id: Id,
    label: &str,
    value: &mut u16,
    range: Range,
    unit: &str,
    width: f32,
) -> Response {
    let drag = egui::DragValue::new(value)
        .speed(f64::from(range.step))
        .range(range.min..=range.max)
        .max_decimals(0)
        .update_while_editing(false);
    let mut response = number_entry(ui, id, label, unit, width, drag);
    if response.changed()
        && let Some(new) = quantise(range, i64::from(*value))
    {
        *value = new;
        response.mark_changed();
    }
    response
}

pub fn signed_number_field(
    ui: &mut Ui,
    id: Id,
    label: &str,
    value: &mut i8,
    range: std::ops::RangeInclusive<i8>,
    unit: &str,
    width: f32,
) -> Response {
    let drag = egui::DragValue::new(value)
        .range(range)
        .max_decimals(0)
        .update_while_editing(false);
    number_entry(ui, id, label, unit, width, drag)
}

pub fn decimal_number_field(
    ui: &mut Ui,
    id: Id,
    label: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    step: f64,
    width: f32,
) -> Response {
    let drag = egui::DragValue::new(value)
        .range(range)
        .speed(step)
        .max_decimals(2)
        .clamp_existing_to_range(false)
        .update_while_editing(false);
    number_entry(ui, id, label, "", width, drag)
}

fn number_entry(
    ui: &mut Ui,
    id: Id,
    label: &str,
    unit: &str,
    width: f32,
    drag: egui::DragValue<'_>,
) -> Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, m::NUMBER_HEIGHT), Sense::hover());
    ui.painter().rect(
        rect,
        m::NUMBER_RADIUS,
        theme::RAISED,
        Stroke::new(m::HAIRLINE, theme::LINE_STRONG),
        StrokeKind::Inside,
    );
    let unit_galley = galley(ui, unit, FontRole::Caps, theme::FAINT);
    let unit_width = unit_galley.size().x;
    let input = Rect::from_min_max(
        rect.min + Vec2::new(s::ROW_GAP, 0.),
        Pos2::new(
            rect.right() - s::ROW_GAP - unit_width - s::RAIL_ITEM_GAP,
            rect.bottom(),
        ),
    );
    let response = ui
        .scope_builder(egui::UiBuilder::new().max_rect(input), |ui| {
            ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
            ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::NONE;
            ui.visuals_mut().widgets.active.bg_stroke = Stroke::NONE;
            ui.spacing_mut().interact_size.y = m::NUMBER_HEIGHT;
            ui.style_mut().override_font_id = Some(FontRole::Mono.id());
            ui.push_id(id, |ui| ui.add_sized(input.size(), drag)).inner
        })
        .inner;
    ui.painter().galley(
        Pos2::new(
            rect.right() - s::ROW_GAP - unit_width,
            rect.center().y - unit_galley.size().y / 2.,
        ),
        unit_galley,
        theme::FAINT,
    );
    focus(ui, &response, rect, m::NUMBER_RADIUS);
    response.on_hover_text(label)
}
#[derive(Debug, Clone, Copy)]
pub struct SliderNumberWidth {
    pub total: f32,
    pub number: f32,
}
pub fn slider_number(
    ui: &mut Ui,
    id: Id,
    label: &str,
    value: &mut u16,
    range: Range,
    unit: &str,
    widths: SliderNumberWidth,
) -> Response {
    slider_number_with_ranges(ui, id, label, value, (range, range), unit, widths)
}

/// The numeric field can accept a finer increment than the slider.
pub fn slider_number_with_ranges(
    ui: &mut Ui,
    id: Id,
    label: &str,
    value: &mut u16,
    (slider_range, number_range): (Range, Range),
    unit: &str,
    widths: SliderNumberWidth,
) -> Response {
    let width = widths.total;
    let number_width = widths.number;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = s::PROFILE_LABEL_GAP;
        let a = slider(
            ui,
            id.with("slider"),
            label,
            value,
            slider_range,
            (width - number_width - s::PROFILE_LABEL_GAP).max(m::SLIDER_THUMB),
        );
        let b = number_field(
            ui,
            id.with("number"),
            label,
            value,
            number_range,
            unit,
            number_width,
        );
        a.union(b)
    })
    .inner
}
pub fn segmented_width(ui: &Ui, labels: &[&str]) -> f32 {
    labels
        .iter()
        .map(|label| {
            galley(ui, label, FontRole::Button, theme::TEXT).size().x + m::SEGMENT_PAD_X * 2.
        })
        .sum::<f32>()
        + labels.len().saturating_sub(1) as f32 * s::SIDE_NAV_GAP
        + (m::SEGMENT_PADDING + m::HAIRLINE) * 2.
}
pub fn segmented<T: PartialEq + Clone>(
    ui: &mut Ui,
    id: Id,
    current: &mut T,
    choices: &[(T, &str)],
) -> Response {
    let widths: Vec<_> = choices
        .iter()
        .map(|(_, label)| {
            galley(ui, label, FontRole::Button, theme::TEXT).size().x + m::SEGMENT_PAD_X * 2.
        })
        .collect();
    let width = segmented_width(
        ui,
        &choices.iter().map(|(_, label)| *label).collect::<Vec<_>>(),
    );
    let height = m::SEGMENT_HEIGHT + (m::SEGMENT_PADDING + m::HAIRLINE) * 2.;
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    ui.painter().rect(
        rect,
        m::SEGMENT_RADIUS,
        theme::CHROME,
        Stroke::new(m::HAIRLINE, theme::LINE),
        StrokeKind::Inside,
    );
    let mut x = rect.left() + m::SEGMENT_PADDING + m::HAIRLINE;
    for (i, ((value, label), width)) in choices.iter().zip(widths).enumerate() {
        let item = Rect::from_min_size(
            Pos2::new(x, rect.top() + m::SEGMENT_PADDING + m::HAIRLINE),
            Vec2::new(width, m::SEGMENT_HEIGHT),
        );
        let mut choice = raw_interaction(ui, id.with(i), item, ui.is_enabled(), Sense::click());
        if choice.clicked() && current != value {
            *current = value.clone();
            choice.mark_changed();
            response.mark_changed();
        }
        let selected = current == value;
        if selected {
            ui.painter()
                .rect_filled(item, m::SEGMENT_ITEM_RADIUS, theme::HOVER);
        }
        text_center(
            ui,
            item.center(),
            label,
            FontRole::Button,
            if selected || choice.hovered() {
                theme::TEXT
            } else {
                theme::MUTED
            },
        );
        focus(ui, &choice, item, m::SEGMENT_ITEM_RADIUS);
        choice.widget_info(|| {
            WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), selected, *label)
        });
        x += width + s::SIDE_NAV_GAP;
        response = response.union(choice);
    }
    response
}
pub fn dropdown<T: PartialEq + Clone>(
    ui: &mut Ui,
    id: Id,
    label: &str,
    current: &mut T,
    choices: &[(T, &str)],
    width: f32,
) -> Response {
    let selected = choices
        .iter()
        .find(|(value, _)| value == current)
        .map_or("—", |(_, label)| *label);
    let caption = selected.lines().next().unwrap_or(selected);
    let mut changed = false;
    let mut response = egui::ComboBox::from_id_salt(id)
        .width(width)
        .truncate()
        .selected_text(egui::RichText::new(caption).font(FontRole::Body.id()))
        .icon(|ui, rect, _visuals, _open| Icon::Down.paint(ui, rect, theme::MUTED))
        .show_ui(ui, |ui| {
            for (value, text) in choices {
                if ui.selectable_label(value == current, *text).clicked() && value != current {
                    *current = value.clone();
                    changed = true;
                }
            }
        })
        .response;
    if changed {
        response.mark_changed();
    }
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_label(label);
        node.set_value(selected);
    });
    focus(ui, &response, response.rect, theme::RADIUS_CONTROL);
    response.on_hover_text(format!("{label}\n{selected}"))
}

pub fn single_line_text_field(ui: &mut Ui, id: Id, label: &str, text: &mut String) -> Response {
    super::hint(ui, label);
    let response = ui.add_sized(
        Vec2::new(ui.available_width(), theme::CONTROL_HEIGHT),
        egui::TextEdit::singleline(text)
            .id(id)
            .font(FontRole::Body.id()),
    );
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_label(label));
    response
}

pub fn assignment_text_field(ui: &mut Ui, id: Id, label: &str, text: &mut String) -> Response {
    let response = ui.add(
        egui::TextEdit::multiline(text)
            .id(id)
            .font(FontRole::Body.id())
            .return_key(None)
            .desired_width(ui.available_width()),
    );
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_label(label));
    response
}

pub fn hex_field(ui: &mut Ui, id: Id, text: &mut String, width: f32) -> Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, theme::CONTROL_HEIGHT), Sense::hover());
    ui.painter().rect(
        rect,
        theme::RADIUS_CONTROL,
        theme::RAISED,
        Stroke::new(
            m::HAIRLINE,
            if text.is_empty() || parse_hex_rgb(text).is_some() {
                theme::LINE_STRONG
            } else {
                theme::DANGER
            },
        ),
        StrokeKind::Inside,
    );
    super::label_at(
        ui,
        id.with("label"),
        Pos2::new(
            rect.left() + m::RAIL_PAD_X,
            rect.center().y - FontRole::Hint.size() / 2.,
        ),
        "Hex",
        FontRole::Hint,
        theme::MUTED,
    );
    let inner = Rect::from_min_max(
        Pos2::new(rect.center().x, rect.top() + m::BUTTON_PAD_Y),
        rect.right_bottom() - Vec2::new(m::RAIL_PAD_X, m::BUTTON_PAD_Y),
    );
    let response = ui
        .scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.add(
                egui::TextEdit::singleline(text)
                    .id(id)
                    .frame(egui::Frame::NONE)
                    .desired_width(inner.width())
                    .font(FontRole::Mono.id())
                    .char_limit(7),
            )
        })
        .inner;
    focus(ui, &response, rect, theme::RADIUS_CONTROL);
    response.on_hover_text("Colour as six hexadecimal digits")
}
