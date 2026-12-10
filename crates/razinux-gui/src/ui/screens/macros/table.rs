use super::*;
#[allow(clippy::too_many_arguments)] // A table renders immutable steps and emits edit intents.
pub(super) fn show(
    ui: &mut Ui,
    rect: Rect,
    steps: &[MacroStep],
    recording: bool,
    testing: bool,
    progress: Option<&str>,
    state: &mut PageState,
    actions: &mut Vec<Action>,
) {
    panel(ui, rect);
    let inner = rect.shrink2(Vec2::new(p::TABLE_PAD_X, p::TABLE_PAD_Y));
    let at_x = inner.right()
        - if recording {
            s::ZERO
        } else {
            p::TABLE_REMOVE + p::SIDE_PAD
        };
    for (i, (x, text)) in [
        (inner.left() + m::TABLE_CELL_PAD, "NO."),
        (inner.left() + p::TABLE_INDEX + m::TABLE_CELL_PAD, "ACTION"),
        (
            inner.left() + p::TABLE_INDEX + p::TABLE_ACTION + m::TABLE_CELL_PAD,
            "INPUT",
        ),
        (
            at_x - m::TABLE_CELL_PAD - w::galley(ui, "AT", FontRole::Caps, theme::FAINT).size().x,
            "AT",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        w::label_at(
            ui,
            Id::unique(("macro-table-heading", i)),
            Pos2::new(x, inner.top() + p::TABLE_PAD_Y),
            text,
            FontRole::Caps,
            theme::FAINT,
        );
    }
    let rows = Rect::from_min_max(
        inner.min + Vec2::new(s::ZERO, m::TABLE_HEADER),
        inner.max - Vec2::new(s::ZERO, if recording { s::ZERO } else { p::TABLE_FOOTER }),
    );
    scope(ui, rows, Id::unique("macro-steps-scope"), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("macro-steps")
            .stick_to_bottom(recording)
            .show_rows(
                ui,
                m::TABLE_ROW,
                steps.len() + usize::from(recording),
                |ui, visible| {
                    let start = visible.start.min(steps.len());
                    let end = visible.end.min(steps.len());
                    for (offset, step) in steps[start..end].iter().enumerate() {
                        let index = start + offset;
                        let (r, _) = ui.allocate_exact_size(
                            Vec2::new(rows.width(), m::TABLE_ROW),
                            egui::Sense::hover(),
                        );
                        ui.painter().line_segment(
                            [r.left_top(), r.right_top()],
                            egui::Stroke::new(m::HAIRLINE, theme::LINE),
                        );
                        let id = Id::unique(("macro-step", index));
                        let (kind, value) = action_label(&step.action);
                        w::label_at(
                            ui,
                            id.with("index"),
                            r.min + Vec2::splat(m::TABLE_CELL_PAD),
                            &format!("{:02}", index + 1),
                            FontRole::Mono,
                            theme::MUTED,
                        );
                        label(
                            ui,
                            id.with("action"),
                            r.min
                                + Vec2::new(p::TABLE_INDEX + m::TABLE_CELL_PAD, m::TABLE_CELL_PAD),
                            kind,
                            FontRole::BodyStrong,
                        );
                        let input_pos = r.min
                            + Vec2::new(
                                p::TABLE_INDEX + p::TABLE_ACTION + m::TABLE_CELL_PAD,
                                m::TABLE_CELL_PAD,
                            );
                        if matches!(step.action, StepAction::KeyDown(_) | StepAction::KeyUp(_)) {
                            w::key_badge(ui, id.with("value"), input_pos, &value);
                        } else {
                            w::label_at(
                                ui,
                                id.with("value"),
                                input_pos,
                                &value,
                                if matches!(step.action, StepAction::DelayUs(_)) {
                                    FontRole::Body
                                } else {
                                    FontRole::Mono
                                },
                                theme::MUTED,
                            );
                        }
                        let text = format!("{} ms", format_ms(step.at_us));
                        let g = w::galley(ui, &text, FontRole::Mono, theme::MUTED);
                        w::accessible_galley(
                            ui,
                            id.with("time"),
                            Pos2::new(
                                at_x - m::TABLE_CELL_PAD - g.size().x,
                                r.top() + m::TABLE_CELL_PAD,
                            ),
                            g,
                            theme::MUTED,
                        );
                        if !recording {
                            let edit = Rect::from_min_max(
                                r.min,
                                Pos2::new(r.right() - p::TABLE_REMOVE, r.bottom()),
                            );
                            if w::interaction(
                                ui,
                                Id::unique(("macro-edit-step", index)),
                                edit,
                                &format!("Edit step {}: {kind}, {value}", index + 1),
                                !testing,
                            )
                            .clicked()
                            {
                                state.dialog =
                                    Some(Dialog::Step(StepForm::new(index, step.clone())));
                                state.focus = true;
                            }
                            if !testing
                                && w::icon_button(
                                    ui,
                                    Id::unique(("macro-remove-step", index)),
                                    Rect::from_min_size(
                                        Pos2::new(
                                            r.right() - p::TABLE_REMOVE,
                                            r.center().y - theme::CONTROL_HEIGHT / 2.,
                                        ),
                                        Vec2::splat(theme::CONTROL_HEIGHT),
                                    ),
                                    &format!("Remove step {}", index + 1),
                                    Icon::Trash,
                                    theme::profiles::ICON_SIZE,
                                )
                                .clicked()
                            {
                                actions.push(Action::Remove(index));
                            }
                        }
                    }
                    if recording && visible.contains(&steps.len()) {
                        let (r, _) = ui.allocate_exact_size(
                            Vec2::new(rows.width(), m::TABLE_ROW),
                            egui::Sense::hover(),
                        );
                        ui.painter().line_segment(
                            [r.left_top(), r.right_top()],
                            egui::Stroke::new(m::HAIRLINE, theme::LINE),
                        );
                        hint(
                            ui,
                            Id::unique("macro-listening-index"),
                            r.min + Vec2::splat(m::TABLE_CELL_PAD),
                            &format!("{:02}", steps.len() + 1),
                        );
                        hint(
                            ui,
                            Id::unique("macro-listening"),
                            r.min
                                + Vec2::new(p::TABLE_INDEX + m::TABLE_CELL_PAD, m::TABLE_CELL_PAD),
                            progress.unwrap_or("Listening for the next input…"),
                        );
                    }
                },
            );
    });
    if !recording {
        let r = Rect::from_min_size(
            Pos2::new(
                rect.left() + m::CARD_PADDING,
                rect.bottom() - p::TABLE_FOOTER + theme::profiles::ICON_GAP,
            ),
            Vec2::new(w::icon_text_width(ui, "Add step"), theme::CONTROL_HEIGHT),
        );
        if w::icon_text_button(
            ui,
            Id::unique("macro-add-step"),
            r,
            Icon::Plus,
            "Add step",
            w::ButtonKind::Ghost,
            !testing,
        )
        .clicked()
        {
            let at = steps.last().map_or(0, |s| {
                s.at_us
                    + if let StepAction::DelayUs(us) = s.action {
                        us
                    } else {
                        0
                    }
            });
            state.dialog = Some(Dialog::Step(StepForm::new(
                steps.len(),
                MacroStep {
                    at_us: at,
                    action: StepAction::KeyDown(MacroKey::DesktopPhysical(String::new())),
                },
            )));
            state.focus = true;
        }
    }
}
