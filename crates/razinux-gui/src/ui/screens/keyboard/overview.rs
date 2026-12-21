use super::*;
use crate::ui::icons::Icon;
use razinux_core::workspace::{
    SavedGameMode, SavedGameModeComboSetting, SavedGameModeSetting, SavedGameModeState,
};
pub(super) fn show(
    ui: &mut Ui,
    rect: Rect,
    data: &PageData<'_>,
    settings: &KeyboardSettings,
) -> Vec<PageAction> {
    show_page(ui, rect, data, settings, None)
}

pub(super) fn show_saved(
    ui: &mut Ui,
    rect: Rect,
    data: &PageData<'_>,
    settings: &KeyboardSettings,
    game_mode: SavedGameMode,
    global_game_mode: bool,
) -> Vec<PageAction> {
    show_page(
        ui,
        rect,
        data,
        settings,
        Some((game_mode, global_game_mode)),
    )
}

fn show_page(
    ui: &mut Ui,
    rect: Rect,
    data: &PageData<'_>,
    settings: &KeyboardSettings,
    saved: Option<(SavedGameMode, bool)>,
) -> Vec<PageAction> {
    let d = data.device;
    let id = Id::unique(("keyboard-overview", d.id));
    let mut actions = vec![];
    header(
        ui,
        rect,
        id,
        &d.model,
        if saved.is_some() {
            "Editing saved settings · device not connected"
        } else if d.connection == Connection::Usb {
            "Connected over USB."
        } else {
            connection(d)
        },
        !d.connected,
    );
    if saved.is_none() {
        let (status, kind) = support(d);
        let bw = w::galley(ui, status, FontRole::Badge, theme::TEXT).size().x + m::BADGE_PAD_X * 2.;
        w::badge_at(
            ui,
            id.with("support"),
            Pos2::new(rect.right() - bw, rect.top() + m::CARD_PADDING),
            status,
            kind,
        );
    }
    let top = rect.top() + p::HEADER_HEIGHT;
    let right = rect.right() - p::OVERVIEW_RIGHT;
    let stage = Rect::from_min_size(
        Pos2::new(rect.left(), top),
        Vec2::new(right - rect.left() - theme::GAP, m::DEVICE_STAGE_HEIGHT),
    );
    w::stage_at(ui, stage, theme::RADIUS_STAGE, theme::BASE);
    let empty = BTreeSet::new();
    let mut art = Vec2::from(k::OVERVIEW_ART);
    if saved.is_some() {
        let available_width = stage.width() - m::CARD_PADDING * 2.;
        art *= (available_width / art.x).clamp(s::ZERO, 1.);
    }
    keyboard_at(
        ui,
        Rect::from_center_size(stage.center() - Vec2::new(s::ZERO, m::CARD_GAP), art),
        id.with("diagram"),
        data,
        settings,
        &empty,
        &empty,
        mapped(d, Capability::Lighting),
        false,
    );
    w::label_center(
        ui,
        id.with("profile"),
        stage.center() + Vec2::new(s::ZERO, k::OVERVIEW_PROFILE_Y),
        &format!("PROFILE · {}", data.profile),
        FontRole::Caps,
        theme::FAINT,
    );
    let enabled = settings
        .lighting
        .layers
        .iter()
        .rev()
        .filter(|l| l.enabled)
        .map(|l| l.name.as_str())
        .collect::<Vec<_>>()
        .join(" over ");
    let cards = [
        (
            DeviceSection::Lighting,
            format!("{} layers", settings.lighting.layers.len()),
            if enabled.is_empty() {
                "All layers off".into()
            } else {
                enabled
            },
        ),
        (
            DeviceSection::Keys,
            format!("{} remapped keys", settings.keymap[0].len()),
            "Base layer".into(),
        ),
    ];
    let mut y = top;
    for (section, value, sub) in cards {
        if !crate::ui::state::sections(d).contains(&section) {
            continue;
        }
        let r = Rect::from_min_size(
            Pos2::new(right, y),
            Vec2::new(p::OVERVIEW_RIGHT, p::OVERVIEW_CARD),
        );
        card(
            ui,
            r,
            id.with(section.label()),
            section.label(),
            &value,
            &sub,
        );
        if w::interaction(
            ui,
            Id::unique(("keyboard-open", d.id, section.label())),
            r,
            section.label(),
            true,
        )
        .clicked()
        {
            actions.push(PageAction::Open(section))
        }
        y += p::OVERVIEW_CARD + m::CARD_GAP;
    }
    if let Some((game_mode, global_game_mode)) = saved {
        actions.extend(saved_game_mode(
            ui,
            Pos2::new(right, y),
            id.with("game"),
            game_mode,
            global_game_mode,
            data.interactive,
        ));
        return actions;
    }
    if d.level(Capability::GameMode) != CapLevel::Absent {
        let r = Rect::from_min_size(
            Pos2::new(right, y),
            Vec2::new(p::OVERVIEW_RIGHT, k::GAME_CARD_HEIGHT),
        );
        card(
            ui,
            r,
            id.with("game"),
            "Game mode",
            if settings.game_mode { "On" } else { "Off" },
            "Profile intent · input filtering not connected.",
        );
        let toggle = Rect::from_min_size(
            Pos2::new(
                r.right() - m::CARD_PADDING - m::TOGGLE_WIDTH,
                r.top() + m::CARD_GAP,
            ),
            Vec2::new(m::TOGGLE_WIDTH, theme::CONTROL_HEIGHT),
        );
        if mapped(d, Capability::GameMode) {
            let mut value = settings.game_mode;
            if scope(ui, toggle, id.with("game-scope"), |ui| {
                w::compact_toggle(
                    ui,
                    Id::unique(("keyboard-game", d.id)),
                    "Game mode",
                    &mut value,
                )
            })
            .changed()
            {
                actions.push(PageAction::Keyboard(KeyboardEdit::GameMode(value)))
            }
        } else {
            hint(ui, id.with("game-not"), toggle.min, "Not yet");
        }
        y += k::GAME_CARD_HEIGHT + m::CARD_GAP;
    }
    let r = Rect::from_min_size(
        Pos2::new(right, y),
        Vec2::new(p::OVERVIEW_RIGHT, p::OVERVIEW_CARD),
    );
    card(
        ui,
        r,
        id.with("device"),
        "Device",
        &format!("Firmware {}", d.firmware.as_deref().unwrap_or("unknown")),
        &format!("{} Hz polling", settings.polling_hz),
    );
    if w::interaction(
        ui,
        Id::unique(("keyboard-open", d.id, "Device")),
        r,
        "Device",
        true,
    )
    .clicked()
    {
        actions.push(PageAction::Open(DeviceSection::Device))
    }
    actions
}
fn saved_game_mode(
    ui: &mut Ui,
    origin: Pos2,
    id: Id,
    mode: SavedGameMode,
    global: bool,
    interactive: bool,
) -> Vec<PageAction> {
    let state = match mode.state {
        SavedGameModeState::Off => "Off",
        SavedGameModeState::On => "On",
        SavedGameModeState::InGame => "Only in games",
    };
    let mut options = vec![
        (
            "Only in games",
            mode.focus_only(),
            SavedGameModeSetting::FocusOnly as fn(bool) -> SavedGameModeSetting,
        ),
        (
            "Disable Alt+Tab",
            mode.alt_tab_disabled.unwrap_or_default(),
            SavedGameModeSetting::AltTab,
        ),
        (
            "Disable Alt+F4",
            mode.alt_f4_disabled.unwrap_or_default(),
            SavedGameModeSetting::AltF4,
        ),
    ];
    if let Some(disabled) = mode.alt_space_disabled {
        options.push((
            "Disable Alt+Space",
            disabled,
            SavedGameModeSetting::AltSpace,
        ));
    }
    let row_height = theme::CONTROL_HEIGHT + m::CARD_GAP;
    let combo_rows = if mode.custom_combinations.is_some() {
        4.
    } else {
        0.
    };
    let r = Rect::from_min_size(
        origin,
        Vec2::new(
            p::OVERVIEW_RIGHT,
            k::GAME_CARD_HEIGHT + (options.len() as f32 + combo_rows) * row_height,
        ),
    );
    card(
        ui,
        r,
        id,
        "Game mode",
        if global { "Saved preferences" } else { state },
        if global {
            "Device-wide switch pending mapping."
        } else {
            "Super key blocking follows the saved mode."
        },
    );
    let toggle = Rect::from_min_size(
        Pos2::new(
            r.right() - m::CARD_PADDING - m::TOGGLE_WIDTH,
            r.top() + m::CARD_GAP,
        ),
        Vec2::new(m::TOGGLE_WIDTH, theme::CONTROL_HEIGHT),
    );
    let mut enabled = mode.enabled();
    let mut actions = Vec::new();
    if !global
        && scope(ui, toggle, id.with("toggle-scope"), |ui| {
            ui.add_enabled_ui(interactive, |ui| {
                w::compact_toggle(ui, id.with("enabled"), "Game mode", &mut enabled)
            })
            .inner
        })
        .changed()
    {
        actions.push(PageAction::SavedGameMode(SavedGameModeSetting::Enabled(
            enabled,
        )));
    }

    let x = r.left() + m::CARD_PADDING;
    let mut y = r.top() + k::GAME_CARD_HEIGHT;
    for (label, mut checked, setting) in options {
        let bounds = Rect::from_min_size(
            Pos2::new(x, y),
            Vec2::new(r.width() - m::CARD_PADDING * 2., theme::CONTROL_HEIGHT),
        );
        let changed = scope(ui, bounds, id.with((label, "scope")), |ui| {
            ui.add_enabled_ui(interactive && (global || mode.enabled()), |ui| {
                w::toggle(ui, id.with(label), label, &mut checked)
            })
            .inner
        })
        .changed();
        if changed {
            actions.push(PageAction::SavedGameMode(setting(checked)));
        }
        y += row_height;
    }
    if let Some(combos) = &mode.custom_combinations {
        hint(
            ui,
            id.with("combo-title"),
            Pos2::new(x, y),
            "Custom combinations",
        );
        y += row_height;
        let width = r.width() - m::CARD_PADDING * 2.;
        let key_width = (width - m::TOGGLE_WIDTH - m::ICON_BUTTON - m::CARD_GAP * 3.) / 2.;
        for (index, combo) in combos.iter().enumerate() {
            let row_id = id.with(("combo", index));
            let label = format!("Combination {}", index + 1);
            let mut enabled = combo.enabled;
            let bounds = Rect::from_min_size(
                Pos2::new(x, y),
                Vec2::new(m::TOGGLE_WIDTH, theme::CONTROL_HEIGHT),
            );
            if scope(ui, bounds, row_id.with("enable-scope"), |ui| {
                ui.add_enabled_ui(interactive, |ui| {
                    w::compact_toggle(ui, row_id.with("enable"), &label, &mut enabled)
                })
                .inner
            })
            .changed()
            {
                actions.push(PageAction::SavedGameMode(SavedGameModeSetting::Combo {
                    index,
                    change: SavedGameModeComboSetting::Enabled(enabled),
                }));
            }
            let first_x = bounds.right() + m::CARD_GAP;
            for (first, key_x, selected_key, caption) in [
                (true, first_x, &combo.first_key, "First key"),
                (
                    false,
                    first_x + key_width + m::CARD_GAP,
                    &combo.second_key,
                    "Second key",
                ),
            ] {
                let names = mode.combo_choices(index, first);
                let labels = names
                    .iter()
                    .map(|name| match *name {
                        "DKM_KBMK_01" => "Previous track".into(),
                        "DKM_KBMK_02" => "Play / pause".into(),
                        "DKM_KBMK_03" => "Next track".into(),
                        "DKM_KBMK_04" => "Dial click".into(),
                        "DKM_KB_SIDE2" => "Left button 2".into(),
                        "KEY_LEFT_GUI" => "Left Super".into(),
                        _ => name.trim_start_matches("KEY_").replace('_', " "),
                    })
                    .collect::<Vec<_>>();
                let mut choices = names
                    .iter()
                    .copied()
                    .zip(labels.iter().map(String::as_str))
                    .collect::<Vec<_>>();
                if selected_key.is_none() {
                    choices.insert(0, ("", "—"));
                }
                let mut selected = selected_key.as_deref().unwrap_or_default();
                let field = Rect::from_min_size(
                    Pos2::new(key_x, y),
                    Vec2::new(key_width, theme::CONTROL_HEIGHT),
                );
                let changed = scope(ui, field, row_id.with((caption, "scope")), |ui| {
                    ui.add_enabled_ui(interactive && combo.enabled, |ui| {
                        w::dropdown(
                            ui,
                            row_id.with(caption),
                            caption,
                            &mut selected,
                            &choices,
                            key_width,
                        )
                    })
                    .inner
                })
                .changed();
                if changed && !selected.is_empty() {
                    let change = if first {
                        SavedGameModeComboSetting::FirstKey(selected.to_owned())
                    } else {
                        SavedGameModeComboSetting::SecondKey(selected.to_owned())
                    };
                    actions.push(PageAction::SavedGameMode(SavedGameModeSetting::Combo {
                        index,
                        change,
                    }));
                }
            }
            let clear = Rect::from_min_size(
                Pos2::new(r.right() - m::CARD_PADDING - m::ICON_BUTTON, y),
                Vec2::splat(m::ICON_BUTTON),
            );
            if interactive
                && (combo.enabled || combo.first_key.is_some())
                && w::icon_button(
                    ui,
                    row_id.with("clear"),
                    clear,
                    "Clear combination",
                    Icon::Trash,
                    theme::metrics::ICON_BUTTON / 2.,
                )
                .clicked()
            {
                actions.push(PageAction::SavedGameMode(SavedGameModeSetting::Combo {
                    index,
                    change: SavedGameModeComboSetting::Clear,
                }));
            }
            y += row_height;
        }
    }
    actions
}

fn card(ui: &Ui, r: Rect, id: Id, title: &str, value: &str, sub: &str) {
    panel(ui, r);
    let pos = r.min + Vec2::new(m::CARD_PADDING, p::CARD_PAD_Y);
    w::label_at(
        ui,
        id.with("cap"),
        pos,
        &title.to_uppercase(),
        FontRole::Caps,
        theme::FAINT,
    );
    if title != "Game mode" {
        Icon::Right.paint(
            ui,
            Rect::from_min_size(
                Pos2::new(r.right() - m::CARD_PADDING - m::BUTTON_PAD_X, pos.y),
                Vec2::splat(m::BUTTON_PAD_X),
            ),
            theme::FAINT,
        );
    }
    label(
        ui,
        id.with("value"),
        pos + Vec2::new(s::ZERO, p::CARD_VALUE_Y),
        value,
        FontRole::OverviewValue,
    );
    paragraph(
        ui,
        id.with("hint"),
        Rect::from_min_max(
            pos + Vec2::new(s::ZERO, p::CARD_HINT_Y),
            r.max - Vec2::splat(m::CARD_PADDING),
        ),
        sub,
    );
}
