use super::*;
pub(super) fn show(
    ui: &mut Ui,
    width: f32,
    data: &Data<'_>,
    state: &mut PageState,
    actions: &mut Vec<Action>,
) {
    let columns = ((width + theme::GAP) / (p::MIN_CARD + theme::GAP))
        .floor()
        .clamp(1., 3.) as usize;
    let card_width = (width - theme::GAP * (columns - 1) as f32) / columns as f32;
    for row in data.workspace.profiles.chunks(columns) {
        let (r, _) = ui.allocate_exact_size(Vec2::new(width, p::CARD_HEIGHT), egui::Sense::hover());
        for (index, profile) in row.iter().enumerate() {
            let card = Rect::from_min_size(
                r.min + Vec2::new(index as f32 * (card_width + theme::GAP), s::ZERO),
                Vec2::new(card_width, p::CARD_HEIGHT),
            );
            panel(ui, card);
            let active = Some(profile.id) == data.workspace.active_profile;
            if active {
                ui.painter().rect_stroke(
                    card,
                    theme::RADIUS_CARD,
                    egui::Stroke::new(m::HAIRLINE, theme::accent(ui)),
                    egui::StrokeKind::Inside,
                );
            }
            let response = w::interaction(
                ui,
                Id::unique(("profile-card", profile.id)),
                card,
                &format!("Profile {}", profile.name),
                data.interactive,
            );
            if state.focus_profile == Some(profile.id) {
                response.request_focus();
                response.scroll_to_me(Some(egui::Align::Center));
                state.focus_profile = None;
            }
            let inner = card.shrink(m::CARD_PADDING);
            let title = Rect::from_min_size(
                inner.min,
                Vec2::new(
                    inner.width() - w::button_width(ui, "Activate") - p::BUTTON_GAP,
                    p::CARD_TITLE_HEIGHT,
                ),
            );
            scope(ui, title, response.id.with("title"), |ui| {
                ui.set_clip_rect(ui.clip_rect().intersect(title));
                let g = w::galley(ui, &profile.name, FontRole::ProfileTitle, theme::TEXT);
                w::accessible_galley(
                    ui,
                    response.id.with("name"),
                    Pos2::new(title.left(), title.center().y - g.size().y / 2.),
                    g,
                    theme::TEXT,
                );
            });
            let activate = Rect::from_min_size(
                Pos2::new(inner.right() - w::button_width(ui, "Activate"), inner.top()),
                Vec2::new(w::button_width(ui, "Activate"), p::CARD_TITLE_HEIGHT),
            );
            let clicked = if active {
                let bw = w::galley(ui, "Active", FontRole::Badge, theme::TEXT)
                    .size()
                    .x
                    + m::BADGE_PAD_X * 2.;
                w::badge_at(
                    ui,
                    response.id.with("active"),
                    Pos2::new(inner.right() - bw, inner.top()),
                    "Active",
                    w::BadgeKind::Accent,
                );
                false
            } else {
                w::button(
                    ui,
                    Id::unique(("profile-activate", profile.id)),
                    activate,
                    "Activate",
                    w::ButtonKind::Normal,
                    true,
                )
                .clicked()
            };
            if clicked || response.clicked() {
                actions.push(Action::Activate(profile.id));
            }
            hint(
                ui,
                response.id.with("description"),
                card.min + Vec2::new(m::CARD_PADDING, p::CARD_DESC_Y),
                &profile.description,
            );
            let rows = Rect::from_min_max(
                card.min + Vec2::new(m::CARD_PADDING, p::CARD_ROWS_Y),
                inner.max,
            );
            scope(ui, rows, response.id.with("settings"), |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(response.id.with("rows-scroll"))
                    .show(ui, |ui| {
                        let bound = profile.devices.iter().map(|(device, settings)| {
                            (device, kind(settings), None, summary(settings))
                        });
                        let imported = profile.imported_mice.iter().map(|(device, mouse)| {
                            let status = if mouse.target.is_some() {
                                "Assigned"
                            } else {
                                "Not assigned"
                            };
                            (
                                device,
                                mouse.model.as_str(),
                                Some(status),
                                match (&mouse.sensitivity, mouse.polling_hz) {
                                    (Some(sensitivity), Some(rate)) => {
                                        mouse_summary(sensitivity, rate)
                                    }
                                    _ => "Application button profile".into(),
                                },
                            )
                        });
                        let keyboards =
                            profile.imported_keyboards.iter().map(|(device, keyboard)| {
                                let summary = match keyboard {
                                    ImportedKeyboardProfile::HuntsmanV3Pro {
                                        actuation,
                                        snap_tap,
                                        ..
                                    } => match actuation.key_count() {
                                        0 => match snap_tap {
                                            Some(settings) if settings.enabled => {
                                                "Snap Tap on".into()
                                            }
                                            Some(_) => "Snap Tap off".into(),
                                            None => "Saved actuation".into(),
                                        },
                                        1 => "1 key".into(),
                                        count => format!("{count} keys"),
                                    },
                                    ImportedKeyboardProfile::BlackWidowV4 {
                                        assignments, ..
                                    }
                                    | ImportedKeyboardProfile::Digital { assignments, .. } => {
                                        match assignments.len() {
                                            1 => "1 remap".into(),
                                            count => format!("{count} remaps"),
                                        }
                                    }
                                };
                                (device, keyboard.name(), Some("Not assigned"), summary)
                            });
                        let headsets = profile.imported_headsets.iter().map(|(device, headset)| {
                            let summary = headset
                                .playback_equalizer
                                .as_ref()
                                .and_then(|equalizer| equalizer.selected_preset())
                                .map_or_else(
                                    || "Saved audio".to_owned(),
                                    |preset| format!("{} EQ", preset.label()),
                                );
                            (device, headset.model.name(), Some("Not assigned"), summary)
                        });
                        let mats = profile.imported_mats.iter().map(|(device, mat)| {
                            let summary = if mat.brightness.enabled {
                                format!("{}% brightness", mat.brightness.percent)
                            } else {
                                "Off".into()
                            };
                            (device, mat.model.name(), Some("Not assigned"), summary)
                        });
                        for (device, label, status, value) in bound
                            .chain(imported)
                            .chain(keyboards)
                            .chain(headsets)
                            .chain(mats)
                        {
                            let (row, _) = ui.allocate_exact_size(
                                Vec2::new(rows.width(), p::CARD_ROW),
                                egui::Sense::hover(),
                            );
                            ui.painter().line_segment(
                                [row.left_top(), row.right_top()],
                                egui::Stroke::new(m::HAIRLINE, theme::LINE),
                            );
                            let g = w::galley(ui, &value, FontRole::Hint, theme::TEXT);
                            let value_left = row.right() - g.size().x;
                            let label_id = response.id.with((device, "kind"));
                            if let Some(status) = status {
                                w::elided_label(
                                    ui,
                                    label_id,
                                    Rect::from_min_max(
                                        row.min,
                                        Pos2::new(
                                            (value_left - m::CARD_GAP).max(row.left()),
                                            row.bottom(),
                                        ),
                                    ),
                                    &format!("{label} · {status}"),
                                    FontRole::Hint,
                                    theme::MUTED,
                                );
                            } else {
                                hint(
                                    ui,
                                    label_id,
                                    row.min + Vec2::new(s::ZERO, p::SLOT_GAP),
                                    label,
                                );
                            }
                            w::accessible_galley(
                                ui,
                                response.id.with((device, "summary")),
                                Pos2::new(value_left, row.top() + p::SLOT_GAP),
                                g,
                                theme::TEXT,
                            );
                        }
                    });
            });
            let naga_entry = profile.sole_imported_naga().map(|(entry, _)| entry);
            let assignable = naga_entry.is_some()
                && data.interactive
                && !data.busy
                && !data.wired_naga.is_empty();
            let mut saved_devices: Vec<_> = saved_mouse_choices(profile)
                .into_iter()
                .map(|(device, name)| (name, device, DeviceKind::Mouse))
                .collect();
            saved_devices.extend(
                profile
                    .imported_keyboards
                    .iter()
                    .map(|(&device, keyboard)| {
                        (keyboard.name().to_owned(), device, DeviceKind::Keyboard)
                    }),
            );
            saved_devices.extend(profile.imported_headsets.iter().map(|(&device, headset)| {
                (headset.model.name().to_owned(), device, DeviceKind::Headset)
            }));
            saved_devices.extend(
                profile
                    .imported_mats
                    .iter()
                    .map(|(&device, mat)| (mat.model.name().to_owned(), device, DeviceKind::Mat)),
            );
            let editable = !saved_devices.is_empty() && data.interactive && !data.busy;
            let keyboard_menu = (assignable || editable)
                && response.has_focus()
                && ui.input_mut(|input| input.consume_key(egui::Modifiers::SHIFT, egui::Key::F10));
            let anchor = response.id.with("keyboard-menu");
            if keyboard_menu || response.secondary_clicked() {
                ui.data_mut(|data| data.insert_temp(anchor, keyboard_menu));
            }
            let mut menu = egui::Popup::context_menu(&response);
            if ui.data(|data| data.get_temp(anchor).unwrap_or(false)) {
                menu = menu.at_position(card.left_bottom());
            }
            if keyboard_menu {
                menu = menu.open_memory(egui::SetOpenCommand::Bool(true));
            }
            menu.show(|ui| {
                let action = if profile.devices.is_empty()
                    && (!profile.imported_mice.is_empty()
                        || !profile.imported_keyboards.is_empty()
                        || !profile.imported_headsets.is_empty()
                        || !profile.imported_mats.is_empty())
                {
                    "Activate"
                } else {
                    "Apply profile"
                };
                if ui.button(action).clicked() {
                    actions.push(Action::Activate(profile.id));
                    ui.close();
                }
                if editable {
                    let mut select = |ui: &mut Ui, device, kind, label: &str, focus| {
                        let choice = ui.button(label);
                        if focus {
                            choice.request_focus();
                        }
                        if choice.clicked() {
                            actions.push(match kind {
                                DeviceKind::Mouse => Action::EditSavedMouse(profile.id, device),
                                DeviceKind::Headset => Action::EditSavedHeadset(profile.id, device),
                                DeviceKind::Mat => Action::EditSavedMat(profile.id, device),
                                _ => Action::EditSavedKeyboard(profile.id, device),
                            });
                            ui.close();
                        }
                    };
                    let label = EDIT_SAVED_SETTINGS;
                    if let [(_, device, kind)] = saved_devices.as_slice() {
                        select(ui, *device, *kind, label, keyboard_menu);
                    } else {
                        let submenu = ui.menu_button(label, |ui| {
                            for (label, device, kind) in &saved_devices {
                                select(ui, *device, *kind, label, false);
                            }
                        });
                        if keyboard_menu {
                            submenu.response.request_focus();
                        }
                    }
                }
                if assignable && let Some(entry) = naga_entry {
                    let mut select = |ui: &mut Ui,
                                      connection: &razinux_core::inventory::UsbConnection,
                                      label: &str,
                                      focus: bool| {
                        let choice = ui.button(label);
                        if focus {
                            choice.request_focus();
                        }
                        if choice.clicked() {
                            actions.push(Action::AssignNaga(profile.id, entry, connection.handle));
                            ui.close();
                        }
                    };
                    let label = "Assign wired Naga Pro";
                    if let [connection] = data.wired_naga {
                        select(ui, connection, label, keyboard_menu && !editable);
                    } else {
                        let assign = ui.menu_button(label, |ui| {
                            for connection in data.wired_naga {
                                if let Some(endpoint) = connection
                                    .endpoints
                                    .iter()
                                    .find(|endpoint| endpoint.interface == 0)
                                {
                                    let path = String::from_utf8_lossy(&endpoint.path);
                                    select(ui, connection, &path, false);
                                }
                            }
                        });
                        if keyboard_menu && !editable {
                            assign.response.request_focus();
                        }
                    }
                }
                if ui.button("Rename").clicked() {
                    state.open(Dialog::Rename {
                        id: profile.id,
                        name: profile.name.clone(),
                        description: profile.description.clone(),
                    });
                    ui.close();
                }
                if ui.button("Duplicate").clicked() {
                    state.open(Dialog::Duplicate {
                        id: profile.id,
                        name: format!("{} copy", profile.name),
                    });
                    ui.close();
                }
                if ui.button("Export").clicked() {
                    actions.push(Action::BeginExport(profile.id));
                    ui.close();
                }
                if ui.button("Delete").clicked() {
                    state.open(Dialog::Delete(profile.id));
                    ui.close();
                }
            });
            if response.has_focus() && data.interactive && ui.is_enabled() {
                if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F2)) {
                    state.open(Dialog::Rename {
                        id: profile.id,
                        name: profile.name.clone(),
                        description: profile.description.clone(),
                    });
                }
                if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Delete)) {
                    state.open(Dialog::Delete(profile.id));
                }
                if ui.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::D)) {
                    state.open(Dialog::Duplicate {
                        id: profile.id,
                        name: format!("{} copy", profile.name),
                    });
                }
            }
        }
        ui.advance_cursor_after_rect(r);
        ui.add_space(p::SECTION_GAP);
    }
    for device in data.devices.iter().filter(|d| {
        d.limits.onboard_slots > 0 && d.level(Capability::OnboardProfiles) != CapLevel::Absent
    }) {
        let (r, _) =
            ui.allocate_exact_size(Vec2::new(width, p::SLOT_CARD_HEIGHT), egui::Sense::hover());
        panel(ui, r);
        let inner = r.shrink(m::CARD_PADDING);
        let id = Id::unique(("profile-slots", device.id));
        label(
            ui,
            id.with("title"),
            inner.min,
            &format!("Stored on {}", device.model),
            FontRole::SectionHeading,
        );
        hint(
            ui,
            id.with("hint"),
            inner.min + Vec2::new(s::ZERO, theme::mouse::CONTROL_LABEL_GAP),
            "Slot contents are unknown. On-board writing is not mapped yet.",
        );
        let text = "Write active profile to slot";
        let b = Rect::from_min_size(
            Pos2::new(inner.right() - w::button_width(ui, text), inner.top()),
            Vec2::new(w::button_width(ui, text), theme::CONTROL_HEIGHT),
        );
        w::button(ui, id.with("write"), b, text, w::ButtonKind::Normal, false)
            .on_hover_text("On-board writes are not mapped yet");
        let strip = Rect::from_min_size(
            Pos2::new(inner.left(), r.top() + p::SLOT_Y),
            Vec2::new(inner.width(), p::SLOT_HEIGHT),
        );
        scope(ui, strip, id.with("slot-scroll"), |ui| {
            egui::ScrollArea::horizontal()
                .id_salt(id.with("slots"))
                .show(ui, |ui| {
                    let count = device.limits.onboard_slots;
                    let sw = ((inner.width() - p::SLOT_GAP * (count.saturating_sub(1)) as f32)
                        / count as f32)
                        .max(p::SLOT_MIN_WIDTH);
                    let (all, _) = ui.allocate_exact_size(
                        Vec2::new((sw + p::SLOT_GAP) * count as f32, p::SLOT_HEIGHT),
                        egui::Sense::hover(),
                    );
                    for index in 0..count {
                        let slot = Rect::from_min_size(
                            all.min + Vec2::new(index as f32 * (sw + p::SLOT_GAP), s::ZERO),
                            Vec2::new(sw, p::SLOT_HEIGHT),
                        );
                        w::dashed_panel_at(ui, slot, theme::RADIUS_CONTROL, theme::LINE_STRONG);
                        w::label_at(
                            ui,
                            id.with((index, "slot")),
                            slot.min + Vec2::new(p::SLOT_PAD, p::SLOT_LABEL_Y),
                            &format!("SLOT {}", index + 1),
                            FontRole::Caps,
                            theme::FAINT,
                        );
                        hint(
                            ui,
                            id.with((index, "unknown")),
                            slot.min + Vec2::new(p::SLOT_PAD, p::SLOT_VALUE_Y),
                            "Unknown",
                        );
                    }
                });
        });
        ui.advance_cursor_after_rect(r);
        ui.add_space(p::SECTION_GAP);
    }
    if let Some(report) = data.application {
        let height = m::CARD_PADDING * 2.
            + theme::mouse::INFO_HEADING_HEIGHT
            + (m::KEY_VALUE_HEIGHT * report.outcomes.len() as f32).min(p::REPORT_MAX);
        let (r, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
        panel(ui, r);
        let inner = r.shrink(m::CARD_PADDING);
        let id = Id::unique("profile-results");
        label(
            ui,
            id,
            inner.min,
            "Last profile application",
            FontRole::SectionHeading,
        );
        let rows = Rect::from_min_max(
            inner.min + Vec2::new(s::ZERO, theme::mouse::INFO_HEADING_HEIGHT),
            inner.max,
        );
        scope(ui, rows, id.with("results"), |ui| {
            egui::ScrollArea::vertical().id_salt(id).show(ui, |ui| {
                for (device, outcome) in &report.outcomes {
                    let name = data
                        .devices
                        .iter()
                        .find(|d| d.id == *device)
                        .map_or_else(|| device.to_string(), |d| d.model.clone());
                    let value = match outcome {
                        Err(e) => e.to_string(),
                        Ok(r) => {
                            let failures = r
                                .capabilities
                                .iter()
                                .filter(|c| {
                                    c.outcome != razinux_core::backend::ApplyOutcome::Applied
                                })
                                .count();
                            if failures == 0 {
                                "Applied".into()
                            } else {
                                format!("{failures} capabilities not applied")
                            }
                        }
                    };
                    w::key_value(ui, &name, &value);
                }
            });
        });
    }
}
