use super::*;
use razinux_core::workspace::Macro;
fn assignment_name(value: &Assignment, macros: &[Macro]) -> String {
    match value {
        Assignment::Mouse(v) => match v {
            MouseAction::LeftClick => "Left click",
            MouseAction::RightClick => "Right click",
            MouseAction::MiddleClick => "Middle click",
            MouseAction::Forward => "Forward",
            MouseAction::Back => "Back",
            MouseAction::ScrollUp => "Scroll up",
            MouseAction::ScrollDown => "Scroll down",
        }
        .into(),
        Assignment::Key(v) => format!("Key: {v}"),
        Assignment::Macro(id) => format!(
            "Macro: {}",
            macros
                .iter()
                .find(|m| m.id == *id)
                .map_or("Unavailable", |m| m.name.as_str())
        ),
        Assignment::Media(v) => format!(
            "Media: {}",
            match v {
                MediaKey::PlayPause => "Play / pause",
                MediaKey::Next => "Next",
                MediaKey::Previous => "Previous",
                MediaKey::VolumeUp => "Volume up",
                MediaKey::VolumeDown => "Volume down",
                MediaKey::Mute => "Mute",
            }
        ),
        Assignment::CycleStage => "Cycle sensitivity stage".into(),
        Assignment::HoldLayer => "Hold for second layer".into(),
        Assignment::Disabled => "Disabled".into(),
    }
}
pub(super) fn buttons(
    ui: &mut Ui,
    rect: Rect,
    data: &PageData<'_>,
    settings: &MouseSettings,
    state: &mut DevicePageState,
) -> Vec<PageAction> {
    let d = data.device;
    let id = Id::unique(("mouse-buttons", d.id));
    let mut actions = vec![];
    if !mapped(d, Capability::Buttons) {
        return super::super::device::not_mapped(ui, rect, data, "Buttons", Capability::Buttons);
    }
    header(
        ui,
        rect,
        id,
        "Buttons",
        "Remap any button to a key, a macro or a device function.",
        !d.connected,
    );

    let labels = ["Base layer", "Second layer"];
    let width = w::segmented_width(ui, &labels);
    let r = Rect::from_min_size(
        Pos2::new(rect.right() - width, rect.top() + m::CARD_PADDING),
        Vec2::new(width, theme::CONTROL_HEIGHT),
    );
    scope(ui, r, id.with("layer-scope"), |ui| {
        w::segmented(
            ui,
            id.with("layer"),
            &mut state.layer,
            &[(0, labels[0]), (1, labels[1])],
        )
    });
    state.layer = state.layer.min(settings.buttons.len() - 1);
    let top = rect.top() + p::HEADER_HEIGHT;
    let right = rect.right() - p::BUTTONS_RIGHT;
    let stage = Rect::from_min_size(
        Pos2::new(rect.left(), top),
        Vec2::new(right - rect.left() - theme::GAP, m::DEVICE_STAGE_HEIGHT),
    );
    w::stage_at(ui, stage, theme::RADIUS_STAGE, theme::BASE);
    if let Some(art) = art::paint(
        ui,
        id.with("art"),
        Rect::from_center_size(stage.center(), p::ART_BUTTONS.into()),
        d.kind,
        colour(data.settings),
    ) {
        for (i, button) in d.limits.buttons.iter().enumerate() {
            if let Some([x, y]) = button.diagram_anchor {
                w::diagram_number(
                    ui,
                    id.with(("number", i)),
                    art.min
                        + Vec2::new(
                            f32::from(x) / p::ANCHOR_SCALE * art.width(),
                            f32::from(y) / p::ANCHOR_SCALE * art.height(),
                        ),
                    i,
                );
            }
        }
    }
    let table = Rect::from_min_size(
        Pos2::new(right, top),
        Vec2::new(p::BUTTONS_RIGHT, m::DEVICE_STAGE_HEIGHT),
    );
    panel(ui, table);
    let inside = table.shrink2(Vec2::new(p::TABLE_PAD_X, p::TABLE_PAD_Y));
    for (text, x) in [
        ("No.", inside.left()),
        ("Button", inside.left() + p::NUMBER_COLUMN),
        (
            "Assignment",
            inside.left() + p::NUMBER_COLUMN + p::NAME_COLUMN,
        ),
    ] {
        w::label_at(
            ui,
            id.with(("header", text)),
            Pos2::new(x + m::TABLE_CELL_PAD, inside.top() + p::TABLE_PAD_Y),
            &text.to_uppercase(),
            FontRole::Caps,
            theme::FAINT,
        );
    }
    let list = Rect::from_min_max(
        inside.min + Vec2::new(s::ZERO, m::TABLE_HEADER),
        inside.max - Vec2::new(s::ZERO, p::MAINTENANCE_ROW),
    );
    let defaults = [
        Assignment::Mouse(MouseAction::LeftClick),
        Assignment::Mouse(MouseAction::RightClick),
        Assignment::Mouse(MouseAction::MiddleClick),
        Assignment::Mouse(MouseAction::Forward),
        Assignment::Mouse(MouseAction::Back),
        Assignment::CycleStage,
        Assignment::Media(MediaKey::PlayPause),
        Assignment::Media(MediaKey::Next),
        Assignment::Media(MediaKey::Previous),
        Assignment::Media(MediaKey::VolumeUp),
        Assignment::Media(MediaKey::VolumeDown),
        Assignment::Media(MediaKey::Mute),
        Assignment::HoldLayer,
        Assignment::Disabled,
    ];
    scope(ui, list, id.with("list"), |ui| {
        egui::ScrollArea::vertical()
            .id_salt(id.with("scroll"))
            .show(ui, |ui| {
                let origin = ui.cursor().min;
                for (i, (definition, current)) in d
                    .limits
                    .buttons
                    .iter()
                    .zip(&settings.buttons[state.layer])
                    .enumerate()
                {
                    let y = origin.y + i as f32 * m::TABLE_ROW;
                    let r = Rect::from_min_size(
                        Pos2::new(list.left(), y),
                        Vec2::new(list.width(), m::TABLE_ROW),
                    );
                    ui.allocate_rect(r, egui::Sense::hover());
                    ui.painter().line_segment(
                        [r.left_top(), r.right_top()],
                        egui::Stroke::new(m::HAIRLINE, theme::LINE),
                    );
                    scope(
                        ui,
                        Rect::from_min_size(
                            r.min
                                + Vec2::new(
                                    m::TABLE_CELL_PAD,
                                    (m::TABLE_ROW - m::NUMBER_CHIP) / 2.,
                                ),
                            Vec2::splat(m::NUMBER_CHIP),
                        ),
                        id.with(("chip", i)),
                        |ui| w::chip(ui, &(i + 1).to_string()),
                    );
                    label(
                        ui,
                        id.with(("name", i)),
                        r.min
                            + Vec2::new(
                                p::NUMBER_COLUMN + m::TABLE_CELL_PAD,
                                (m::TABLE_ROW - FontRole::Body.size()) / 2.,
                            ),
                        &definition.label,
                        FontRole::BodyStrong,
                    );
                    let select = Rect::from_min_max(
                        Pos2::new(
                            r.left() + p::NUMBER_COLUMN + p::NAME_COLUMN + m::TABLE_CELL_PAD,
                            r.top() + (m::TABLE_ROW - theme::CONTROL_HEIGHT) / 2.,
                        ),
                        Pos2::new(r.right() - m::TABLE_CELL_PAD, r.bottom()),
                    );
                    let mut available: Vec<_> = defaults.iter().cloned().map(Some).collect();
                    if mapped(d, Capability::Macros) {
                        available.extend(data.macros.iter().map(|m| Some(Assignment::Macro(m.id))))
                    }
                    if !available.contains(&Some(current.clone())) {
                        available.insert(0, Some(current.clone()))
                    }
                    available.push(None);
                    let names: Vec<_> = available
                        .iter()
                        .map(|v| {
                            v.as_ref().map_or_else(
                                || "Keyboard key…".into(),
                                |v| assignment_name(v, data.macros),
                            )
                        })
                        .collect();
                    let choices: Vec<_> = available
                        .iter()
                        .cloned()
                        .zip(names.iter().map(String::as_str))
                        .collect();
                    let mut value = Some(current.clone());
                    let response = scope(ui, select, id.with(("assign-scope", i)), |ui| {
                        w::dropdown(
                            ui,
                            id.with(("assignment", i)),
                            &format!("Assignment for {}", definition.label),
                            &mut value,
                            &choices,
                            select.width(),
                        )
                    });
                    if state.focus_button == Some(i) {
                        ui.scroll_to_rect(r, Some(egui::Align::Center));
                        response.request_focus();
                        state.focus_button = None;
                    }
                    if response.changed() {
                        if let Some(value) = value {
                            actions.push(PageAction::Edit(MouseEdit::Assign {
                                layer: state.layer,
                                button: i,
                                value,
                            }))
                        } else {
                            state.key_edit = Some((
                                state.layer,
                                i,
                                if let Assignment::Key(code) = current {
                                    code.clone()
                                } else {
                                    String::new()
                                },
                            ))
                        }
                    }
                }
            });
    });
    paragraph(
        ui,
        id.with("left-click-hint"),
        Rect::from_min_max(
            Pos2::new(
                inside.left() + m::TABLE_CELL_PAD,
                (list.top() + d.limits.buttons.len() as f32 * m::TABLE_ROW).min(list.bottom())
                    + m::CARD_GAP,
            ),
            inside.max,
        ),
        "Left click stays assigned to at least one button so the mouse is always usable.",
    );
    actions
}
