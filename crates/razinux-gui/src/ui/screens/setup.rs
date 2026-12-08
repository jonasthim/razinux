//! Installer diagnostics are backend results, never GUI-owned privileged operations.
use super::home::HomeAction;
use crate::ui::{
    icons::Icon,
    theme::{self, FontRole, home as h, metrics as m},
    widgets as w,
};
use eframe::egui::{self, Id, Pos2, Rect, Stroke, Ui, Vec2};
use razinux_core::backend::*;
pub fn show(
    ui: &mut Ui,
    content: Rect,
    result: Option<&Result<SetupReport, BackendError>>,
) -> Option<HomeAction> {
    let width = h::SETUP_WIDTH.min(content.width() - m::FULL_PAGE_PAD_X * 2.);
    let origin = Pos2::new(
        content.center().x - width / 2.,
        content.center().y - h::SETUP_HEIGHT / 2.,
    );
    w::label_at(
        ui,
        Id::unique("setup-cap"),
        origin,
        "FIRST RUN",
        FontRole::Caps,
        theme::FAINT,
    );
    w::label_at(
        ui,
        Id::unique("setup-title"),
        origin + Vec2::new(0., h::SETUP_TITLE),
        "Give Razinux access to your devices",
        FontRole::PageTitle,
        theme::TEXT,
    );
    let demo = result
        .and_then(|r| r.as_ref().ok())
        .is_some_and(|r| r.demonstration);
    let intro = if demo {
        "Demonstration checks do not inspect this computer. Native packages install device access automatically; the application runs as your ordinary desktop user."
    } else {
        "Native packages install device access automatically. These checks show installer and session integration without running the application as root."
    };
    let g = w::wrapped_galley(ui, intro, FontRole::BodyLarge, theme::MUTED, width);
    w::accessible_galley(
        ui,
        Id::unique("setup-intro"),
        origin + Vec2::new(0., h::SETUP_INTRO),
        g,
        theme::MUTED,
    );
    let mut action = None;
    let mut completed = 0;
    let mut count = 0;
    if let Some(Ok(report)) = result {
        count = report.checks.len();
        let card = Rect::from_min_size(
            origin + Vec2::new(0., h::SETUP_CARD),
            Vec2::new(width, count as f32 * h::SETUP_ROW),
        );
        w::panel_at(ui, card, theme::RADIUS_CARD, theme::PANEL);
        for (index, check) in report.checks.iter().enumerate() {
            let id = Id::unique(("setup-row", index));
            let top = card.top() + index as f32 * h::SETUP_ROW;
            let left = card.left() + h::SETUP_CONTENT_INSET;
            let right = card.right() - m::CARD_PADDING;
            if index > 0 {
                ui.painter().line_segment(
                    [
                        Pos2::new(card.left() + m::CARD_PADDING, top),
                        Pos2::new(right, top),
                    ],
                    Stroke::new(m::HAIRLINE, theme::LINE),
                );
            }
            let mut chip =
                ui.new_child(egui::UiBuilder::new().id_salt(id.with("number")).max_rect(
                    Rect::from_min_size(
                        Pos2::new(card.left() + m::CARD_PADDING, top + m::CARD_PADDING),
                        Vec2::splat(m::NUMBER_CHIP),
                    ),
                ));
            w::chip(&mut chip, &(index + 1).to_string());
            let title = match check.kind {
                SetupKind::UsbPolicy => "Install the udev rule",
                SetupKind::InputAccess => "Input access",
                SetupKind::SessionService => "Start the daemon",
            };
            w::label_at(
                ui,
                id.with("title"),
                Pos2::new(left, top + m::CARD_PADDING + h::SETUP_GAP / 2.),
                title,
                FontRole::BodyStrong,
                theme::TEXT,
            );
            let (status, kind) = match check.state {
                CheckState::Done => {
                    completed += 1;
                    ("Done", w::BadgeKind::Ok)
                }
                CheckState::Needed => ("Needed", w::BadgeKind::Caution),
                CheckState::NotYet => ("Not yet", w::BadgeKind::Muted),
            };
            let badge_width = w::galley(ui, status, FontRole::Badge, theme::TEXT).size().x
                + m::BADGE_PAD_X * 2.
                + if check.state == CheckState::Done {
                    m::BADGE_ICON + m::BADGE_GAP
                } else {
                    0.
                };
            let pos = Pos2::new(right - badge_width, top + m::CARD_PADDING);
            if check.state == CheckState::Done {
                w::badge_icon_at(ui, id.with("state"), pos, status, kind, Icon::Check);
            } else {
                w::badge_at(ui, id.with("state"), pos, status, kind);
            }
            let g = w::wrapped_galley(
                ui,
                &check.detail,
                FontRole::Hint,
                theme::MUTED,
                right - left,
            );
            w::accessible_galley(
                ui,
                id.with("detail"),
                Pos2::new(left, top + h::SETUP_DESCRIPTION),
                g,
                theme::MUTED,
            );
            let code = Rect::from_min_size(
                Pos2::new(left, top + h::SETUP_COMMAND),
                Vec2::new(
                    right - left - h::SETUP_COPY_WIDTH - h::SETUP_GAP,
                    theme::CONTROL_HEIGHT,
                ),
            );
            w::panel_at(ui, code, theme::metrics::NUMBER_RADIUS, theme::CHROME);
            let command = check.command.as_deref().unwrap_or("Not implemented yet");
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(code));
            child.set_clip_rect(code.shrink(m::HAIRLINE));
            w::label_at(
                &child,
                id.with("command"),
                Pos2::new(
                    code.left() + m::TABLE_CELL_PAD,
                    code.center().y - FontRole::Mono.size() / 2.,
                ),
                command,
                FontRole::Mono,
                if check.command.is_some() {
                    theme::TEXT
                } else {
                    theme::MUTED
                },
            );
            let copy = Rect::from_min_size(
                Pos2::new(right - h::SETUP_COPY_WIDTH, code.top()),
                Vec2::new(h::SETUP_COPY_WIDTH, theme::CONTROL_HEIGHT),
            );
            if w::labelled_icon_button(
                ui,
                Id::unique(("setup-copy", index)),
                copy,
                "Copy",
                Icon::Copy,
                false,
                w::ButtonKind::Normal,
                check.command.is_some(),
            )
            .clicked()
                && let Some(command) = &check.command
            {
                ui.ctx().copy_text(command.clone());
            }
        }
    } else {
        let message = match result {
            Some(Err(error)) => format!("Could not check device access: {error}"),
            _ => "Device-access checks are unavailable from this backend.".into(),
        };
        let g = w::wrapped_galley(ui, &message, FontRole::Body, theme::MUTED, width);
        w::accessible_galley(
            ui,
            Id::unique("setup-error"),
            origin + Vec2::new(0., h::SETUP_CARD),
            g,
            theme::MUTED,
        );
    }
    let footer = Rect::from_min_size(
        origin + Vec2::new(0., h::SETUP_FOOTER),
        Vec2::new(width, theme::CONTROL_HEIGHT),
    );
    w::label_at(
        ui,
        Id::unique("setup-progress"),
        Pos2::new(
            footer.left(),
            footer.center().y - FontRole::Hint.size() / 2.,
        ),
        &format!("{completed} of {count} complete"),
        FontRole::Hint,
        theme::MUTED,
    );
    let check_width = w::icon_button_width(ui, "Check again");
    let check = Rect::from_min_size(
        Pos2::new(footer.right() - check_width, footer.top()),
        Vec2::new(check_width, theme::CONTROL_HEIGHT),
    );
    if w::labelled_icon_button(
        ui,
        Id::unique("setup-check"),
        check,
        "Check again",
        Icon::Refresh,
        false,
        w::ButtonKind::Primary,
        true,
    )
    .clicked()
    {
        action = Some(HomeAction::CheckAgain);
    }
    let skip_width = w::button_width(ui, "Skip for now");
    let skip = Rect::from_min_size(
        Pos2::new(check.left() - h::BUTTON_GAP - skip_width, footer.top()),
        Vec2::new(skip_width, theme::CONTROL_HEIGHT),
    );
    if w::button(
        ui,
        Id::unique("setup-back"),
        skip,
        "Skip for now",
        w::ButtonKind::Ghost,
        true,
    )
    .clicked()
    {
        action = Some(HomeAction::Back);
    }
    action
}
