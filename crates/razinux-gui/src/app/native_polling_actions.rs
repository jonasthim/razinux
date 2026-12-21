use super::DesktopApp;
use crate::ui::{
    overlays::{self, DockAction},
    screens::home::native::escaped,
    state::NoticeKind,
};
use eframe::egui::{Context, Rect, Ui};
use razinux_core::{inventory::UsbConnectionId, ipc::PollingApplyOutcome};
use std::time::Duration;

impl DesktopApp {
    pub(super) fn poll_native_polling_apply(&mut self, context: &Context) {
        if self.native_reads.dpi.polling_applying() {
            context.request_repaint_after(Duration::from_millis(100));
        }
        let Some(outcome) = self.native_reads.dpi.poll_polling_apply() else {
            return;
        };
        let (kind, title, detail) = match outcome {
            PollingApplyOutcome::Verified { rate } => (
                NoticeKind::Success,
                "Polling rate applied",
                format!("Device readback confirmed {} Hz.", rate.hertz()),
            ),
            PollingApplyOutcome::BeforeWrite { message } => (
                NoticeKind::Failure,
                "Could not apply polling rate",
                escaped(&message),
            ),
            PollingApplyOutcome::BaselineChanged {} => (
                NoticeKind::Failure,
                "Polling rate changed",
                "Read the current polling rate before editing again.".into(),
            ),
            PollingApplyOutcome::Unconfirmed { .. } => (
                NoticeKind::Failure,
                "Polling rate unconfirmed",
                "Read the current polling rate before editing again.".into(),
            ),
        };
        self.notices.push(
            kind,
            title.into(),
            detail,
            self.started.elapsed().as_millis() as u64,
        );
    }

    pub(super) fn native_polling_dock(&mut self, ui: &Ui, content: Rect, handle: UsbConnectionId) {
        if self.native_reads.dpi.selected() != Some(handle)
            || self.native_reads.dpi.polling_edit().is_none()
        {
            return;
        }
        match overlays::device_apply_dock(ui, content, self.native_reads.dpi.polling_applying()) {
            Some(DockAction::Discard) => self.native_reads.dpi.discard_polling_edit(),
            Some(DockAction::Apply) => {
                if let Some(config) = &self.native_service
                    && let Err(error) = self.native_reads.dpi.apply_polling_edit(handle, config)
                {
                    self.notices.push(
                        NoticeKind::Failure,
                        "Could not apply polling rate".into(),
                        escaped(&error),
                        self.started.elapsed().as_millis() as u64,
                    );
                }
            }
            _ => {}
        }
    }
}
