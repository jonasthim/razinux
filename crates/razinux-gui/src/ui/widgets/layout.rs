//! Shared visual/layout primitives from the supplied HTML specification.
use super::{accessible_galley, focus, galley, raw_interaction, text_center};
use crate::ui::theme::{self, FontRole, metrics as m};
use eframe::egui::{
    self, Color32, Id, InnerResponse, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui,
    Vec2, WidgetInfo,
};
#[derive(Debug, Clone, Copy)]
pub enum BadgeKind {
    Default,
    Ok,
    Accent,
    Caution,
    Danger,
    Muted,
}
impl BadgeKind {
    pub(super) fn colours(self, ui: &Ui) -> (Color32, Color32) {
        match self {
            Self::Default => (theme::TEXT, theme::RAISED),
            Self::Ok => (theme::OK, theme::OK_TINT),
            Self::Accent => (theme::accent(ui), theme::accent_tint(ui)),
            Self::Caution => (theme::CAUTION, theme::CAUTION_TINT),
            Self::Danger => (theme::DANGER, theme::DANGER_TINT),
            Self::Muted => (theme::MUTED, theme::RAISED),
        }
    }
}
pub fn badge(ui: &mut Ui, label: &str, kind: BadgeKind) -> Response {
    let (fg, bg) = kind.colours(ui);
    let g = galley(ui, label, FontRole::Badge, fg);
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(g.size().x + 2. * m::BADGE_PAD_X, m::BADGE_HEIGHT),
        Sense::hover(),
    );
    ui.painter().rect_filled(rect, m::BADGE_RADIUS, bg);
    accessible_galley(ui, response.id, rect.center() - g.size() / 2., g, fg)
}
pub fn chip(ui: &mut Ui, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(m::NUMBER_CHIP), Sense::hover());
    ui.painter()
        .circle_filled(rect.center(), m::NUMBER_CHIP / 2., theme::HOVER);
    let g = galley(ui, label, FontRole::Chip, theme::TEXT);
    accessible_galley(
        ui,
        response.id,
        rect.center() - g.size() / 2.,
        g,
        theme::TEXT,
    )
}
pub fn card<R>(ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    egui::Frame::new()
        .fill(theme::PANEL)
        .stroke(Stroke::new(m::HAIRLINE, theme::LINE))
        .corner_radius(theme::RADIUS_CARD)
        .inner_margin(m::CARD_PADDING)
        .show(ui, |ui| {
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = m::CARD_GAP;
                body(ui)
            })
            .inner
        })
}
/// A keyboard-accessible disclosure using the standard ghost button and tokens.
pub fn details<R>(ui: &mut Ui, id: Id, label: &str, body: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let state = id.with("open");
    let mut open = ui.data_mut(|data| data.get_temp::<bool>(state).unwrap_or(false));
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(
            super::icon_button_width(ui, label).min(ui.available_width()),
            theme::CONTROL_HEIGHT,
        ),
        Sense::hover(),
    );
    let response = super::labelled_icon_button(
        ui,
        id,
        rect,
        label,
        if open {
            crate::ui::icons::Icon::Down
        } else {
            crate::ui::icons::Icon::Right
        },
        false,
        super::ButtonKind::Ghost,
        true,
    );
    if response.clicked() {
        open = !open;
        ui.data_mut(|data| data.insert_temp(state, open));
    }
    ui.ctx()
        .accesskit_node_builder(id, |node| node.set_expanded(open));
    open.then(|| body(ui))
}
pub fn key_value(ui: &mut Ui, label: &str, value: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), m::KEY_VALUE_HEIGHT),
        Sense::hover(),
    );
    ui.painter().line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(m::HAIRLINE, theme::LINE),
    );
    let label_galley = galley(ui, label, FontRole::Body, theme::MUTED);
    let value_galley = galley(ui, value, FontRole::Body, theme::TEXT);
    let label_right = rect.left() + label_galley.size().x + m::CARD_GAP;
    accessible_galley(
        ui,
        response.id.with("label"),
        Pos2::new(rect.left(), rect.center().y - label_galley.size().y / 2.),
        label_galley,
        theme::MUTED,
    );
    let value_id = response.id.with("value");
    let value_left = rect.right() - value_galley.size().x;
    if value_left < label_right && !value.is_empty() {
        super::elided_label(
            ui,
            value_id,
            Rect::from_min_max(
                Pos2::new(label_right.min(rect.right()), rect.top()),
                rect.max,
            ),
            value,
            FontRole::Body,
            theme::TEXT,
        );
    } else {
        accessible_galley(
            ui,
            value_id,
            Pos2::new(value_left, rect.center().y - value_galley.size().y / 2.),
            value_galley,
            theme::TEXT,
        );
    }
    response
}
/// Allocation only; cells may contain shared editing widgets as well as text.
pub fn table_row<R>(
    ui: &mut Ui,
    widths: &[f32],
    header: bool,
    mut cell: impl FnMut(&mut Ui, usize) -> R,
) -> Vec<R> {
    let height = if header {
        m::TABLE_HEADER
    } else {
        m::TABLE_ROW
    };
    let width = widths.iter().sum();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    if !header {
        ui.painter().line_segment(
            [rect.left_top(), rect.right_top()],
            Stroke::new(m::HAIRLINE, theme::LINE),
        );
    }
    let mut x = rect.left();
    let mut result = vec![];
    for (i, width) in widths.iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(x + m::TABLE_CELL_PAD, rect.top()),
            Vec2::new((*width - 2. * m::TABLE_CELL_PAD).max(0.), height),
        );
        result.push(
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(rect)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
                |ui| cell(ui, i),
            )
            .inner,
        );
        x += width;
    }
    result
}
pub fn stage(ui: &mut Ui, size: Vec2, radius: f32) -> (Rect, Response) {
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    stage_at(ui, rect, radius, theme::BASE);
    (rect, response)
}
pub fn stage_at(ui: &Ui, rect: Rect, radius: f32, fill: Color32) {
    ui.painter().rect(
        rect,
        radius,
        fill,
        Stroke::new(m::HAIRLINE, theme::LINE),
        StrokeKind::Inside,
    );
    let painter = ui.painter().with_clip_rect(rect.shrink(m::HAIRLINE));
    let mut x = rect.left() + m::GRID_OFFSET + m::GRID_PITCH / 2.;
    while x < rect.right() {
        let mut y = rect.top() + m::GRID_OFFSET + m::GRID_PITCH / 2.;
        while y < rect.bottom() {
            let inner = rect.shrink(radius);
            let dx = (inner.left() - x).max(x - inner.right()).max(0.);
            let dy = (inner.top() - y).max(y - inner.bottom()).max(0.);
            if dx * dx + dy * dy <= (radius - m::GRID_DOT).max(0.).powi(2) {
                painter.circle_filled(Pos2::new(x, y), m::GRID_DOT, theme::LINE_STRONG);
            }
            y += m::GRID_PITCH;
        }
        x += m::GRID_PITCH;
    }
}
pub fn effect_tile(ui: &mut Ui, id: Id, label: &str, selected: bool, width: f32) -> Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, m::EFFECT_HEIGHT), Sense::hover());
    let response = raw_interaction(ui, id, rect, ui.is_enabled(), Sense::click());
    ui.painter().rect(
        rect,
        theme::RADIUS_CONTROL,
        if selected {
            theme::accent_tint(ui)
        } else if response.hovered() {
            theme::HOVER
        } else {
            theme::RAISED
        },
        Stroke::new(
            m::HAIRLINE,
            if selected {
                theme::accent(ui)
            } else {
                theme::LINE_STRONG
            },
        ),
        StrokeKind::Inside,
    );
    text_center(
        ui,
        rect.center(),
        label,
        FontRole::Button,
        if selected || response.hovered() {
            theme::TEXT
        } else {
            theme::MUTED
        },
    );
    focus(ui, &response, rect, theme::RADIUS_CONTROL);
    response
        .widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), selected, label));
    response.on_hover_text(label)
}
pub fn swatch(ui: &mut Ui, id: Id, color: Color32, selected: bool) -> Response {
    let label = format!("#{:02X}{:02X}{:02X}", color.r(), color.g(), color.b());
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(m::SWATCH_SIZE), Sense::hover());
    let response = raw_interaction(ui, id, rect, ui.is_enabled(), Sense::click());
    ui.painter().rect_filled(rect, m::SWATCH_RADIUS, color);
    if selected {
        ui.painter().rect_stroke(
            rect,
            m::SWATCH_RADIUS,
            Stroke::new(m::SWATCH_STROKE, theme::TEXT),
            StrokeKind::Inside,
        );
    }
    focus(ui, &response, rect, m::SWATCH_RADIUS);
    response
        .widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), selected, &label));
    response.on_hover_text(label)
}
pub fn section_heading(ui: &mut Ui, label: &str) {
    let g = galley(ui, label, FontRole::SectionHeading, theme::TEXT);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), g.size().y), Sense::hover());
    accessible_galley(ui, response.id, rect.min, g, theme::TEXT);
}
pub fn hint(ui: &mut Ui, label: &str) {
    let g = super::wrapped_galley(
        ui,
        label,
        FontRole::Hint,
        theme::MUTED,
        ui.available_width(),
    );
    let (rect, response) = ui.allocate_exact_size(g.size(), Sense::hover());
    accessible_galley(ui, response.id, rect.min, g, theme::MUTED);
}

pub fn table_header(ui: &mut Ui, columns: &[(&str, f32)]) {
    let widths: Vec<_> = columns.iter().map(|(_, width)| *width).collect();
    table_row(ui, &widths, true, |ui, index| {
        let label = columns[index].0.to_uppercase();
        let g = galley(ui, &label, FontRole::Caps, theme::FAINT);
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), g.size().y), Sense::hover());
        accessible_galley(ui, response.id, rect.min, g, theme::FAINT);
    });
}

pub fn badge_icon_at(
    ui: &Ui,
    id: Id,
    pos: Pos2,
    label: &str,
    kind: BadgeKind,
    icon: crate::ui::icons::Icon,
) -> Response {
    let (fg, bg) = kind.colours(ui);
    let g = galley(ui, label, FontRole::Badge, fg);
    let rect = Rect::from_min_size(
        pos,
        Vec2::new(
            g.size().x + 2. * m::BADGE_PAD_X + m::BADGE_ICON + m::BADGE_GAP,
            m::BADGE_HEIGHT,
        ),
    );
    ui.painter().rect_filled(rect, m::BADGE_RADIUS, bg);
    icon.paint(
        ui,
        Rect::from_center_size(
            Pos2::new(
                rect.left() + m::BADGE_PAD_X + m::BADGE_ICON / 2.,
                rect.center().y,
            ),
            Vec2::splat(m::BADGE_ICON),
        ),
        fg,
    );
    accessible_galley(
        ui,
        id,
        Pos2::new(
            rect.left() + m::BADGE_PAD_X + m::BADGE_ICON + m::BADGE_GAP,
            rect.center().y - g.size().y / 2.,
        ),
        g,
        fg,
    )
}

/// A sensitivity stage uses the same keyboard/focus contract as other controls.
pub fn sensitivity_stage(
    ui: &Ui,
    id: Id,
    rect: Rect,
    index: usize,
    value: &str,
    active: bool,
) -> Response {
    let title = sensitivity_stage_label(index + 1, active);
    let response = super::interaction(ui, id, rect, &title, true);
    paint_sensitivity_stage(ui, id, rect, &title, value, active, response.hovered());
    response
}

pub(crate) fn sensitivity_stage_readout(
    ui: &Ui,
    id: Id,
    rect: Rect,
    number: usize,
    value: &str,
    active: bool,
) {
    let title = sensitivity_stage_label(number, active);
    paint_sensitivity_stage(ui, id, rect, &title, value, active, false);
}

fn sensitivity_stage_label(number: usize, active: bool) -> String {
    format!("Stage {number}{}", if active { " · active" } else { "" })
}

fn paint_sensitivity_stage(
    ui: &Ui,
    id: Id,
    rect: Rect,
    title: &str,
    value: &str,
    active: bool,
    hovered: bool,
) {
    use crate::ui::theme::mouse as p;
    ui.painter().rect(
        rect,
        m::SENSITIVITY_STAGE_RADIUS,
        if active {
            theme::accent_tint(ui)
        } else if hovered {
            theme::HOVER
        } else {
            theme::RAISED
        },
        Stroke::new(
            m::HAIRLINE,
            if active {
                theme::accent(ui)
            } else {
                theme::LINE_STRONG
            },
        ),
        StrokeKind::Inside,
    );
    super::label_at(
        ui,
        id.with("label"),
        rect.min + Vec2::splat(p::STAGE_PADDING),
        title,
        FontRole::Caps,
        if active { theme::TEXT } else { theme::MUTED },
    );
    let value_role = if galley(ui, value, FontRole::StageNumber, theme::TEXT)
        .size()
        .x
        > rect.width() - p::STAGE_PADDING * 2.
    {
        FontRole::OverviewValue
    } else {
        FontRole::StageNumber
    };
    super::label_at(
        ui,
        id.with("value"),
        Pos2::new(
            rect.left() + p::STAGE_PADDING,
            rect.bottom() - p::STAGE_PADDING - value_role.size(),
        ),
        value,
        value_role,
        theme::TEXT,
    );
}
pub fn diagram_number(ui: &Ui, id: Id, centre: Pos2, index: usize) -> Response {
    let r = crate::ui::theme::mouse::CALL_OUT_RADIUS;
    ui.painter().circle(
        centre,
        r,
        theme::HOVER,
        Stroke::new(m::HAIRLINE, theme::FAINT),
    );
    super::label_center(
        ui,
        id,
        centre,
        &(index + 1).to_string(),
        FontRole::Chip,
        theme::TEXT,
    )
}

pub fn diagram_marker(ui: &Ui, id: Id, centre: Pos2, index: usize, label: &str) {
    let response = diagram_number(ui, id, centre, index).on_hover_text(label);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Label,
            ui.is_enabled(),
            format!("{} · {label}", index + 1),
        )
    });
}

pub fn diagram_callout(
    ui: &Ui,
    id: Id,
    bounds: Rect,
    anchors: [[f32; 2]; 2],
    index: usize,
    label: &str,
) {
    let [centre, target] = anchors
        .map(|[x, y]| bounds.min + bounds.size() * Vec2::new(x, y) / theme::mouse::ANCHOR_SCALE);
    ui.painter()
        .line_segment([centre, target], Stroke::new(m::HAIRLINE, theme::FAINT));
    diagram_marker(ui, id, centre, index, label);
}

pub fn layer_row(
    ui: &Ui,
    id: Id,
    rect: Rect,
    name: &str,
    description: &str,
    selected: bool,
) -> Response {
    use crate::ui::{
        icons::Icon,
        theme::{keyboard as k, shell as s},
    };
    let response = raw_interaction(ui, id, rect, ui.is_enabled(), Sense::click_and_drag());
    ui.painter().rect(
        rect,
        theme::RADIUS_CONTROL,
        if selected {
            theme::RAISED
        } else {
            theme::PANEL
        },
        Stroke::new(
            m::HAIRLINE,
            if selected {
                theme::accent(ui)
            } else {
                theme::LINE
            },
        ),
        StrokeKind::Inside,
    );
    Icon::Grip.paint(
        ui,
        Rect::from_center_size(
            Pos2::new(
                rect.left() + k::LAYER_ROW_INSET + m::BUTTON_PAD_X / 2.,
                rect.center().y,
            ),
            Vec2::splat(m::BUTTON_PAD_X),
        ),
        theme::FAINT,
    );
    let g = galley(ui, name, FontRole::BodyStrong, theme::TEXT);
    let x = rect.left() + k::LAYER_LABEL_X;
    let desc_x = x + g.size().x + s::BRAND_GAP;
    let clipped = ui.painter().with_clip_rect(Rect::from_min_max(
        rect.min,
        Pos2::new(
            rect.right() - m::TOGGLE_WIDTH - k::LAYER_ROW_INSET * 2.,
            rect.bottom(),
        ),
    ));
    clipped.galley(
        Pos2::new(x, rect.center().y - g.size().y / 2.),
        g,
        theme::TEXT,
    );
    let g = galley(ui, description, FontRole::Hint, theme::MUTED);
    clipped.galley(
        Pos2::new(desc_x, rect.center().y - g.size().y / 2.),
        g,
        theme::MUTED,
    );
    response.widget_info(|| {
        WidgetInfo::selected(
            Role::Button,
            ui.is_enabled(),
            selected,
            format!("Layer {name}"),
        )
    });
    focus(ui, &response, rect, theme::RADIUS_CONTROL);
    super::describe(ui, &response, description);
    response.on_hover_text(format!("{name}\n{description}\nSelect or drag to reorder. Alt+Up/Down moves, Delete removes, Ctrl+D duplicates."))
}

pub fn key_badge(ui: &Ui, id: Id, pos: Pos2, label: &str) -> Response {
    let g = galley(ui, label, FontRole::Mono, theme::TEXT);
    let rect = Rect::from_min_size(
        pos,
        Vec2::new(
            g.size().x + crate::ui::theme::keyboard::KEY_BADGE_PAD * 2.,
            crate::ui::theme::shell::KEY_HINT_HEIGHT,
        ),
    );
    ui.painter().rect(
        rect,
        crate::ui::theme::shell::KEY_HINT_RADIUS,
        theme::CHROME,
        Stroke::new(m::HAIRLINE, theme::LINE_STRONG),
        StrokeKind::Inside,
    );
    accessible_galley(ui, id, rect.center() - g.size() / 2., g, theme::TEXT)
}
