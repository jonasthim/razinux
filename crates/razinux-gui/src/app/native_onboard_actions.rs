use super::DesktopApp;
use crate::ui::{
    overlays::{self, DockAction},
    screens::home::{HomeAction, native::escaped},
    state::{NoticeKind, Route},
};
use eframe::egui::{Context, Rect, Ui};
use razinux_core::{inventory::UsbConnectionId, ipc::OnboardApplyOutcome};
use std::time::Duration;

impl DesktopApp {
    pub(super) fn poll_native_onboard_selection(
        &mut self,
        current: Option<UsbConnectionId>,
        context: &Context,
    ) {
        self.native_onboard_selection
            .update_scope(current, self.native_service.as_ref());
        if self.native_onboard_selection.pending() {
            context.request_repaint_after(Duration::from_millis(100));
        }
        let Some((handle, outcome)) = self.native_onboard_selection.poll() else {
            return;
        };
        if current == Some(handle) {
            self.native_reads.onboard.clear();
        }
        let (kind, title, detail) = match outcome {
            OnboardApplyOutcome::Verified { active_id } => {
                if self.route == Route::NativeDevice(handle) && current == Some(handle) {
                    self.home_action(HomeAction::ReadOnboard(handle));
                }
                (
                    NoticeKind::Success,
                    "On-board profile selected",
                    format!("Device readback confirmed active profile ID {active_id}."),
                )
            }
            OnboardApplyOutcome::BaselineChanged {} => (
                NoticeKind::Failure,
                "On-board profile changed",
                "Read the on-board slots again before selecting a profile.".into(),
            ),
            OnboardApplyOutcome::BeforeWrite { message } => (
                NoticeKind::Failure,
                "Could not select on-board profile",
                escaped(&message),
            ),
            OnboardApplyOutcome::Unconfirmed { .. } => (
                NoticeKind::Failure,
                "On-board profile unconfirmed",
                "Read the on-board slots again before selecting a profile.".into(),
            ),
        };
        self.notices.push(
            kind,
            title.into(),
            detail,
            self.started.elapsed().as_millis() as u64,
        );
    }

    pub(super) fn native_onboard_dock(&mut self, ui: &Ui, content: Rect, handle: UsbConnectionId) {
        if self.native_onboard_selection.draft(handle).is_none() {
            return;
        }
        match overlays::device_apply_dock(ui, content, self.native_onboard_selection.applying()) {
            Some(DockAction::Discard) => self.native_onboard_selection.discard(),
            Some(DockAction::Apply) => {
                if let Some(config) = &self.native_service
                    && let Some(Ok(observation)) = self.native_reads.onboard.result(handle)
                {
                    self.native_onboard_selection
                        .apply(handle, observation, config);
                }
            }
            _ => {}
        }
    }
}
