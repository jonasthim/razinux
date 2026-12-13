use super::{native_buttons::key_label, *};
use razinux_core::{
    ProfileId,
    workspace::{
        Macro, MouseBindingEdit, MouseBindingInput, MouseButtonLayer, MouseKeyBinding,
        MouseKeyModifier, MouseMacroBinding, MouseSideplate,
    },
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Bindings<'a> {
    pub keys: &'a [MouseKeyBinding],
    pub macros: &'a [MouseMacroBinding],
}

pub(crate) struct Draft {
    original_keys: Vec<MouseKeyBinding>,
    original_macros: Vec<MouseMacroBinding>,
    edited_keys: BTreeMap<usize, MouseKeyBinding>,
    edited_macros: BTreeMap<usize, ProfileId>,
    keyboard_editor: Option<(usize, MouseKeyBinding)>,
    layer: MouseButtonLayer,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AssignmentChoice {
    Key(u8),
    EditChord,
}

#[derive(Debug, Clone, Copy, Hash)]
enum Row {
    Key(usize),
    Macro(usize),
}

enum RowEdit {
    Key(usize, AssignmentChoice),
    Macro(usize, ProfileId),
}

impl Draft {
    pub fn new(bindings: Bindings<'_>) -> Self {
        Self {
            original_keys: bindings.keys.to_vec(),
            original_macros: bindings.macros.to_vec(),
            edited_keys: BTreeMap::new(),
            edited_macros: BTreeMap::new(),
            keyboard_editor: None,
            layer: if bindings
                .keys
                .iter()
                .map(|key| key.layer)
                .chain(bindings.macros.iter().map(|link| link.layer))
                .any(|layer| layer == MouseButtonLayer::Base)
            {
                MouseButtonLayer::Base
            } else {
                MouseButtonLayer::Second
            },
        }
    }

    pub fn discard(&mut self) {
        self.edited_keys.clear();
        self.edited_macros.clear();
        self.dismiss_keyboard_editor();
    }

    pub fn keyboard_editor_open(&self) -> bool {
        self.keyboard_editor.is_some()
    }

    pub fn dismiss_keyboard_editor(&mut self) {
        self.keyboard_editor = None;
    }

    pub fn sync_clean(&mut self, bindings: Bindings<'_>) {
        if self.change_count() == 0
            && (self.original_keys != bindings.keys || self.original_macros != bindings.macros)
        {
            *self = Self::new(bindings);
        }
    }

    pub fn change_count(&self) -> usize {
        self.edited_keys.len() + self.edited_macros.len()
    }

    pub fn staged_macro_targets(&self) -> impl Iterator<Item = ProfileId> + '_ {
        self.edited_macros.values().copied()
    }

    pub fn changes(&self) -> Vec<MouseBindingEdit> {
        self.edited_keys
            .iter()
            .map(|(&index, binding)| MouseBindingEdit::Key {
                original: self.original_keys[index].clone(),
                hid_usage: binding.hid_usage,
                modifiers: binding.modifiers.clone(),
            })
            .chain(
                self.edited_macros
                    .iter()
                    .map(|(&index, &macro_id)| MouseBindingEdit::Macro {
                        original: self.original_macros[index],
                        macro_id,
                    }),
            )
            .collect()
    }

    fn key_binding(&self, index: usize) -> &MouseKeyBinding {
        self.edited_keys
            .get(&index)
            .unwrap_or(&self.original_keys[index])
    }

    fn stage_key(&mut self, index: usize, binding: MouseKeyBinding) {
        if binding == self.original_keys[index] {
            self.edited_keys.remove(&index);
        } else {
            self.edited_keys.insert(index, binding);
        }
    }

    fn stage_macro(&mut self, index: usize, macro_id: ProfileId) {
        if macro_id == self.original_macros[index].macro_id {
            self.edited_macros.remove(&index);
        } else {
            self.edited_macros.insert(index, macro_id);
        }
    }
}

pub(crate) fn show(
    ui: &mut Ui,
    content: Rect,
    id: Id,
    draft: &mut Draft,
    macros: &[Macro],
    interactive: bool,
) {
    let page_interactive = interactive && !draft.keyboard_editor_open();
    let rect = body_rect(content);
    header(
        ui,
        rect,
        id,
        "Buttons",
        "Editing saved button assignments.",
        false,
    );
    let layers = ["Base layer", "Second layer"];
    let width = w::segmented_width(ui, &layers);
    let selector = Rect::from_min_size(
        Pos2::new(rect.right() - width, rect.top() + m::CARD_PADDING),
        Vec2::new(width, theme::CONTROL_HEIGHT),
    );
    scope(ui, selector, id.with("layer-scope"), |ui| {
        ui.add_enabled_ui(page_interactive, |ui| {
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
    let macro_choices: Vec<_> = macros
        .iter()
        .filter(|_| !draft.original_macros.is_empty())
        .map(|item| (item.id, format!("Macro: {}", item.name)))
        .collect();
    let macro_choices: Vec<_> = macro_choices
        .iter()
        .map(|(id, name)| (*id, name.as_str()))
        .collect();
    let mut selected = None;
    scope(ui, list, id.with("rows"), |ui| {
        egui::ScrollArea::vertical().id_salt(id).show(ui, |ui| {
            let mut rows = draft
                .original_keys
                .iter()
                .enumerate()
                .map(|(index, key)| (Row::Key(index), key.input, key.layer))
                .chain(
                    draft
                        .original_macros
                        .iter()
                        .enumerate()
                        .map(|(index, link)| (Row::Macro(index), link.input, link.layer)),
                )
                .filter(|&(_, _, layer)| layer == draft.layer)
                .peekable();
            if rows.peek().is_none() {
                hint(
                    ui,
                    id.with("empty-layer"),
                    ui.cursor().min,
                    "No saved button assignments on this layer.",
                );
            }
            for (position, (source, input, _)) in rows.enumerate() {
                let (row, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), m::TABLE_ROW),
                    egui::Sense::hover(),
                );
                let row_id = id.with(source);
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
                let name = input_name(input);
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
                let change = scope(ui, select, row_id.with("selection"), |ui| {
                    ui.add_enabled_ui(page_interactive, |ui| {
                        let label = format!("Assignment for {name}");
                        let id = row_id.with("assignment");
                        match source {
                            Row::Key(index) => key_dropdown(
                                ui,
                                id,
                                &label,
                                draft.key_binding(index),
                                select.width(),
                            )
                            .map(|choice| RowEdit::Key(index, choice)),
                            Row::Macro(index) => {
                                let mut macro_id = draft
                                    .edited_macros
                                    .get(&index)
                                    .copied()
                                    .unwrap_or(draft.original_macros[index].macro_id);
                                w::dropdown(
                                    ui,
                                    id,
                                    &label,
                                    &mut macro_id,
                                    &macro_choices,
                                    select.width(),
                                )
                                .changed()
                                .then_some(RowEdit::Macro(index, macro_id))
                            }
                        }
                    })
                    .inner
                });
                if change.is_some() {
                    selected = change;
                }
            }
        });
    });
    match selected {
        Some(RowEdit::Key(index, choice)) => {
            let mut binding = draft.key_binding(index).clone();
            match choice {
                AssignmentChoice::Key(usage) => {
                    binding.hid_usage = usage;
                    draft.stage_key(index, binding);
                }
                AssignmentChoice::EditChord => draft.keyboard_editor = Some((index, binding)),
            }
        }
        Some(RowEdit::Macro(index, macro_id)) => draft.stage_macro(index, macro_id),
        None => {}
    }
    show_keyboard_editor(ui, id.with("keyboard-key"), draft, interactive);
}

fn key_dropdown(
    ui: &mut Ui,
    id: Id,
    label: &str,
    binding: &MouseKeyBinding,
    width: f32,
) -> Option<AssignmentChoice> {
    let mut value = AssignmentChoice::Key(binding.hid_usage);
    let choices: Vec<_> =
        std::iter::once((AssignmentChoice::EditChord, "Keyboard key…".into()))
            .chain(keys().map(|(usage, name)| {
                (AssignmentChoice::Key(usage), assignment_name(binding, name))
            }))
            .collect();
    let choices: Vec<_> = choices
        .iter()
        .map(|(choice, label)| (*choice, label.as_str()))
        .collect();
    w::dropdown(ui, id, label, &mut value, &choices, width)
        .changed()
        .then_some(value)
}

fn keys() -> impl Iterator<Item = (u8, &'static str)> {
    (0x04..=0x2e).filter_map(|usage| key_label(usage).map(|name| (usage, name)))
}

fn show_keyboard_editor(ui: &Ui, id: Id, draft: &mut Draft, interactive: bool) {
    let Some((_, binding)) = &mut draft.keyboard_editor else {
        return;
    };
    let modal = keyboard_key_dialog(ui.ctx(), id, |ui| {
        let choices: Vec<_> = keys().collect();
        w::dropdown(
            ui,
            id.with("key"),
            "Key code",
            &mut binding.hid_usage,
            &choices,
            ui.available_width(),
        );
        ui.add_space(m::CARD_GAP);
        use MouseKeyModifier::*;
        let modifiers: [&[_]; 2] = [
            &[LeftControl, LeftShift, LeftAlt, LeftMeta],
            &[RightControl, RightShift, RightAlt],
        ];
        ui.columns(modifiers.len(), |columns| {
            for (column, modifiers) in columns.iter_mut().zip(modifiers) {
                for &modifier in modifiers {
                    let mut enabled = binding.modifiers.contains(&modifier);
                    if w::toggle(
                        column,
                        id.with(modifier.label()),
                        modifier.label(),
                        &mut enabled,
                    )
                    .changed()
                    {
                        if enabled {
                            binding.modifiers.push(modifier);
                        } else {
                            binding.modifiers.retain(|&current| current != modifier);
                        }
                    }
                }
            }
        });
        if let Some(name) = key_label(binding.hid_usage) {
            ui.add_space(m::CARD_GAP);
            ui.label(assignment_name(binding, name));
        }
        keyboard_key_actions(ui, id, interactive)
    });
    if modal.inner == Some(KeyboardKeyAction::Choose) {
        if let Some((index, binding)) = draft.keyboard_editor.take() {
            draft.stage_key(index, binding);
        }
    } else if modal.inner == Some(KeyboardKeyAction::Cancel) || modal.should_close() {
        draft.dismiss_keyboard_editor();
    }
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
