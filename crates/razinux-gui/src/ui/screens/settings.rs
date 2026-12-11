//! Desktop preferences and backend diagnostics. No privileged operations live here.
use super::common::*;
use crate::{
    capture_control::CaptureControl,
    preferences::UiPreferences,
    ui::{
        theme::{self, FontRole, metrics as m, settings as p},
        widgets as w,
    },
};
use eframe::egui::{self, Id, Pos2, Rect, Ui, Vec2};
use razinux_core::{
    backend::*,
    capture::CaptureOrigin,
    device::{Device, DeviceId},
    workspace::{ReportDirection, Workspace},
};
#[derive(Default)]
pub struct PageState {
    pub capture_device: Option<DeviceId>,
}
pub enum Action {
    Accent(theme::Accent),
    LoginStartup(bool),
    SystemTray(bool),
    AppSwitch(bool),
    RestartResident,
    CheckAgain,
    Fix,
    StartCapture(DeviceId),
    ExportCapture,
}
pub struct Data<'a> {
    pub preferences: &'a UiPreferences,
    pub login_startup: Result<bool, &'a str>,
    pub tray_description: Option<&'a str>,
    pub workspace: &'a Workspace,
    pub setup: Option<&'a Result<SetupReport, BackendError>>,
    pub devices: &'a [Device],
    pub capture_available: &'a [DeviceId],
    pub capture: &'a CaptureControl,
    pub demonstration: bool,
    pub interactive: bool,
    pub restart_available: bool,
}
fn row(ui: &Ui, rect: Rect, id: Id, text: &str) {
    ui.painter().line_segment(
        [rect.left_top(), rect.right_top()],
        egui::Stroke::new(m::HAIRLINE, theme::LINE),
    );
    w::label_at(
        ui,
        id,
        Pos2::new(rect.left(), rect.center().y - FontRole::Body.size() / 2.),
        text,
        FontRole::Body,
        theme::MUTED,
    );
}
fn toggle(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    label: &str,
    value: &mut bool,
    enabled: bool,
    description: &str,
) -> bool {
    let control = Rect::from_center_size(
        Pos2::new(rect.right() - m::TOGGLE_WIDTH / 2., rect.center().y),
        Vec2::new(m::TOGGLE_WIDTH, theme::CONTROL_HEIGHT),
    );
    scope(ui, control, id.with("area"), |ui| {
        let response = ui
            .add_enabled_ui(enabled, |ui| w::compact_toggle(ui, id, label, value))
            .inner;
        w::describe(ui, &response, description);
        response.on_hover_text(description).changed()
    })
}
fn status(data: &Data<'_>, kind: SetupKind) -> Option<CheckState> {
    data.setup
        .and_then(|r| r.as_ref().ok())
        .and_then(|r| r.checks.iter().find(|c| c.kind == kind))
        .map(|c| c.state)
}
fn badge(ui: &mut Ui, id: Id, row: Rect, text: &str, kind: w::BadgeKind, right_gap: f32) {
    let width = w::galley(ui, text, FontRole::Badge, theme::TEXT).size().x + m::BADGE_PAD_X * 2.;
    w::badge_at(
        ui,
        id,
        Pos2::new(
            row.right() - right_gap - width,
            row.center().y - m::BADGE_HEIGHT / 2.,
        ),
        text,
        kind,
    );
}
pub fn show(ui: &mut Ui, content: Rect, data: &Data<'_>, state: &mut PageState) -> Vec<Action> {
    let mut actions = vec![];
    let id = Id::unique("settings");
    let rect = Rect::from_min_max(
        content.min + Vec2::new(m::FULL_PAGE_PAD_X, m::PAGE_PAD_Y),
        content.max - Vec2::new(m::FULL_PAGE_PAD_X, m::PAGE_PAD_Y),
    );
    header(
        ui,
        rect,
        id,
        "Settings",
        "App behaviour, the background service and tools for mapping new devices.",
        false,
    );
    let left_width = (rect.width() - theme::GAP) * p::LEFT_FRACTION;
    let general = Rect::from_min_size(
        rect.min + Vec2::new(p::ZERO, p::BODY_Y),
        Vec2::new(left_width, p::GENERAL_HEIGHT),
    );
    general::show(ui, general, id, data, &mut actions);
    let daemon = Rect::from_min_size(
        Pos2::new(general.left(), general.bottom() + theme::GAP),
        Vec2::new(left_width, p::DAEMON_HEIGHT),
    );
    diagnostics::show(ui, daemon, id, data, &mut actions);
    let capture = Rect::from_min_size(
        Pos2::new(general.right() + theme::GAP, general.top()),
        Vec2::new(
            rect.right() - general.right() - theme::GAP,
            p::CAPTURE_HEIGHT,
        ),
    );
    capture::show(ui, capture, id, data, state, &mut actions);
    actions
}

mod capture;
mod diagnostics;
mod general;
