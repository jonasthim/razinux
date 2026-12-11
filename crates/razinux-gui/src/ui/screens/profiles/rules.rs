use super::*;
pub(super) fn show(
    ui: &mut Ui,
    width: f32,
    data: &Data<'_>,
    state: &mut PageState,
    actions: &mut Vec<Action>,
) {
    let id = Id::unique("profile-rules");
    let height = p::RULE_INSET
        + m::HAIRLINE * 2.
        + m::TABLE_HEADER
        + m::TABLE_ROW * (data.workspace.rules.len() + 1) as f32;
    let (r, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    panel(ui, r);
    let inner = r.shrink(p::RULE_INSET);
    let pattern_x = inner.left() + inner.width() * p::RULE_NAME_FRACTION;
    for (i, (x, text)) in [
        (inner.left() + m::TABLE_CELL_PAD, "WHEN THIS IS FOCUSED"),
        (pattern_x + m::TABLE_CELL_PAD, "WINDOW CLASS"),
        (inner.right() - p::RULE_PROFILE_FROM_RIGHT, "USE PROFILE"),
        (inner.right() - p::RULE_TOGGLE_FROM_RIGHT, "ON"),
    ]
    .into_iter()
    .enumerate()
    {
        w::label_at(
            ui,
            id.with(("head", i)),
            Pos2::new(x, inner.top() + p::SLOT_GAP),
            text,
            FontRole::Caps,
            theme::FAINT,
        );
    }
    for (i, rule) in data.workspace.rules.iter().enumerate() {
        let row = Rect::from_min_size(
            Pos2::new(
                inner.left(),
                inner.top() + m::TABLE_HEADER + i as f32 * m::TABLE_ROW,
            ),
            Vec2::new(inner.width(), m::TABLE_ROW),
        );
        ui.painter().line_segment(
            [row.left_top(), row.right_top()],
            egui::Stroke::new(m::HAIRLINE, theme::LINE),
        );
        let response = w::interaction(
            ui,
            id.with(rule.id),
            Rect::from_min_max(
                row.min,
                Pos2::new(
                    inner.right() - p::RULE_PROFILE_FROM_RIGHT - theme::GAP,
                    row.bottom(),
                ),
            ),
            &format!("Edit rule {}", rule.label),
            data.interactive,
        );
        label(
            ui,
            id.with((rule.id, "name")),
            row.min + Vec2::splat(m::TABLE_CELL_PAD),
            &rule.label,
            FontRole::BodyStrong,
        );
        w::label_at(
            ui,
            id.with((rule.id, "pattern")),
            Pos2::new(pattern_x + m::TABLE_CELL_PAD, row.top() + m::TABLE_CELL_PAD),
            &rule.window_class,
            FontRole::Mono,
            theme::MUTED,
        );
        let mut profile = rule.profile;
        let dropdown = Rect::from_min_size(
            Pos2::new(
                inner.right() - p::RULE_PROFILE_FROM_RIGHT,
                row.center().y - theme::CONTROL_HEIGHT / 2.,
            ),
            Vec2::new(p::RULE_PROFILE_WIDTH, theme::CONTROL_HEIGHT),
        );
        let choices: Vec<_> = data
            .workspace
            .profiles
            .iter()
            .map(|p| (p.id, p.name.as_str()))
            .collect();
        if scope(ui, dropdown, id.with((rule.id, "choice")), |ui| {
            w::dropdown(
                ui,
                Id::unique(("rule-profile", rule.id)),
                "Use profile",
                &mut profile,
                &choices,
                dropdown.width(),
            )
        })
        .changed()
        {
            let mut next = rule.clone();
            next.profile = profile;
            actions.push(Action::Edit(WorkspaceEdit::PutRule(next)));
        }
        let toggle = Rect::from_min_size(
            Pos2::new(
                inner.right() - p::RULE_TOGGLE_FROM_RIGHT,
                row.center().y - theme::CONTROL_HEIGHT / 2.,
            ),
            Vec2::new(p::RULE_TOGGLE_WIDTH, theme::CONTROL_HEIGHT),
        );
        let mut enabled = rule.enabled;
        if scope(ui, toggle, id.with((rule.id, "on-scope")), |ui| {
            w::compact_toggle(
                ui,
                Id::unique(("rule-enabled", rule.id)),
                &format!("Rule for {} enabled", rule.label),
                &mut enabled,
            )
        })
        .changed()
        {
            let mut next = rule.clone();
            next.enabled = enabled;
            actions.push(Action::Edit(WorkspaceEdit::PutRule(next)));
        }
        let remove = Rect::from_min_size(
            Pos2::new(
                inner.right() - p::RULE_REMOVE_FROM_RIGHT,
                row.center().y - theme::CONTROL_HEIGHT / 2.,
            ),
            Vec2::splat(theme::CONTROL_HEIGHT),
        );
        if w::icon_button(
            ui,
            Id::unique(("rule-remove", rule.id)),
            remove,
            "Remove rule",
            Icon::Trash,
            p::ICON_SIZE,
        )
        .clicked()
        {
            actions.push(Action::Edit(WorkspaceEdit::RemoveRule(rule.id)));
        }
        response.context_menu(|ui| {
            if ui.button("Edit rule").clicked() {
                state.open(Dialog::Rule(rule.clone()));
                ui.close();
            }
            if ui
                .add_enabled(i > 0, egui::Button::new("Move up"))
                .clicked()
            {
                actions.push(Action::Edit(WorkspaceEdit::MoveRule {
                    id: rule.id,
                    index: i - 1,
                }));
                ui.close();
            }
            if ui
                .add_enabled(
                    i + 1 < data.workspace.rules.len(),
                    egui::Button::new("Move down"),
                )
                .clicked()
            {
                actions.push(Action::Edit(WorkspaceEdit::MoveRule {
                    id: rule.id,
                    index: i + 1,
                }));
                ui.close();
            }
        });
        if response.clicked() {
            state.open(Dialog::Rule(rule.clone()));
        }
        if response.has_focus() && data.interactive && ui.is_enabled() {
            if i > 0
                && ui.input_mut(|input| input.consume_key(egui::Modifiers::ALT, egui::Key::ArrowUp))
            {
                actions.push(Action::Edit(WorkspaceEdit::MoveRule {
                    id: rule.id,
                    index: i - 1,
                }));
            }
            if i + 1 < data.workspace.rules.len()
                && ui.input_mut(|input| {
                    input.consume_key(egui::Modifiers::ALT, egui::Key::ArrowDown)
                })
            {
                actions.push(Action::Edit(WorkspaceEdit::MoveRule {
                    id: rule.id,
                    index: i + 1,
                }));
            }
        }
    }
    let row = Rect::from_min_size(
        Pos2::new(
            inner.left(),
            inner.top() + m::TABLE_HEADER + data.workspace.rules.len() as f32 * m::TABLE_ROW,
        ),
        Vec2::new(inner.width(), m::TABLE_ROW),
    );
    ui.painter().line_segment(
        [row.left_top(), row.right_top()],
        egui::Stroke::new(m::HAIRLINE, theme::LINE),
    );
    label(
        ui,
        id.with("fallback-name"),
        row.min + Vec2::splat(m::TABLE_CELL_PAD),
        "Anything else",
        FontRole::BodyStrong,
    );
    hint(
        ui,
        id.with("fallback-pattern"),
        Pos2::new(pattern_x + m::TABLE_CELL_PAD, row.top() + m::TABLE_CELL_PAD),
        "—",
    );
    if let Some(mut fallback) = data.workspace.fallback_profile {
        let field = Rect::from_min_size(
            Pos2::new(
                inner.right() - p::RULE_PROFILE_FROM_RIGHT,
                row.center().y - theme::CONTROL_HEIGHT / 2.,
            ),
            Vec2::new(p::RULE_PROFILE_WIDTH, theme::CONTROL_HEIGHT),
        );
        let choices: Vec<_> = data
            .workspace
            .profiles
            .iter()
            .map(|p| (p.id, p.name.as_str()))
            .collect();
        if scope(ui, field, id.with("fallback-choice"), |ui| {
            w::dropdown(
                ui,
                id.with("fallback"),
                "Fallback profile",
                &mut fallback,
                &choices,
                field.width(),
            )
        })
        .changed()
        {
            actions.push(Action::Edit(WorkspaceEdit::SetFallback(fallback)));
        }
    }
    ui.advance_cursor_after_rect(r);
    ui.add_space(p::SECTION_GAP);
    let note = Rect::from_min_size(ui.cursor().min, Vec2::new(width, p::RULE_NOTE_HEIGHT));
    paragraph(
        ui,
        id.with("note"),
        note,
        if data.picking_window {
            "KWin is waiting for a window. Press Escape to cancel."
        } else {
            data.foreground_note.unwrap_or(
                "Rules are checked top to bottom. The window class comes from your compositor.",
            )
        },
    );
    ui.allocate_rect(note, egui::Sense::hover());
}
