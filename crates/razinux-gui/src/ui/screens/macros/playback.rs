use super::*;
use razinux_core::workspace::{
    ImportedKeyboardProfile, MouseBindingInput, MouseButtonLayer, SavedKeyboardAction,
    SavedKeyboardLayer,
};

pub(super) fn show(
    ui: &mut Ui,
    rect: Rect,
    workspace: &Workspace,
    devices: &[Device],
    editor: &mut MacroEditor,
    actions: &mut Vec<Action>,
) {
    panel(ui, rect);
    let inner = rect.shrink(m::CARD_PADDING);
    label(
        ui,
        Id::unique("macro-playback-title"),
        inner.min,
        "Playback",
        FontRole::SectionHeading,
    );
    let testing = editor.testing();
    let Some(draft) = &mut editor.draft else {
        return;
    };
    hint(
        ui,
        Id::unique("macro-run-label"),
        inner.min + Vec2::new(s::ZERO, p::HEADER_HEIGHT),
        "Run",
    );
    let modes = Rect::from_min_size(
        inner.min + Vec2::new(s::ZERO, p::OPTIONS_RUN_Y),
        Vec2::new(inner.width(), theme::CONTROL_HEIGHT),
    );
    scope(ui, modes, Id::unique("macro-run-scope"), |ui| {
        if testing {
            ui.disable();
        }
        w::segmented(
            ui,
            Id::unique("macro-run"),
            &mut draft.edited.run,
            &[
                (RunMode::Once, "Once"),
                (RunMode::WhileHeld, "While held"),
                (RunMode::Toggle, "Toggle"),
            ],
        );
    });
    hint(
        ui,
        Id::unique("macro-speed-label"),
        inner.min + Vec2::new(s::ZERO, p::SPEED_LABEL_Y),
        "Speed",
    );
    let controls = Rect::from_min_size(
        inner.min + Vec2::new(s::ZERO, p::OPTIONS_SPEED_Y),
        Vec2::new(inner.width(), theme::CONTROL_HEIGHT),
    );
    scope(ui, controls, Id::unique("macro-speed-scope"), |ui| {
        if testing {
            ui.disable();
        }
        ui.horizontal(|ui| {
            let range = razinux_core::device::Range {
                min: MIN_SPEED,
                max: MAX_SPEED,
                step: 1,
            };
            w::slider(
                ui,
                Id::unique("macro-speed"),
                "Speed",
                &mut draft.edited.speed_pct,
                range,
                controls.width() - p::NUMBER_WIDTH - theme::GAP,
            );
            w::number_field(
                ui,
                Id::unique("macro-speed-value"),
                "Speed value",
                &mut draft.edited.speed_pct,
                range,
                "%",
                p::NUMBER_WIDTH,
            );
        });
    });
    let toggle = Rect::from_min_size(
        inner.min + Vec2::new(s::ZERO, p::OPTIONS_DELAYS_Y),
        Vec2::new(inner.width(), theme::CONTROL_HEIGHT),
    );
    scope(ui, toggle, Id::unique("macro-delays-scope"), |ui| {
        if testing {
            ui.disable();
        }
        w::toggle(
            ui,
            Id::unique("macro-keep-delays"),
            "Keep recorded delays",
            &mut draft.edited.keep_delays,
        );
    });
    let top = inner.top() + p::OPTIONS_LINK_Y;
    ui.painter().line_segment(
        [Pos2::new(inner.left(), top), Pos2::new(inner.right(), top)],
        egui::Stroke::new(m::HAIRLINE, theme::LINE),
    );
    w::label_at(
        ui,
        Id::unique("macro-assigned-title"),
        Pos2::new(inner.left(), top + p::SIDE_PAD),
        "ASSIGNED TO",
        FontRole::Caps,
        theme::FAINT,
    );
    let active = assignments(workspace, devices, draft.edited.id);
    let saved = saved_assignment_rows(workspace, draft.edited.id);
    let count = active.len() + saved.len();
    let area = Rect::from_min_max(Pos2::new(inner.left(), top + p::HEADER_HEIGHT), inner.max);
    scope(ui, area, Id::unique("macro-links"), |ui| {
        if count == 0 {
            ui.label(
                egui::RichText::new("Not assigned")
                    .font(FontRole::Hint.id())
                    .color(theme::MUTED),
            );
            return;
        }
        egui::ScrollArea::vertical()
            .id_salt("macro-assigned-scroll")
            .show_rows(ui, theme::CONTROL_HEIGHT, count, |ui, rows| {
                for index in rows {
                    let (r, _) = ui.allocate_exact_size(
                        Vec2::new(area.width(), theme::CONTROL_HEIGHT),
                        egui::Sense::hover(),
                    );
                    let Some((text, route)) = active.get(index) else {
                        let (text, detail) = &saved[index - active.len()];
                        let label = w::elided_label(
                            ui,
                            Id::unique(("macro-saved-assignment", index)),
                            r,
                            text,
                            FontRole::Body,
                            theme::TEXT,
                        );
                        w::describe(ui, &label, detail);
                        label.on_hover_text(detail);
                        continue;
                    };
                    let available = match route.route {
                        Route::Device(id, _) => devices.iter().any(|d| d.id == id),
                        Route::SavedKeyboardKeys(..) => true,
                        _ => false,
                    };
                    let response = w::interaction(
                        ui,
                        Id::unique(("macro-assignment", index)),
                        r,
                        text,
                        available,
                    );
                    if let Some(detail) = &route.detail {
                        w::describe(ui, &response, detail);
                        response.clone().on_hover_text(detail);
                    } else if !available {
                        let reason =
                            "Device information is unavailable. This saved assignment is kept.";
                        w::describe(ui, &response, reason);
                        response.clone().on_hover_text(reason);
                    }
                    if response.clicked() {
                        actions.push(Action::Link(route.clone()));
                    }
                    w::elided_label(
                        ui,
                        Id::unique(("macro-assignment-label", index)),
                        Rect::from_min_max(r.min, r.max - Vec2::new(p::SIDE_PAD, s::ZERO)),
                        text,
                        FontRole::Body,
                        if available { theme::TEXT } else { theme::FAINT },
                    );
                    Icon::Right.paint(
                        ui,
                        Rect::from_center_size(
                            Pos2::new(r.right() - theme::profiles::ICON_GAP, r.center().y),
                            Vec2::splat(theme::profiles::ICON_SIZE),
                        ),
                        theme::MUTED,
                    );
                }
            });
    });
}

fn saved_assignment_rows(workspace: &Workspace, macro_id: ProfileId) -> Vec<(String, String)> {
    let mut rows = vec![];
    for profile in &workspace.profiles {
        for (device, bindings) in &profile.mouse_macros {
            for binding in bindings
                .iter()
                .filter(|binding| binding.macro_id == macro_id)
            {
                let layer = match binding.layer {
                    MouseButtonLayer::Base => "Base layer",
                    MouseButtonLayer::Second => "Second layer",
                };
                let input = mouse_input_label(binding.input);
                let model = profile
                    .device_names
                    .get(device)
                    .cloned()
                    .or_else(|| {
                        profile
                            .imported_mice
                            .get(device)
                            .map(|mouse| mouse.model.clone())
                    })
                    .unwrap_or_else(|| device.to_string());
                let playback = macro_playback_label(binding.playback);
                rows.push((
                    format!("{input} · {layer}"),
                    format!(
                        "{} · {model} · {playback}\nSaved assignment. Physical playback from this button is unavailable.",
                        profile.name,
                    ),
                ));
            }
        }
        for keyboard in profile.imported_keyboards.values() {
            let ImportedKeyboardProfile::HuntsmanV3Pro { actuation, .. } = keyboard else {
                continue;
            };
            for key in &actuation.keys {
                let input = key
                    .input_id
                    .strip_prefix("KEY_")
                    .unwrap_or(&key.input_id)
                    .replace('_', " ");
                let layer = match key.layer {
                    SavedKeyboardLayer::Base => "Base layer",
                    SavedKeyboardLayer::Second => "Second layer",
                };
                for (index, action) in key.stage_assignments.iter().enumerate() {
                    if let Some(SavedKeyboardAction::Macro {
                        macro_id: id,
                        playback,
                    }) = action
                        && *id == macro_id
                    {
                        let stage = index + 1;
                        let playback = macro_playback_label(*playback);
                        rows.push((
                            format!("{input} · {layer} · Stage {stage}"),
                            format!("{} · {} · {playback}", profile.name, keyboard.name()),
                        ));
                    }
                }
            }
        }
    }
    rows
}

fn mouse_input_label(input: MouseBindingInput) -> String {
    use MouseBindingInput::*;
    match input {
        PrimaryClick => "Primary click",
        SecondaryClick => "Secondary click",
        WheelClick => "Wheel click",
        WheelUp => "Wheel up",
        WheelDown => "Wheel down",
        WheelLeft => "Wheel left",
        WheelRight => "Wheel right",
        SensitivityUp => "Sensitivity up",
        SensitivityDown => "Sensitivity down",
        ProfileCycle => "Cycle profile",
        SideFront => "Side front",
        SideBack => "Side back",
        RightSideFront => "Right side front",
        RightSideBack => "Right side back",
        SensitivityCycle => "Sensitivity cycle",
        SensitivityClutch => "Sensitivity clutch",
        WheelModeToggle => "Wheel mode button",
        FunctionButton => "Second layer button",
        AiPromptButton => "AI prompt button",
        Side { plate, position } => {
            return format!("{}-button · Button {position}", plate.button_count());
        }
    }
    .into()
}

fn assignments(
    workspace: &Workspace,
    devices: &[Device],
    id: ProfileId,
) -> Vec<(String, AssignmentTarget)> {
    let mut links = Vec::new();
    for profile in &workspace.profiles {
        for (device, keyboard) in &profile.imported_keyboards {
            for row in keyboard.assignments() {
                let SavedKeyboardAction::Macro { macro_id, playback } = row.action else {
                    continue;
                };
                if macro_id != id {
                    continue;
                }
                let (layer, label) = match row.layer {
                    SavedKeyboardLayer::Base => (0, "Base layer"),
                    SavedKeyboardLayer::Second => (1, "Fn layer"),
                };
                let input = row
                    .input_id
                    .strip_prefix("KEY_")
                    .unwrap_or(&row.input_id)
                    .replace('_', " ");
                links.push((
                    format!("{input} · {label}"),
                    AssignmentTarget {
                        route: Route::SavedKeyboardKeys(profile.id, *device),
                        layer,
                        key: Some(row.input_usage.to_string()),
                        button: None,
                        detail: Some(format!(
                            "{} · {} · {}",
                            profile.name,
                            keyboard.name(),
                            macro_playback_label(playback)
                        )),
                    },
                ));
            }
        }
    }
    let Some(profile) = workspace
        .profiles
        .iter()
        .find(|p| Some(p.id) == workspace.active_profile)
    else {
        return links;
    };
    for (device, settings) in &profile.devices {
        let metadata = devices.iter().find(|d| d.id == *device);
        let model = metadata
            .map(|d| d.model.clone())
            .or_else(|| profile.device_names.get(device).cloned())
            .unwrap_or_else(|| device.to_string());
        match settings {
            DeviceSettings::Mouse(m) => {
                for (layer, buttons) in m.buttons.iter().enumerate() {
                    for (index, a) in buttons.iter().enumerate() {
                        if *a == Assignment::Macro(id) {
                            let button = metadata
                                .and_then(|d| d.limits.buttons.get(index))
                                .map_or_else(
                                    || format!("Button {}", index + 1),
                                    |b| b.label.clone(),
                                );
                            links.push((
                                format!(
                                    "{model} · {button}{}",
                                    if layer == 0 { "" } else { " · Second layer" }
                                ),
                                AssignmentTarget {
                                    route: Route::Device(*device, DeviceSection::Buttons),
                                    layer,
                                    key: None,
                                    button: Some(index),
                                    detail: None,
                                },
                            ));
                        }
                    }
                }
            }
            DeviceSettings::Keyboard(k) => {
                for (layer, remaps) in k.keymap.iter().enumerate() {
                    for remap in remaps {
                        if remap.on_tap == Assignment::Macro(id)
                            || remap.on_hold == Some(Assignment::Macro(id))
                        {
                            links.push((
                                format!(
                                    "{model} · {}{}",
                                    key_label(&remap.key),
                                    if layer == 0 { "" } else { " · Fn layer" }
                                ),
                                AssignmentTarget {
                                    route: Route::Device(*device, DeviceSection::Keys),
                                    layer,
                                    key: Some(remap.key.clone()),
                                    button: None,
                                    detail: None,
                                },
                            ));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    links
}
