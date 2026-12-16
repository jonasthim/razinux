use super::*;
use crate::ui::screens::common::{KeyboardKeyAction, assignment_dialog, assignment_dialog_actions};
use razinux_core::workspace::{
    NagaV2BrowserAppError, NagaV2WheelDirection, NagaV2WheelMode, NagaV2WheelPointId,
    SavedNagaV2Wheel, SavedNagaV2WheelCoordinates, SavedNagaV2WheelDirection,
};

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Modes,
    Curve,
    Applications,
}

#[derive(Clone, Copy, PartialEq)]
enum ApplicationList {
    Linux,
    Windows,
}

pub(super) struct Editor {
    wheel: SavedNagaV2Wheel,
    page: Page,
    direction: NagaV2WheelDirection,
    point: NagaV2WheelPointId,
    application_list: ApplicationList,
    application_input: String,
    application_error: Option<NagaV2BrowserAppError>,
}

pub(super) fn show(
    ui: &mut Ui,
    bounds: Rect,
    id: Id,
    saved: &SavedNagaV2Wheel,
    editor: &mut Option<Editor>,
) -> Option<SavedNagaV2Wheel> {
    panel(ui, bounds);
    let inner = bounds.shrink(m::CARD_PADDING);
    label(
        ui,
        id.with("label"),
        inner.min,
        "Wheel mode",
        FontRole::SectionHeading,
    );
    let controls = Rect::from_min_max(
        inner.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP),
        inner.max,
    );
    scope(ui, controls, id.with("controls"), |ui| {
        ui.horizontal(|ui| {
            if button(ui, id.with("open"), "Edit wheel…", editor.is_none()).clicked() {
                *editor = Some(Editor {
                    wheel: saved.clone(),
                    page: Page::Modes,
                    direction: NagaV2WheelDirection::Up,
                    point: NagaV2WheelPointId::Middle,
                    application_list: ApplicationList::Windows,
                    application_input: String::new(),
                    application_error: None,
                });
            }
            ui.label(
                egui::RichText::new(saved.active_mode.label())
                    .font(FontRole::Hint.id())
                    .color(theme::MUTED),
            );
        });
    });
    if !ui.is_enabled() {
        *editor = None;
        return None;
    }
    let draft = editor.as_mut()?;
    let dialog = assignment_dialog(ui.ctx(), id.with("dialog"), "Scroll wheel", |ui| {
        let mut pages = vec![(Page::Modes, "Modes")];
        if draft.wheel.active_mode == NagaV2WheelMode::Custom {
            pages.push((Page::Curve, "Custom curve"));
        }
        if draft.wheel.browser_detection {
            pages.push((Page::Applications, "Applications"));
        }
        if pages.len() > 1 {
            w::segmented(ui, id.with("page"), &mut draft.page, &pages);
            ui.add_space(m::CARD_GAP);
        }
        match draft.page {
            Page::Modes => mode_controls(ui, id, &mut draft.wheel),
            Page::Curve => curve_controls(ui, id, draft, saved),
            Page::Applications => application_controls(ui, id.with("applications"), draft),
        }
        assignment_dialog_actions(
            ui,
            id.with("actions"),
            "Use settings",
            &draft.wheel != saved,
        )
    });
    if dialog.inner == Some(KeyboardKeyAction::Choose) {
        return editor.take().map(|editor| editor.wheel);
    }
    if dialog.should_close() || dialog.inner == Some(KeyboardKeyAction::Cancel) {
        *editor = None;
    }
    None
}

fn button(ui: &mut Ui, id: Id, label: &str, enabled: bool) -> egui::Response {
    let rect = Rect::from_min_size(
        ui.cursor().min,
        Vec2::new(w::button_width(ui, label), theme::CONTROL_HEIGHT),
    );
    ui.allocate_rect(rect, egui::Sense::hover());
    w::button(ui, id, rect, label, w::ButtonKind::Normal, enabled)
}

fn mode_controls(ui: &mut Ui, id: Id, wheel: &mut SavedNagaV2Wheel) {
    let enabled_count = wheel.modes.iter().filter(|row| row.enabled).count();
    let mut reorder = None;
    for index in 0..wheel.modes.len() {
        let mode = wheel.modes[index].mode;
        let mut enabled = wheel.modes[index].enabled;
        let active = mode == wheel.active_mode;
        let row_id = id.with(("mode", index));
        ui.horizontal(|ui| {
            let description = if active {
                format!("{} · Active", mode.label())
            } else {
                mode.label().to_owned()
            };
            let bounds = Rect::from_min_size(
                ui.cursor().min,
                Vec2::new(p::ASSIGN_MODE_WIDTH, theme::CONTROL_HEIGHT),
            );
            ui.allocate_rect(bounds, egui::Sense::hover());
            if w::button(
                ui,
                row_id.with("select"),
                bounds,
                &description,
                w::ButtonKind::Normal,
                enabled && !active,
            )
            .clicked()
            {
                wheel.select_mode(mode);
            }
            ui.add_enabled_ui(!enabled || enabled_count > 1, |ui| {
                if w::toggle(ui, row_id.with("enabled"), "Cycle", &mut enabled)
                    .on_hover_text(format!("Include {} when cycling", mode.label()))
                    .changed()
                {
                    wheel.enable_mode(index, enabled);
                }
            });
            if button(ui, row_id.with("earlier"), "Earlier", index > 0)
                .on_hover_text(format!("Move {} earlier", mode.label()))
                .clicked()
            {
                reorder = Some((index, index - 1));
            }
            if button(
                ui,
                row_id.with("later"),
                "Later",
                index + 1 < wheel.modes.len(),
            )
            .on_hover_text(format!("Move {} later", mode.label()))
            .clicked()
            {
                reorder = Some((index, index + 1));
            }
        });
    }
    if let Some((from, to)) = reorder {
        wheel.move_mode(from, to);
    }
    ui.add_space(m::CARD_GAP);
    ui.add_enabled_ui(wheel.active_mode == NagaV2WheelMode::Smooth, |ui| {
        w::toggle(
            ui,
            id.with("acceleration"),
            "Scroll acceleration",
            &mut wheel.acceleration,
        )
        .on_disabled_hover_text("Available in Smooth mode");
    });
    w::toggle(
        ui,
        id.with("browser"),
        "Browser detection preference",
        &mut wheel.browser_detection,
    );
    w::toggle(
        ui,
        id.with("resolution"),
        "High-resolution scrolling",
        &mut wheel.high_resolution,
    );
}

fn application_controls(ui: &mut Ui, id: Id, draft: &mut Editor) {
    let previous = draft.application_list;
    w::segmented(
        ui,
        id.with("kind"),
        &mut draft.application_list,
        &[
            (ApplicationList::Linux, "Linux"),
            (ApplicationList::Windows, "Windows"),
        ],
    );
    if draft.application_list != previous {
        draft.application_input.clear();
        draft.application_error = None;
    }
    ui.add_space(m::CARD_GAP);
    let label = match draft.application_list {
        ApplicationList::Linux => "Linux window class",
        ApplicationList::Windows => "Windows executable path",
    };
    if w::single_line_text_field(
        ui,
        id.with("application"),
        label,
        &mut draft.application_input,
    )
    .changed()
    {
        draft.application_error = None;
    }
    if button(
        ui,
        id.with("add"),
        "Add application",
        !draft.application_input.trim().is_empty(),
    )
    .clicked()
    {
        let result = match draft.application_list {
            ApplicationList::Linux => draft
                .wheel
                .add_browsing_window_class(&draft.application_input),
            ApplicationList::Windows => {
                draft.wheel.add_browsing_app(draft.application_input.trim())
            }
        };
        draft.application_error = result.err();
        if draft.application_error.is_none() {
            draft.application_input.clear();
        }
    }
    if let Some(error) = draft.application_error {
        let message = match error {
            NagaV2BrowserAppError::InvalidExecutable => "Enter a valid .exe path.",
            NagaV2BrowserAppError::InvalidWindowClass => "Enter a valid window class.",
            NagaV2BrowserAppError::AlreadyListed => "This application is already listed.",
            NagaV2BrowserAppError::ListFull => "The application list is full.",
        };
        w::hint(ui, message);
    }
    ui.add_space(m::CARD_GAP);
    match draft.application_list {
        ApplicationList::Linux => {
            let classes = &mut draft.wheel.browsing_window_classes;
            if let Some(index) = application_rows(
                ui,
                id.with("linux"),
                classes.iter().map(|class| (class.as_str(), None)),
            ) {
                classes.remove(index);
            }
        }
        ApplicationList::Windows => {
            let apps = &mut draft.wheel.browsing_apps;
            if let Some(index) = application_rows(
                ui,
                id.with("windows"),
                apps.iter()
                    .map(|app| (app.name.as_str(), Some(app.path.as_str()))),
            ) {
                apps.remove(index);
            }
        }
    }
}

fn application_rows<'a>(
    ui: &mut Ui,
    id: Id,
    apps: impl ExactSizeIterator<Item = (&'a str, Option<&'a str>)>,
) -> Option<usize> {
    if apps.len() == 0 {
        w::hint(ui, "No applications saved");
        return None;
    }
    let mut remove = None;
    egui::ScrollArea::vertical()
        .id_salt(id)
        .max_height(p::BROWSER_APPS_LIST_HEIGHT)
        .show(ui, |ui| {
            for (index, (name, path)) in apps.enumerate() {
                ui.horizontal(|ui| {
                    let response = button(ui, id.with(("remove", index)), "Remove", true);
                    ui.ctx().accesskit_node_builder(response.id, |node| {
                        node.set_label(format!("Remove {name}"));
                    });
                    if response.clicked() {
                        remove = Some(index);
                    }
                    ui.add(egui::Label::new(name).truncate())
                        .on_hover_text(path.unwrap_or(name));
                });
            }
        });
    remove
}

fn curve_controls(ui: &mut Ui, id: Id, draft: &mut Editor, saved: &SavedNagaV2Wheel) {
    use NagaV2WheelDirection::{Down, Up};
    let mut linked = draft.wheel.custom.linked;
    if w::toggle(ui, id.with("link"), "Link scroll directions", &mut linked).changed() {
        draft.wheel.custom.set_linked(linked, &saved.custom);
        if linked {
            draft.direction = Up;
        }
    }
    ui.add_enabled_ui(!linked, |ui| {
        w::segmented(
            ui,
            id.with("direction"),
            &mut draft.direction,
            &[(Up, "Scroll up"), (Down, "Scroll down")],
        );
    });
    let value = draft.wheel.custom.direction(draft.direction);
    let mut tension = u16::from(value.tension);
    let mut steps = u16::from(value.steps);
    for (name, value, min, max) in [
        (
            "Tension",
            &mut tension,
            0,
            SavedNagaV2WheelDirection::MAX_TENSION,
        ),
        (
            "Steps",
            &mut steps,
            SavedNagaV2WheelDirection::MIN_STEPS,
            SavedNagaV2WheelDirection::MAX_STEPS,
        ),
    ] {
        ui.label(name);
        w::slider_number(
            ui,
            id.with(name),
            name,
            value,
            Range {
                min: u16::from(min),
                max: u16::from(max),
                step: 1,
            },
            "",
            w::SliderNumberWidth {
                total: ui.available_width(),
                number: p::VALUE_WIDTH,
            },
        );
    }
    let value = draft.wheel.custom.direction(draft.direction);
    if tension != u16::from(value.tension) {
        draft
            .wheel
            .custom
            .set_tension(draft.direction, tension as u8);
    }
    if steps != u16::from(draft.wheel.custom.direction(draft.direction).steps) {
        draft.wheel.custom.set_steps(draft.direction, steps as u8);
    }
    plot(ui, id.with("plot"), draft);
    point_fields(ui, id, draft);
}

fn plot(ui: &mut Ui, id: Id, draft: &mut Editor) {
    use NagaV2WheelDirection::{Down, Up};
    use SavedNagaV2WheelCoordinates as Coordinates;
    let (outer, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), p::CURVE_PREVIEW_HEIGHT),
        egui::Sense::hover(),
    );
    panel(ui, outer);
    let plot = outer.shrink(m::CARD_GAP);
    let to_screen = |[x, y]: [f64; 2]| {
        Pos2::new(
            plot.left() + plot.width() * (x / Coordinates::WIDTH) as f32,
            plot.top() + plot.height() * (y / Coordinates::HEIGHT) as f32,
        )
    };
    let color = theme::accent(ui);
    let other = if draft.direction == Up { Down } else { Up };
    for direction in [other, draft.direction] {
        let curve = &draft.wheel.custom.direction(direction).coordinates;
        let points =
            NagaV2WheelPointId::POINTS.map(|(point, _)| to_screen(curve.point(point).position()));
        let stroke = egui::Stroke::new(
            m::HAIRLINE,
            if direction == draft.direction {
                color
            } else {
                theme::MUTED
            },
        );
        for [a, b, c] in [[0, 1, 2], [2, 3, 4]] {
            ui.painter()
                .add(egui::epaint::QuadraticBezierShape::from_points_stroke(
                    [points[a], points[b], points[c]],
                    false,
                    egui::Color32::TRANSPARENT,
                    stroke,
                ));
        }
    }
    for (index, (point, name)) in NagaV2WheelPointId::POINTS.into_iter().enumerate() {
        let position = draft
            .wheel
            .custom
            .direction(draft.direction)
            .coordinates
            .point(point)
            .position();
        let center = to_screen(position);
        let radius = m::SLIDER_THUMB;
        let response = ui
            .interact(
                Rect::from_center_size(center, Vec2::splat(radius * 2.)),
                id.with(index),
                egui::Sense::click_and_drag(),
            )
            .on_hover_text(name);
        if response.clicked() || response.drag_started() {
            draft.point = point;
        }
        if response.dragged()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let x = f64::from((pointer.x - plot.left()) / plot.width()) * Coordinates::WIDTH;
            let y = f64::from((pointer.y - plot.top()) / plot.height()) * Coordinates::HEIGHT;
            draft.wheel.custom.move_point(draft.direction, point, x, y);
        }
        let marker = to_screen(
            draft
                .wheel
                .custom
                .direction(draft.direction)
                .coordinates
                .point(point)
                .position(),
        );
        ui.painter().circle(
            marker,
            radius / 2.,
            if draft.point == point {
                color
            } else {
                theme::PANEL
            },
            egui::Stroke::new(m::HAIRLINE, color),
        );
    }
}

fn point_fields(ui: &mut Ui, id: Id, draft: &mut Editor) {
    ui.horizontal(|ui| {
        w::dropdown(
            ui,
            id.with("point"),
            "Curve point",
            &mut draft.point,
            &NagaV2WheelPointId::POINTS,
            p::ASSIGN_MODE_WIDTH,
        );
        let point = draft
            .wheel
            .custom
            .direction(draft.direction)
            .coordinates
            .point(draft.point);
        let [mut x, mut y] = point.position();
        let x_range = draft.point.x_range().filter(|_| point.fixed != Some(true));
        let x_changed = ui
            .add_enabled_ui(x_range.is_some(), |ui| {
                ui.label("X");
                let range = x_range.unwrap_or(x..=x);
                w::decimal_number_field(
                    ui,
                    id.with("x"),
                    "Curve point X",
                    &mut x,
                    range,
                    p::WHEEL_POINT_STEP,
                    p::VALUE_WIDTH,
                )
                .changed()
            })
            .inner;
        ui.label("Y");
        let y_changed = w::decimal_number_field(
            ui,
            id.with("y"),
            "Curve point Y",
            &mut y,
            draft.point.y_range(),
            p::WHEEL_POINT_STEP,
            p::VALUE_WIDTH,
        )
        .changed();
        if x_changed || y_changed {
            draft
                .wheel
                .custom
                .move_point(draft.direction, draft.point, x, y);
        }
    });
}
