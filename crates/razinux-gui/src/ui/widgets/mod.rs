//! Shared shell primitives; later steps extend these with editing controls.
use super::{
    icons::Icon,
    theme::{self, FontRole},
};
use eframe::egui::{
    self, Color32, Id, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo,
};
#[derive(Debug, Clone, Copy)]
pub enum ButtonKind {
    Normal,
    Primary,
    Ghost,
    Danger,
}
pub fn galley(ui: &Ui, text: &str, role: FontRole, color: Color32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.append(text, theme::shell::ZERO, role.format(color));
    ui.painter().layout_job(job)
}
pub fn text(ui: &Ui, pos: Pos2, text: &str, role: FontRole, color: Color32) {
    ui.painter()
        .galley(pos, galley(ui, text, role, color), color);
}
pub fn text_center(ui: &Ui, center: Pos2, text: &str, role: FontRole, color: Color32) {
    let g = galley(ui, text, role, color);
    ui.painter().galley(center - g.size() / 2., g, color);
}
pub(super) fn raw_interaction(
    ui: &Ui,
    id: Id,
    rect: Rect,
    enabled: bool,
    sense: Sense,
) -> Response {
    ui.interact(rect, id, if enabled { sense } else { Sense::hover() })
}
pub(super) fn focus(ui: &Ui, response: &Response, rect: Rect, radius: f32) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(theme::metrics::FOCUS_OFFSET),
            radius,
            Stroke::new(theme::metrics::FOCUS_WIDTH, theme::accent(ui)),
            StrokeKind::Outside,
        );
    }
}
pub fn interaction(ui: &Ui, id: Id, rect: Rect, label: &str, enabled: bool) -> Response {
    let response = raw_interaction(ui, id, rect, enabled, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    focus(ui, &response, rect, theme::RADIUS_CONTROL);
    response.on_hover_text(label)
}
pub fn button_width(ui: &Ui, label: &str) -> f32 {
    galley(ui, label, FontRole::Button, theme::TEXT).size().x + 2. * theme::metrics::BUTTON_PAD_X
}
pub fn button(
    ui: &Ui,
    id: Id,
    rect: Rect,
    label: &str,
    kind: ButtonKind,
    enabled: bool,
) -> Response {
    let response = interaction(ui, id, rect, label, enabled);
    let hovered = response.hovered() && enabled;
    let (fill, stroke, fg) = match kind {
        ButtonKind::Normal => (
            if hovered { theme::HOVER } else { theme::RAISED },
            theme::LINE_STRONG,
            theme::TEXT,
        ),
        ButtonKind::Primary => (
            if hovered {
                theme::accent(ui).gamma_multiply(theme::metrics::PRIMARY_HOVER_BRIGHTNESS)
            } else {
                theme::accent(ui)
            },
            theme::accent(ui),
            theme::ACCENT_INK,
        ),
        ButtonKind::Ghost => (
            if hovered {
                theme::RAISED
            } else {
                Color32::TRANSPARENT
            },
            Color32::TRANSPARENT,
            theme::MUTED,
        ),
        ButtonKind::Danger => (theme::DANGER, theme::DANGER, theme::DANGER_INK),
    };
    let alpha = if enabled {
        1.
    } else {
        ui.visuals().disabled_alpha
    };
    ui.painter().rect(
        rect,
        theme::RADIUS_CONTROL,
        fill.gamma_multiply(alpha),
        Stroke::new(theme::metrics::HAIRLINE, stroke.gamma_multiply(alpha)),
        StrokeKind::Inside,
    );
    text_center(
        ui,
        rect.center(),
        label,
        FontRole::Button,
        fg.gamma_multiply(alpha),
    );
    response
}
pub fn icon_button(ui: &Ui, id: Id, rect: Rect, label: &str, icon: Icon, size: f32) -> Response {
    let response = interaction(ui, id, rect, label, true);
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, theme::shell::WINDOW_BUTTON_RADIUS, theme::RAISED);
    }
    icon.paint(
        ui,
        Rect::from_center_size(rect.center(), egui::Vec2::splat(size)),
        if response.hovered() {
            theme::TEXT
        } else {
            theme::MUTED
        },
    );
    response
}
pub fn wrapped_galley(
    ui: &Ui,
    text: &str,
    role: FontRole,
    color: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.append(text, theme::shell::ZERO, role.format(color));
    job.wrap.max_width = width;
    ui.painter().layout_job(job)
}
/// Painter placement with a real accessible text node, used by floating overlays.
pub fn accessible_galley(
    ui: &Ui,
    id: Id,
    pos: Pos2,
    galley: std::sync::Arc<egui::Galley>,
    color: Color32,
) -> Response {
    let response = ui.interact(Rect::from_min_size(pos, galley.size()), id, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, ui.is_enabled(), galley.text()));
    ui.painter()
        .galley(pos - galley.rect.min.to_vec2(), galley, color);
    response
}
/// A bounded single-line label retains its full accessible name and tooltip.
pub fn elided_label(
    ui: &Ui,
    id: Id,
    rect: Rect,
    text: &str,
    role: FontRole,
    color: Color32,
) -> Response {
    let mut job = egui::text::LayoutJob::default();
    job.append(text, theme::shell::ZERO, role.format(color));
    job.wrap.max_width = rect.width().max(theme::shell::ZERO);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    let response = ui.interact(rect, id, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, ui.is_enabled(), text));
    ui.painter()
        .with_clip_rect(rect.intersect(ui.clip_rect()))
        .galley(
            egui::pos2(rect.left(), rect.center().y - galley.size().y / 2.)
                - galley.rect.min.to_vec2(),
            galley,
            color,
        );
    response.on_hover_text(text)
}
pub fn describe(ui: &Ui, response: &Response, description: &str) {
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_description(description));
}
mod controls;
mod layout;
mod macro_playback;
pub use controls::*;
pub use layout::*;
pub(crate) use macro_playback::MacroPlaybackDraft;

pub fn label_at(
    ui: &Ui,
    id: Id,
    pos: Pos2,
    text: &str,
    role: FontRole,
    color: Color32,
) -> Response {
    accessible_galley(ui, id, pos, galley(ui, text, role, color), color)
}
pub fn label_center(
    ui: &Ui,
    id: Id,
    pos: Pos2,
    text: &str,
    role: FontRole,
    color: Color32,
) -> Response {
    let g = galley(ui, text, role, color);
    accessible_galley(ui, id, pos - g.size() / 2., g, color)
}
pub fn panel_at(ui: &Ui, rect: Rect, radius: f32, fill: Color32) {
    ui.painter().rect(
        rect,
        radius,
        fill,
        Stroke::new(theme::metrics::HAIRLINE, theme::LINE),
        StrokeKind::Inside,
    );
}
pub fn badge_at(ui: &mut Ui, id: Id, pos: Pos2, label: &str, kind: BadgeKind) -> Response {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(id)
            .max_rect(Rect::from_min_size(
                pos,
                egui::Vec2::new(button_width(ui, label), theme::metrics::BADGE_HEIGHT),
            ))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    badge(&mut child, label, kind)
}
pub fn icon_button_width(ui: &Ui, label: &str) -> f32 {
    button_width(ui, label) + theme::home::BUTTON_ICON + theme::home::ICON_GAP
}
#[allow(clippy::too_many_arguments)]
pub fn labelled_icon_button(
    ui: &Ui,
    id: Id,
    rect: Rect,
    label: &str,
    icon: Icon,
    trailing: bool,
    kind: ButtonKind,
    enabled: bool,
) -> Response {
    let response = button(ui, id, rect, "", kind, enabled);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    let fg = match kind {
        ButtonKind::Primary => theme::ACCENT_INK,
        ButtonKind::Danger => theme::DANGER_INK,
        ButtonKind::Ghost => theme::MUTED,
        ButtonKind::Normal => theme::TEXT,
    };
    let fg = if enabled {
        fg
    } else {
        fg.gamma_multiply(ui.visuals().disabled_alpha)
    };
    let g = galley(ui, label, FontRole::Button, fg);
    let icon_size = theme::home::BUTTON_ICON;
    let width = g.size().x + icon_size + theme::home::ICON_GAP;
    let left = rect.center().x - width / 2.;
    let (text_x, icon_x) = if trailing {
        (left, left + g.size().x + theme::home::ICON_GAP)
    } else {
        (left + icon_size + theme::home::ICON_GAP, left)
    };
    ui.painter()
        .galley(Pos2::new(text_x, rect.center().y - g.size().y / 2.), g, fg);
    icon.paint(
        ui,
        Rect::from_center_size(
            Pos2::new(icon_x + icon_size / 2., rect.center().y),
            egui::Vec2::splat(icon_size),
        ),
        fg,
    );
    response.on_hover_text(label)
}

/// Dashed outline used by the handoff's empty-state plug well.
pub fn dashed_panel_at(ui: &Ui, rect: Rect, radius: f32, color: Color32) {
    let mut points = vec![];
    for (center, start) in [
        (
            rect.left_top() + egui::vec2(radius, radius),
            std::f32::consts::PI,
        ),
        (
            rect.right_top() + egui::vec2(-radius, radius),
            -std::f32::consts::FRAC_PI_2,
        ),
        (rect.right_bottom() + egui::vec2(-radius, -radius), 0.),
        (
            rect.left_bottom() + egui::vec2(radius, -radius),
            std::f32::consts::FRAC_PI_2,
        ),
    ] {
        for index in 0..=theme::home::CURVE_SEGMENTS {
            let angle = start
                + std::f32::consts::FRAC_PI_2 * index as f32 / theme::home::CURVE_SEGMENTS as f32;
            points.push(center + egui::Vec2::angled(angle) * radius);
        }
    }
    points.push(points[0]);
    ui.painter().extend(egui::Shape::dashed_line(
        &points,
        Stroke::new(theme::metrics::HAIRLINE, color),
        theme::home::EMPTY_DASH,
        theme::home::EMPTY_DASH,
    ));
}

pub fn centred_wrapped_galley(
    ui: &Ui,
    text: &str,
    role: FontRole,
    color: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.append(text, theme::shell::ZERO, role.format(color));
    job.wrap.max_width = width;
    job.halign = egui::Align::Center;
    ui.painter().layout_job(job)
}

mod keyboard;
pub use keyboard::*;

pub fn icon_text_width(ui: &Ui, label: &str) -> f32 {
    button_width(ui, label) + theme::profiles::ICON_SIZE + theme::profiles::ICON_GAP
}
pub fn icon_text_button(
    ui: &Ui,
    id: Id,
    rect: Rect,
    icon: crate::ui::icons::Icon,
    label: &str,
    kind: ButtonKind,
    enabled: bool,
) -> Response {
    let response = button(ui, id, rect, "", kind, enabled);
    let color = if matches!(kind, ButtonKind::Primary) {
        theme::ACCENT_INK
    } else {
        theme::TEXT
    };
    let width = icon_text_width(ui, label) - theme::metrics::BUTTON_PAD_X * 2.;
    let start = rect.center().x - width / 2.;
    icon.paint(
        ui,
        Rect::from_center_size(
            egui::pos2(start + theme::profiles::ICON_SIZE / 2., rect.center().y),
            egui::Vec2::splat(theme::profiles::ICON_SIZE),
        ),
        color,
    );
    label_at(
        ui,
        id.with("label"),
        egui::pos2(
            start + theme::profiles::ICON_SIZE + theme::profiles::ICON_GAP,
            rect.center().y - FontRole::Button.size() / 2.,
        ),
        label,
        FontRole::Button,
        color,
    );
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, enabled && ui.is_enabled(), label)
    });
    response
}
