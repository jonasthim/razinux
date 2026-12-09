//! Local capture page and explicit export intent. Hardware IO stays in the backend.
#[derive(Default)]
pub struct PageState {
    pub next_change: String,
    pub dialog: Option<Dialog>,
    pub error: Option<String>,
    pub picking: bool,
    pub writing: bool,
    pub(crate) focus_cancel: bool,
    pub(crate) epoch: u64,
    pub(crate) after_stop: Option<AfterStop>,
}
pub enum Dialog {
    Export { path: String, replace: bool },
    Discard,
}
#[derive(Clone, Copy)]
pub(crate) enum AfterStop {
    Export,
    Cancel,
}
impl PageState {
    pub fn open_export(&mut self) {
        if matches!(self.dialog, Some(Dialog::Export { .. })) {
            return;
        }
        self.epoch = self.epoch.wrapping_add(1);
        self.dialog = Some(Dialog::Export {
            path: String::new(),
            replace: false,
        });
        self.focus_cancel = true;
        self.error = None;
    }
    pub fn close_dialog(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
        self.dialog = None;
        self.picking = false;
        self.error = None;
    }
}

use super::common::*;
use crate::{
    capture_control::CaptureControl,
    ui::{
        theme::{self, FontRole, capture as p, metrics as m},
        widgets as w,
    },
};
use eframe::egui::{self, Id, Pos2, Rect, Ui, Vec2};
use razinux_core::{capture::CaptureOrigin, device::Device, workspace::ReportDirection};
mod dialogs;
#[derive(Clone, Copy)]
pub enum Action {
    Start,
    StopAndSave,
    Cancel,
    Mark,
    Export,
    Discard,
    ConfirmDiscard,
    CloseDialog,
    ChooseFile,
    Write,
}
pub struct Data<'a> {
    pub requested_device: razinux_core::device::DeviceId,
    pub control: &'a CaptureControl,
    pub device: Option<&'a Device>,
    pub available: bool,
    pub now_ms: u64,
    pub interactive: bool,
}
impl Data<'_> {
    fn snapshot(&self) -> Option<&razinux_core::workspace::Capture> {
        self.control
            .snapshot()
            .filter(|c| c.device == self.requested_device)
    }
    fn document(&self) -> Option<&razinux_core::capture::CaptureDocument> {
        self.control
            .document()
            .filter(|d| d.capture.device == self.requested_device)
    }
}
pub fn show(ui: &mut Ui, content: Rect, data: &Data<'_>, state: &mut PageState) -> Vec<Action> {
    let mut actions = vec![];
    let id = Id::unique("capture");
    let rect = Rect::from_min_max(
        content.min + Vec2::new(m::FULL_PAGE_PAD_X, m::PAGE_PAD_Y),
        content.max - Vec2::new(m::FULL_PAGE_PAD_X, m::PAGE_PAD_Y),
    );
    let active = data.control.active() && data.snapshot().is_some();
    let stopping = data.control.stopping();
    let demo =
        data.snapshot().is_some() && data.control.origin() == Some(CaptureOrigin::Demonstration);
    let name = data.device.map_or("selected device", |d| d.model.as_str());
    let subtitle = if demo {
        format!("Demonstration capture for {name}. Reports are authored samples.")
    } else if active {
        format!("Capturing {name}. Nothing leaves this computer until you export the file.")
    } else {
        format!("Capture reports for {name}. Choose when to export the file.")
    };
    header(ui, rect, id, "Map a new device", &subtitle, false);
    let (primary, action, enabled) = if stopping {
        ("Stopping…", Action::StopAndSave, false)
    } else if active {
        ("Stop and save", Action::StopAndSave, true)
    } else if data.document().is_some() {
        ("Export capture", Action::Export, true)
    } else {
        ("Start capture", Action::Start, data.available)
    };
    let width = w::button_width(ui, primary);
    let button = Rect::from_min_size(
        Pos2::new(rect.right() - width, rect.top() + p::HEADER_BUTTON_Y),
        Vec2::new(width, theme::CONTROL_HEIGHT),
    );
    if w::button(
        ui,
        id.with("stop"),
        button,
        primary,
        w::ButtonKind::Primary,
        enabled && data.interactive,
    )
    .clicked()
    {
        actions.push(action);
    }
    let cancel_label = if active { "Cancel" } else { "Back" };
    let cancel_width = w::button_width(ui, cancel_label);
    let cancel = Rect::from_min_size(
        Pos2::new(button.left() - m::CARD_GAP - cancel_width, button.top()),
        Vec2::new(cancel_width, theme::CONTROL_HEIGHT),
    );
    if w::button(
        ui,
        id.with("cancel"),
        cancel,
        cancel_label,
        w::ButtonKind::Ghost,
        data.interactive,
    )
    .clicked()
    {
        actions.push(Action::Cancel);
    }
    if !active && data.document().is_some() {
        let label = if data.control.has_unsaved() {
            "Discard capture"
        } else {
            "Start another capture"
        };
        let width = w::button_width(ui, label);
        let b = Rect::from_min_size(
            Pos2::new(cancel.left() - m::CARD_GAP - width, cancel.top()),
            Vec2::new(width, theme::CONTROL_HEIGHT),
        );
        if w::button(
            ui,
            id.with("secondary"),
            b,
            label,
            w::ButtonKind::Normal,
            data.interactive
                && (!data.control.has_unsaved() && data.available || data.control.has_unsaved()),
        )
        .clicked()
        {
            actions.push(if data.control.has_unsaved() {
                Action::Discard
            } else {
                Action::Start
            });
        }
    }
    let top = rect.top() + p::BODY_Y;
    let left = Rect::from_min_size(
        Pos2::new(rect.left(), top),
        Vec2::new(p::GUIDE_WIDTH, p::GUIDE_HEIGHT),
    );
    panel(ui, left);
    label(
        ui,
        id.with("guide-title"),
        left.min + Vec2::splat(m::CARD_PADDING),
        "How to capture",
        FontRole::SectionHeading,
    );
    let steps = [
        (
            "Name the change",
            "Type what you are about to change, for example Sidetone up.",
        ),
        (
            "Change one thing",
            if demo {
                "Review the sample reports. Device input is not observed in this demonstration."
            } else {
                "Use the control on the device itself. One setting per mark."
            },
        ),
        (
            "Mark it",
            "Razinux tags the reports observed since the previous mark.",
        ),
    ];
    for (i, (title, body)) in steps.into_iter().enumerate() {
        let y = left.top() + p::STEP_Y + i as f32 * p::STEP_ROW;
        let chip = Rect::from_min_size(
            Pos2::new(left.left() + m::CARD_PADDING, y),
            Vec2::splat(m::NUMBER_CHIP),
        );
        scope(ui, chip, id.with(("chip", i)), |ui| {
            w::chip(ui, &(i + 1).to_string());
        });
        let x = left.left() + p::STEP_TEXT_X;
        label(
            ui,
            id.with(("step", i)),
            Pos2::new(x, y),
            title,
            FontRole::BodyStrong,
        );
        paragraph(
            ui,
            id.with(("step-body", i)),
            Rect::from_min_size(
                Pos2::new(x, y + p::STEP_BODY_Y),
                Vec2::new(left.right() - m::CARD_PADDING - x, p::STEP_BODY_HEIGHT),
            ),
            body,
        );
    }
    let snapshot = data.snapshot();
    let marks = snapshot.map_or(&[][..], |c| c.marks.as_slice());
    let marks_top = left.bottom() + theme::GAP;
    let marks_height = (p::MARKS_HEADER
        + p::MARKS_ROW * marks.len().max(p::MIN_MARK_ROWS) as f32
        + m::CARD_PADDING)
        .min((rect.bottom() - marks_top).max(p::MARKS_HEADER));
    let marks_rect = Rect::from_min_size(
        Pos2::new(left.left(), marks_top),
        Vec2::new(left.width(), marks_height),
    );
    panel(ui, marks_rect);
    label(
        ui,
        id.with("marks-title"),
        marks_rect.min + Vec2::splat(m::CARD_PADDING),
        "Marks in this capture",
        FontRole::SectionHeading,
    );
    let list = Rect::from_min_max(
        marks_rect.min + Vec2::new(m::CARD_PADDING, p::MARKS_HEADER),
        marks_rect.max - Vec2::splat(m::CARD_PADDING),
    );
    scope(ui, list, id.with("marks"), |ui| {
        if marks.is_empty() {
            ui.label(
                egui::RichText::new("No marks yet")
                    .font(FontRole::Hint.id())
                    .color(theme::MUTED),
            );
        } else {
            egui::ScrollArea::vertical()
                .id_salt(id.with("marks-scroll"))
                .show_rows(ui, p::MARKS_ROW, marks.len(), |ui, range| {
                    for i in range {
                        let (row, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), p::MARKS_ROW),
                            egui::Sense::hover(),
                        );
                        ui.painter().line_segment(
                            [row.left_top(), row.right_top()],
                            egui::Stroke::new(m::HAIRLINE, theme::LINE),
                        );
                        let count = w::galley(
                            ui,
                            &format!("{} reports", marks[i].report_indices.len()),
                            FontRole::Mono,
                            theme::FAINT,
                        );
                        w::elided_label(
                            ui,
                            id.with(("mark-label", i)),
                            Rect::from_min_max(
                                row.min,
                                Pos2::new(row.right() - count.size().x - m::CARD_GAP, row.bottom()),
                            ),
                            &marks[i].label,
                            FontRole::Body,
                            theme::MUTED,
                        );
                        w::accessible_galley(
                            ui,
                            id.with(("mark-count", i)),
                            Pos2::new(
                                row.right() - count.size().x,
                                row.center().y - count.size().y / 2.,
                            ),
                            count,
                            theme::FAINT,
                        );
                    }
                });
        }
    });
    let panel_rect = Rect::from_min_size(
        Pos2::new(left.right() + theme::GAP, top),
        Vec2::new(rect.right() - left.right() - theme::GAP, p::REPORTS_HEIGHT),
    );
    panel(ui, panel_rect);
    label(
        ui,
        id.with("reports-title"),
        panel_rect.min + Vec2::splat(m::CARD_PADDING),
        if active {
            "Live reports"
        } else {
            "Captured reports"
        },
        FontRole::SectionHeading,
    );
    let elapsed = data.control.elapsed_ms(data.now_ms) / p::MILLIS_PER_SECOND;
    let status = if stopping {
        "Stopping".into()
    } else if active {
        format!(
            "{} · {:02}:{:02}",
            if demo { "Sample" } else { "Capturing" },
            elapsed / p::SECONDS_PER_MINUTE,
            elapsed % p::SECONDS_PER_MINUTE
        )
    } else if data.document().is_some() {
        "Stopped".into()
    } else {
        "Ready".into()
    };
    let bw = w::galley(ui, &status, FontRole::Badge, theme::TEXT)
        .size()
        .x
        + m::BADGE_PAD_X * 2.;
    w::badge_at(
        ui,
        id.with("status"),
        Pos2::new(
            panel_rect.right() - m::CARD_PADDING - bw,
            panel_rect.top() + m::CARD_PADDING,
        ),
        &status,
        if active {
            w::BadgeKind::Danger
        } else {
            w::BadgeKind::Muted
        },
    );
    let log = Rect::from_min_size(
        panel_rect.min + Vec2::new(m::CARD_PADDING, p::LOG_Y),
        Vec2::new(panel_rect.width() - m::CARD_PADDING * 2., p::LOG_HEIGHT),
    );
    w::panel_at(ui, log, m::NUMBER_RADIUS, theme::CHROME);
    scope(ui, log.shrink(p::LOG_PAD), id.with("log"), |ui| {
        let reports = snapshot.map_or(&[][..], |c| c.reports.as_slice());
        if reports.is_empty() {
            ui.label(
                egui::RichText::new(if data.available {
                    "No reports yet"
                } else {
                    "Report capture is unavailable for this backend or device."
                })
                .font(FontRole::Hint.id())
                .color(theme::MUTED),
            );
        } else {
            egui::ScrollArea::both()
                .id_salt(id.with("log-scroll"))
                .show_rows(ui, p::LOG_ROW, reports.len(), |ui, range| {
                    for i in range {
                        let r = &reports[i];
                        let direction = match r.direction {
                            ReportDirection::ToDevice => ">",
                            ReportDirection::FromDevice => "<",
                        };
                        let bytes = r
                            .bytes
                            .iter()
                            .map(|b| format!("{b:02x}"))
                            .collect::<Vec<_>>()
                            .join(" ");
                        let galley = w::galley(
                            ui,
                            &format!("{direction} {bytes}"),
                            FontRole::Mono,
                            theme::MUTED,
                        );
                        let (row, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width().max(galley.size().x), p::LOG_ROW),
                            egui::Sense::hover(),
                        );
                        w::accessible_galley(
                            ui,
                            id.with(("report", i)),
                            Pos2::new(row.left(), row.center().y - galley.size().y / 2.),
                            galley,
                            theme::MUTED,
                        )
                        .on_hover_text(format!("{} ms", r.at_ms));
                    }
                });
        }
    });
    label(
        ui,
        id.with("next-label"),
        panel_rect.min + Vec2::new(m::CARD_PADDING, p::NEXT_LABEL_Y),
        "What are you changing next?",
        FontRole::Hint,
    );
    let mark_width = w::button_width(ui, "Mark now");
    let mark_rect = Rect::from_min_size(
        Pos2::new(
            panel_rect.right() - m::CARD_PADDING - mark_width,
            panel_rect.top() + p::NEXT_INPUT_Y,
        ),
        Vec2::new(mark_width, theme::CONTROL_HEIGHT),
    );
    let input_rect = Rect::from_min_max(
        Pos2::new(panel_rect.left() + m::CARD_PADDING, mark_rect.top()),
        Pos2::new(mark_rect.left() - m::CARD_GAP, mark_rect.bottom()),
    );
    scope(ui, input_rect, id.with("input-area"), |ui| {
        ui.add_enabled(
            data.interactive && active && !stopping,
            egui::TextEdit::singleline(&mut state.next_change)
                .id(id.with("next-change"))
                .font(FontRole::Body.id())
                .desired_width(input_rect.width())
                .char_limit(razinux_core::capture::MAX_MARK_LABEL),
        )
        .widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::TextInput,
                data.interactive && active && !stopping,
                "What are you changing next?",
            )
        });
    });
    if w::button(
        ui,
        id.with("mark"),
        mark_rect,
        "Mark now",
        w::ButtonKind::Normal,
        data.interactive && active && !stopping && !state.next_change.trim().is_empty(),
    )
    .clicked()
    {
        actions.push(Action::Mark);
    }
    let reports = snapshot.map_or(0, |c| c.reports.len());
    hint(
        ui,
        id.with("counts"),
        panel_rect.min + Vec2::new(m::CARD_PADDING, p::COUNTS_Y),
        &format!("{reports} reports · {} marks", marks.len()),
    );
    if data.snapshot().is_some()
        && let Some(error) = &data.control.error
    {
        paragraph(
            ui,
            id.with("source-error"),
            Rect::from_min_size(
                Pos2::new(panel_rect.left(), panel_rect.bottom() + theme::GAP),
                Vec2::new(panel_rect.width(), p::ERROR_HEIGHT),
            ),
            error,
        );
    }
    if state.dialog.is_none()
        && let Some(error) = &state.error
    {
        paragraph(
            ui,
            id.with("file-error"),
            Rect::from_min_size(
                Pos2::new(rect.left(), marks_rect.bottom() + theme::GAP),
                Vec2::new(left.width(), p::ERROR_HEIGHT),
            ),
            error,
        );
    }
    dialogs::show(ui, data, state, &mut actions);
    actions
}
