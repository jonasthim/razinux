use super::DesktopApp;
use crate::ui::{
    overlays::{self, DockAction},
    screens::home::native::escaped,
    state::NoticeKind,
};
use eframe::egui::{Context, Rect, Ui};
use razinux_core::{inventory::UsbConnectionId, ipc::ViperButtonApplyOutcome as Outcome};
use std::time::Duration;

impl DesktopApp {
    pub(super) fn poll_viper_button_apply(
        &mut self,
        current: Option<UsbConnectionId>,
        ctx: &Context,
    ) {
        let outcome = self.native_reads.buttons.viper.poll_apply(current);
        if self.native_reads.buttons.viper.applying() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        let Some(outcome) = outcome else { return };
        let (kind, title, detail) = match outcome {
            Outcome::Verified { .. } => (
                NoticeKind::Success,
                "Button assignment applied",
                "Device readback confirmed the change.".into(),
            ),
            Outcome::BeforeWrite { message } => (
                NoticeKind::Failure,
                "Could not apply button assignment",
                escaped(&message),
            ),
            Outcome::BaselineChanged {} => (
                NoticeKind::Failure,
                "Stored button assignment changed",
                "Refresh assignments before editing again.".into(),
            ),
            Outcome::Unconfirmed { .. } => (
                NoticeKind::Failure,
                "Button assignment change unconfirmed",
                "Refresh assignments before editing again.".into(),
            ),
        };
        self.notices.push(
            kind,
            title.into(),
            detail,
            self.started.elapsed().as_millis() as u64,
        );
    }

    pub(super) fn viper_button_dock(&mut self, ui: &Ui, bounds: Rect, id: UsbConnectionId) {
        let buttons = &mut self.native_reads.buttons.viper;
        let Some(applying) = buttons.dock(id) else {
            return;
        };
        match overlays::device_apply_dock(ui, bounds, applying) {
            Some(DockAction::Discard) => buttons.discard(),
            Some(DockAction::Apply) => {
                if let Some(config) = &self.native_service {
                    buttons.start_apply(id, config);
                }
            }
            _ => {}
        }
    }
}
