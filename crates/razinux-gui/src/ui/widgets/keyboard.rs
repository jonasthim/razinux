//! Shared keyboard drawing from reported geometry, with accessible per-key controls.
use crate::ui::keyboard::KeyboardLayout;
use eframe::egui::{self, Color32, Id, Rect, Response, Stroke, Ui};
use razinux_core::settings::Rgb;
use std::collections::{BTreeMap, BTreeSet};
pub struct KeyboardVisual<'a> {
    pub colours: Option<&'a BTreeMap<String, Rgb>>,
    /// Selection remains available to assistive technology even when outlines are hidden.
    pub show_selection_outline: bool,
    pub selected: &'a BTreeSet<String>,
    pub remapped: &'a BTreeSet<String>,
    pub interactive: bool,
}
fn luminance(rgb: Rgb) -> f32 {
    let values = rgb.map(|c| {
        let v = f32::from(c) / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    values[0] * 0.2126 + values[1] * 0.7152 + values[2] * 0.0722
}
pub fn key_text_colour(rgb: Rgb) -> Color32 {
    let luminance = luminance(rgb);
    if (luminance + 0.05) / 0.05 > 1.05 / (luminance + 0.05) {
        crate::ui::theme::keyboard::LIT_INK_DARK
    } else {
        crate::ui::theme::keyboard::LIT_INK_LIGHT
    }
}
pub fn keyboard_diagram(
    ui: &Ui,
    id: Id,
    layout: &KeyboardLayout,
    visual: &KeyboardVisual<'_>,
) -> Vec<(String, Response)> {
    use crate::ui::theme::{self, FontRole, keyboard as k, metrics as m};
    let scale = layout.scale;
    ui.painter().rect(
        layout.case,
        m::KEYBOARD_RADIUS * scale,
        theme::PANEL,
        egui::Stroke::new(k::CASE_STROKE * scale, theme::ART_STROKE),
        egui::StrokeKind::Inside,
    );
    layout
        .keys
        .iter()
        .map(|key| {
            let key_id = id.with(&key.code);
            let selected = visual.selected.contains(&key.code);
            let outline = selected && visual.show_selection_outline;
            let enabled = visual.interactive && ui.is_enabled();
            let mut response = super::raw_interaction(
                ui,
                key_id,
                key.rect,
                enabled,
                egui::Sense::click_and_drag(),
            );
            let colour = visual.colours.and_then(|m| m.get(&key.code)).copied();
            let fill = colour.map_or(theme::ART_BODY, |rgb| {
                Color32::from_rgb(rgb[0], rgb[1], rgb[2])
            });
            if let Some(overhang) = key.top_overhang {
                let wing = super::raw_interaction(
                    ui,
                    key_id.with("overhang"),
                    overhang,
                    enabled,
                    egui::Sense::CLICK | egui::Sense::DRAG,
                );
                if wing.clicked() {
                    response.request_focus();
                }
                response = response.union(wing);
            }
            let fill = if response.hovered() && colour.is_none() {
                theme::HOVER
            } else {
                fill
            };
            let stroke = if outline {
                Stroke::new(m::FOCUS_WIDTH * scale, theme::accent(ui))
            } else {
                Stroke::new(m::HAIRLINE * scale, theme::KEY_STROKE)
            };
            if let Some(wing) = key.top_overhang {
                let mut fill_mesh = egui::Mesh::default();
                fill_mesh.add_colored_rect(key.rect, fill);
                fill_mesh.add_colored_rect(wing, fill);
                ui.painter().add(egui::Shape::mesh(fill_mesh));
                ui.painter()
                    .add(stepped_outline(key.rect, wing, 0., stroke));
            } else {
                ui.painter().rect(
                    key.rect,
                    m::KEY_RADIUS * scale,
                    fill,
                    stroke,
                    egui::StrokeKind::Inside,
                );
            }
            response.widget_info(|| {
                if visual.interactive {
                    egui::WidgetInfo::selected(egui::Role::Button, enabled, selected, &key.name)
                } else {
                    egui::WidgetInfo::labeled(egui::Role::Image, ui.is_enabled(), &key.name)
                }
            });
            if !key.label.is_empty() {
                let role = if key.label.chars().count() > 2 {
                    FontRole::KeyboardKeySmall
                } else {
                    FontRole::KeyboardKey
                };
                let fg = colour.map_or(theme::MUTED, key_text_colour);
                let mut format = role.format(fg);
                format.font_id.size *= scale;
                let mut job = egui::text::LayoutJob::default();
                job.append(&key.label, theme::shell::ZERO, format);
                let galley = ui.painter().layout_job(job);
                super::accessible_galley(
                    ui,
                    key_id.with("text"),
                    key.rect.center() - galley.size() / 2.,
                    galley,
                    fg,
                );
            }
            if visual.remapped.contains(&key.code) {
                ui.painter().circle_filled(
                    key.rect.right_top()
                        + egui::vec2(-k::REMAP_DOT_INSET, k::REMAP_DOT_INSET) * scale,
                    k::REMAP_DOT * scale,
                    theme::accent(ui),
                );
                super::describe(ui, &response, "Remapped key");
            }
            if visual.interactive {
                if let Some(wing) = key.top_overhang {
                    if response.has_focus() {
                        ui.painter().add(stepped_outline(
                            key.rect,
                            wing,
                            m::FOCUS_OFFSET,
                            Stroke::new(m::FOCUS_WIDTH, theme::accent(ui)),
                        ));
                    }
                } else {
                    super::focus(ui, &response, key.rect, m::KEY_RADIUS * scale);
                }
            }
            (key.code.clone(), response.on_hover_text(&key.name))
        })
        .collect()
}

fn stepped_outline(rect: Rect, wing: Rect, inset: f32, stroke: Stroke) -> egui::Shape {
    let body = rect.expand(inset);
    let wing = wing.expand(inset);
    egui::Shape::closed_line(
        vec![
            wing.left_top(),
            body.right_top(),
            body.right_bottom(),
            body.left_bottom(),
            egui::pos2(body.left(), wing.bottom()),
            wing.left_bottom(),
        ],
        stroke,
    )
}
