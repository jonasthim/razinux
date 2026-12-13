use super::DesktopApp;
use crate::ui::{
    overlays::{self, DockAction},
    screens::home::native::escaped,
    state::NoticeKind,
};
use eframe::egui::{Rect, Ui};
use razinux_core::{
    inventory::UsbConnectionId, ipc::SideButtonApplyOutcome, workspace::SavedProfile,
};

impl DesktopApp {
    pub(super) fn saved_button_profile(&self) -> Option<&SavedProfile> {
        self.saved_workspace_generation()?;
        let profile = self
            .workspace
            .profiles
            .iter()
            .find(|profile| self.workspace.active_profile == Some(profile.id))?;
        profile
            .imported_naga
            .iter()
            .any(|(id, mouse)| {
                mouse.target.is_some()
                    && profile.mouse_keys.get(id).is_some_and(|bindings| {
                        bindings.iter().any(|binding| binding.modifiers.is_empty())
                    })
            })
            .then_some(profile)
    }

    pub(super) fn poll_native_side_button_apply(&mut self, current: Option<UsbConnectionId>) {
        let Some(outcome) = self
            .native_buttons
            .poll_apply(current, self.native_service.as_ref())
        else {
            return;
        };
        let (kind, title, detail) = match outcome {
            SideButtonApplyOutcome::Verified { .. } => (
                NoticeKind::Success,
                "Assignment applied",
                "Device readback confirmed the change.".into(),
            ),
            SideButtonApplyOutcome::BeforeWrite { message } => (
                NoticeKind::Failure,
                "Could not apply assignment",
                escaped(&message),
            ),
            SideButtonApplyOutcome::BaselineChanged {} => (
                NoticeKind::Failure,
                "Stored assignment changed",
                "Read assignments before editing again.".into(),
            ),
            SideButtonApplyOutcome::Unconfirmed { .. } => (
                NoticeKind::Failure,
                "Assignment change unconfirmed",
                "Read assignments before editing again.".into(),
            ),
        };
        self.notices.push(
            kind,
            title.into(),
            detail,
            self.started.elapsed().as_millis() as u64,
        );
    }

    pub(super) fn native_side_button_dock(&mut self, ui: &Ui, content: Rect, id: UsbConnectionId) {
        let Some(applying) = self.native_buttons.dock(id) else {
            return;
        };
        if !applying && !self.native_buttons.edit_available() {
            return;
        }
        match overlays::device_apply_dock(ui, content, applying) {
            Some(DockAction::Discard) => self.native_buttons.discard_edit(),
            Some(DockAction::Apply) => {
                if let Some(config) = &self.native_service {
                    self.native_buttons.apply_edit(id, config);
                }
            }
            _ => {}
        }
    }
}
