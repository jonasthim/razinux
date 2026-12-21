use super::*;
use razinux_core::workspace::{
    NagaV2WheelMode, SavedGameMode, SavedGameModeState, SensitivityCurveMode,
};
#[allow(clippy::too_many_arguments)] // The form edits an isolated import preview, not workspace state.
pub(super) fn show(
    ui: &mut Ui,
    data: &Data<'_>,
    state: &PageState,
    path: &mut String,
    bundle: &mut Option<ProfileBundle>,
    policy: &mut ImportConflict,
    actions: &mut Vec<Action>,
) -> (Option<Action>, bool) {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = m::CARD_GAP;
        let width = ui.available_width() - w::button_width(ui, "Choose file") - m::CARD_GAP;
        let response = ui.add_sized(
            Vec2::new(width, theme::CONTROL_HEIGHT),
            egui::TextEdit::singleline(path)
                .id(Id::unique("profile-path"))
                .font(FontRole::Mono.id())
                .hint_text("Absolute file path; press Enter"),
        );
        if state.focus_cancel {
            response.request_focus();
        }
        if response.changed() {
            *bundle = None;
            changed = true;
        }
        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            actions.push(Action::Load(path.clone()));
        }
        let r = Rect::from_min_size(
            ui.cursor().min,
            Vec2::new(w::button_width(ui, "Choose file"), theme::CONTROL_HEIGHT),
        );
        if w::button(
            ui,
            Id::unique("profile-choose-file"),
            r,
            "Choose file",
            w::ButtonKind::Normal,
            !state.picking && !state.loading,
        )
        .clicked()
        {
            actions.push(Action::ChooseFile);
        }
        ui.allocate_rect(r, egui::Sense::hover());
    });
    ui.add_space(p::FORM_GAP);
    let source = state
        .synapse_import
        .as_ref()
        .filter(|source| &source.path == path);
    let chooses_record = source.is_some_and(|source| source.choices.len() > 1);
    let name_label = if source.is_some_and(|source| source.selects_macro()) {
        "Macro name"
    } else {
        "Profile name"
    };
    if let Some(source) = source.filter(|_| chooses_record) {
        let row = w::key_value(ui, name_label, "").rect;
        let choices: Vec<_> = source
            .choices
            .iter()
            .enumerate()
            .map(|(index, choice)| (index, choice.label.as_str()))
            .collect();
        let mut selected = source.selected;
        let id = Id::unique("synapse-import-profile");
        let picker = Rect::from_min_size(
            Pos2::new(
                row.right() - p::IMPORT_NAME_WIDTH,
                row.center().y - theme::CONTROL_HEIGHT / 2.,
            ),
            Vec2::new(p::IMPORT_NAME_WIDTH, theme::CONTROL_HEIGHT),
        );
        if scope(ui, picker, id, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
            ui.add_enabled_ui(!state.waiting && !data.busy, |ui| {
                w::dropdown(
                    ui,
                    id,
                    name_label,
                    &mut selected,
                    &choices,
                    p::IMPORT_NAME_WIDTH,
                )
            })
            .inner
        })
        .changed()
        {
            actions.push(Action::SelectSynapseRecord(selected));
            return (None, true);
        }
    }
    if let Some(source) = source.filter(|source| source.selects_macro()) {
        if !chooses_record && let Some(choice) = source.selected_choice() {
            let name = source
                .macro_draft
                .as_ref()
                .map_or(choice.label.as_str(), |draft| draft.name.as_str());
            w::key_value(ui, name_label, name);
        }
        let Some(draft) = &source.macro_draft else {
            return (None, changed);
        };
        w::key_value(ui, "Steps", &draft.steps.len().to_string());
        w::key_value(ui, "Assigned to", "Not assigned");
        let lower_name = draft.name.to_lowercase();
        if data
            .workspace
            .macros
            .iter()
            .any(|existing| existing.name.to_lowercase() == lower_name)
        {
            ui.add_space(p::FORM_GAP);
            ui.label(
                egui::RichText::new(format!("A macro named {} already exists", draft.name))
                    .font(FontRole::Hint.id())
                    .color(theme::DANGER),
            );
            return (None, changed);
        }
        return (
            Some(Action::Edit(WorkspaceEdit::PutMacro(draft.clone()))),
            changed,
        );
    }
    let Some(bundle) = bundle else {
        if let Some(source) = source {
            if !chooses_record && let Some(choice) = source.selected_choice() {
                w::key_value(ui, name_label, &choice.label);
            }
            return (None, changed);
        }
        ui.label(
            egui::RichText::new(if state.loading {
                "Loading profile…"
            } else {
                "Choose a profile file to review its contents."
            })
            .font(FontRole::Hint.id())
            .color(theme::MUTED),
        );
        return (None, changed);
    };
    if !chooses_record {
        w::key_value(ui, "Profile name", &bundle.profile.name);
    }
    if bundle.profile.imported_mice.len() == 1
        && let Some(mouse) = bundle.profile.imported_mice.values().next()
    {
        if let Some(application) = &mouse.application_profile {
            w::key_value(ui, "Application profile", &application.short_name);
            if let Some(rate) = mouse.polling_hz {
                w::key_value(ui, "Application wired polling rate", &format!("{rate} Hz"));
            }
            if let Some(rate) = application.wireless_polling_hz {
                w::key_value(
                    ui,
                    "Application wireless polling rate",
                    &format!("{rate} Hz"),
                );
            }
        }
        if let Some(performance) = &mouse.performance
            && let Some(polling_hz) = mouse.polling_hz
        {
            if let Some(sensitivity) = mouse.displayed_dpi() {
                let dpi = match sensitivity {
                    [x, y] if x == y => format!("{x} DPI"),
                    [x, y] => format!("{x} × {y} DPI"),
                };
                w::key_value(ui, "Sensitivity", &dpi);
            }
            if let Some(rate) = performance.wireless_polling_hz {
                w::key_value(ui, "Wired polling rate", &format!("{polling_hz} Hz"));
                w::key_value(ui, "Wireless polling rate", &format!("{rate} Hz"));
            } else {
                w::key_value(ui, "Polling rate", &format!("{polling_hz} Hz"));
            }
            if let Some(game) = performance.in_game_polling {
                let state = if game.enabled { "On" } else { "Off" };
                w::key_value(
                    ui,
                    "In-game polling",
                    &format!(
                        "{state} · {} Hz wired · {} Hz wireless",
                        game.wired_hz, game.wireless_hz
                    ),
                );
            }
            if let Some(curve) = &performance.dynamic_sensitivity {
                let summary = if !curve.enabled {
                    format!("Off · {} saved", curve.mode.label())
                } else if curve.mode == SensitivityCurveMode::Custom && curve.samples.is_empty() {
                    "Custom · curve pending".to_owned()
                } else {
                    curve.mode.label().to_owned()
                };
                w::key_value(ui, "Speed-dependent sensitivity", &summary);
            }
        }
        for (label, setting) in [
            ("Brightness", mouse.brightness),
            ("Dimming level", mouse.smart_dimming),
        ] {
            if let Some(setting) = setting {
                let value = if setting.enabled {
                    format!("{}%", setting.percent)
                } else {
                    format!("Off · {}% saved", setting.percent)
                };
                w::key_value(ui, label, &value);
            }
        }
        if let Some(wheel) = &mouse.naga_v2_wheel {
            let mode = wheel.active_mode.label();
            let summary = match (wheel.active_mode, wheel.custom.linked) {
                (NagaV2WheelMode::Custom, true) => format!("{mode} · Linked directions"),
                (NagaV2WheelMode::Custom, false) => format!("{mode} · Independent directions"),
                _ => mode.to_owned(),
            };
            w::key_value(ui, "Wheel mode", &summary);
        }
        if let Some(wheel) = mouse.scroll_wheel {
            w::key_value(ui, "Wheel mode", wheel.mode.label());
            w::key_value(
                ui,
                "Scroll acceleration",
                if wheel.acceleration { "On" } else { "Off" },
            );
            w::key_value(
                ui,
                "Automatic wheel switching",
                if wheel.auto_switch { "On" } else { "Off" },
            );
        }
    }
    let key_count: usize = bundle.profile.mouse_keys.values().map(Vec::len).sum();
    if key_count > 0 {
        w::key_value(ui, "Key assignments", &key_count.to_string());
    }
    let button_count: usize = bundle.profile.mouse_buttons.values().map(Vec::len).sum();
    if button_count > 0 {
        w::key_value(ui, "Button assignments", &button_count.to_string());
    }
    if let Some(source) = source.filter(|source| source.skipped_button_assignments > 0) {
        w::key_value(
            ui,
            "Skipped button assignments",
            &source.skipped_button_assignments.to_string(),
        );
    }
    if let Some(reason) = source.and_then(|source| source.linked_macro_warning.as_deref()) {
        let response = w::key_value(ui, "Macro assignments", "Skipped");
        let reason = format!("Import will save the available settings. {reason}");
        w::describe(ui, &response, &reason);
        response.on_hover_text(reason);
    } else {
        let count: usize = bundle.profile.mouse_macros.values().map(Vec::len).sum();
        if count > 0 {
            w::key_value(ui, "Macro assignments", &count.to_string());
        }
    }
    if let Some(source) = source.filter(|source| source.skipped_macro_assignments > 0) {
        w::key_value(
            ui,
            "Skipped macro assignments",
            &source.skipped_macro_assignments.to_string(),
        );
    }
    if bundle.profile.imported_keyboards.len() == 1
        && let Some(keyboard) = bundle.profile.imported_keyboards.values().next()
    {
        match keyboard {
            ImportedKeyboardProfile::HuntsmanV3Pro {
                actuation,
                snap_tap,
                game_mode,
                ..
            } => {
                if let Some(pair) = &actuation.profile {
                    w::key_value(ui, "Profile actuation", &pair.actuation.to_string());
                    w::key_value(ui, "Profile release", &pair.release.to_string());
                }
                let macros = keyboard.macro_ids().count();
                let keys = actuation.assignment_count() - macros;
                if keys > 0 {
                    w::key_value(ui, "Key assignments", &keys.to_string());
                }
                if macros > 0 {
                    w::key_value(ui, "Macro assignments", &macros.to_string());
                }
                let count = actuation.key_count();
                if count > 0 {
                    w::key_value(ui, "Keys with saved thresholds", &count.to_string());
                }
                if let Some(enabled) = actuation.continuous_rapid_trigger {
                    w::key_value(
                        ui,
                        "Continuous Rapid Trigger",
                        if enabled { "On" } else { "Off" },
                    );
                }
                let count = actuation.rapid_trigger_key_count();
                if count > 0 {
                    w::key_value(ui, "Keys with Rapid Trigger", &count.to_string());
                }
                if let Some(settings) = game_mode {
                    game_mode_summary(ui, settings);
                }
                if let Some(settings) = snap_tap {
                    let state = if settings.enabled { "On" } else { "Off" };
                    let first = settings
                        .first_key
                        .strip_prefix("KEY_")
                        .unwrap_or(&settings.first_key);
                    let second = settings
                        .second_key
                        .strip_prefix("KEY_")
                        .unwrap_or(&settings.second_key);
                    w::key_value(ui, "Snap Tap", &format!("{state} · {first} + {second}"));
                }
            }
            ImportedKeyboardProfile::BlackWidowV4 {
                assignments,
                game_mode,
                ..
            }
            | ImportedKeyboardProfile::Digital {
                assignments,
                game_mode,
                ..
            } => {
                let macros = assignments
                    .iter()
                    .filter(|row| row.action.macro_id().is_some())
                    .count();
                let keys = assignments.len() - macros;
                w::key_value(ui, "Key assignments", &keys.to_string());
                if macros > 0 {
                    w::key_value(ui, "Macro assignments", &macros.to_string());
                }
                if let Some(settings) = game_mode {
                    game_mode_summary(ui, settings);
                }
                if let Some(source) = source.filter(|source| source.skipped_key_assignments > 0) {
                    w::key_value(
                        ui,
                        "Skipped assignments",
                        &source.skipped_key_assignments.to_string(),
                    );
                }
            }
        }
    }
    if bundle.profile.imported_headsets.len() == 1
        && let Some(headset) = bundle.profile.imported_headsets.values().next()
        && let Some(equalizer) = headset.playback_equalizer.as_ref()
        && let Some(preset) = equalizer.selected_preset()
    {
        w::key_value(ui, "Playback equaliser", preset.label());
        w::key_value(ui, "Saved bands", &preset.current_db.len().to_string());
    }
    egui::ScrollArea::vertical()
        .id_salt("import-devices")
        .max_height(p::IMPORT_LIST_MAX)
        .show(ui, |ui| {
            let bound = bundle.profile.devices.keys().map(|id| {
                let name = data
                    .devices
                    .iter()
                    .find(|d| d.id == *id)
                    .map(|d| d.model.clone())
                    .or_else(|| bundle.profile.device_names.get(id).cloned())
                    .unwrap_or_else(|| id.to_string());
                let connected = data.devices.iter().any(|d| d.id == *id && d.connected);
                let state = if connected {
                    "Connected"
                } else {
                    "Not connected · kept for later"
                };
                (id, name, state, connected)
            });
            let unbound = bundle
                .profile
                .imported_mice
                .iter()
                .map(|(id, mouse)| (id, mouse.model.clone(), "Not assigned", false));
            let keyboards = bundle
                .profile
                .imported_keyboards
                .iter()
                .map(|(id, keyboard)| (id, keyboard.name().to_owned(), "Not assigned", false));
            let headsets = bundle
                .profile
                .imported_headsets
                .iter()
                .map(|(id, headset)| (id, headset.model.name().to_owned(), "Not assigned", false));
            let mats = bundle
                .profile
                .imported_mats
                .iter()
                .map(|(id, mat)| (id, mat.model.name().to_owned(), "Not assigned", false));
            for (id, name, state, connected) in bound
                .chain(unbound)
                .chain(keyboards)
                .chain(headsets)
                .chain(mats)
            {
                let (row, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), p::FORM_ROW),
                    egui::Sense::hover(),
                );
                ui.painter().line_segment(
                    [row.left_top(), row.right_top()],
                    egui::Stroke::new(m::HAIRLINE, theme::LINE),
                );
                hint(
                    ui,
                    Id::unique(("import-model", id)),
                    row.min + Vec2::new(s::ZERO, m::CARD_GAP),
                    &name,
                );
                let bw = w::galley(ui, state, FontRole::Badge, theme::TEXT).size().x
                    + m::BADGE_PAD_X * 2.;
                w::badge_at(
                    ui,
                    Id::unique(("import-connected", id)),
                    Pos2::new(row.right() - bw, row.center().y - m::BADGE_HEIGHT / 2.),
                    state,
                    if connected {
                        w::BadgeKind::Ok
                    } else {
                        w::BadgeKind::Muted
                    },
                );
            }
        });
    if data
        .workspace
        .profiles
        .iter()
        .any(|p| p.name.to_lowercase() == bundle.profile.name.to_lowercase())
    {
        ui.add_space(p::FORM_GAP);
        ui.label(
            egui::RichText::new(format!(
                "A profile named {} already exists",
                bundle.profile.name
            ))
            .font(FontRole::Hint.id())
            .color(theme::MUTED),
        );
        ui.add_space(p::ICON_GAP);
        w::segmented(
            ui,
            Id::unique("profile-import-conflict"),
            policy,
            &[
                (ImportConflict::Replace, "Replace it"),
                (ImportConflict::KeepBoth, "Keep both"),
            ],
        );
    }
    (Some(Action::Import(bundle.clone(), *policy)), changed)
}

fn game_mode_summary(ui: &mut Ui, settings: &SavedGameMode) {
    let state = match settings.state {
        SavedGameModeState::Off => "Off",
        SavedGameModeState::On => "On",
        SavedGameModeState::InGame => "Only in games",
    };
    let disabled = [
        (settings.super_key_disabled, "Super"),
        (settings.alt_tab_disabled, "Alt+Tab"),
        (settings.alt_f4_disabled, "Alt+F4"),
        (settings.alt_space_disabled, "Alt+Space"),
    ]
    .into_iter()
    .filter_map(|(flag, label)| (flag == Some(true)).then_some(label))
    .collect::<Vec<_>>();
    let value = if settings.state == SavedGameModeState::Off || disabled.is_empty() {
        state.to_owned()
    } else {
        format!("{state} · {}", disabled.join(", "))
    };
    w::key_value(ui, "Game mode", &value);
    if let Some(combos) = &settings.custom_combinations {
        w::key_value(
            ui,
            "Custom combinations",
            &format!(
                "{} enabled",
                combos.iter().filter(|combo| combo.enabled).count()
            ),
        );
    }
}
