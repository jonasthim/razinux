use super::DesktopApp;
use crate::{
    native_lighting::LightingDock,
    ui::{
        overlays::{self, DockAction},
        screens::home::native::escaped,
        state::NoticeKind,
    },
};
use eframe::egui::{Context, Rect, Ui};
use razinux_core::{
    inventory::{UsbConnection, UsbConnectionId},
    ipc::{LightingApplyOutcome, LightingPreviewOutcome, PreviewStep},
};
use std::time::Duration;

impl DesktopApp {
    pub(super) fn poll_native_lighting_preview(&mut self, current: Option<UsbConnectionId>) {
        let Some(outcome) = self
            .native_lighting
            .poll_preview(current, self.native_service.as_ref())
        else {
            return;
        };
        let (title, detail) = match outcome {
            LightingPreviewOutcome::Attempted {
                stream,
                reset: PreviewStep::Completed {},
                restored: PreviewStep::Completed {},
            } => match stream {
                PreviewStep::Completed {} | PreviewStep::Stopped {} => return,
                PreviewStep::Failed { message } => ("Could not preview colour", escaped(&message)),
            },
            LightingPreviewOutcome::StoppedBeforeWrite {} => return,
            LightingPreviewOutcome::BeforeWrite { message } => {
                ("Could not preview colour", escaped(&message))
            }
            LightingPreviewOutcome::Unconfirmed { .. }
            | LightingPreviewOutcome::Attempted { .. } => (
                "Lighting preview unconfirmed",
                "Read the current brightness before editing again.".into(),
            ),
        };
        self.notices.push(
            NoticeKind::Failure,
            title.into(),
            detail,
            self.started.elapsed().as_millis() as u64,
        );
    }

    pub(super) fn poll_native_lighting_apply(&mut self, context: &Context) {
        if self.native_lighting.applying() {
            context.request_repaint_after(Duration::from_millis(100));
        }
        let Some((outcome, restored)) = self.native_lighting.poll_apply() else {
            return;
        };
        let (kind, title, detail) = match outcome {
            LightingApplyOutcome::Verified { .. } => (
                NoticeKind::Success,
                if restored {
                    "Brightness restored"
                } else {
                    "Brightness applied"
                },
                if restored {
                    "Device readback confirmed the original brightness."
                } else {
                    "Device readback confirmed the brightness change."
                }
                .into(),
            ),
            LightingApplyOutcome::BeforeWrite { message } => (
                NoticeKind::Failure,
                "Could not apply brightness",
                escaped(&message),
            ),
            LightingApplyOutcome::BaselineChanged {} => (
                NoticeKind::Failure,
                "Stored brightness changed",
                "Read the current brightness before editing again.".into(),
            ),
            LightingApplyOutcome::Unconfirmed { .. } => (
                NoticeKind::Failure,
                "Brightness change unconfirmed",
                "Read the current brightness before editing again.".into(),
            ),
        };
        self.notices.push(
            kind,
            title.into(),
            detail,
            self.started.elapsed().as_millis() as u64,
        );
    }

    pub(super) fn native_lighting_dock(
        &mut self,
        ui: &Ui,
        content: Rect,
        connection: &UsbConnection,
    ) {
        let Some(model) = connection.lighting_apply_target() else {
            return;
        };
        let handle = connection.handle;
        let Some(phase) = self.native_lighting.dock(handle, model) else {
            return;
        };
        #[cfg(feature = "naga-wired-brightness-trial")]
        if matches!(phase, LightingDock::Applied)
            && (self.native_lighting.wheel_trial.has_draft()
                || self.native_lighting.wheel_trial.applying())
        {
            return;
        }
        let action = match phase {
            LightingDock::Draft => overlays::device_apply_dock(ui, content, false),
            LightingDock::Applying => overlays::device_apply_dock(ui, content, true),
            LightingDock::Applied => overlays::lighting_restore_dock(ui, content, false),
            LightingDock::Restoring => overlays::lighting_restore_dock(ui, content, true),
        };
        match action {
            Some(DockAction::Discard) => self.native_lighting.discard_draft(handle),
            Some(DockAction::Apply) => {
                if let Some(config) = &self.native_service
                    && let Err(error) = self
                        .native_lighting
                        .apply_edit(handle, config, phase, model)
                {
                    self.notices.push(
                        NoticeKind::Failure,
                        "Could not apply brightness".into(),
                        escaped(&error),
                        self.started.elapsed().as_millis() as u64,
                    );
                }
            }
            _ => {}
        }
    }
}
