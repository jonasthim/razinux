use super::*;
use razinux_core::ipc::{ButtonAssignmentSample, ButtonBankRow, NagaButton};

pub(super) fn show(
    ui: &Ui,
    stage: Rect,
    id: Id,
    rows: &[ButtonAssignmentSample],
    wheel: &[ButtonBankRow],
    profile_button: Option<&ButtonBankRow>,
) {
    let side = rows
        .iter()
        .enumerate()
        .filter_map(|(index, sample)| {
            sideplate_position(sample.button)
                .map(|[column, row]| (index, sample.button, column, row))
        })
        .collect::<Vec<_>>();
    let plate_height = side
        .iter()
        .map(|(_, _, _, row)| row + 1)
        .max()
        .or(profile_button.map(|_| 1))
        .map_or(s::ZERO, |rows| {
            rows as f32 * p::BUTTON_GRID_PITCH + m::CARD_PADDING + m::CARD_GAP
        });
    let top = Rect::from_min_max(
        stage.min,
        Pos2::new(stage.right(), stage.bottom() - plate_height),
    );
    let art_bounds = Rect::from_center_size(top.center(), top.size().min(p::ART_BUTTONS.into()));
    if let Some(bounds) = art::paint(
        ui,
        id.with("art"),
        art_bounds,
        DeviceKind::Mouse,
        theme::MUTED,
    ) {
        for (index, sample) in rows.iter().enumerate() {
            if let Some(top_button) = NagaButton::TOP
                .iter()
                .position(|&button| button == sample.button)
            {
                callout(
                    ui,
                    id,
                    bounds,
                    p::TOP_BUTTON_CALLOUTS[top_button],
                    index,
                    (sample.button.selector(), sample.button.label()),
                );
            }
        }
        for (offset, (row, anchors)) in wheel.iter().zip(p::WHEEL_CALLOUTS).enumerate() {
            if let Some(label) = row.wheel_input_label() {
                callout(
                    ui,
                    id,
                    bounds,
                    anchors,
                    rows.len() + offset,
                    (row.selector, label),
                );
            }
        }
    }

    let group_offset = if profile_button.is_some() && !side.is_empty() {
        p::BUTTON_GROUP_OFFSET
    } else {
        s::ZERO
    };
    let title_y = top.bottom() + m::CARD_GAP / 2.;
    if let Some(columns) = side.iter().map(|(_, _, column, _)| column + 1).max() {
        let title = Pos2::new(stage.center().x - group_offset, title_y);
        w::label_center(
            ui,
            id.with("sideplate"),
            title,
            "Sideplate",
            FontRole::SectionHeading,
            theme::TEXT,
        );
        let width = (columns - 1) as f32 * p::BUTTON_GRID_PITCH;
        let origin = Pos2::new(title.x - width / 2., title.y + p::BUTTON_GRID_PITCH);
        for (index, button, column, row) in side {
            let centre = origin + Vec2::new(column as f32, row as f32) * p::BUTTON_GRID_PITCH;
            number(ui, id, centre, index, (button.selector(), button.label()));
        }
    }
    if let Some(profile) = profile_button {
        let title = Pos2::new(stage.center().x + group_offset, title_y);
        w::label_center(
            ui,
            id.with("underside"),
            title,
            "Underside",
            FontRole::SectionHeading,
            theme::TEXT,
        );
        let centre = Pos2::new(title.x, title.y + p::BUTTON_GRID_PITCH);
        number(
            ui,
            id,
            centre,
            rows.len() + wheel.len(),
            (profile.selector, PROFILE_SWITCH),
        );
    }
}

fn callout(
    ui: &Ui,
    id: Id,
    bounds: Rect,
    anchors: [[f32; 2]; 2],
    index: usize,
    button: (u8, &str),
) {
    let [label, target] =
        anchors.map(|[x, y]| bounds.min + bounds.size() * Vec2::new(x, y) / p::ANCHOR_SCALE);
    ui.painter().line_segment(
        [label, target],
        egui::Stroke::new(m::HAIRLINE, theme::FAINT),
    );
    number(ui, id, label, index, button);
}

fn number(ui: &Ui, id: Id, position: Pos2, index: usize, (selector, label): (u8, &str)) {
    let response =
        w::diagram_number(ui, id.with(("button", selector)), position, index).on_hover_text(label);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Label,
            ui.is_enabled(),
            format!("{} · {label}", index + 1),
        )
    });
}

/// Row and column order from the pinned side views, expressed as a grid of
/// our own markers. The caller only places buttons in validated readback.
fn sideplate_position(button: NagaButton) -> Option<[usize; 2]> {
    use NagaButton::{Side1, Side2, Side3, Side4, Side5, Side6};

    [Side6, Side1, Side5, Side2, Side4, Side3]
        .iter()
        .position(|&candidate| candidate == button)
        .map(|index| [index % 2, index / 2])
        .or_else(|| {
            NagaButton::TWELVE_KEY_SIDE
                .iter()
                .position(|&candidate| candidate == button)
                .map(|index| [index % 3, index / 3])
        })
}
