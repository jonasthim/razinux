use super::DesktopApp;
use crate::ui::{
    overlays::{self, DockAction},
    screens::home::native::escaped,
    state::NoticeKind,
};
use eframe::egui::{Rect, Ui};
use razinux_core::{inventory::UsbConnectionId, ipc::PowerApplyOutcome};

impl DesktopApp {
    pub(super) fn poll_native_power_apply(&mut self, current: Option<UsbConnectionId>) {
        let Some(outcome) = self.native_reads.power.poll_apply(current) else {
            return;
        };
        let (kind, title, detail) = match outcome {
            PowerApplyOutcome::Verified { .. } => (
                NoticeKind::Success,
                "Power setting applied",
                "Device readback confirmed the change.".into(),
            ),
            PowerApplyOutcome::BeforeWrite { message } => (
                NoticeKind::Failure,
                "Could not apply power setting",
                escaped(&message),
            ),
            PowerApplyOutcome::BaselineChanged {} => (
                NoticeKind::Failure,
                "Stored power setting changed",
                "Refresh power settings before editing again.".into(),
            ),
            PowerApplyOutcome::Unconfirmed { .. } => (
                NoticeKind::Failure,
                "Power setting change unconfirmed",
                "Refresh power settings before editing again.".into(),
            ),
        };
        self.notices.push(
            kind,
            title.into(),
            detail,
            self.started.elapsed().as_millis() as u64,
        );
    }

    pub(super) fn native_power_dock(&mut self, ui: &Ui, content: Rect, id: UsbConnectionId) {
        let Some(applying) = self.native_reads.power.dock(id) else {
            return;
        };
        match overlays::device_apply_dock(ui, content, applying) {
            Some(DockAction::Discard) => self.native_reads.power.discard_edit(),
            Some(DockAction::Apply) => {
                if !self.native_reads.dpi.pending()
                    && !self.native_reads.dpi.draft_active()
                    && let Some(config) = &self.native_service
                {
                    self.native_reads.power.apply_edit(id, config);
                }
            }
            _ => {}
        }
    }
}
