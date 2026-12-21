use super::*;
use razinux_core::workspace::{
    MouseScrollMode, SavedDynamicSensitivity, SavedMouseGamePolling, SavedMousePerformanceLimits,
    SavedMousePerformanceSettings, SavedMouseRotation, SavedMouseScrollWheel, SavedNagaV2Wheel,
};

mod curve;
mod wheel;
#[allow(clippy::too_many_arguments)] // A labelled slider plus its advertised range and unit.
pub(crate) fn field_slider(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    text: &str,
    value: u16,
    range: Range,
    unit: &str,
    number: f32,
) -> Option<u16> {
    field_slider_with_ranges(ui, rect, id, text, value, (range, range), unit, number)
}

#[allow(clippy::too_many_arguments)] // A labelled slider and its numeric field.
fn field_slider_with_ranges(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    text: &str,
    value: u16,
    ranges: (Range, Range),
    unit: &str,
    number: f32,
) -> Option<u16> {
    hint(ui, id.with("label"), rect.min, text);
    let mut next = value;
    let r = Rect::from_min_max(
        rect.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP),
        rect.max,
    );
    let response = scope(ui, r, id, |ui| {
        w::slider_number_with_ranges(
            ui,
            id,
            text,
            &mut next,
            ranges,
            unit,
            w::SliderNumberWidth {
                total: r.width(),
                number,
            },
        )
    });
    response.changed().then_some(next)
}
pub(super) fn performance(
    ui: &mut Ui,
    rect: Rect,
    data: &PageData<'_>,
    settings: &MouseSettings,
) -> Vec<PageAction> {
    let d = data.device;
    let id = Id::unique(("mouse-performance", d.id));
    let mut actions = vec![];
    header(
        ui,
        rect,
        id,
        "Performance",
        "Sensitivity, polling and sensor behaviour.",
        !d.connected,
    );
    w::badge_at(
        ui,
        id.with("demo"),
        Pos2::new(
            rect.right() - p::PERF_XY_WIDTH,
            rect.top() + m::CARD_PADDING,
        ),
        "Demonstration settings",
        w::BadgeKind::Caution,
    );
    let card = Rect::from_min_size(
        rect.min + Vec2::new(s::ZERO, p::HEADER_HEIGHT),
        Vec2::new(rect.width(), p::SENSITIVITY_HEIGHT),
    );
    if mapped(d, Capability::Sensitivity)
        && let Some(sensitivity_range) = d.limits.sensitivity
    {
        actions.extend(
            sensitivity_panel(
                ui,
                card,
                SensitivityPanel {
                    id,
                    device: d.id,
                    sensitivity: &settings.sensitivity,
                    sensitivity_range,
                    slider_step: None,
                    max_stages: d.limits.max_stages,
                    allow_separate_xy: true,
                    visible: None,
                    minimum_visible_stages: None,
                    active_only: false,
                    independent: None,
                    cycle_button: settings.buttons[0]
                        .iter()
                        .position(|a| *a == Assignment::CycleStage),
                },
            )
            .into_iter()
            .map(PageAction::Edit),
        );
    } else {
        not_mapped_card(ui, card, id, "Sensitivity stages")
    }
    let power = d.connection != Connection::Usb && d.level(Capability::Power) != CapLevel::Absent;
    let count = if power { 3 } else { 2 };
    let width = (rect.width() - theme::GAP * (count - 1) as f32) / count as f32;
    let y = card.bottom() + theme::GAP;
    let polling = Rect::from_min_size(
        Pos2::new(rect.left(), y),
        Vec2::new(width, p::PERFORMANCE_ROW_HEIGHT),
    );
    if mapped(d, Capability::PollingRate) {
        actions.extend(
            polling_panel(
                ui,
                polling,
                id,
                "Polling rate",
                Some(settings.polling_hz),
                &d.limits.polling_hz,
                true,
            )
            .map(|rate| PageAction::Edit(MouseEdit::Polling(rate))),
        );
    } else {
        not_mapped_card(ui, polling, id.with("poll-not"), "Polling rate")
    }
    let lift = Rect::from_min_size(
        Pos2::new(polling.right() + theme::GAP, y),
        Vec2::new(width, p::PERFORMANCE_ROW_HEIGHT),
    );
    if mapped(d, Capability::LiftOff) {
        if let Some(next) = lift_off_panel(
            ui,
            lift,
            id.with("lift"),
            Some(&settings.sensor),
            &d.limits.lift_off,
            d.limits.asymmetric_cutoff,
        ) {
            if next.lift_off != settings.sensor.lift_off {
                actions.push(PageAction::Edit(MouseEdit::LiftOff(next.lift_off)));
            }
            if next.asymmetric_cutoff != settings.sensor.asymmetric_cutoff {
                actions.push(PageAction::Edit(MouseEdit::Asymmetric(
                    next.asymmetric_cutoff,
                )));
            }
        }
    } else {
        not_mapped_card(ui, lift, id.with("lift-not"), "Lift-off distance")
    }
    if power {
        let r = Rect::from_min_size(
            Pos2::new(lift.right() + theme::GAP, y),
            Vec2::new(width, p::PERFORMANCE_ROW_HEIGHT),
        );
        if mapped(d, Capability::Power)
            && let Some(power) = &settings.power
        {
            panel(ui, r);
            let inner = r.shrink(m::CARD_PADDING);
            label(
                ui,
                id.with("power-title"),
                inner.min,
                "Power",
                FontRole::SectionHeading,
            );
            for (i, text, value, range) in [
                (
                    0,
                    "Sleep after",
                    power.sleep_after_min,
                    d.limits.sleep_minutes,
                ),
                (
                    1,
                    "Low-battery warning",
                    power.low_battery_pct,
                    d.limits.low_battery_pct,
                ),
            ] {
                if let Some(range) = range {
                    let r = Rect::from_min_size(
                        inner.min
                            + Vec2::new(
                                s::ZERO,
                                p::CONTROL_LABEL_GAP + m::CARD_GAP + i as f32 * p::FIELD_STEP,
                            ),
                        Vec2::new(inner.width(), p::FIELD_STEP),
                    );
                    if let Some(value) = field_slider(
                        ui,
                        r,
                        id.with(("power", i)),
                        text,
                        value,
                        range,
                        if i == 0 { "min" } else { "%" },
                        p::VALUE_WIDTH,
                    ) {
                        actions.push(PageAction::Edit(if i == 0 {
                            MouseEdit::Sleep(value)
                        } else {
                            MouseEdit::LowBattery(value)
                        }))
                    }
                }
            }
        } else {
            not_mapped_card(ui, r, id.with("power-not"), "Power")
        }
    }
    actions
}

fn lift_off_panel(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    current: Option<&Sensor>,
    distances: &[LiftOff],
    allow_asymmetric: bool,
) -> Option<Sensor> {
    panel(ui, rect);
    let inner = rect.shrink(m::CARD_PADDING);
    label(
        ui,
        id.with("title"),
        inner.min,
        "Lift-off distance",
        FontRole::SectionHeading,
    );
    let choices: Vec<_> = distances
        .iter()
        .map(|distance| {
            let label = match distance {
                LiftOff::Low => "Low",
                LiftOff::Medium => "Medium",
                LiftOff::High => "High",
            };
            (Some(*distance), label)
        })
        .collect();
    let mut distance = current.map(|sensor| sensor.lift_off);
    let mut asymmetric_cutoff = current.is_some_and(|sensor| sensor.asymmetric_cutoff);
    let r = Rect::from_min_max(
        inner.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP + m::CARD_GAP),
        inner.max,
    );
    scope(ui, r, id.with("distance-scope"), |ui| {
        w::segmented(ui, id.with("distance"), &mut distance, &choices);
    });
    if allow_asymmetric {
        let r = Rect::from_min_max(
            inner.min + Vec2::new(s::ZERO, p::FIELD_STEP + p::CONTROL_LABEL_GAP),
            inner.max,
        );
        scope(ui, r, id.with("asym-scope"), |ui| {
            ui.add_enabled_ui(distance.is_some(), |ui| {
                w::toggle(
                    ui,
                    id.with("asym"),
                    "Asymmetric cut-off",
                    &mut asymmetric_cutoff,
                );
            });
        });
    }
    let next = Sensor {
        lift_off: distance?,
        asymmetric_cutoff,
    };
    (current != Some(&next)).then_some(next)
}

struct SensitivityPanel<'a> {
    id: Id,
    device: DeviceId,
    sensitivity: &'a Sensitivity,
    sensitivity_range: Range,
    slider_step: Option<u16>,
    max_stages: usize,
    allow_separate_xy: bool,
    visible: Option<&'a [bool]>,
    minimum_visible_stages: Option<usize>,
    independent: Option<&'a [bool]>,
    active_only: bool,
    cycle_button: Option<usize>,
}

fn sensitivity_panel(ui: &mut Ui, card: Rect, data: SensitivityPanel<'_>) -> Vec<MouseEdit> {
    let SensitivityPanel {
        id,
        device,
        sensitivity,
        sensitivity_range,
        slider_step,
        max_stages,
        allow_separate_xy,
        visible,
        minimum_visible_stages,
        independent,
        active_only,
        cycle_button,
    } = data;
    let stage_has_separate_axes =
        |index| independent.map_or(sensitivity.separate_xy, |modes| modes[index]);
    let mut edits = Vec::new();
    panel(ui, card);
    let inside = card.shrink(m::CARD_PADDING);
    label(
        ui,
        id.with("sensitivity-title"),
        inside.min,
        "Sensitivity stages",
        FontRole::SectionHeading,
    );
    let add = Rect::from_min_size(
        Pos2::new(inside.right() - m::ICON_BUTTON, inside.top()),
        Vec2::splat(m::ICON_BUTTON),
    );
    if visible.is_none() {
        let response = w::button(
            ui,
            Id::unique(("add-stage", device)),
            add,
            "+",
            w::ButtonKind::Normal,
            sensitivity.stages.len() < max_stages,
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, response.enabled(), "Add stage")
        });
        if response.on_hover_text("Add stage").clicked() {
            edits.push(MouseEdit::AddStage)
        }
    } else if let Some(rows) = visible.filter(|_| minimum_visible_stages.is_some() && !active_only)
    {
        let response = w::button(
            ui,
            Id::unique(("restore-stage", device)),
            add,
            "+",
            w::ButtonKind::Normal,
            rows.contains(&false),
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, response.enabled(), "Add stage")
        });
        let response = response.on_hover_text("Add stage");
        egui::Popup::menu(&response).show(|ui| {
            for (index, &shown) in rows.iter().enumerate() {
                if !shown
                    && ui
                        .button(format!(
                            "Stage {} · {} DPI",
                            index + 1,
                            sensitivity.stages[index][0]
                        ))
                        .clicked()
                {
                    edits.push(MouseEdit::RestoreStage(index));
                    ui.close();
                }
            }
        });
    }
    if let Some(button) = cycle_button {
        hint(
            ui,
            id.with("cycle"),
            Pos2::new(
                add.left() - p::PERF_XY_WIDTH,
                inside.top() + m::BUTTON_PAD_Y,
            ),
            &format!("Cycle with button {}", button + 1),
        );
    }
    let stages: Vec<_> = sensitivity
        .stages
        .iter()
        .enumerate()
        .filter(|(index, _)| {
            if active_only {
                *index == sensitivity.active
            } else {
                visible.is_none_or(|rows| rows.get(*index) == Some(&true))
            }
        })
        .collect();
    let count = stages.len();
    let width =
        (inside.width() - p::STAGE_GAP * count.saturating_sub(1) as f32) / count.max(1) as f32;
    for (position, (i, value)) in stages.into_iter().enumerate() {
        let r = Rect::from_min_size(
            Pos2::new(
                inside.left() + position as f32 * (width + p::STAGE_GAP),
                card.top() + p::SENSITIVITY_STAGES_Y,
            ),
            Vec2::new(width, m::SENSITIVITY_STAGE_HEIGHT),
        );
        let value = if stage_has_separate_axes(i) {
            format!("{} × {}", value[0], value[1])
        } else {
            value[0].to_string()
        };
        if w::sensitivity_stage(
            ui,
            Id::unique(("mouse-stage", device, i)),
            r,
            i,
            &value,
            i == sensitivity.active,
        )
        .clicked()
        {
            edits.push(MouseEdit::SelectStage(i))
        }
        let removable = visible.is_none() && count > 1
            || !active_only && minimum_visible_stages.is_some_and(|minimum| count > minimum);
        if removable {
            let remove = Rect::from_min_size(
                Pos2::new(r.right() - p::STAGE_REMOVE, r.bottom() - p::STAGE_REMOVE),
                Vec2::splat(p::STAGE_REMOVE),
            );
            let response = w::button(
                ui,
                Id::unique(("remove-stage", device, i)),
                remove,
                "×",
                w::ButtonKind::Ghost,
                true,
            );
            let name = format!("Remove stage {}", i + 1);
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, response.enabled(), &name)
            });
            if response.on_hover_text(&name).clicked() {
                edits.push(MouseEdit::RemoveStage(i))
            }
        }
    }
    if let Some(stage) = sensitivity.stages.get(sensitivity.active) {
        let separate = stage_has_separate_axes(sensitivity.active);
        let columns = if separate { 2 } else { 1 };
        let allwidth = if allow_separate_xy {
            inside.width() - p::PERF_XY_WIDTH - m::CARD_GAP
        } else {
            inside.width()
        };
        for (axis, &current) in stage.iter().enumerate().take(columns) {
            let width = (allwidth - m::CARD_GAP * (columns - 1) as f32) / columns as f32;
            let r = Rect::from_min_size(
                Pos2::new(
                    inside.left() + axis as f32 * (width + m::CARD_GAP),
                    card.top() + p::SENSITIVITY_SLIDER_Y,
                ),
                Vec2::new(width, p::FIELD_STEP),
            );
            let text = if separate {
                format!(
                    "Stage {} {} sensitivity",
                    sensitivity.active + 1,
                    if axis == 0 { "X" } else { "Y" }
                )
            } else {
                format!("Stage {} sensitivity", sensitivity.active + 1)
            };
            let slider_range = Range {
                step: slider_step.unwrap_or(sensitivity_range.step),
                ..sensitivity_range
            };
            if let Some(value) = field_slider_with_ranges(
                ui,
                r,
                id.with(("dpi", axis)),
                &text,
                current,
                (slider_range, sensitivity_range),
                "DPI",
                p::DPI_WIDTH,
            ) {
                edits.push(MouseEdit::Dpi { axis, value })
            }
        }
        let r = Rect::from_min_size(
            Pos2::new(
                inside.right() - p::PERF_XY_WIDTH,
                card.top() + p::SENSITIVITY_XY_Y,
            ),
            Vec2::new(p::PERF_XY_WIDTH, theme::CONTROL_HEIGHT),
        );
        let mut separate = separate;
        if allow_separate_xy
            && scope(ui, r, id.with("xy"), |ui| {
                w::toggle(
                    ui,
                    id.with("separate-xy"),
                    "Separate X and Y",
                    &mut separate,
                )
            })
            .changed()
        {
            edits.push(MouseEdit::SeparateXY(separate))
        }
    }
    edits
}

fn polling_panel(
    ui: &mut Ui,
    polling: Rect,
    id: Id,
    title: &str,
    current: Option<u16>,
    rates: &[u16],
    show_hint: bool,
) -> Option<u16> {
    panel(ui, polling);
    let inner = polling.shrink(m::CARD_PADDING);
    label(
        ui,
        id.with("poll-title"),
        inner.min,
        title,
        FontRole::SectionHeading,
    );
    let controls = Rect::from_min_max(
        inner.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP + m::CARD_GAP),
        inner.max,
    );
    let mut rate = current;
    scope(ui, controls, id.with("poll-scope"), |ui| {
        let names: Vec<_> = rates.iter().map(u16::to_string).collect();
        let choices: Vec<_> = rates
            .iter()
            .copied()
            .map(Some)
            .zip(names.iter().map(String::as_str))
            .collect();
        w::segmented(ui, id.with("polling"), &mut rate, &choices)
    });
    if show_hint {
        paragraph(
            ui,
            id.with("poll-hint"),
            Rect::from_min_max(
                inner.min + Vec2::new(s::ZERO, p::FIELD_STEP + p::CONTROL_LABEL_GAP),
                inner.max,
            ),
            "Hertz. Higher rates use more battery.",
        );
    }
    rate.filter(|&selected| Some(selected) != current)
}

fn polling_choices(ui: &mut Ui, id: Id, value: &mut u16, rates: &[u16]) {
    let names: Vec<_> = rates.iter().map(u16::to_string).collect();
    let choices: Vec<_> = rates
        .iter()
        .copied()
        .zip(names.iter().map(String::as_str))
        .collect();
    w::segmented(ui, id, value, &choices);
}

#[derive(Default)]
pub(crate) struct SavedPerformanceEditors {
    curve: Option<SavedDynamicSensitivity>,
    wheel: Option<wheel::Editor>,
}

impl SavedPerformanceEditors {
    pub(crate) fn is_open(&self) -> bool {
        self.curve.is_some() || self.wheel.is_some()
    }
}

pub(crate) struct SavedPerformanceEdits {
    pub mouse: Vec<MouseEdit>,
    pub wireless_polling: Option<u16>,
    pub in_game_polling: Option<SavedMouseGamePolling>,
    pub dpi_stages_enabled: Option<bool>,
    pub scroll_wheel: Option<SavedMouseScrollWheel>,
    pub naga_v2_wheel: Option<SavedNagaV2Wheel>,
    pub sensor: Option<Sensor>,
    pub rotation: Option<SavedMouseRotation>,
    pub dynamic_sensitivity: Option<SavedDynamicSensitivity>,
}

pub(crate) fn saved_performance(
    ui: &mut Ui,
    content: Rect,
    id: Id,
    device: DeviceId,
    limits: SavedMousePerformanceLimits,
    draft: &SavedMousePerformanceSettings,
    editors: &mut SavedPerformanceEditors,
) -> SavedPerformanceEdits {
    let rect = body_rect(content);
    header(
        ui,
        rect,
        id,
        "Performance",
        if limits.single_dpi_range.is_some() {
            "Shared device defaults · Application polling"
        } else {
            "Editing saved performance settings."
        },
        false,
    );
    let card = Rect::from_min_size(
        rect.min + Vec2::new(s::ZERO, p::HEADER_HEIGHT),
        Vec2::new(rect.width(), p::SENSITIVITY_HEIGHT),
    );
    let stored = draft.dual_rate.as_ref();
    let visible = stored.map(|settings| settings.visible_dpi_stages.as_slice());
    let independent = stored.and_then(|settings| settings.independent_dpi_stages.as_deref());
    let active_only = stored.is_some_and(|settings| !settings.dpi_stages_enabled);
    let mut edits =
        if let Some(settings) = stored.filter(|_| active_only && !limits.switch_dpi_stages) {
            panel(ui, card);
            let inside = card.shrink(m::CARD_PADDING);
            label(
                ui,
                id.with("stages-off"),
                inside.min,
                "Sensitivity stages disabled",
                FontRole::SectionHeading,
            );
            hint(
                ui,
                id.with("fixed-dpi-title"),
                inside.min + Vec2::new(s::ZERO, p::SENSITIVITY_STAGES_Y),
                "Saved DPI",
            );
            label(
                ui,
                id.with("fixed-dpi"),
                inside.min + Vec2::new(s::ZERO, p::SENSITIVITY_STAGES_Y + p::CONTROL_LABEL_GAP),
                &format!("{} × {} DPI", settings.dpi[0], settings.dpi[1]),
                FontRole::StageNumber,
            );
            Vec::new()
        } else {
            sensitivity_panel(
                ui,
                card,
                SensitivityPanel {
                    id,
                    device,
                    sensitivity: &draft.sensitivity,
                    sensitivity_range: if active_only {
                        limits.single_dpi_range.unwrap_or(limits.dpi)
                    } else {
                        limits.dpi
                    },
                    slider_step: limits.dpi_slider_step,
                    max_stages: limits.max_stages,
                    allow_separate_xy: limits.separate_xy
                        && (independent.is_some()
                            || (!active_only
                                && visible.is_none_or(|rows| rows.iter().all(|&row| row)))),
                    visible,
                    minimum_visible_stages: limits.minimum_visible_stages,
                    independent,
                    active_only,
                    cycle_button: None,
                },
            )
        };
    let dpi_stages_enabled = stored
        .filter(|_| limits.switch_dpi_stages)
        .and_then(|settings| {
            let mut enabled = settings.dpi_stages_enabled;
            let can_enable =
                enabled || settings.visible_dpi_stages.get(draft.sensitivity.active) == Some(&true);
            let inside = card.shrink(m::CARD_PADDING);
            let controls = Rect::from_min_size(
                Pos2::new(inside.right() - p::PERF_XY_WIDTH, inside.top()),
                Vec2::new(p::PERF_XY_WIDTH, theme::CONTROL_HEIGHT),
            );
            scope(ui, controls, id.with("stage-bank-scope"), |ui| {
                ui.add_enabled_ui(can_enable, |ui| {
                    w::toggle(ui, id.with("stage-bank"), "Enable stages", &mut enabled)
                        .on_disabled_hover_text("The saved active stage is hidden");
                });
            });
            (enabled != settings.dpi_stages_enabled).then_some(enabled)
        });
    let polling = Rect::from_min_size(
        Pos2::new(rect.left(), card.bottom() + theme::GAP),
        Vec2::new((rect.width() - theme::GAP) / 2., p::PERFORMANCE_ROW_HEIGHT),
    );
    edits.extend(
        polling_panel(
            ui,
            polling,
            id,
            if !limits.wireless_polling_hz.is_empty() {
                "Wired polling rate"
            } else {
                "Polling rate"
            },
            Some(draft.polling_hz),
            limits.polling_hz,
            !limits.in_game_polling,
        )
        .map(MouseEdit::Polling),
    );
    let right = polling.translate(Vec2::new(polling.width() + theme::GAP, s::ZERO));
    let wireless_polling = stored
        .filter(|_| !limits.wireless_polling_hz.is_empty())
        .and_then(|settings| {
            polling_panel(
                ui,
                right,
                id.with("wireless"),
                "Wireless polling rate",
                settings.wireless_polling_hz,
                limits.wireless_polling_hz,
                !limits.in_game_polling,
            )
        });
    let in_game_polling = stored
        .filter(|_| limits.in_game_polling)
        .and_then(|settings| {
            saved_game_polling(
                ui,
                [polling, right],
                id.with("in-game-polling"),
                settings
                    .in_game_polling
                    .unwrap_or(SavedMouseGamePolling::STOCK),
                limits,
            )
        });
    let scroll_wheel = draft
        .scroll_wheel
        .and_then(|wheel| saved_scroll_wheel(ui, right, id.with("scroll-wheel"), wheel));
    let sensor = if limits.lift_off.is_empty() {
        None
    } else {
        lift_off_panel(
            ui,
            right,
            id.with("lift"),
            draft.sensor.as_ref(),
            limits.lift_off,
            true,
        )
    };
    let advanced = Rect::from_min_size(
        Pos2::new(rect.left(), polling.bottom() + theme::GAP),
        Vec2::new(
            polling.width(),
            m::CARD_PADDING + p::CONTROL_LABEL_GAP + theme::CONTROL_HEIGHT + m::CARD_PADDING,
        ),
    );
    let rotation = if limits.rotation {
        let saved = stored
            .and_then(|settings| settings.rotation)
            .unwrap_or_default();
        saved_rotation(ui, advanced, id.with("rotation"), saved)
    } else {
        None
    };
    let dynamic_sensitivity = if limits.dynamic_sensitivity {
        let saved = stored.and_then(|settings| settings.dynamic_sensitivity.as_ref());
        let bounds = advanced.translate(Vec2::new(right.left() - polling.left(), s::ZERO));
        curve::show(ui, bounds, id.with("curve"), saved, &mut editors.curve)
    } else {
        editors.curve = None;
        None
    };
    let naga_v2_wheel = if let Some(wheel) = &draft.naga_v2_wheel {
        wheel::show(
            ui,
            advanced,
            id.with("naga-v2-wheel"),
            wheel,
            &mut editors.wheel,
        )
    } else {
        editors.wheel = None;
        None
    };
    SavedPerformanceEdits {
        mouse: edits,
        wireless_polling,
        in_game_polling,
        dpi_stages_enabled,
        scroll_wheel,
        naga_v2_wheel,
        sensor,
        rotation,
        dynamic_sensitivity,
    }
}

fn saved_game_polling(
    ui: &mut Ui,
    [wired, wireless]: [Rect; 2],
    id: Id,
    saved: SavedMouseGamePolling,
    limits: SavedMousePerformanceLimits,
) -> Option<SavedMouseGamePolling> {
    let game_row = |card: Rect| {
        let inner = card.shrink(m::CARD_PADDING);
        let top = inner.min + Vec2::new(s::ZERO, p::FIELD_STEP + m::CARD_GAP);
        let controls =
            Rect::from_min_max(top + Vec2::new(s::ZERO, theme::CONTROL_HEIGHT), inner.max);
        (top, controls)
    };
    let (wired_top, wired_controls) = game_row(wired);
    let mut next = saved;
    scope(
        ui,
        Rect::from_min_max(wired_top, wired.right_bottom()),
        id.with("enable-scope"),
        |ui| {
            w::toggle(ui, id.with("enable"), "In-game polling", &mut next.enabled);
        },
    );
    let (wireless_top, wireless_controls) = game_row(wireless);
    label(
        ui,
        id.with("wireless-title"),
        wireless_top + Vec2::new(s::ZERO, m::BUTTON_PAD_Y),
        "In-game wireless polling",
        FontRole::Hint,
    );
    ui.add_enabled_ui(next.enabled, |ui| {
        scope(ui, wired_controls, id.with("wired-scope"), |ui| {
            polling_choices(ui, id.with("wired"), &mut next.wired_hz, limits.polling_hz);
        });
        scope(ui, wireless_controls, id.with("wireless-scope"), |ui| {
            polling_choices(
                ui,
                id.with("wireless"),
                &mut next.wireless_hz,
                limits.wireless_polling_hz,
            );
        });
    });
    (next != saved).then_some(next)
}

fn saved_rotation(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    rotation: SavedMouseRotation,
) -> Option<SavedMouseRotation> {
    panel(ui, rect);
    let inner = rect.shrink(m::CARD_PADDING);
    label(
        ui,
        id.with("title"),
        inner.min,
        "Mouse rotation",
        FontRole::SectionHeading,
    );
    let controls = Rect::from_min_max(
        inner.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP),
        inner.max,
    );
    let mut next = rotation;
    scope(ui, controls, id.with("controls"), |ui| {
        ui.horizontal(|ui| {
            w::toggle(ui, id.with("enabled"), "Enable rotation", &mut next.enabled);
            ui.add_space(m::CARD_GAP);
            ui.add_enabled_ui(next.enabled, |ui| {
                ui.label("Rotation angle");
                w::signed_number_field(
                    ui,
                    id.with("angle"),
                    "Rotation angle",
                    &mut next.angle_degrees,
                    SavedMouseRotation::ANGLES,
                    "°",
                    p::VALUE_WIDTH,
                );
            });
        });
    });
    (next != rotation).then_some(next)
}

fn saved_scroll_wheel(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    wheel: SavedMouseScrollWheel,
) -> Option<SavedMouseScrollWheel> {
    panel(ui, rect);
    let inner = rect.shrink(m::CARD_PADDING);
    label(
        ui,
        id.with("title"),
        inner.min,
        "Wheel mode",
        FontRole::SectionHeading,
    );
    let controls = Rect::from_min_max(
        inner.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP),
        inner.max,
    );
    let mut next = wheel;
    scope(ui, controls, id.with("controls"), |ui| {
        let modes = MouseScrollMode::CHOICES.map(|mode| (mode, mode.label()));
        w::segmented(ui, id.with("mode"), &mut next.mode, &modes);
        ui.add_space(s::PROFILE_LABEL_GAP);
        w::toggle(
            ui,
            id.with("acceleration"),
            "Scroll acceleration",
            &mut next.acceleration,
        );
        w::toggle(
            ui,
            id.with("switching"),
            "Automatic wheel switching",
            &mut next.auto_switch,
        );
    });
    (next != wheel).then_some(next)
}
