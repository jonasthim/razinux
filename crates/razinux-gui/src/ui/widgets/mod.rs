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
    ui.painter().galley(pos, galley, color);
    response
}
pub fn describe(ui: &Ui, response: &Response, description: &str) {
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_description(description));
}
mod controls;
mod layout;
pub use controls::*;
pub use layout::*;
