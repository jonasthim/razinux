use super::*;
pub(super) fn show(ui: &mut Ui, general: Rect, id: Id, data: &Data<'_>, actions: &mut Vec<Action>) {
    panel(ui, general);
    label(
        ui,
        id.with("general-title"),
        general.min + Vec2::splat(m::CARD_PADDING),
        "General",
        FontRole::SectionHeading,
    );
    for (i, (key, text)) in [
        ("startup", "Start Razinux when I log in"),
        ("tray", "Keep running in the system tray"),
        ("switching", "Switch profiles by focused app"),
        ("accent", "Theme accent"),
    ]
    .into_iter()
    .enumerate()
    {
        let r = Rect::from_min_size(
            general.min + Vec2::new(m::CARD_PADDING, p::GENERAL_ROWS_Y + i as f32 * p::ROW),
            Vec2::new(general.width() - m::CARD_PADDING * 2., p::ROW),
        );
        row(ui, r, id.with(("label", key)), text);
        match i {
            0 => {
                let mut value = data.login_startup.unwrap_or(false);
                if toggle(
                    ui,
                    r,
                    id.with(key),
                    text,
                    &mut value,
                    data.interactive && data.login_startup.is_ok(),
                    data.login_startup
                        .err()
                        .unwrap_or("Opens Razinux when your desktop session starts."),
                ) {
                    actions.push(Action::LoginStartup(value));
                }
            }
            1 => {
                let mut value = data.tray_description.is_some() && data.preferences.tray();
                if toggle(
                    ui,
                    r,
                    id.with(key),
                    text,
                    &mut value,
                    data.interactive && data.tray_description.is_some(),
                    data.tray_description
                        .unwrap_or("The system tray is unavailable in this session."),
                ) {
                    actions.push(Action::SystemTray(value));
                }
            }
            2 => {
                let mut value = data.workspace.app_switching;
                if toggle(
                    ui,
                    r,
                    id.with(key),
                    text,
                    &mut value,
                    data.interactive,
                    if data.demonstration {
                        "Saves the app-switching preference."
                    } else {
                        "Selects the profile for the focused app on KDE. Device application is pending."
                    },
                ) {
                    actions.push(Action::AppSwitch(value));
                }
                if data.demonstration {
                    w::label_at(
                        ui,
                        id.with("intent-note"),
                        Pos2::new(
                            r.right() - p::INTENT_NOTE_WIDTH,
                            r.center().y - FontRole::Badge.size() / 2.,
                        ),
                        "Saved preference only",
                        FontRole::Badge,
                        theme::FAINT,
                    );
                }
            }
            _ => {
                let mut accent = data.preferences.accent();
                let control = Rect::from_min_size(
                    Pos2::new(
                        r.right() - p::ACCENT_WIDTH,
                        r.center().y - theme::CONTROL_HEIGHT / 2.,
                    ),
                    Vec2::new(p::ACCENT_WIDTH, theme::CONTROL_HEIGHT),
                );
                scope(ui, control, id.with("accent-area"), |ui| {
                    ui.add_enabled_ui(data.interactive, |ui| {
                        let choices = theme::Accent::ALL.map(|value| (value, value.label()));
                        if w::dropdown(
                            ui,
                            id.with("accent"),
                            "Theme accent",
                            &mut accent,
                            &choices,
                            p::ACCENT_WIDTH,
                        )
                        .changed()
                        {
                            actions.push(Action::Accent(accent));
                        }
                    });
                });
            }
        }
    }
}
