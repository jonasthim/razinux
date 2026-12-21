//! Floating dock, notices and modal containers; content stays in its screen module.
use super::{
    icons::Icon,
    state::{DockState, NoticeKind, Notices},
    theme::{self, FontRole, metrics as m, shell as s},
    widgets::{self as w, ButtonKind},
};
use eframe::egui::{self, Id, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockAction {
    Discard,
    Save,
    Apply,
}
pub fn dock(ui: &Ui, content: Rect, state: DockState, profile_name: &str) -> Option<DockAction> {
    dock_with_save(ui, content, state, profile_name, true)
}

pub(crate) fn dock_with_save(
    ui: &Ui,
    content: Rect,
    state: DockState,
    profile_name: &str,
    can_save: bool,
) -> Option<DockAction> {
    dock_with_save_label(
        ui,
        content,
        state,
        profile_name,
        can_save,
        "Save to profile",
    )
}

pub(crate) fn dock_with_save_label(
    ui: &Ui,
    content: Rect,
    state: DockState,
    profile_name: &str,
    can_save: bool,
    save_label: &str,
) -> Option<DockAction> {
    let (label, can_apply, applied) = match state {
        DockState::Hidden => return None,
        DockState::Unsaved { changes, can_apply } => (
            format!(
                "{changes} unsaved change{}",
                if changes == 1 { "" } else { "s" }
            ),
            can_apply,
            false,
        ),
        DockState::AppliedNotSaved => {
            (format!("Applied, not saved to {profile_name}"), false, true)
        }
    };
    let mut buttons = vec![
        ("Discard", DockAction::Discard, ButtonKind::Ghost, true),
        (
            save_label,
            DockAction::Save,
            if applied || !can_apply {
                ButtonKind::Primary
            } else {
                ButtonKind::Normal
            },
            can_save,
        ),
    ];
    if !applied {
        buttons.push((
            "Apply to device",
            DockAction::Apply,
            ButtonKind::Primary,
            can_apply,
        ));
    }
    dock_buttons(ui, content, &label, buttons)
}
pub fn macro_dock(ui: &Ui, content: Rect) -> Option<DockAction> {
    dock_buttons(
        ui,
        content,
        "Unsaved macro",
        vec![
            ("Discard", DockAction::Discard, ButtonKind::Ghost, true),
            ("Save macro", DockAction::Save, ButtonKind::Primary, true),
        ],
    )
}
#[cfg(any(
    feature = "keyboard-onboard-key-write-lab",
    feature = "naga-dpi-editor",
    feature = "viper-dpi-write-lab",
    feature = "naga-lighting-editor",
    feature = "naga-wired-wheel-lighting-trial",
    feature = "naga-onboard-profile-write-lab",
    feature = "naga-polling-write-lab",
    feature = "viper-polling-write-lab",
    feature = "naga-power-write-lab",
    feature = "naga-side-button-editor",
    feature = "viper-button-write-lab",
))]
pub fn device_apply_dock(ui: &Ui, content: Rect, applying: bool) -> Option<DockAction> {
    device_apply_dock_with_validation(ui, content, applying, true)
}

pub fn device_apply_dock_with_validation(
    ui: &Ui,
    content: Rect,
    applying: bool,
    can_apply: bool,
) -> Option<DockAction> {
    let label = if applying {
        "Applying to device…"
    } else {
        "1 unsaved change"
    };
    dock_buttons(
        ui,
        content,
        label,
        vec![
            ("Discard", DockAction::Discard, ButtonKind::Ghost, !applying),
            (
                "Apply to device",
                DockAction::Apply,
                ButtonKind::Primary,
                !applying && can_apply,
            ),
        ],
    )
}
#[cfg(feature = "naga-side-button-editor")]
pub fn assignment_restore_dock(ui: &Ui, content: Rect) -> Option<DockAction> {
    dock_buttons(
        ui,
        content,
        "Assignment verified",
        vec![("Discard", DockAction::Discard, ButtonKind::Ghost, true)],
    )
}

#[cfg(feature = "naga-lighting-editor")]
pub fn lighting_restore_dock(ui: &Ui, content: Rect, restoring: bool) -> Option<DockAction> {
    let label = if restoring {
        "Restoring brightness…"
    } else {
        "Brightness verified"
    };
    dock_buttons(
        ui,
        content,
        label,
        vec![(
            "Restore brightness",
            DockAction::Apply,
            ButtonKind::Primary,
            !restoring,
        )],
    )
}

fn dock_buttons(
    ui: &Ui,
    content: Rect,
    label: &str,
    buttons: Vec<(&str, DockAction, ButtonKind, bool)>,
) -> Option<DockAction> {
    let label_size = w::galley(ui, label, FontRole::BodyStrong, theme::TEXT).size();
    let label_total = s::STATUS_DOT
        + s::DOCK_LABEL_GAP
        + label_size.x
        + s::DOCK_GAP * 2.
        + m::HAIRLINE
        + s::DOCK_SEPARATOR_MARGIN * 2.;
    let width = s::DOCK_LEFT_PADDING
        + label_total
        + buttons
            .iter()
            .map(|(label, ..)| w::button_width(ui, label) + s::DOCK_GAP)
            .sum::<f32>()
        + s::DOCK_PADDING
        - s::DOCK_GAP;
    let rect = Rect::from_center_size(
        Pos2::new(
            content.center().x,
            content.bottom() - m::FLOAT_BOTTOM - s::DOCK_HEIGHT / 2.,
        ),
        Vec2::new(width, s::DOCK_HEIGHT),
    );
    ui.painter()
        .add(theme::float_shadow().as_shape(rect, m::FLOAT_RADIUS));
    ui.painter().rect(
        rect,
        m::FLOAT_RADIUS,
        theme::FLOAT,
        Stroke::new(m::HAIRLINE, theme::LINE_STRONG),
        StrokeKind::Inside,
    );
    let mut x = rect.left() + s::DOCK_LEFT_PADDING;
    ui.painter().circle_filled(
        Pos2::new(x + s::STATUS_DOT / 2., rect.center().y),
        s::STATUS_DOT / 2.,
        theme::accent(ui),
    );
    x += s::STATUS_DOT + s::DOCK_LABEL_GAP;
    w::label_at(
        ui,
        Id::unique("dock-status"),
        Pos2::new(x, rect.center().y - label_size.y / 2.),
        label,
        FontRole::BodyStrong,
        theme::TEXT,
    );
    x += label_size.x + s::DOCK_GAP + s::DOCK_SEPARATOR_MARGIN;
    ui.painter().line_segment(
        [
            Pos2::new(x, rect.center().y - s::DOCK_SEPARATOR_HEIGHT / 2.),
            Pos2::new(x, rect.center().y + s::DOCK_SEPARATOR_HEIGHT / 2.),
        ],
        Stroke::new(m::HAIRLINE, theme::LINE_STRONG),
    );
    x += m::HAIRLINE + s::DOCK_GAP + s::DOCK_SEPARATOR_MARGIN;
    let mut result = None;
    for (label, action, kind, enabled) in buttons {
        let width = w::button_width(ui, label);
        let button = Rect::from_center_size(
            Pos2::new(x + width / 2., rect.center().y),
            Vec2::new(width, theme::CONTROL_HEIGHT),
        );
        if w::button(
            ui,
            Id::unique(("dock", label)),
            button,
            label,
            kind,
            enabled,
        )
        .clicked()
            && enabled
        {
            result = Some(action);
        }
        x += width + s::DOCK_GAP;
    }
    result
}
pub fn notices(ui: &Ui, window: Rect, notices: &mut Notices) -> Option<super::state::RetryAction> {
    let mut bottom = window.bottom() - s::TOAST_BOTTOM;
    let mut dismiss = vec![];
    let mut retry = None;
    for notice in notices.items.iter().rev() {
        let color = match notice.kind {
            NoticeKind::Information => theme::accent(ui),
            NoticeKind::Success => theme::OK,
            NoticeKind::Partial => theme::CAUTION,
            NoticeKind::Failure => theme::DANGER,
        };
        let body_width = m::TOAST_WIDTH
            - s::TOAST_PADDING_X * 2.
            - s::STATUS_DOT
            - s::TOAST_GAP
            - s::TOAST_CLOSE;
        let body = w::wrapped_galley(
            ui,
            &notice.message,
            FontRole::Hint,
            theme::MUTED,
            body_width,
        );
        let title = w::wrapped_galley(ui, &notice.title, FontRole::Button, theme::TEXT, body_width);
        let has_retry = notice.retry.is_some();
        let height = s::TOAST_PADDING_Y * 2.
            + title.size().y
            + s::RAIL_ITEM_GAP
            + body.size().y
            + if has_retry {
                theme::CONTROL_HEIGHT + s::ROW_GAP
            } else {
                s::ZERO
            };
        let rect = Rect::from_min_size(
            Pos2::new(
                window.right() - s::TOAST_RIGHT - m::TOAST_WIDTH,
                bottom - height,
            ),
            Vec2::new(m::TOAST_WIDTH, height),
        );
        ui.painter()
            .add(theme::float_shadow().as_shape(rect, m::TOAST_RADIUS));
        ui.painter().rect(
            rect,
            m::TOAST_RADIUS,
            theme::FLOAT,
            Stroke::new(m::HAIRLINE, theme::LINE_STRONG),
            StrokeKind::Inside,
        );
        let x = rect.left() + s::TOAST_PADDING_X + s::STATUS_DOT + s::TOAST_GAP;
        let y = rect.top() + s::TOAST_PADDING_Y;
        ui.painter().circle_filled(
            Pos2::new(
                rect.left() + s::TOAST_PADDING_X + s::STATUS_DOT / 2.,
                y + FontRole::Button.size() / 2.,
            ),
            s::STATUS_DOT / 2.,
            color,
        );
        let title_h = title.size().y;
        w::accessible_galley(
            ui,
            Id::unique(("notice-title", notice.id)),
            Pos2::new(x, y),
            title,
            theme::TEXT,
        );
        w::accessible_galley(
            ui,
            Id::unique(("notice-body", notice.id)),
            Pos2::new(x, y + title_h + s::RAIL_ITEM_GAP),
            body,
            theme::MUTED,
        );
        let description = format!("{} {}", notice.title, notice.message);
        let close = Rect::from_min_size(
            Pos2::new(rect.right() - s::TOAST_PADDING_X - s::TOAST_CLOSE, y),
            Vec2::splat(s::TOAST_CLOSE),
        );
        let close_response = w::icon_button(
            ui,
            Id::unique(("dismiss-notice", notice.id)),
            close,
            "Dismiss notice",
            Icon::Close,
            s::MAXIMIZE_ICON,
        );
        w::describe(ui, &close_response, &description);
        if close_response.clicked() {
            dismiss.push(notice.id);
        }
        if has_retry {
            let width = w::button_width(ui, "Try again");
            let button = Rect::from_min_size(
                Pos2::new(
                    x,
                    rect.bottom() - s::TOAST_PADDING_Y - theme::CONTROL_HEIGHT,
                ),
                Vec2::new(width, theme::CONTROL_HEIGHT),
            );
            let retry_response = w::button(
                ui,
                Id::unique(("retry-notice", notice.id)),
                button,
                "Try again",
                ButtonKind::Normal,
                true,
            );
            w::describe(ui, &retry_response, &description);
            if retry_response.clicked() {
                retry = notice.retry.clone();
                dismiss.push(notice.id);
            }
        }
        bottom = rect.top() - s::TOAST_GAP;
    }
    for id in dismiss {
        notices.dismiss(id);
    }
    retry
}
pub struct ConfirmDialog {
    pub title: String,
    pub body: String,
    pub confirm: String,
    pub destructive: bool,
    pub focus_cancel: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogAction {
    Cancel,
    Confirm,
}
pub fn confirm(ctx: &egui::Context, dialog: &mut ConfirmDialog) -> Option<DialogAction> {
    let frame = egui::Frame::new()
        .fill(theme::MODAL)
        .stroke(Stroke::new(m::HAIRLINE, theme::LINE_STRONG))
        .corner_radius(m::DIALOG_RADIUS)
        .inner_margin(m::DIALOG_PADDING)
        .shadow(theme::dialog_shadow());
    let response = egui::Modal::new(Id::unique("confirm-dialog"))
        .backdrop_color(theme::scrim())
        .frame(frame)
        .show(ctx, |ui| {
            let width = m::DIALOG_CONFIRM_WIDTH - (m::DIALOG_PADDING + m::HAIRLINE) * 2.;
            ui.set_width(width);
            let title =
                w::wrapped_galley(ui, &dialog.title, FontRole::DialogTitle, theme::TEXT, width);
            let body = w::wrapped_galley(ui, &dialog.body, FontRole::Body, theme::MUTED, width);
            let height = title.size().y
                + s::DIALOG_GAP
                + body.size().y
                + s::DIALOG_GAP
                + theme::CONTROL_HEIGHT;
            let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
            let title_h = title.size().y;
            w::accessible_galley(ui, Id::unique("dialog-title"), rect.min, title, theme::TEXT);
            w::accessible_galley(
                ui,
                Id::unique("dialog-body"),
                rect.min + Vec2::new(s::ZERO, title_h + s::DIALOG_GAP),
                body,
                theme::MUTED,
            );
            let description = format!("{} {}", dialog.title, dialog.body);
            ui.ctx().accesskit_node_builder(ui.scope_id(), |node| {
                node.set_role(egui::Role::Dialog);
                node.set_label(&dialog.title);
                node.set_description(&dialog.body);
            });
            let confirm_w = w::button_width(ui, &dialog.confirm);
            let cancel_w = w::button_width(ui, "Cancel");
            let confirm_rect = Rect::from_min_size(
                Pos2::new(
                    rect.right() - confirm_w,
                    rect.bottom() - theme::CONTROL_HEIGHT,
                ),
                Vec2::new(confirm_w, theme::CONTROL_HEIGHT),
            );
            let cancel_rect = Rect::from_min_size(
                Pos2::new(
                    confirm_rect.left() - s::DIALOG_ACTION_GAP - cancel_w,
                    confirm_rect.top(),
                ),
                Vec2::new(cancel_w, theme::CONTROL_HEIGHT),
            );
            let cancel = w::button(
                ui,
                Id::unique("dialog-cancel"),
                cancel_rect,
                "Cancel",
                ButtonKind::Ghost,
                true,
            );
            w::describe(ui, &cancel, &description);
            if dialog.focus_cancel {
                cancel.request_focus();
                dialog.focus_cancel = false;
            }
            if cancel.clicked() {
                return Some(DialogAction::Cancel);
            }
            let confirm = w::button(
                ui,
                Id::unique("dialog-confirm"),
                confirm_rect,
                &dialog.confirm,
                if dialog.destructive {
                    ButtonKind::Danger
                } else {
                    ButtonKind::Primary
                },
                true,
            );
            w::describe(ui, &confirm, &description);
            if confirm.clicked() {
                return Some(DialogAction::Confirm);
            }
            None
        });
    if response.should_close() {
        Some(DialogAction::Cancel)
    } else {
        response.inner
    }
}
