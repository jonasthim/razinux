use super::DesktopApp;
use crate::ui::{
    overlays::{self, DockAction},
    screens::home::native::escaped,
    state::NoticeKind,
};
use eframe::egui::{Context, Rect, Ui};
use razinux_core::{inventory::UsbConnectionId, ipc::DpiApplyOutcome};
use std::time::Duration;

impl DesktopApp {
    pub(super) fn poll_native_dpi_apply(&mut self, context: &Context) {
        if self.native_reads.dpi.applying() {
            context.request_repaint_after(Duration::from_millis(100));
        }
        if let Some(outcome) = self.native_reads.dpi.poll_apply() {
            let (kind, title, detail) = match outcome {
                DpiApplyOutcome::Verified { .. } => (
                    NoticeKind::Success,
                    "Sensitivity applied",
                    "Device readback confirmed the sensitivity change.".into(),
                ),
                DpiApplyOutcome::BeforeWrite { message } => (
                    NoticeKind::Failure,
                    "Could not apply sensitivity",
                    escaped(&message),
                ),
                DpiApplyOutcome::BaselineChanged {} => (
                    NoticeKind::Failure,
                    "Sensitivity stages changed",
                    "Read the current stages before editing again.".into(),
                ),
                DpiApplyOutcome::Unconfirmed { .. } => (
                    NoticeKind::Failure,
                    "Sensitivity edit unconfirmed",
                    "Read the current stages before editing again.".into(),
                ),
            };
            self.notices.push(
                kind,
                title.into(),
                detail,
                self.started.elapsed().as_millis() as u64,
            );
        }
    }

    pub(super) fn native_dpi_dock(&mut self, ui: &Ui, content: Rect, handle: UsbConnectionId) {
        if self.native_reads.dpi.selected() != Some(handle)
            || !self.native_reads.dpi.sensitivity_draft_active()
        {
            return;
        }
        match overlays::device_apply_dock(ui, content, self.native_reads.dpi.applying()) {
            Some(DockAction::Discard) => self.native_reads.dpi.discard_edit(),
            Some(DockAction::Apply) => {
                if let Some(config) = &self.native_service
                    && let Err(error) = self.native_reads.dpi.apply_edit(handle, config)
                {
                    self.notices.push(
                        NoticeKind::Failure,
                        "Could not apply sensitivity".into(),
                        escaped(&error),
                        self.started.elapsed().as_millis() as u64,
                    );
                }
            }
            _ => {}
        }
    }
}
