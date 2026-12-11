use super::*;
pub(super) fn show(ui: &mut Ui, daemon: Rect, id: Id, data: &Data<'_>, actions: &mut Vec<Action>) {
    panel(ui, daemon);
    label(
        ui,
        id.with("daemon-title"),
        daemon.min + Vec2::splat(m::CARD_PADDING),
        "Daemon",
        FontRole::SectionHeading,
    );
    let restart_width = w::button_width(ui, "Restart");
    let restart = Rect::from_min_size(
        Pos2::new(
            daemon.right() - m::CARD_PADDING - restart_width,
            daemon.top() + m::CARD_PADDING,
        ),
        Vec2::new(restart_width, theme::CONTROL_HEIGHT),
    );
    let enabled = data.interactive && data.restart_available;
    let clicked = scope(ui, restart, id.with("restart-area"), |ui| {
        if !enabled {
            ui.disable();
        }
        w::button(
            ui,
            id.with("restart"),
            restart,
            "Restart",
            w::ButtonKind::Normal,
            enabled,
        )
        .on_hover_text("Restart the resident service when it is idle.")
        .clicked()
    });
    if clicked {
        actions.push(Action::RestartResident);
    }
    let check_width = w::button_width(ui, "Check again");
    let check = Rect::from_min_size(
        Pos2::new(restart.left() - m::CARD_GAP - check_width, restart.top()),
        Vec2::new(check_width, theme::CONTROL_HEIGHT),
    );
    if w::button(
        ui,
        id.with("check"),
        check,
        "Check again",
        w::ButtonKind::Ghost,
        data.interactive,
    )
    .clicked()
    {
        actions.push(Action::CheckAgain);
    }
    for (i, text) in ["Status", "Service", "udev rule", "Input access"]
        .into_iter()
        .enumerate()
    {
        let r = Rect::from_min_size(
            daemon.min + Vec2::new(m::CARD_PADDING, p::STATUS_ROWS_Y + i as f32 * p::ROW),
            Vec2::new(daemon.width() - m::CARD_PADDING * 2., p::ROW),
        );
        row(ui, r, id.with(("status-label", i)), text);
        match i {
            0 | 1 => {
                let value = if data.setup.is_some_and(Result::is_err) {
                    "Check failed"
                } else if i == 0 && data.demonstration {
                    "Demo backend"
                } else {
                    match status(data, SetupKind::SessionService) {
                        Some(CheckState::Done) => {
                            if i == 0 {
                                "Connected"
                            } else {
                                "Running"
                            }
                        }
                        Some(CheckState::Needed) => "Needs setup",
                        Some(CheckState::NotYet) if i == 1 && data.demonstration => {
                            "Device runtime pending"
                        }
                        Some(CheckState::NotYet) => "Not implemented",
                        None => "Not checked",
                    }
                };
                badge(
                    ui,
                    id.with(("status", i)),
                    r,
                    value,
                    w::BadgeKind::Muted,
                    p::ZERO,
                );
            }
            _ => {
                let kind = if i == 2 {
                    SetupKind::UsbPolicy
                } else {
                    SetupKind::InputAccess
                };
                let (text, style) = match status(data, kind) {
                    Some(CheckState::Done) => (
                        if data.demonstration {
                            "Installed · sample"
                        } else {
                            "Installed"
                        },
                        w::BadgeKind::Ok,
                    ),
                    Some(CheckState::Needed) => ("Needed", w::BadgeKind::Caution),
                    Some(CheckState::NotYet) => ("Not yet", w::BadgeKind::Muted),
                    None => ("Not checked", w::BadgeKind::Muted),
                };
                let gap = if i == 3 {
                    let width = w::button_width(ui, "Fix");
                    let b = Rect::from_min_size(
                        Pos2::new(r.right() - width, r.center().y - theme::CONTROL_HEIGHT / 2.),
                        Vec2::new(width, theme::CONTROL_HEIGHT),
                    );
                    if w::button(
                        ui,
                        id.with("fix"),
                        b,
                        "Fix",
                        w::ButtonKind::Ghost,
                        data.interactive,
                    )
                    .clicked()
                    {
                        actions.push(Action::Fix);
                    }
                    width + m::CARD_GAP
                } else {
                    p::ZERO
                };
                badge(ui, id.with(("check-state", i)), r, text, style, gap);
            }
        }
    }
    let mut footer = daemon.bottom() + theme::GAP;
    if let Some(Err(error)) = data.setup {
        paragraph(
            ui,
            id.with("setup-error"),
            Rect::from_min_size(
                Pos2::new(daemon.left(), footer),
                Vec2::new(daemon.width(), p::ERROR_HEIGHT),
            ),
            &error.to_string(),
        );
        footer += p::ERROR_HEIGHT;
    }
    if let Some(error) = data.preferences.error() {
        paragraph(
            ui,
            id.with("preference-error"),
            Rect::from_min_size(
                Pos2::new(daemon.left(), footer),
                Vec2::new(daemon.width(), p::ERROR_HEIGHT),
            ),
            error,
        );
        footer += p::ERROR_HEIGHT;
    }
    hint(
        ui,
        id.with("affiliation"),
        Pos2::new(daemon.left(), footer),
        "Razinux is an independent community project. It is not made, endorsed or supported by Razer.",
    );
}
