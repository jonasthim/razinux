use super::*;
use crate::ui::screens::common::{KeyboardKeyAction, assignment_dialog, assignment_dialog_actions};
use razinux_core::workspace::SensitivityCurveMode::{self, Classic, Custom, Jump, Natural};

const MODES: [(SensitivityCurveMode, &str); 4] = [
    (Classic, "Classic"),
    (Natural, "Natural"),
    (Jump, "Jump"),
    (Custom, "Custom"),
];

pub(super) fn show(
    ui: &mut Ui,
    bounds: Rect,
    id: Id,
    saved: Option<&SavedDynamicSensitivity>,
    editor: &mut Option<SavedDynamicSensitivity>,
) -> Option<SavedDynamicSensitivity> {
    panel(ui, bounds);
    let inner = bounds.shrink(m::CARD_PADDING);
    label(
        ui,
        id.with("title"),
        inner.min,
        "Speed-dependent sensitivity",
        FontRole::SectionHeading,
    );
    let controls = Rect::from_min_max(
        inner.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP),
        inner.max,
    );
    let off = SavedDynamicSensitivity::default();
    let saved = saved.unwrap_or(&off);
    scope(ui, controls, id.with("controls"), |ui| {
        ui.horizontal(|ui| {
            let rect = Rect::from_min_size(
                ui.cursor().min,
                Vec2::new(w::button_width(ui, "Edit curve…"), theme::CONTROL_HEIGHT),
            );
            ui.allocate_rect(rect, egui::Sense::hover());
            if w::button(
                ui,
                id.with("edit"),
                rect,
                "Edit curve…",
                w::ButtonKind::Normal,
                editor.is_none(),
            )
            .clicked()
            {
                *editor = Some(saved.clone());
            }
            let mode = if saved.enabled {
                saved.mode.label()
            } else {
                "Off"
            };
            ui.label(
                egui::RichText::new(mode)
                    .font(FontRole::Hint.id())
                    .color(theme::MUTED),
            );
        });
    });
    if !ui.is_enabled() {
        *editor = None;
        return None;
    }
    let value = editor.as_mut()?;
    let modal = assignment_dialog(
        ui.ctx(),
        id.with("editor"),
        "Speed-dependent sensitivity",
        |ui| {
            w::toggle(ui, id.with("enabled"), "Enable curve", &mut value.enabled);
            ui.add_space(m::CARD_GAP);
            ui.add_enabled_ui(value.enabled, |ui| curve_controls(ui, id, value));
            assignment_dialog_actions(ui, id.with("actions"), "Use curve", true)
        },
    );
    if modal.inner == Some(KeyboardKeyAction::Choose) {
        return editor.take().filter(|draft| draft != saved);
    }
    if modal.should_close() || modal.inner == Some(KeyboardKeyAction::Cancel) {
        *editor = None;
    }
    None
}

fn curve_controls(ui: &mut Ui, id: Id, value: &mut SavedDynamicSensitivity) {
    let mut mode = value.mode;
    if w::segmented(ui, id.with("mode"), &mut mode, &MODES).changed() {
        value.choose_mode(mode);
    }
    if value.mode != Custom {
        return;
    }
    ui.add_space(m::CARD_GAP);
    ui.horizontal(|ui| {
        ui.label("Template");
        let mut template = value.template.unwrap_or(Custom);
        if w::segmented(ui, id.with("template"), &mut template, &MODES[..3]).changed() {
            value.choose_template(template);
        }
    });
    if let Some(mut points) = value.control_points() {
        ui.add_space(m::CARD_GAP);
        if point_fields(ui, id, &mut points) {
            value.set_custom_points(points);
        }
    } else {
        ui.label("Choose a template to edit its control points.");
    }
    if value.samples.is_empty() {
        ui.label("Curve pending");
    } else {
        ui.add_space(m::CARD_GAP);
        preview(ui, value);
    }
}

fn point_fields(
    ui: &mut Ui,
    id: Id,
    points: &mut [[f64; 2]; SavedDynamicSensitivity::ANCHORS],
) -> bool {
    let mut changed = false;
    egui::Grid::new(id.with("points")).show(ui, |ui| {
        ui.label("Point");
        ui.label("Speed");
        ui.label("Multiplier");
        ui.end_row();
        let spacing = SavedDynamicSensitivity::MIN_SPACING;
        for i in 0..points.len() {
            let label = format!("{}", i + 1);
            ui.label(&label);
            let [mut x, mut y] = points[i];
            let min = i
                .checked_sub(1)
                .map_or(0.0, |previous| points[previous][0] + spacing);
            let max = points
                .get(i + 1)
                .map_or(SavedDynamicSensitivity::MAX_SPEED, |next| next[0] - spacing);
            let speed_editable = i > 0 && min <= max;
            let speed_range = if speed_editable { min..=max } else { x..=x };
            let response = ui
                .add_enabled_ui(speed_editable, |ui| {
                    w::decimal_number_field(
                        ui,
                        id.with((i, "speed")),
                        &format!("Point {label} speed"),
                        &mut x,
                        speed_range,
                        SavedDynamicSensitivity::MIN_SPACING,
                        p::VALUE_WIDTH,
                    )
                })
                .inner;
            changed |= response.changed();
            changed |= w::decimal_number_field(
                ui,
                id.with((i, "multiplier")),
                &format!("Point {label} multiplier"),
                &mut y,
                SavedDynamicSensitivity::GAIN,
                *SavedDynamicSensitivity::GAIN.start(),
                p::VALUE_WIDTH,
            )
            .changed();
            points[i] = [x, y];
            ui.end_row();
        }
    });
    changed
}

fn preview(ui: &mut Ui, value: &SavedDynamicSensitivity) {
    let (plot, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), p::CURVE_PREVIEW_HEIGHT),
        egui::Sense::hover(),
    );
    panel(ui, plot);
    let plot = plot.shrink(m::CARD_GAP);
    let gains = value.samples.iter().filter_map(|sample| sample.as_f64());
    let max = gains.clone().fold(1.0, f64::max);
    let last = value.samples.len().saturating_sub(1).max(1) as f32;
    let points = gains
        .enumerate()
        .map(|(index, gain)| {
            Pos2::new(
                plot.left() + plot.width() * index as f32 / last,
                plot.bottom() - plot.height() * (gain / max) as f32,
            )
        })
        .collect();
    ui.painter().add(egui::Shape::line(
        points,
        egui::Stroke::new(m::HAIRLINE, theme::accent(ui)),
    ));
}
