//! Shared hardware information and disconnected/unmapped templates.
use super::common::*;
use crate::ui::{
    art,
    theme::{self, FontRole, device_page as t, metrics as m, mouse as p, shell as s},
    widgets as w,
};
use eframe::egui::{Id, Pos2, Rect, Ui, Vec2};
use razinux_core::{device::*, settings::*};
fn level(level: CapLevel) -> (&'static str, eframe::egui::Color32) {
    match level {
        CapLevel::Full => ("Full", theme::OK),
        CapLevel::Partial => ("Partial", theme::CAUTION),
        CapLevel::NotYet => ("Not yet", theme::MUTED),
        CapLevel::Absent => ("—", theme::FAINT),
    }
}
pub fn show(ui: &mut Ui, rect: Rect, data: &PageData<'_>) -> Vec<PageAction> {
    let keyboard = if let DeviceSettings::Keyboard(settings) = data.settings {
        Some(settings)
    } else {
        None
    };
    show_hardware(ui, rect, data.device, keyboard, None, &[])
}

pub(super) fn show_hardware(
    ui: &mut Ui,
    rect: Rect,
    d: &Device,
    keyboard: Option<&KeyboardSettings>,
    observed_slots: Option<&str>,
    readback_rows: &[(&str, String)],
) -> Vec<PageAction> {
    let mut actions = vec![];
    let id = Id::unique(("device-details", d.id));
    header(
        ui,
        rect,
        id,
        "Device",
        "Hardware details, maintenance and what Razinux can control.",
        !d.connected,
    );
    let y = rect.top() + p::HEADER_HEIGHT;
    let right = rect.right() - p::SUPPORT_WIDTH;
    let width = right - rect.left() - theme::GAP;
    let connection = match d.connection {
        Connection::Usb => "USB",
        Connection::Dongle => "Wireless dongle",
        Connection::Bluetooth => "Bluetooth",
    };
    let slots = || {
        observed_slots.map(str::to_owned).unwrap_or_else(|| {
            if d.limits.onboard_slots == 0 {
                "—".into()
            } else {
                format!("{} total · usage unknown", d.limits.onboard_slots)
            }
        })
    };
    let mut rows = if let Some(settings) = keyboard {
        vec![
            ("Model", d.model.clone()),
            ("Connection", connection.into()),
            (
                "Firmware",
                d.firmware.clone().unwrap_or_else(|| "Unknown".into()),
            ),
            ("Layout", settings.layout.clone()),
            ("Polling rate", format!("{} Hz", settings.polling_hz)),
        ]
    } else if d.kind == DeviceKind::Headset {
        vec![
            ("Model", d.model.clone()),
            ("Connection", connection.into()),
            (
                "Firmware",
                d.firmware.clone().unwrap_or_else(|| "Unknown".into()),
            ),
            ("Lighting zones", d.limits.zones.len().to_string()),
            ("On-board slots", slots()),
        ]
    } else {
        vec![
            ("Model", d.model.clone()),
            ("Connection", connection.into()),
            (
                "Firmware",
                d.firmware.clone().unwrap_or_else(|| "Unknown".into()),
            ),
            (
                "Dongle firmware",
                d.receiver_firmware.clone().unwrap_or_else(|| "—".into()),
            ),
            ("On-board slots", slots()),
        ]
    };
    rows.extend(readback_rows.iter().cloned());
    let info_h =
        m::CARD_PADDING * 2. + p::INFO_HEADING_HEIGHT + m::KEY_VALUE_HEIGHT * rows.len() as f32;
    let info = Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(width, info_h));
    panel(ui, info);
    let inner = info.shrink(m::CARD_PADDING);
    label(
        ui,
        id.with("information-title"),
        inner.min,
        "Information",
        FontRole::SectionHeading,
    );
    for (i, (key, value)) in rows.into_iter().enumerate() {
        let r = Rect::from_min_size(
            inner.min
                + Vec2::new(
                    s::ZERO,
                    p::INFO_HEADING_HEIGHT + i as f32 * m::KEY_VALUE_HEIGHT,
                ),
            Vec2::new(inner.width(), m::KEY_VALUE_HEIGHT),
        );
        let editable = keyboard.is_some()
            && ((i == 3 && mapped(d, Capability::Layout))
                || (i == 4 && mapped(d, Capability::PollingRate)));
        scope(ui, r, id.with(("info-row", i)), |ui| {
            w::key_value(ui, key, if editable { "" } else { &value })
        });
        if editable && let Some(settings) = keyboard {
            let field = Rect::from_min_size(
                Pos2::new(
                    r.right() - theme::keyboard::INFO_FIELD_WIDTH,
                    r.center().y - theme::CONTROL_HEIGHT / 2.,
                ),
                Vec2::new(theme::keyboard::INFO_FIELD_WIDTH, theme::CONTROL_HEIGHT),
            );
            if i == 3 {
                let mut value = settings.layout.clone();
                let choices: Vec<_> = d
                    .limits
                    .layouts
                    .iter()
                    .map(|v| (v.clone(), v.as_str()))
                    .collect();
                if scope(ui, field, id.with("layout-scope"), |ui| {
                    w::dropdown(
                        ui,
                        Id::unique(("keyboard-layout", d.id)),
                        "Keyboard layout",
                        &mut value,
                        &choices,
                        field.width(),
                    )
                })
                .changed()
                {
                    actions.push(PageAction::Keyboard(
                        super::keyboard_edit::KeyboardEdit::Layout(value),
                    ))
                }
            } else {
                let mut value = settings.polling_hz;
                let names: Vec<_> = d
                    .limits
                    .polling_hz
                    .iter()
                    .map(|v| format!("{v} Hz"))
                    .collect();
                let choices: Vec<_> = d
                    .limits
                    .polling_hz
                    .iter()
                    .copied()
                    .zip(names.iter().map(String::as_str))
                    .collect();
                if scope(ui, field, id.with("poll-scope"), |ui| {
                    w::dropdown(
                        ui,
                        Id::unique(("keyboard-polling", d.id)),
                        "Polling rate",
                        &mut value,
                        &choices,
                        field.width(),
                    )
                })
                .changed()
                {
                    actions.push(PageAction::Keyboard(
                        super::keyboard_edit::KeyboardEdit::Polling(value),
                    ))
                }
            }
        }
    }
    let maintenance_rows = if keyboard.is_some() {
        vec![
            (
                "Test keys",
                "Shows every key press so you can find a faulty switch.",
                "Open tester",
            ),
            (
                "Reset device",
                "Returns every setting on the keyboard to factory defaults.",
                "Reset…",
            ),
        ]
    } else if d.kind != DeviceKind::Mouse {
        vec![(
            "Reset device",
            "Returns device settings to factory defaults.",
            "Reset…",
        )]
    } else {
        vec![
            (
                "Surface calibration",
                "Tunes lift-off distance to your mouse mat.",
                "Calibrate",
            ),
            (
                "Pair with a dongle",
                "Use when the mouse was paired to another receiver.",
                "Pair",
            ),
            (
                "Reset device",
                "Returns every setting on the mouse to factory defaults.",
                "Reset…",
            ),
        ]
    };
    let maintenance = Rect::from_min_size(
        Pos2::new(rect.left(), info.bottom() + theme::GAP),
        Vec2::new(
            width,
            m::CARD_PADDING * 2.
                + p::INFO_HEADING_HEIGHT
                + p::MAINTENANCE_ROW * maintenance_rows.len() as f32,
        ),
    );
    panel(ui, maintenance);
    let inside = maintenance.shrink(m::CARD_PADDING);
    label(
        ui,
        id.with("maintenance-title"),
        inside.min,
        "Maintenance",
        FontRole::SectionHeading,
    );
    for (i, (title, hint_text, button)) in maintenance_rows.into_iter().enumerate() {
        let r = Rect::from_min_size(
            inside.min
                + Vec2::new(
                    s::ZERO,
                    p::INFO_HEADING_HEIGHT + i as f32 * p::MAINTENANCE_ROW,
                ),
            Vec2::new(inside.width(), p::MAINTENANCE_ROW),
        );
        ui.painter().line_segment(
            [r.left_top(), r.right_top()],
            eframe::egui::Stroke::new(m::HAIRLINE, theme::LINE),
        );
        label(
            ui,
            id.with(("maintenance", i)),
            r.min + Vec2::new(s::ZERO, m::CARD_GAP),
            title,
            FontRole::BodyStrong,
        );
        hint(
            ui,
            id.with(("maintenance-hint", i)),
            r.min + Vec2::new(s::ZERO, m::CARD_GAP + p::CONTROL_LABEL_GAP),
            hint_text,
        );
        let b = Rect::from_min_size(
            Pos2::new(
                r.right() - w::button_width(ui, button),
                r.top() + (r.height() - theme::CONTROL_HEIGHT) / 2.,
            ),
            Vec2::new(w::button_width(ui, button), theme::CONTROL_HEIGHT),
        );
        w::button(
            ui,
            id.with(("maintenance-button", i)),
            b,
            button,
            w::ButtonKind::Normal,
            false,
        )
        .on_hover_text("Not implemented yet");
    }
    let mut caps: Vec<_> = d
        .capabilities
        .iter()
        .filter(|(_, l)| **l != CapLevel::Absent)
        .collect();
    caps.sort_by_key(|(cap, _)| {
        if keyboard.is_some() {
            match cap {
                Capability::Lighting => 0,
                Capability::Keys => 1,
                Capability::FnLayer => 2,
                Capability::Macros => 3,
                Capability::VolumeDial => 4,
                Capability::GameMode => 5,
                _ => 6,
            }
        } else {
            match cap {
                Capability::Sensitivity => 0,
                Capability::PollingRate => 1,
                Capability::LiftOff => 2,
                Capability::Buttons => 3,
                Capability::Lighting => 4,
                Capability::Battery => 5,
                Capability::OnboardProfiles => 6,
                _ => 7,
            }
        }
    });
    let height = m::CARD_PADDING * 2.
        + p::INFO_HEADING_HEIGHT
        + m::KEY_VALUE_HEIGHT * caps.len() as f32
        + p::MAINTENANCE_ROW;
    let support = Rect::from_min_size(Pos2::new(right, y), Vec2::new(p::SUPPORT_WIDTH, height));
    panel(ui, support);
    let inside = support.shrink(m::CARD_PADDING);
    label(
        ui,
        id.with("support-title"),
        inside.min,
        "What Razinux can control",
        FontRole::SectionHeading,
    );
    for (i, (&cap, &l)) in caps.iter().copied().enumerate() {
        let y = inside.top() + p::INFO_HEADING_HEIGHT + i as f32 * m::KEY_VALUE_HEIGHT;
        let (text, color) = level(l);
        ui.painter().line_segment(
            [Pos2::new(inside.left(), y), Pos2::new(inside.right(), y)],
            eframe::egui::Stroke::new(m::HAIRLINE, theme::LINE),
        );
        label(
            ui,
            id.with(("cap", i)),
            Pos2::new(inside.left(), y + m::CARD_GAP),
            if cap == Capability::Lighting && keyboard.is_some() {
                "Per-key lighting"
            } else {
                capability_name(cap)
            },
            FontRole::Body,
        );
        let g = w::galley(ui, text, FontRole::BodyStrong, color);
        w::accessible_galley(
            ui,
            id.with(("cap-level", i)),
            Pos2::new(inside.right() - g.size().x, y + m::CARD_GAP),
            g,
            color,
        );
    }
    paragraph(
        ui,
        id.with("firmware-note"),
        Rect::from_min_max(
            Pos2::new(
                inside.left(),
                inside.bottom() - p::MAINTENANCE_ROW + m::CARD_GAP,
            ),
            inside.max,
        ),
        "Firmware updating is not implemented yet. Use the manufacturer's updater for now.",
    );
    actions
}
fn capability_name(cap: Capability) -> &'static str {
    match cap {
        Capability::Sensitivity => "Sensitivity stages",
        Capability::PollingRate => "Polling rate",
        Capability::LiftOff => "Lift-off distance",
        Capability::Buttons => "Button remapping",
        Capability::Lighting => "Lighting",
        Capability::Battery => "Battery level",
        Capability::OnboardProfiles => "On-board profiles",
        Capability::Power => "Power",
        Capability::Macros => "Macros",
        Capability::Keys => "Key remapping",
        Capability::Audio => "Audio",
        Capability::GameMode => "Game mode",
        Capability::Layout => "Layout",
        Capability::VolumeDial => "Volume dial",
        Capability::FnLayer => "Fn layer",
    }
}
pub fn disconnected(ui: &mut Ui, content: Rect, data: &PageData<'_>) -> Vec<PageAction> {
    let d = data.device;
    let id = Id::unique(("disconnected", d.id));
    let centre = content.center();
    let art_rect = Rect::from_center_size(
        centre + Vec2::new(s::ZERO, t::EMPTY_ART_OFFSET),
        p::ART_DISCONNECTED.into(),
    );
    scope(ui, art_rect, id.with("dim-art"), |ui| {
        ui.set_opacity(p::DISCONNECTED_OPACITY);
        art::paint(ui, id.with("art"), art_rect, d.kind, theme::ACCENT);
    });
    w::label_center(
        ui,
        id.with("title"),
        centre + Vec2::new(s::ZERO, p::EMPTY_TITLE_Y),
        &format!("{} is not connected", d.model),
        FontRole::EmptyTitle,
        theme::TEXT,
    );
    let text = Rect::from_min_size(
        Pos2::new(centre.x - p::EMPTY_WIDTH / 2., centre.y + p::EMPTY_BODY_Y),
        Vec2::new(p::EMPTY_WIDTH, p::MAINTENANCE_ROW),
    );
    let body = w::centred_wrapped_galley(
        ui,
        match d.connection {
            Connection::Usb => {
                "Plug in the device's USB cable. Your settings stay saved in the profile. Apply them when the device is connected."
            }
            Connection::Dongle => {
                "Switch the device on or plug in its dongle. Your settings stay saved in the profile. Apply them when the device is connected."
            }
            Connection::Bluetooth => {
                "Switch the device on and connect it through Bluetooth. Your settings stay saved in the profile. Apply them when the device is connected."
            }
        },
        FontRole::Body,
        theme::MUTED,
        text.width(),
    );
    let pos = Pos2::new(centre.x - body.size().x / 2., text.top());
    w::accessible_galley(ui, id.with("body"), pos, body, theme::MUTED);
    let a = w::button_width(ui, "Edit saved settings");
    let b = w::button_width(ui, "Rescan");
    let start = Pos2::new(
        centre.x - (a + b + m::CARD_GAP) / 2.,
        centre.y + p::EMPTY_BUTTON_Y,
    );
    let mut actions = vec![];
    if w::button(
        ui,
        Id::unique(("edit-saved", d.id)),
        Rect::from_min_size(start, Vec2::new(a, theme::CONTROL_HEIGHT)),
        "Edit saved settings",
        w::ButtonKind::Normal,
        true,
    )
    .clicked()
    {
        actions.push(PageAction::EditSaved)
    }
    if w::button(
        ui,
        Id::unique(("disconnected-rescan", d.id)),
        Rect::from_min_size(
            start + Vec2::new(a + m::CARD_GAP, s::ZERO),
            Vec2::new(b, theme::CONTROL_HEIGHT),
        ),
        "Rescan",
        w::ButtonKind::Primary,
        true,
    )
    .clicked()
    {
        actions.push(PageAction::Rescan)
    }
    actions
}
pub fn not_mapped(
    ui: &mut Ui,
    rect: Rect,
    data: &PageData<'_>,
    title: &str,
    capability: Capability,
) -> Vec<PageAction> {
    let id = Id::unique(("not-mapped", data.device.id));
    let gap = data.device.gaps.get(&capability);
    header(
        ui,
        rect,
        id,
        title,
        gap.map_or("These settings are not mapped yet.", |g| {
            g.description.as_str()
        }),
        !data.device.connected,
    );
    let status = "Not mapped yet";
    let bw = w::galley(ui, status, FontRole::Badge, theme::TEXT).size().x + m::BADGE_PAD_X * 2.;
    w::badge_at(
        ui,
        id.with("status"),
        Pos2::new(rect.right() - bw, rect.top() + m::CARD_PADDING),
        status,
        w::BadgeKind::Caution,
    );
    let y = rect.top() + p::HEADER_HEIGHT;
    let right = rect.right() - t::HELP_WIDTH;
    let missing = Rect::from_min_size(
        Pos2::new(rect.left(), y),
        Vec2::new(right - rect.left() - theme::GAP, t::MISSING_HEIGHT),
    );
    panel(ui, missing);
    let inner = missing.shrink(m::CARD_PADDING);
    label(
        ui,
        id.with("missing"),
        inner.min,
        "What is missing",
        FontRole::SectionHeading,
    );
    let rows = Rect::from_min_max(
        inner.min + Vec2::new(s::ZERO, p::INFO_HEADING_HEIGHT),
        inner.max,
    );
    scope(ui, rows, id.with("missing-rows"), |ui| {
        eframe::egui::ScrollArea::vertical()
            .id_salt(id.with("feature-scroll"))
            .show(ui, |ui| {
                if let Some(gap) = gap {
                    for (i, feature) in gap.features.iter().enumerate() {
                        let (r, _) = ui.allocate_exact_size(
                            Vec2::new(rows.width(), m::KEY_VALUE_HEIGHT),
                            eframe::egui::Sense::hover(),
                        );
                        ui.painter().line_segment(
                            [r.left_top(), r.right_top()],
                            eframe::egui::Stroke::new(m::HAIRLINE, theme::LINE),
                        );
                        label(
                            ui,
                            id.with(("feature", i)),
                            r.min + Vec2::new(s::ZERO, m::CARD_GAP),
                            &feature.label,
                            FontRole::BodyStrong,
                        );
                        let text = match feature.state {
                            GapState::NoProtocolData => "No protocol data yet",
                            GapState::ObservedNotDecoded if gap.demonstration => {
                                "Sample capture, not decoded"
                            }
                            GapState::ObservedNotDecoded => "Seen in captures, not decoded",
                            GapState::NotYet => "Not mapped yet",
                        };
                        if feature.state == GapState::ObservedNotDecoded {
                            let width = w::galley(ui, text, FontRole::Badge, theme::CAUTION)
                                .size()
                                .x
                                + m::BADGE_PAD_X * 2.;
                            w::badge_at(
                                ui,
                                id.with(("feature-state", i)),
                                Pos2::new(
                                    r.right() - width,
                                    r.center().y - theme::metrics::BADGE_HEIGHT / 2.,
                                ),
                                text,
                                w::BadgeKind::Caution,
                            );
                        } else {
                            let g = w::galley(ui, text, FontRole::Hint, theme::MUTED);
                            w::accessible_galley(
                                ui,
                                id.with(("feature-state", i)),
                                Pos2::new(r.right() - g.size().x, r.top() + m::CARD_GAP),
                                g,
                                theme::MUTED,
                            );
                        }
                    }
                    if let Some(text) = &gap.still_works {
                        let g =
                            w::wrapped_galley(ui, text, FontRole::Hint, theme::MUTED, rows.width());
                        let (r, _) = ui.allocate_exact_size(
                            Vec2::new(rows.width(), g.size().y + m::CARD_GAP),
                            eframe::egui::Sense::hover(),
                        );
                        ui.painter().line_segment(
                            [r.left_top(), r.right_top()],
                            eframe::egui::Stroke::new(m::HAIRLINE, theme::LINE),
                        );
                        w::accessible_galley(
                            ui,
                            id.with("still-works"),
                            r.min + Vec2::new(s::ZERO, m::CARD_GAP),
                            g,
                            theme::MUTED,
                        );
                    }
                } else {
                    w::key_value(ui, title, "Not mapped yet");
                }
            });
    });
    let help = Rect::from_min_size(
        Pos2::new(right, y),
        Vec2::new(t::HELP_WIDTH, t::HELP_HEIGHT),
    );
    panel(ui, help);
    let inner = help.shrink(m::CARD_PADDING);
    label(
        ui,
        id.with("help"),
        inner.min,
        "Help map it",
        FontRole::SectionHeading,
    );
    paragraph(
        ui,
        id.with("help-text"),
        Rect::from_min_max(
            inner.min + Vec2::new(s::ZERO, p::CONTROL_LABEL_GAP),
            inner.max,
        ),
        "Capture tooling and verified protocol data are needed to add support. The capture workflow is still being built.",
    );
    let b = Rect::from_min_size(
        Pos2::new(inner.left(), inner.bottom() - theme::CONTROL_HEIGHT),
        Vec2::new(
            w::button_width(ui, "Start a capture"),
            theme::CONTROL_HEIGHT,
        ),
    );
    let mut actions = vec![];
    if w::button(
        ui,
        id.with("capture"),
        b,
        "Start a capture",
        w::ButtonKind::Primary,
        true,
    )
    .clicked()
    {
        actions.push(PageAction::Capture);
    }
    let catalogue = Rect::from_min_size(
        b.right_top() + Vec2::new(m::CARD_GAP, s::ZERO),
        Vec2::new(
            w::button_width(ui, "Supported devices"),
            theme::CONTROL_HEIGHT,
        ),
    );
    if w::button(
        ui,
        id.with("catalogue"),
        catalogue,
        "Supported devices",
        w::ButtonKind::Ghost,
        true,
    )
    .clicked()
    {
        actions.push(PageAction::Catalogue);
    }
    actions
}
