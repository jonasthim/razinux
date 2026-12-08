use super::*;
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
    hint(ui, id.with("label"), rect.min, text);
    let mut next = value;
    let r = Rect::from_min_max(
        rect.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP),
        rect.max,
    );
    let response = scope(ui, r, id, |ui| {
        w::slider_number(
            ui,
            id,
            text,
            &mut next,
            range,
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
        let response = w::button(
            ui,
            Id::unique(("add-stage", d.id)),
            add,
            "+",
            w::ButtonKind::Normal,
            settings.sensitivity.stages.len() < d.limits.max_stages,
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, response.enabled(), "Add stage")
        });
        if response.on_hover_text("Add stage").clicked() {
            actions.push(PageAction::Edit(MouseEdit::AddStage))
        }
        if let Some(button) = settings.buttons[0]
            .iter()
            .position(|a| *a == Assignment::CycleStage)
        {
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
        let count = settings.sensitivity.stages.len();
        let width =
            (inside.width() - p::STAGE_GAP * count.saturating_sub(1) as f32) / count.max(1) as f32;
        for (i, value) in settings.sensitivity.stages.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(
                    inside.left() + i as f32 * (width + p::STAGE_GAP),
                    card.top() + p::SENSITIVITY_STAGES_Y,
                ),
                Vec2::new(width, m::SENSITIVITY_STAGE_HEIGHT),
            );
            let value = if settings.sensitivity.separate_xy {
                format!("{} × {}", value[0], value[1])
            } else {
                value[0].to_string()
            };
            if w::sensitivity_stage(
                ui,
                Id::unique(("mouse-stage", d.id, i)),
                r,
                i,
                &value,
                i == settings.sensitivity.active,
            )
            .clicked()
            {
                actions.push(PageAction::Edit(MouseEdit::SelectStage(i)))
            }
            if count > 1 {
                let remove = Rect::from_min_size(
                    Pos2::new(r.right() - p::STAGE_REMOVE, r.bottom() - p::STAGE_REMOVE),
                    Vec2::splat(p::STAGE_REMOVE),
                );
                let response = w::button(
                    ui,
                    Id::unique(("remove-stage", d.id, i)),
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
                    actions.push(PageAction::Edit(MouseEdit::RemoveStage(i)))
                }
            }
        }
        if let Some(stage) = settings.sensitivity.stages.get(settings.sensitivity.active) {
            let separate = settings.sensitivity.separate_xy;
            let columns = if separate { 2 } else { 1 };
            let allwidth = inside.width() - p::PERF_XY_WIDTH - m::CARD_GAP;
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
                        settings.sensitivity.active + 1,
                        if axis == 0 { "X" } else { "Y" }
                    )
                } else {
                    format!("Stage {} sensitivity", settings.sensitivity.active + 1)
                };
                if let Some(value) = field_slider(
                    ui,
                    r,
                    id.with(("dpi", axis)),
                    &text,
                    current,
                    sensitivity_range,
                    "DPI",
                    p::DPI_WIDTH,
                ) {
                    actions.push(PageAction::Edit(MouseEdit::Dpi { axis, value }))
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
            if scope(ui, r, id.with("xy"), |ui| {
                w::toggle(
                    ui,
                    id.with("separate-xy"),
                    "Separate X and Y",
                    &mut separate,
                )
            })
            .changed()
            {
                actions.push(PageAction::Edit(MouseEdit::SeparateXY(separate)))
            }
        }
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
        panel(ui, polling);
        let inner = polling.shrink(m::CARD_PADDING);
        label(
            ui,
            id.with("poll-title"),
            inner.min,
            "Polling rate",
            FontRole::SectionHeading,
        );
        let names: Vec<_> = d.limits.polling_hz.iter().map(u16::to_string).collect();
        let choices: Vec<_> = d
            .limits
            .polling_hz
            .iter()
            .copied()
            .zip(names.iter().map(String::as_str))
            .collect();
        let mut rate = settings.polling_hz;
        let r = Rect::from_min_max(
            inner.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP + m::CARD_GAP),
            inner.max,
        );
        if scope(ui, r, id.with("poll-scope"), |ui| {
            w::segmented(ui, id.with("polling"), &mut rate, &choices)
        })
        .changed()
        {
            actions.push(PageAction::Edit(MouseEdit::Polling(rate)))
        }
        paragraph(
            ui,
            id.with("poll-hint"),
            Rect::from_min_max(
                inner.min + Vec2::new(s::ZERO, p::FIELD_STEP + p::CONTROL_LABEL_GAP),
                inner.max,
            ),
            "Hertz. Higher rates use more battery.",
        );
    } else {
        not_mapped_card(ui, polling, id.with("poll-not"), "Polling rate")
    }
    let lift = Rect::from_min_size(
        Pos2::new(polling.right() + theme::GAP, y),
        Vec2::new(width, p::PERFORMANCE_ROW_HEIGHT),
    );
    if mapped(d, Capability::LiftOff) {
        panel(ui, lift);
        let inner = lift.shrink(m::CARD_PADDING);
        label(
            ui,
            id.with("lift-title"),
            inner.min,
            "Lift-off distance",
            FontRole::SectionHeading,
        );
        let choices: Vec<_> = d
            .limits
            .lift_off
            .iter()
            .map(|v| {
                (
                    *v,
                    match v {
                        LiftOff::Low => "Low",
                        LiftOff::Medium => "Medium",
                        LiftOff::High => "High",
                    },
                )
            })
            .collect();
        let mut value = settings.sensor.lift_off;
        let r = Rect::from_min_max(
            inner.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP + m::CARD_GAP),
            inner.max,
        );
        if scope(ui, r, id.with("lift-scope"), |ui| {
            w::segmented(ui, id.with("lift"), &mut value, &choices)
        })
        .changed()
        {
            actions.push(PageAction::Edit(MouseEdit::LiftOff(value)))
        }
        if d.limits.asymmetric_cutoff {
            let mut asym = settings.sensor.asymmetric_cutoff;
            let r = Rect::from_min_max(
                inner.min + Vec2::new(s::ZERO, p::FIELD_STEP + p::CONTROL_LABEL_GAP),
                inner.max,
            );
            if scope(ui, r, id.with("asym-scope"), |ui| {
                w::toggle(ui, id.with("asym"), "Asymmetric cut-off", &mut asym)
            })
            .changed()
            {
                actions.push(PageAction::Edit(MouseEdit::Asymmetric(asym)))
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
