//! The live Performance page consumes the resident's bounded observations.
use super::*;
use crate::{
    native_dpi::DpiRead,
    native_power::PowerRead,
    native_read::ConnectionRead,
    ui::screens::home::{HomeAction, native as gear},
};
use razinux_core::{
    inventory::{InventoryPhase, NAGA_PRO_RECEIVER_PID, UsbConnection, VIPER_MINI_PID},
    ipc::{DpiObservation, DpiStageBank, NagaSensorObservation},
    workspace::ImportedMouseProfile,
};

pub(crate) type SensorRead = ConnectionRead<NagaSensorObservation>;

pub(crate) fn sidebar_device(
    handle: DeviceId,
    connection: Option<&UsbConnection>,
    has_sensitivity_readback: bool,
    has_button_readback: bool,
    has_lighting_readback: bool,
    has_onboard_readback: bool,
) -> Device {
    let product_id = connection.map(|group| group.parent.product_id);
    Device {
        id: handle,
        model: match product_id {
            Some(VIPER_MINI_PID) => "Razer Viper Mini",
            Some(_) => "Razer Naga Pro",
            None => "Mouse",
        }
        .into(),
        kind: DeviceKind::Mouse,
        connection: match product_id {
            Some(NAGA_PRO_RECEIVER_PID) => Connection::Dongle,
            _ => Connection::Usb,
        },
        connected: connection.is_some(),
        battery_pct: None,
        firmware: None,
        receiver_firmware: None,
        capabilities: [
            (Capability::Sensitivity, has_sensitivity_readback),
            (Capability::Buttons, has_button_readback),
            (Capability::Lighting, has_lighting_readback),
            (Capability::OnboardProfiles, has_onboard_readback),
        ]
        .map(|(capability, read)| {
            (
                capability,
                if read {
                    CapLevel::Partial
                } else {
                    CapLevel::NotYet
                },
            )
        })
        .into(),
        gaps: Default::default(),
        limits: Default::default(),
    }
}

pub(crate) fn show(
    ui: &mut Ui,
    content: Rect,
    connection: Option<&UsbConnection>,
    phase: Option<InventoryPhase>,
    (read, saved): (&mut DpiRead, Option<&ImportedMouseProfile>),
    (power_read, sensor_read): (&mut PowerRead, &SensorRead),
    can_read: bool,
) -> Option<HomeAction> {
    let rect = body_rect(content);
    let Some(connection) = connection else {
        return unavailable(ui, rect, phase);
    };
    let id = Id::unique(("native-performance", connection.handle));
    header(
        ui,
        rect,
        id,
        "Performance",
        "Sensitivity, polling and sensor behaviour.",
        false,
    );
    let result = if read.selected() == Some(connection.handle) {
        read.result()
    } else {
        None
    };
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    let draft = read.edit_value();
    #[cfg(not(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab")))]
    let draft = None;
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    let mut next = None;
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    let mut stage_saved = false;
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    let saved_preview = read.saved_bank_preview();
    #[cfg(not(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab")))]
    let saved_preview: Option<DpiStageBank> = None;
    let card = Rect::from_min_size(
        rect.min + Vec2::new(s::ZERO, p::HEADER_HEIGHT),
        Vec2::new(rect.width(), p::SENSITIVITY_HEIGHT),
    );
    panel(ui, card);
    let inside = card.shrink(m::CARD_PADDING);
    let stages_title = "Sensitivity stages";
    label(
        ui,
        id.with("sensitivity-title"),
        inside.min,
        stages_title,
        FontRole::SectionHeading,
    );
    let mut button = inside;
    button.min.x = button.right() - p::PERF_XY_WIDTH;
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    let can_read = can_read && read.polling_edit().is_none();
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    let can_read = can_read && !read.sensitivity_draft_active();
    #[cfg(any(
        feature = "naga-dpi-editor",
        feature = "viper-dpi-write-lab",
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    let can_stage = !power_read.pending() && !power_read.edit_active() && !sensor_read.pending();
    let clicked = scope(ui, button, id.with("read"), |ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            gear::dpi_button(
                ui,
                Id::unique(("performance-read", connection.handle)),
                connection,
                read,
                can_read
                    && !power_read.pending()
                    && !power_read.edit_active()
                    && !sensor_read.pending(),
            )
        })
        .inner
    });

    if let Some(sensitivity) = saved.and_then(|mouse| mouse.sensitivity.as_ref())
        && let Some(&[x, y]) = sensitivity.stages.get(sensitivity.active)
    {
        let saved_dpi = if x == y {
            x.to_string()
        } else {
            format!("{x} × {y}")
        };
        let text = format!("Saved stage {} · {saved_dpi} DPI", sensitivity.active + 1);
        let title_width = w::galley(ui, stages_title, FontRole::SectionHeading, theme::TEXT)
            .size()
            .x;
        let left = inside.left() + title_width + m::CARD_GAP;
        let right = button.left() - m::CARD_GAP;
        if right > left {
            let row = Rect::from_min_max(
                Pos2::new(left, inside.top()),
                Pos2::new(right, inside.top() + theme::CONTROL_HEIGHT),
            );
            w::elided_label(
                ui,
                id.with("saved-sensitivity"),
                row,
                &text,
                FontRole::Hint,
                theme::MUTED,
            )
            .on_hover_text(text);
        }
    }

    match result {
        Some(Ok(observation)) => {
            let (badge, kind) = if saved_preview.is_some() {
                ("Saved DPI draft", w::BadgeKind::Accent)
            } else {
                ("Reads back from device", w::BadgeKind::Ok)
            };
            let width =
                w::galley(ui, badge, FontRole::Badge, theme::OK).size().x + 2. * m::BADGE_PAD_X;
            w::badge_at(
                ui,
                id.with("readback"),
                Pos2::new(rect.right() - width, rect.top() + m::BUTTON_PAD_Y),
                badge,
                kind,
            );
            let bank = saved_preview.as_ref().unwrap_or(&observation.bank);
            let standard_layout = show_stages(ui, id, card, observation, bank, draft, connection);
            #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
            if let Some(range) = read.editor_range().filter(|_| saved_preview.is_none()) {
                let active = usize::from(observation.bank.active_stage);
                let value = draft.unwrap_or(observation.bank.stages[active - 1].x);
                let r = Rect::from_min_size(
                    Pos2::new(inside.left(), card.top() + p::SENSITIVITY_SLIDER_Y),
                    Vec2::new(
                        inside.width() - p::PERF_XY_WIDTH - m::CARD_GAP,
                        p::FIELD_STEP,
                    ),
                );
                next = ui
                    .add_enabled_ui(
                        read.can_edit_sensitivity()
                            && !power_read.pending()
                            && !power_read.edit_active()
                            && !sensor_read.pending(),
                        |ui| {
                            super::field_slider(
                                ui,
                                r,
                                id.with("dpi"),
                                &format!("Stage {active} sensitivity"),
                                value,
                                range,
                                "DPI",
                                p::DPI_WIDTH,
                            )
                        },
                    )
                    .inner;
            } else if standard_layout {
                dpi_unit(ui, id, card);
            }
            #[cfg(not(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab")))]
            if standard_layout {
                dpi_unit(ui, id, card);
            }
            #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
            if saved
                .and_then(|mouse| mouse.sensitivity.as_ref())
                .and_then(|sensitivity| read.saved_sensitivity_edit(sensitivity))
                .is_some()
            {
                let caption = "Stage saved DPI";
                let button = Rect::from_min_size(
                    Pos2::new(
                        inside.right() - w::button_width(ui, caption),
                        inside.bottom() - theme::CONTROL_HEIGHT,
                    ),
                    Vec2::new(w::button_width(ui, caption), theme::CONTROL_HEIGHT),
                );
                if w::button(
                    ui,
                    id.with("stage-saved-dpi"),
                    button,
                    caption,
                    w::ButtonKind::Normal,
                    can_stage,
                )
                .clicked()
                {
                    stage_saved = true;
                }
            }
        }
        Some(Err(error)) => paragraph(
            ui,
            id.with("error"),
            Rect::from_min_max(
                inside.min + Vec2::new(s::ZERO, p::SENSITIVITY_STAGES_Y),
                inside.max,
            ),
            &format!(
                "Could not read sensitivity stages. {}",
                gear::escaped(error)
            ),
        ),
        None => hint(
            ui,
            id.with("no-read"),
            Pos2::new(inside.left(), card.top() + p::SENSITIVITY_STAGES_Y),
            "No reading yet",
        ),
    }
    let power_available = connection.supports_naga_power_read();
    let columns = (2 + usize::from(power_available)) as f32;
    let lower_width = (rect.width() - (columns - 1.) * theme::GAP) / columns;
    let polling = Rect::from_min_size(
        Pos2::new(rect.left(), card.bottom() + theme::GAP),
        Vec2::new(lower_width, p::PERFORMANCE_ROW_HEIGHT),
    );
    let lift = polling.translate(Vec2::new(lower_width + theme::GAP, s::ZERO));
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    let mut next_rate = None;
    if connection.supports_naga_polling_read() || connection.supports_viper_mini_read() {
        panel(ui, polling);
        let inner = polling.shrink(m::CARD_PADDING);
        label(
            ui,
            id.with("polling"),
            inner.min,
            "Polling rate",
            FontRole::SectionHeading,
        );
        let value = match result {
            Some(Ok(observation)) => gear::polling_readout(connection, observation)
                .unwrap_or_else(|| "Unavailable".to_owned()),
            _ => "No reading yet".to_owned(),
        };
        let rate_label = inner.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP);
        #[cfg(any(
            feature = "naga-polling-write-lab",
            feature = "viper-polling-write-lab"
        ))]
        let rate_label = if let Some((rates, mut rate)) = read.polling_options()
            && read.selected() == Some(connection.handle)
        {
            let names = rates.map(|rate| rate.hertz().to_string());
            let choices: Vec<_> = rates
                .into_iter()
                .zip(names.iter().map(String::as_str))
                .collect();
            let r = Rect::from_min_max(rate_label + Vec2::new(s::ZERO, m::CARD_GAP), inner.max);
            if scope(ui, r, id.with("poll-scope"), |ui| {
                ui.add_enabled_ui(
                    read.can_edit_polling()
                        && !power_read.pending()
                        && !power_read.edit_active()
                        && !sensor_read.pending(),
                    |ui| w::segmented(ui, id.with("poll-options"), &mut rate, &choices),
                )
                .inner
            })
            .changed()
            {
                next_rate = Some(rate);
            }
            hint(
                ui,
                id.with("poll-unit"),
                rate_label + Vec2::new(s::ZERO, p::FIELD_STEP),
                "Hertz. Higher rates use more battery.",
            );
            rate_label + Vec2::new(s::ZERO, p::FIELD_STEP + p::CONTROL_LABEL_GAP)
        } else {
            rate_label
        };
        hint(ui, id.with("rate"), rate_label, &value);
        if let Some(rate) = saved.and_then(|mouse| mouse.polling_hz) {
            let text = format!("Saved · {rate} Hz");
            let y = inner.bottom() - theme::CONTROL_HEIGHT;
            let right = inner.right();
            #[cfg(any(
                feature = "naga-polling-write-lab",
                feature = "viper-polling-write-lab"
            ))]
            let right = if let Some(target) = read.saved_polling_edit(rate) {
                let caption = "Stage saved rate";
                let size = Vec2::new(w::button_width(ui, caption), theme::CONTROL_HEIGHT);
                let button = Rect::from_min_size(Pos2::new(right - size.x, y), size);
                if w::button(
                    ui,
                    id.with("stage-saved-rate"),
                    button,
                    caption,
                    w::ButtonKind::Normal,
                    can_stage,
                )
                .clicked()
                {
                    next_rate = Some(target);
                }
                (button.left() - m::CARD_GAP).max(inner.left())
            } else {
                right
            };
            let row =
                Rect::from_min_max(Pos2::new(inner.left(), y), Pos2::new(right, inner.bottom()));
            w::elided_label(
                ui,
                id.with("saved-polling"),
                row,
                &text,
                FontRole::Hint,
                theme::MUTED,
            )
            .on_hover_text(text);
        }
    } else {
        not_mapped_card(ui, polling, id.with("polling"), "Polling rate");
    }
    let sensor_clicked = if connection.supports_naga_sensor_read() {
        let enabled =
            can_read && !read.pending() && !power_read.pending() && !power_read.edit_active();
        show_sensor(
            ui,
            lift,
            id.with("lift"),
            connection.handle,
            sensor_read,
            enabled,
        )
    } else {
        not_mapped_card(ui, lift, id.with("lift"), "Lift-off distance");
        false
    };
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    if stage_saved && let Some(sensitivity) = saved.and_then(|mouse| mouse.sensitivity.as_ref()) {
        read.stage_saved_sensitivity(sensitivity);
    }
    #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
    if let Some(value) = next {
        read.set_edit(value);
    }
    #[cfg(any(
        feature = "naga-polling-write-lab",
        feature = "viper-polling-write-lab"
    ))]
    if let Some(rate) = next_rate {
        read.set_polling_edit(rate);
    }
    if power_available {
        let power = lift.translate(Vec2::new(lower_width + theme::GAP, s::ZERO));
        let can_read_power = can_read && !read.pending() && !sensor_read.pending();
        #[cfg(feature = "naga-power-write-lab")]
        let can_read_power = can_read_power && !read.draft_active();
        if show_power(
            ui,
            power,
            id.with("power"),
            connection.handle,
            power_read,
            can_read_power,
        ) {
            return Some(HomeAction::ReadPower(connection.handle));
        }
    }
    if sensor_clicked {
        Some(HomeAction::ReadSensor(connection.handle))
    } else {
        clicked.then_some(HomeAction::ReadSensitivity(connection.handle))
    }
}

fn show_sensor(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    connection: DeviceId,
    read: &SensorRead,
    enabled: bool,
) -> bool {
    panel(ui, rect);
    let inside = rect.shrink(m::CARD_PADDING);
    label(
        ui,
        id.with("title"),
        inside.min,
        "Lift-off distance",
        FontRole::SectionHeading,
    );
    let caption = if read.pending() {
        "Reading…"
    } else {
        "Refresh sensor"
    };
    let size = Vec2::new(w::button_width(ui, caption), theme::CONTROL_HEIGHT);
    let button = Rect::from_min_size(inside.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP), size);
    let clicked = w::button(
        ui,
        id.with("read"),
        button,
        caption,
        w::ButtonKind::Normal,
        enabled && !read.pending(),
    )
    .clicked();
    let top = Pos2::new(inside.left(), button.bottom() + theme::GAP);
    let footer = Pos2::new(inside.left(), inside.bottom() - theme::GAP);
    let text_end = Pos2::new(inside.right(), footer.y);
    match read.result(connection) {
        Some(Ok(observation)) => {
            hint(
                ui,
                id.with("state"),
                top,
                &format!(
                    "Sensor ID {} · Raw state {}",
                    observation.sensor_id, observation.state_raw
                ),
            );
            let parameters = observation
                .parameters
                .iter()
                .map(|value| format!("{value:02X}"))
                .collect::<Vec<_>>()
                .join(" ");
            paragraph(
                ui,
                id.with("configuration"),
                Rect::from_min_max(top + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP), text_end),
                &format!("Parameters · {parameters}"),
            );
        }
        Some(Err(error)) => paragraph(
            ui,
            id.with("error"),
            Rect::from_min_max(top, text_end),
            &gear::escaped(error),
        ),
        None if !read.pending() => hint(ui, id.with("empty"), top, "No reading yet"),
        None => (),
    }
    hint(
        ui,
        id.with("unmapped"),
        footer,
        "Lift-off editing · Not mapped yet",
    );
    clicked
}

fn show_power(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    connection: DeviceId,
    read: &mut PowerRead,
    enabled: bool,
) -> bool {
    panel(ui, rect);
    let inside = rect.shrink(m::CARD_PADDING);
    label(
        ui,
        id.with("title"),
        inside.min,
        "Power",
        FontRole::SectionHeading,
    );
    let caption = if read.reading() {
        "Reading…"
    } else {
        "Refresh power settings"
    };
    let size = Vec2::new(w::button_width(ui, caption), theme::CONTROL_HEIGHT);
    let button = Rect::from_min_size(Pos2::new(inside.right() - size.x, inside.top()), size);
    let action = w::button(
        ui,
        id.with("read"),
        button,
        caption,
        w::ButtonKind::Normal,
        enabled && !read.pending() && !read.edit_active(),
    );
    let result_top = Pos2::new(inside.left(), button.bottom() + theme::GAP);
    match read.result(connection) {
        Some(Ok(observation)) => {
            let idle = format!(
                "Sleep after · {} s (on battery)",
                observation.idle_timeout_seconds
            );
            let threshold = format!(
                "Low-battery warning · {} %",
                observation.critical_threshold_percent()
            );
            #[cfg(feature = "naga-power-write-lab")]
            if show_power_fields(
                ui,
                inside,
                id,
                connection,
                read,
                enabled,
                [&idle, &threshold],
            ) {
                return action.clicked();
            }
            hint(ui, id.with("sleep"), result_top, &idle);
            hint(
                ui,
                id.with("warning"),
                result_top + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP),
                &threshold,
            );
        }
        Some(Err(error)) => paragraph(
            ui,
            id.with("error"),
            Rect::from_min_max(result_top, inside.max),
            &gear::escaped(error),
        ),
        None => hint(ui, id.with("empty"), result_top, "No reading yet"),
    }
    action.clicked()
}

#[cfg(feature = "naga-power-write-lab")]
fn show_power_fields(
    ui: &mut Ui,
    inside: Rect,
    id: Id,
    connection: DeviceId,
    read: &mut PowerRead,
    enabled: bool,
    readout: [&str; 2],
) -> bool {
    use crate::native_power::PowerField;
    let fields = [
        (PowerField::Idle, "Sleep after", "min"),
        (PowerField::Threshold, "Low-battery warning", "%"),
    ];
    if fields
        .iter()
        .all(|(field, _, _)| read.field_value(connection, *field).is_none())
    {
        return false;
    }
    for (index, (field, label, unit)) in fields.into_iter().enumerate() {
        let row = Rect::from_min_size(
            inside.min
                + Vec2::new(
                    s::ZERO,
                    p::CONTROL_LABEL_GAP + m::CARD_GAP + index as f32 * p::FIELD_STEP,
                ),
            Vec2::new(inside.width(), p::FIELD_STEP),
        );
        let row_id = id.with(("field", index));
        let Some(value) = read.field_value(connection, field) else {
            hint(ui, row_id, row.min, readout[index]);
            continue;
        };
        let next = ui
            .add_enabled_ui(enabled && read.can_edit_field(connection, field), |ui| {
                super::field_slider(
                    ui,
                    row,
                    row_id,
                    label,
                    value,
                    field.range(),
                    unit,
                    p::VALUE_WIDTH,
                )
            })
            .inner;
        if let Some(value) = next {
            read.set_field(connection, field, value);
        }
    }
    true
}

pub(crate) fn standard_stage_layout(bank: &DpiStageBank, connection: &UsbConnection) -> bool {
    bank.stages.len() <= p::STAGE_COLUMNS
        && bank.stages.iter().enumerate().all(|(index, row)| {
            usize::from(row.id) == index + 1
                && (row.z == 0
                    || (connection.supports_viper_mini_read() && row.z == row.x && row.z == row.y))
        })
}

fn show_stages(
    ui: &mut Ui,
    id: Id,
    card: Rect,
    observation: &DpiObservation,
    bank: &DpiStageBank,
    draft: Option<u16>,
    connection: &UsbConnection,
) -> bool {
    let inside = card.shrink(m::CARD_PADDING);
    let y = card.top() + p::SENSITIVITY_STAGES_Y;
    let rows = &bank.stages;
    // Keep unfamiliar banks legible and preserve their raw IDs and axes.
    let standard_layout = standard_stage_layout(bank, connection);
    if !standard_layout {
        let area = Rect::from_min_max(Pos2::new(inside.left(), y), inside.max);
        scope(ui, area, id.with("raw-stages"), |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| gear::sensitivity_stages(ui, observation));
        });
        return false;
    }
    let width = (inside.width() - p::STAGE_GAP * rows.len().saturating_sub(1) as f32)
        / rows.len().max(1) as f32;
    for (index, row) in rows.iter().enumerate() {
        let tile = Rect::from_min_size(
            Pos2::new(inside.left() + index as f32 * (width + p::STAGE_GAP), y),
            Vec2::new(width, m::SENSITIVITY_STAGE_HEIGHT),
        );
        let active = usize::from(bank.active_stage) == index + 1;
        let value = if active && let Some(dpi) = draft {
            dpi.to_string()
        } else if row.x == row.y {
            row.x.to_string()
        } else {
            format!("{} × {}", row.x, row.y)
        };
        w::sensitivity_stage_readout(
            ui,
            id.with(("stage", index)),
            tile,
            usize::from(row.id),
            &value,
            active,
        );
    }
    true
}

fn dpi_unit(ui: &mut Ui, id: Id, card: Rect) {
    hint(
        ui,
        id.with("sensitivity-units"),
        Pos2::new(
            card.left() + m::CARD_PADDING,
            card.top() + p::SENSITIVITY_SLIDER_Y,
        ),
        "DPI",
    );
}

pub(super) fn unavailable(
    ui: &mut Ui,
    rect: Rect,
    phase: Option<InventoryPhase>,
) -> Option<HomeAction> {
    let id = Id::unique("native-performance-unavailable");
    let title = match phase {
        Some(InventoryPhase::Ready) => "Selected mouse is not connected",
        Some(InventoryPhase::Pending) => "Waiting for device inventory",
        _ => "Inventory unavailable",
    };
    w::label_center(
        ui,
        id.with("title"),
        rect.center(),
        title,
        FontRole::EmptyTitle,
        theme::TEXT,
    );
    let centre = rect.center() + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP + m::BUTTON_PAD_Y);
    let button = Rect::from_center_size(
        centre,
        Vec2::new(w::icon_button_width(ui, "Rescan"), theme::CONTROL_HEIGHT),
    );
    w::labelled_icon_button(
        ui,
        id.with("rescan"),
        button,
        "Rescan",
        Icon::Refresh,
        false,
        w::ButtonKind::Primary,
        phase != Some(InventoryPhase::Disabled),
    )
    .clicked()
    .then_some(HomeAction::Rescan)
}
