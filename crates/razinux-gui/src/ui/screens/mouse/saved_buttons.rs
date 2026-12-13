use super::{native_buttons::key_label, *};
use razinux_core::workspace::{
    MouseBindingInput, MouseButtonLayer, MouseKeyBinding, MouseKeyUsageEdit, MouseSideplate,
};
use std::collections::BTreeMap;

pub(crate) struct Draft {
    original: Vec<MouseKeyBinding>,
    edited: BTreeMap<usize, u8>,
    layer: MouseButtonLayer,
}

impl Draft {
    pub fn new(keys: &[MouseKeyBinding]) -> Self {
        Self {
            original: keys.to_vec(),
            edited: BTreeMap::new(),
            layer: if keys.iter().any(|key| key.layer == MouseButtonLayer::Base) {
                MouseButtonLayer::Base
            } else {
                MouseButtonLayer::Second
            },
        }
    }

    pub fn discard(&mut self) {
        self.edited.clear();
    }

    pub fn sync_clean(&mut self, keys: &[MouseKeyBinding]) {
        if self.edited.is_empty() && self.original != keys {
            *self = Self::new(keys);
        }
    }

    pub fn change_count(&self) -> usize {
        self.edited.len()
    }

    pub fn changes(&self) -> Vec<MouseKeyUsageEdit> {
        self.edited
            .iter()
            .map(|(&index, &hid_usage)| MouseKeyUsageEdit {
                original: self.original[index].clone(),
                hid_usage,
            })
            .collect()
    }
}

pub(crate) fn show(ui: &mut Ui, content: Rect, id: Id, draft: &mut Draft, interactive: bool) {
    let rect = body_rect(content);
    header(
        ui,
        rect,
        id,
        "Buttons",
        "Editing saved keyboard assignments.",
        false,
    );
    let layers = ["Base layer", "Second layer"];
    let width = w::segmented_width(ui, &layers);
    let selector = Rect::from_min_size(
        Pos2::new(rect.right() - width, rect.top() + m::CARD_PADDING),
        Vec2::new(width, theme::CONTROL_HEIGHT),
    );
    scope(ui, selector, id.with("layer-scope"), |ui| {
        ui.add_enabled_ui(interactive, |ui| {
            w::segmented(
                ui,
                id.with("layer"),
                &mut draft.layer,
                &[
                    (MouseButtonLayer::Base, layers[0]),
                    (MouseButtonLayer::Second, layers[1]),
                ],
            );
        });
    });

    let top = rect.top() + p::HEADER_HEIGHT;
    let right = rect.right() - p::BUTTONS_RIGHT;
    let stage = Rect::from_min_max(
        Pos2::new(rect.left(), top),
        Pos2::new(right - theme::GAP, top + m::DEVICE_STAGE_HEIGHT),
    );
    w::stage_at(ui, stage, theme::RADIUS_STAGE, theme::BASE);
    art::paint(
        ui,
        id.with("art"),
        Rect::from_center_size(stage.center(), stage.size().min(p::ART_BUTTONS.into())),
        DeviceKind::Mouse,
        theme::MUTED,
    );
    let table = Rect::from_min_size(
        Pos2::new(right, top),
        Vec2::new(p::BUTTONS_RIGHT, m::DEVICE_STAGE_HEIGHT),
    );
    panel(ui, table);
    let inside = table.shrink2(Vec2::new(p::TABLE_PAD_X, p::TABLE_PAD_Y));
    for (heading, x) in [
        ("No.", m::TABLE_CELL_PAD),
        ("Button", p::NUMBER_COLUMN + m::TABLE_CELL_PAD),
        (
            "Assignment",
            p::NUMBER_COLUMN + p::NAME_COLUMN + m::TABLE_CELL_PAD,
        ),
    ] {
        w::label_at(
            ui,
            id.with(heading),
            inside.min + Vec2::new(x, p::TABLE_PAD_Y),
            &heading.to_uppercase(),
            FontRole::Caps,
            theme::FAINT,
        );
    }
    let list = Rect::from_min_max(inside.min + Vec2::new(s::ZERO, m::TABLE_HEADER), inside.max);
    scope(ui, list, id.with("rows"), |ui| {
        egui::ScrollArea::vertical().id_salt(id).show(ui, |ui| {
            let mut rows = draft
                .original
                .iter()
                .enumerate()
                .filter(|(_, key)| key.layer == draft.layer)
                .peekable();
            if rows.peek().is_none() {
                hint(
                    ui,
                    id.with("empty-layer"),
                    ui.cursor().min,
                    "No saved keyboard assignments on this layer.",
                );
            }
            for (position, (index, key)) in rows.enumerate() {
                let (row, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), m::TABLE_ROW),
                    egui::Sense::hover(),
                );
                let row_id = id.with(index);
                ui.painter().hline(
                    row.x_range(),
                    row.top(),
                    egui::Stroke::new(m::HAIRLINE, theme::LINE),
                );
                let chip = Rect::from_min_size(
                    Pos2::new(
                        row.left() + m::TABLE_CELL_PAD,
                        row.center().y - m::NUMBER_CHIP / 2.,
                    ),
                    Vec2::splat(m::NUMBER_CHIP),
                );
                scope(ui, chip, row_id.with("number"), |ui| {
                    w::chip(ui, &(position + 1).to_string())
                });
                let name = input_name(key.input);
                let assignment_left =
                    row.left() + p::NUMBER_COLUMN + p::NAME_COLUMN + m::TABLE_CELL_PAD;
                w::elided_label(
                    ui,
                    row_id.with("button"),
                    Rect::from_min_max(
                        Pos2::new(chip.left() + p::NUMBER_COLUMN, row.top()),
                        Pos2::new(assignment_left - m::TABLE_CELL_PAD, row.bottom()),
                    ),
                    &name,
                    FontRole::BodyStrong,
                    theme::TEXT,
                );
                let select = Rect::from_min_max(
                    Pos2::new(assignment_left, row.center().y - theme::CONTROL_HEIGHT / 2.),
                    Pos2::new(row.right() - m::TABLE_CELL_PAD, row.bottom()),
                );
                let mut value = draft.edited.get(&index).copied().unwrap_or(key.hid_usage);
                let choices: Vec<_> = (0x04..=0x2e)
                    .filter_map(|usage| {
                        key_label(usage).map(|name| (usage, assignment_name(key, name)))
                    })
                    .collect();
                let options: Vec<_> = choices
                    .iter()
                    .map(|(usage, label)| (*usage, label.as_str()))
                    .collect();
                let changed = scope(ui, select, row_id.with("selection"), |ui| {
                    ui.add_enabled_ui(interactive, |ui| {
                        w::dropdown(
                            ui,
                            row_id.with("assignment"),
                            &format!("Assignment for {name}"),
                            &mut value,
                            &options,
                            select.width(),
                        )
                        .changed()
                    })
                    .inner
                });
                if changed {
                    if value == key.hid_usage {
                        draft.edited.remove(&index);
                    } else {
                        draft.edited.insert(index, value);
                    }
                }
            }
        });
    });
}

fn assignment_name(binding: &MouseKeyBinding, label: &str) -> String {
    if binding.modifiers.is_empty() {
        return label.into();
    }
    binding
        .modifiers
        .iter()
        .map(|modifier| modifier.label())
        .chain(std::iter::once(label.strip_prefix("Key ").unwrap_or(label)))
        .collect::<Vec<_>>()
        .join(" + ")
}

fn input_name(input: MouseBindingInput) -> String {
    match input {
        MouseBindingInput::PrimaryClick => "Primary click",
        MouseBindingInput::SecondaryClick => "Secondary click",
        MouseBindingInput::WheelClick => "Wheel click",
        MouseBindingInput::WheelUp => "Wheel up",
        MouseBindingInput::WheelDown => "Wheel down",
        MouseBindingInput::WheelLeft => "Wheel left",
        MouseBindingInput::WheelRight => "Wheel right",
        MouseBindingInput::SensitivityUp => "Sensitivity up",
        MouseBindingInput::SensitivityDown => "Sensitivity down",
        MouseBindingInput::ProfileCycle => "Cycle profile",
        MouseBindingInput::Side { plate, position } => {
            let plate = match plate {
                MouseSideplate::TwoButtons => "2-button plate",
                MouseSideplate::SixButtons => "6-button plate",
                MouseSideplate::TwelveButtons => "12-button plate",
            };
            return format!("Side {position} · {plate}");
        }
    }
    .into()
}
