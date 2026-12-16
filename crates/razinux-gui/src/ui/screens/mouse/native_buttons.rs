//! Assignment readback and editing for measured mouse controls.
use super::*;
use crate::{native_buttons::ButtonRead, ui::screens::home::HomeAction};
use razinux_core::{
    inventory::{InventoryPhase, UsbConnection},
    ipc::{AssignmentLayer, ButtonAssignmentReport, NagaButtonObservation, NagaKeyModifier},
};

#[cfg(feature = "naga-side-button-write-lab")]
use razinux_core::{
    inventory::UsbConnectionId,
    ipc::{NagaButton, SideButtonAssignment, SideButtonClick, SideButtonKey},
};

#[cfg(feature = "viper-button-write-lab")]
use razinux_core::ipc::ViperButtonEdit;

mod diagram;

pub(super) const HOLD_SECOND_LAYER: &str = "Hold for second layer";
pub(super) const LEFT_CLICK: &str = "Left click";
pub(super) const RIGHT_CLICK: &str = "Right click";
pub(super) const MIDDLE_CLICK: &str = "Middle click";
pub(super) const DISABLED: &str = "Disabled";
const PROFILE_SWITCH: &str = "Profile switch";

pub(crate) struct LayerSelection<'a> {
    pub layer: &'a mut AssignmentLayer,
    #[cfg(feature = "naga-side-button-write-lab")]
    pub saved: Option<SideButtonKey>,
}

pub(crate) fn show(
    ui: &mut Ui,
    content: Rect,
    connection: Option<&UsbConnection>,
    phase: Option<InventoryPhase>,
    read: &mut ButtonRead,
    can_read: bool,
    selection: LayerSelection<'_>,
) -> Option<HomeAction> {
    let LayerSelection {
        layer: selection,
        #[cfg(feature = "naga-side-button-write-lab")]
        saved,
    } = selection;
    let rect = body_rect(content);
    let Some(connection) = connection else {
        return super::native_performance::unavailable(ui, rect, phase);
    };
    let id = Id::unique(("native-buttons", connection.handle));
    header(
        ui,
        rect,
        id,
        "Buttons",
        "Read assignments from the connected mouse.",
        false,
    );
    let layers = ["Base layer", "Second layer"];
    let selector_width = w::segmented_width(ui, &layers);
    let selector = Rect::from_min_size(
        Pos2::new(rect.right() - selector_width, rect.top() + m::CARD_PADDING),
        Vec2::new(selector_width, theme::CONTROL_HEIGHT),
    );
    let result = read.result(connection.handle);
    #[cfg(feature = "viper-button-read-lab")]
    let viper = read.viper.result(connection.handle);
    let status = result.map(|observation| observation.map(|_| ()));
    #[cfg(feature = "viper-button-read-lab")]
    let status = status.or_else(|| viper.map(|observation| observation.map(|_| ())));
    scope(ui, selector, id.with("layer-scope"), |ui| {
        ui.add_enabled_ui(
            matches!(status, Some(Ok(()))) && !read.edit_active(),
            |ui| {
                w::segmented(
                    ui,
                    id.with("layer"),
                    selection,
                    &[
                        (AssignmentLayer::Normal, layers[0]),
                        (AssignmentLayer::Hypershift, layers[1]),
                    ],
                );
            },
        );
    });

    let top = rect.top() + p::HEADER_HEIGHT;
    let right = rect.right() - p::BUTTONS_RIGHT;
    let stage = Rect::from_min_max(
        Pos2::new(rect.left(), top),
        Pos2::new(right - theme::GAP, top + m::DEVICE_STAGE_HEIGHT),
    );
    w::stage_at(ui, stage, theme::RADIUS_STAGE, theme::BASE);
    scope(ui, stage, id.with("stage"), |ui| {
        let (rows, wheel, profile_button) =
            result
                .and_then(Result::ok)
                .map_or((&[][..], &[][..], None), |observation| {
                    (
                        observation.rows(*selection),
                        observation.wheel_rows(*selection),
                        observation.profile_button(*selection),
                    )
                });
        diagram::show(ui, stage, id.with("stage"), rows, wheel, profile_button);
    });
    let table = Rect::from_min_size(
        Pos2::new(right, top),
        Vec2::new(p::BUTTONS_RIGHT, m::DEVICE_STAGE_HEIGHT),
    );
    panel(ui, table);
    let inside = table.shrink2(Vec2::new(p::TABLE_PAD_X, p::TABLE_PAD_Y));
    let caption = if read.pending() {
        "Reading…"
    } else {
        "Read assignments"
    };
    let control = Rect::from_min_size(
        inside.min,
        Vec2::new(w::button_width(ui, caption), theme::CONTROL_HEIGHT),
    );
    let clicked = w::button(
        ui,
        id.with("read"),
        control,
        caption,
        w::ButtonKind::Primary,
        can_read && !read.pending() && !read.checking_plate() && !read.edit_active(),
    )
    .clicked();
    let footer_top = table.bottom() - p::MAINTENANCE_ROW;
    let area = Rect::from_min_max(
        Pos2::new(inside.left(), control.bottom() + m::CARD_GAP),
        Pos2::new(inside.right(), footer_top - theme::GAP),
    );
    #[cfg(feature = "naga-side-button-write-lab")]
    let mut selected = None;
    #[cfg(feature = "viper-button-write-lab")]
    let mut viper_choice = None;
    match status {
        Some(Ok(())) => scope(ui, area, id.with("assignments"), |ui| {
            egui::ScrollArea::vertical()
                .id_salt(id.with("scroll"))
                .show(ui, |ui| {
                    #[cfg(feature = "viper-button-read-lab")]
                    if let Some(Ok(observation)) = viper {
                        show_viper_assignments(
                            ui,
                            id,
                            observation,
                            *selection,
                            #[cfg(feature = "viper-button-write-lab")]
                            read.viper
                                .edit_choice(connection.handle)
                                .filter(|_| can_read && *selection == AssignmentLayer::Hypershift)
                                .map(|choice| ViperAssignmentEditor {
                                    choice,
                                    enabled: !read.viper.applying(),
                                    picked: &mut viper_choice,
                                }),
                        );
                    }
                    if let Some(Ok(observation)) = result {
                        show_assignments(
                            ui,
                            id,
                            observation,
                            *selection,
                            #[cfg(feature = "naga-side-button-write-lab")]
                            AssignmentEditor {
                                read,
                                connection: connection.handle,
                                selected: &mut selected,
                            },
                        );
                    }
                });
        }),
        Some(Err(error)) => paragraph(
            ui,
            id.with("error"),
            area,
            &format!(
                "Could not read button assignments. {}",
                crate::ui::screens::home::native::escaped(error)
            ),
        ),
        None if !read.pending() => hint(ui, id.with("no-read"), area.min, "No reading yet"),
        None => (),
    }
    #[cfg(feature = "viper-button-read-lab")]
    let viper_summary = viper
        .and_then(Result::ok)
        .map(|observation| viper_assignment_summary(observation, *selection));
    #[cfg(feature = "naga-side-button-write-lab")]
    {
        if let Some((button, choice)) = selected {
            match choice {
                AssignmentChoice::Assign(assignment) => {
                    read.set_assignment(connection.handle, button, *selection, assignment);
                }
                AssignmentChoice::Keyboard => {
                    read.open_keyboard_editor(connection.handle, button, *selection)
                }
                AssignmentChoice::Repeat => {
                    read.open_repeat_click_editor(connection.handle, button, *selection)
                }
            }
        }
        show_keyboard_editor(ui, id.with("keyboard-edit"), connection.handle, read, saved);
        show_repeat_click_editor(ui, id.with("repeat-edit"), connection.handle, read);
    }
    let footer = Rect::from_min_max(Pos2::new(inside.left(), footer_top), inside.max);
    #[cfg(feature = "naga-side-button-write-lab")]
    let footer_label = if read
        .result(connection.handle)
        .and_then(Result::ok)
        .is_some_and(|observation| {
            observation.rows(*selection).iter().any(|sample| {
                read.edit_value(connection.handle, sample.button, *selection)
                    .is_some()
            })
        }) {
        "Left click stays assigned to at least one button so the mouse is always usable."
    } else {
        "Assignment editing · Not mapped yet"
    };
    #[cfg(not(feature = "naga-side-button-write-lab"))]
    let footer_label = "Assignment editing · Not mapped yet";
    #[cfg(feature = "viper-button-read-lab")]
    let footer_label = viper_summary.as_deref().unwrap_or(footer_label);
    paragraph(ui, id.with("assignment-status"), footer, footer_label);
    #[cfg(feature = "viper-button-write-lab")]
    if let Some(choice) = viper_choice {
        read.viper.stage(connection.handle, choice);
    }
    #[cfg(feature = "viper-button-read-lab")]
    if connection.supports_viper_button_lab_read() {
        return clicked.then_some(HomeAction::ReadViperAssignments(connection.handle));
    }
    clicked.then_some(HomeAction::ReadAssignments(connection.handle))
}

#[cfg(feature = "naga-side-button-write-lab")]
#[derive(Clone, Copy, PartialEq, Eq)]
enum AssignmentChoice {
    Assign(SideButtonAssignment),
    Keyboard,
    Repeat,
}

#[cfg(feature = "naga-side-button-write-lab")]
struct AssignmentEditor<'a> {
    read: &'a ButtonRead,
    connection: UsbConnectionId,
    selected: &'a mut Option<(NagaButton, AssignmentChoice)>,
}

pub(super) fn key_label(usage: u8) -> Option<&'static str> {
    const LETTERS_AND_DIGITS: [&str; 36] = [
        "Key A", "Key B", "Key C", "Key D", "Key E", "Key F", "Key G", "Key H", "Key I", "Key J",
        "Key K", "Key L", "Key M", "Key N", "Key O", "Key P", "Key Q", "Key R", "Key S", "Key T",
        "Key U", "Key V", "Key W", "Key X", "Key Y", "Key Z", "Key 1", "Key 2", "Key 3", "Key 4",
        "Key 5", "Key 6", "Key 7", "Key 8", "Key 9", "Key 0",
    ];
    match usage {
        0x04..=0x27 => Some(LETTERS_AND_DIGITS[usize::from(usage - 0x04)]),
        0x2d => Some("Key -"),
        0x2e => Some("Key ="),
        _ => None,
    }
}

fn modifier_label(modifier: NagaKeyModifier) -> &'static str {
    match modifier {
        NagaKeyModifier::LeftControl => "Left Control",
        NagaKeyModifier::LeftShift => "Left Shift",
        NagaKeyModifier::LeftAlt => "Left Alt",
        NagaKeyModifier::LeftMeta => "Left Meta",
        NagaKeyModifier::RightControl => "Right Control",
        NagaKeyModifier::RightShift => "Right Shift",
        NagaKeyModifier::RightAlt => "Right Alt",
        NagaKeyModifier::RightMeta => "Right Meta",
    }
}

fn keyboard_label(usage: u8, mask: u8) -> Option<String> {
    let key = key_label(usage)?;
    if mask == 0 {
        return Some(key.into());
    }
    let mut parts: Vec<_> = NagaKeyModifier::DECODE_ORDER
        .into_iter()
        .filter(|modifier| mask & modifier.bit() != 0)
        .map(modifier_label)
        .collect();
    parts.push(key.strip_prefix("Key ").unwrap_or(key));
    Some(parts.join(" + "))
}

#[cfg(feature = "naga-side-button-write-lab")]
fn keyboard_keys() -> impl Iterator<Item = (SideButtonKey, &'static str)> {
    let mut keys = SideButtonKey::ALL;
    keys.sort_unstable_by_key(|key| *key as u8);
    keys.into_iter()
        .filter_map(|key| key_label(key as u8).map(|label| (key, label)))
}

#[cfg(feature = "naga-side-button-write-lab")]
fn show_keyboard_editor(
    ui: &Ui,
    id: Id,
    connection: UsbConnectionId,
    read: &mut ButtonRead,
    saved: Option<SideButtonKey>,
) {
    let valid = !read.pending() && !read.checking_plate();
    let Some(edit) = read.keyboard_editor(connection) else {
        return;
    };
    let modal = keyboard_key_dialog(ui.ctx(), id, |ui| {
        let keys: Vec<_> = keyboard_keys().collect();
        w::dropdown(
            ui,
            id.with("key"),
            "Key code",
            &mut edit.key,
            &keys,
            ui.available_width(),
        );
        if let Some(key) = saved
            && let Some(label) = key_label(key as u8).and_then(|label| label.strip_prefix("Key "))
        {
            ui.add_space(m::CARD_GAP);
            let caption = format!("Use saved key {label}");
            let (button, _) = ui.allocate_exact_size(
                Vec2::new(w::button_width(ui, &caption), theme::CONTROL_HEIGHT),
                egui::Sense::hover(),
            );
            if w::button(
                ui,
                id.with("saved-key"),
                button,
                &caption,
                w::ButtonKind::Normal,
                valid,
            )
            .clicked()
            {
                edit.key = key;
                edit.modifier_mask = 0;
            }
        }
        ui.add_space(m::CARD_GAP);
        use NagaKeyModifier::*;
        let modifiers = [
            [LeftControl, LeftShift, LeftAlt, LeftMeta],
            [RightControl, RightShift, RightAlt, RightMeta],
        ];
        ui.columns(2, |columns| {
            for (column, modifiers) in columns.iter_mut().zip(modifiers) {
                for modifier in modifiers {
                    let bit = modifier.bit();
                    let mut enabled = edit.modifier_mask & bit != 0;
                    if w::toggle(column, id.with(bit), modifier_label(modifier), &mut enabled)
                        .changed()
                    {
                        if enabled {
                            edit.modifier_mask |= bit;
                        } else {
                            edit.modifier_mask &= !bit;
                        }
                    }
                }
            }
        });
        keyboard_key_actions(ui, id, valid)
    });
    if modal.inner.is_some() || modal.should_close() {
        read.finish_keyboard_editor(connection, modal.inner == Some(KeyboardKeyAction::Choose));
    }
}

#[cfg(feature = "naga-side-button-write-lab")]
fn show_repeat_click_editor(ui: &Ui, id: Id, connection: UsbConnectionId, read: &mut ButtonRead) {
    let valid = !read.pending() && !read.checking_plate();
    let Some(edit) = read.repeat_click_editor(connection) else {
        return;
    };
    let modal = assignment_dialog(ui.ctx(), id, "Turbo", |ui| {
        let clicks = [
            (SideButtonClick::Left, LEFT_CLICK),
            (SideButtonClick::Right, RIGHT_CLICK),
            (SideButtonClick::Middle, MIDDLE_CLICK),
        ];
        w::dropdown(
            ui,
            id.with("click"),
            "Repeat while held",
            &mut edit.click,
            &clicks,
            ui.available_width(),
        );
        ui.add_space(m::CARD_GAP);
        let mut rate = u16::from(edit.per_second.get());
        let range = razinux_core::device::Range {
            min: u16::from(*SideButtonAssignment::REPEAT_RATES.start()),
            max: u16::from(*SideButtonAssignment::REPEAT_RATES.end()),
            step: 1,
        };
        w::slider_number(
            ui,
            id.with("rate"),
            "Clicks per second",
            &mut rate,
            range,
            "/s",
            w::SliderNumberWidth {
                total: ui.available_width(),
                number: p::VALUE_WIDTH,
            },
        );
        if let Some(rate) = u8::try_from(rate).ok().and_then(std::num::NonZeroU8::new) {
            edit.per_second = rate;
        }
        assignment_dialog_actions(ui, id, "Done", valid)
    });
    if modal.inner.is_some() || modal.should_close() {
        read.finish_repeat_click_editor(connection, modal.inner == Some(KeyboardKeyAction::Choose));
    }
}

#[cfg(feature = "naga-side-button-write-lab")]
fn choice_label(choice: SideButtonAssignment) -> Option<&'static str> {
    let label = match choice {
        SideButtonAssignment::Key(key) => return key_label(key as u8),
        SideButtonAssignment::Chord { .. } | SideButtonAssignment::RepeatClick { .. } => {
            return None;
        }
        SideButtonAssignment::HoldSecondLayer => HOLD_SECOND_LAYER,
        SideButtonAssignment::LeftClick => LEFT_CLICK,
        SideButtonAssignment::RightClick => RIGHT_CLICK,
        SideButtonAssignment::MiddleClick => MIDDLE_CLICK,
        SideButtonAssignment::Disabled => DISABLED,
    };
    Some(label)
}

fn show_assignments(
    ui: &mut Ui,
    id: Id,
    observation: &NagaButtonObservation,
    requested: AssignmentLayer,
    #[cfg(feature = "naga-side-button-write-lab")] editor: AssignmentEditor<'_>,
) {
    let rows = observation.rows(requested);
    let wheel = observation.wheel_rows(requested);
    let profile_button = observation.profile_button(requested);
    let row_count = rows.len() + wheel.len() + usize::from(profile_button.is_some());
    #[cfg(feature = "naga-side-button-write-lab")]
    let key_choices: Vec<_> = keyboard_keys()
        .map(|(key, label)| {
            (
                AssignmentChoice::Assign(SideButtonAssignment::Key(key)),
                label,
            )
        })
        .collect();
    let area = assignment_table(ui, id, row_count, m::CARD_GAP + p::MAINTENANCE_ROW);
    let row_top = area.top() + m::TABLE_HEADER;
    for (index, sample) in rows.iter().enumerate() {
        let y = row_top + index as f32 * m::TABLE_ROW;
        let row_id = id.with(("row", sample.button.selector()));
        let label_y = assignment_row(
            ui,
            row_id,
            area,
            y,
            index,
            sample.button.selector(),
            sample.button.label(),
        );
        #[cfg(feature = "naga-side-button-write-lab")]
        if let Some(current) = editor
            .read
            .edit_value(editor.connection, sample.button, requested)
        {
            let left = area.left() + ASSIGNMENT_COLUMNS[2].1;
            let top = y + (m::TABLE_ROW - theme::CONTROL_HEIGHT) / 2.;
            let width = area.right() - left - m::TABLE_CELL_PAD - theme::CONTROL_HEIGHT;
            let field = Rect::from_min_size(
                Pos2::new(left, top),
                Vec2::new(width, theme::CONTROL_HEIGHT),
            );
            let mut selected = AssignmentChoice::Assign(current);
            let mut available = Vec::new();
            if !editor
                .read
                .uses_shared_button_banks(editor.connection, sample.button)
            {
                available.push((AssignmentChoice::Keyboard, "Keyboard key…"));
            }
            available.extend(
                SideButtonAssignment::ACTIONS
                    .into_iter()
                    .filter(|choice| {
                        editor.read.supports_target(
                            editor.connection,
                            sample.button,
                            requested,
                            *choice,
                        )
                    })
                    .filter_map(|choice| {
                        choice_label(choice).map(|label| (AssignmentChoice::Assign(choice), label))
                    }),
            );
            if !editor.read.is_wired_trial(editor.connection) {
                available.push((AssignmentChoice::Repeat, "Turbo…"));
            }
            available.extend(key_choices.iter().copied().filter(|(choice, _)| {
                let AssignmentChoice::Assign(key) = choice else {
                    return false;
                };
                editor
                    .read
                    .supports_target(editor.connection, sample.button, requested, *key)
            }));
            let current_label;
            if !available.iter().any(|(choice, _)| *choice == selected) {
                current_label = match current {
                    SideButtonAssignment::Chord { key, modifiers } => {
                        keyboard_label(key as u8, modifiers.get()).unwrap_or_default()
                    }
                    SideButtonAssignment::RepeatClick { click, per_second } => {
                        let label = choice_label(click.assignment()).unwrap_or_default();
                        format!("{label} · {per_second}/s")
                    }
                    _ => assignment(&sample.report),
                };
                available.insert(0, (selected, current_label.as_str()));
            }
            scope(ui, field, row_id.with("assignment-editor"), |ui| {
                ui.add_enabled_ui(
                    editor
                        .read
                        .can_edit_button(editor.connection, sample.button, requested),
                    |ui| {
                        w::dropdown(
                            ui,
                            row_id.with("assignment"),
                            &format!("Assignment for {}", sample.button.label()),
                            &mut selected,
                            &available,
                            width,
                        );
                    },
                );
            });
            if selected != AssignmentChoice::Assign(current) {
                *editor.selected = Some((sample.button, selected));
            }
            continue;
        }
        let assignment = assignment(&sample.report);
        let description = if observation.bank_verified.contains(&sample.button) {
            assignment
        } else {
            format!("{assignment} · Mode {}", sample.report.reported_mode)
        };
        label(
            ui,
            row_id.with("assignment"),
            Pos2::new(area.left() + ASSIGNMENT_COLUMNS[2].1, label_y),
            &description,
            FontRole::Body,
        );
    }
    let stored_wheel = wheel.iter().filter_map(|row| {
        let label = row.wheel_input_label()?;
        Some((
            row,
            label,
            row.stored_scroll().map(|action| action.to_string()),
        ))
    });
    let stored_profile = profile_button.map(|row| {
        (
            row,
            PROFILE_SWITCH,
            row.stored_profile_switch().map(|action| action.to_string()),
        )
    });
    for (offset, (row, button, description)) in stored_wheel.chain(stored_profile).enumerate() {
        let index = rows.len() + offset;
        let y = row_top + index as f32 * m::TABLE_ROW;
        let row_id = id.with(("row", row.selector));
        let label_y = assignment_row(ui, row_id, area, y, index, row.selector, button);
        let description = description.unwrap_or_else(|| format!("Function {}", row.function_id));
        label(
            ui,
            row_id.with("assignment"),
            Pos2::new(area.left() + ASSIGNMENT_COLUMNS[2].1, label_y),
            &description,
            FontRole::Body,
        );
    }
    let checked = observation.bank_verified.len();
    let mut note = if checked == 0 {
        let repeated = observation
            .rows(AssignmentLayer::Normal)
            .iter()
            .zip(observation.rows(AssignmentLayer::Hypershift))
            .all(|(base, second)| base.report == second.report);
        let shared = if repeated {
            " Both layer requests returned the same reports."
        } else {
            ""
        };
        format!(
            "Requested mode {}. Each row shows the reported mode.{shared}",
            requested.selector()
        )
    } else if checked == rows.len() {
        "Assignments checked against both onboard banks.".into()
    } else {
        format!(
            "{checked} of {} assignments checked against both onboard banks.",
            rows.len()
        )
    };
    if !wheel.is_empty() || profile_button.is_some() {
        note.push_str(" Stored assignments are read from the selected onboard bank.");
    }
    paragraph(
        ui,
        id.with("mode"),
        Rect::from_min_max(
            Pos2::new(
                area.left(),
                row_top + row_count as f32 * m::TABLE_ROW + m::CARD_GAP,
            ),
            area.max,
        ),
        &note,
    );
}

const ASSIGNMENT_COLUMNS: [(&str, f32); 3] = [
    ("No.", m::TABLE_CELL_PAD),
    ("Button", p::NUMBER_COLUMN + m::TABLE_CELL_PAD),
    (
        "Assignment",
        p::NUMBER_COLUMN + p::NAME_COLUMN + m::TABLE_CELL_PAD,
    ),
];

fn assignment_table(ui: &mut Ui, id: Id, row_count: usize, note_height: f32) -> Rect {
    let height = m::TABLE_HEADER + row_count as f32 * m::TABLE_ROW + note_height;
    let (area, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), height),
        egui::Sense::hover(),
    );
    for (heading, x) in ASSIGNMENT_COLUMNS {
        w::label_at(
            ui,
            id.with(heading),
            area.min + Vec2::new(x, p::TABLE_PAD_Y),
            &heading.to_uppercase(),
            FontRole::Caps,
            theme::FAINT,
        );
    }
    area
}

fn assignment_row(
    ui: &mut Ui,
    row_id: Id,
    area: Rect,
    y: f32,
    index: usize,
    selector: u8,
    button: &str,
) -> f32 {
    ui.painter().hline(
        area.x_range(),
        y,
        egui::Stroke::new(m::HAIRLINE, theme::LINE),
    );
    scope(
        ui,
        Rect::from_min_size(
            Pos2::new(
                area.left() + ASSIGNMENT_COLUMNS[0].1,
                y + (m::TABLE_ROW - m::NUMBER_CHIP) / 2.,
            ),
            Vec2::splat(m::NUMBER_CHIP),
        ),
        row_id.with("chip"),
        |ui| {
            w::chip(ui, &(index + 1).to_string())
                .on_hover_text(format!("Device selector {}", selector));
        },
    );
    let label_y = y + (m::TABLE_ROW - FontRole::Body.size()) / 2.;
    label(
        ui,
        row_id.with("button"),
        Pos2::new(area.left() + ASSIGNMENT_COLUMNS[1].1, label_y),
        button,
        FontRole::BodyStrong,
    );
    label_y
}

#[cfg(feature = "viper-button-write-lab")]
struct ViperAssignmentEditor<'a> {
    choice: ViperButtonEdit,
    enabled: bool,
    picked: &'a mut Option<ViperButtonEdit>,
}

#[cfg(feature = "viper-button-read-lab")]
fn show_viper_assignments(
    ui: &mut Ui,
    id: Id,
    observation: &razinux_core::ipc::ViperButtonObservation,
    requested: AssignmentLayer,
    #[cfg(feature = "viper-button-write-lab")] mut editor: Option<ViperAssignmentEditor<'_>>,
) {
    let rows = observation.rows(requested);
    let area = assignment_table(ui, id, rows.len(), s::ZERO);
    let row_top = area.top() + m::TABLE_HEADER;
    for (index, sample) in rows.iter().enumerate() {
        let y = row_top + index as f32 * m::TABLE_ROW;
        let row_id = id.with(("row", sample.selector));
        let button = format!("Button {}", sample.selector);
        let label_y = assignment_row(ui, row_id, area, y, index, sample.selector, &button);
        #[cfg(feature = "viper-button-write-lab")]
        if sample.selector == ViperButtonEdit::BUTTON
            && let Some(editor) = &mut editor
        {
            let field = Rect::from_min_max(
                Pos2::new(
                    area.left() + ASSIGNMENT_COLUMNS[2].1,
                    y + (m::TABLE_ROW - theme::CONTROL_HEIGHT) / 2.,
                ),
                Pos2::new(
                    area.right() - m::TABLE_CELL_PAD,
                    y + (m::TABLE_ROW + theme::CONTROL_HEIGHT) / 2.,
                ),
            );
            let mut choice = editor.choice;
            scope(ui, field, row_id.with("assignment-editor"), |ui| {
                ui.add_enabled_ui(editor.enabled, |ui| {
                    if w::dropdown(
                        ui,
                        row_id.with("assignment"),
                        &format!("Assignment for {button}"),
                        &mut choice,
                        &[
                            (ViperButtonEdit::Restore, "Forward"),
                            (ViperButtonEdit::Apply, MIDDLE_CLICK),
                        ],
                        field.width(),
                    )
                    .changed()
                    {
                        *editor.picked = Some(choice);
                    }
                });
            });
            continue;
        }
        let report = &sample.report;
        let description = match (report.function_id, report.data_size, report.data[0]) {
            (1, 1, 3) => MIDDLE_CLICK.into(),
            (1, 1, 4) => "Back".into(),
            (1, 1, 5) => "Forward".into(),
            (function, _, _) => format!("Function {function}"),
        };
        label(
            ui,
            row_id.with("assignment"),
            Pos2::new(area.left() + ASSIGNMENT_COLUMNS[2].1, label_y),
            &format!("{description} · Mode {}", report.reported_mode),
            FontRole::Body,
        );
    }
}

#[cfg(feature = "viper-button-read-lab")]
fn viper_assignment_summary(
    observation: &razinux_core::ipc::ViperButtonObservation,
    requested: AssignmentLayer,
) -> String {
    let note = if observation
        .rows(requested)
        .iter()
        .any(|sample| sample.report.reported_mode != requested.selector())
    {
        " Some replies reported a different mode."
    } else {
        ""
    };
    format!(
        "Profile {} · Requested mode {}.{note}",
        observation.active_profile,
        requested.selector()
    )
}

fn assignment(report: &ButtonAssignmentReport) -> String {
    let bytes = &report.data[..usize::from(report.data_size)];
    match (report.function_id, bytes) {
        (0, []) => DISABLED.into(),
        (1, [1]) => LEFT_CLICK.into(),
        (1, [2]) => RIGHT_CLICK.into(),
        (1, [3]) => MIDDLE_CLICK.into(),
        (2, [mask, usage]) => keyboard_label(*usage, *mask).unwrap_or_else(|| "Function 2".into()),
        (6, [1]) => "Sensitivity up".into(),
        (6, [2]) => "Sensitivity down".into(),
        (12, [1]) => HOLD_SECOND_LAYER.into(),
        (14, [selector @ 1..=3, high, low]) if [*high, *low] != [0, 0] => {
            let click = match selector {
                1 => LEFT_CLICK,
                2 => RIGHT_CLICK,
                _ => MIDDLE_CLICK,
            };
            let interval = u16::from_be_bytes([*high, *low]);
            format!("{click} · {interval} ms repeat")
        }
        (function, _) => format!("Function {function}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_letter_assignments_with_or_without_modifiers() {
        for (usage, letter) in (0x04..=0x1d).zip('A'..='Z') {
            let mut report = ButtonAssignmentReport {
                reported_mode: 1,
                function_id: 2,
                data_size: 2,
                data: [0, usage, 0, 0, 0],
            };
            assert_eq!(assignment(&report), format!("Key {letter}"));
            report.data[0] = 1;
            assert_eq!(assignment(&report), format!("Left Control + {letter}"));
        }
    }

    #[test]
    fn displays_the_measured_unmodified_sideplate_number_assignments() {
        for (usage, label) in (0x1e..=0x27).chain([0x2d, 0x2e]).zip([
            "Key 1", "Key 2", "Key 3", "Key 4", "Key 5", "Key 6", "Key 7", "Key 8", "Key 9",
            "Key 0", "Key -", "Key =",
        ]) {
            let report = ButtonAssignmentReport {
                reported_mode: 1,
                function_id: 2,
                data_size: 2,
                data: [0, usage, 0, 0, 0],
            };
            assert_eq!(assignment(&report), label);
        }
    }
}
