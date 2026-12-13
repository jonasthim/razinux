use super::{DesktopApp, workspace_actions::AfterCommit};
use crate::ui::{
    overlays::{self, DockAction},
    screens::home::native::escaped,
    state::{DockState, NoticeKind},
};
use eframe::egui::{Rect, Ui};
use razinux_core::{
    inventory::UsbConnectionId,
    ipc::{SideButtonApplyDraft, SideButtonApplyOutcome},
    workspace::{SavedProfile, WorkspaceEdit},
};

pub(super) struct SavedKeyApply {
    connection: UsbConnectionId,
    draft: SideButtonApplyDraft,
}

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
            .values()
            .any(|mouse| mouse.target.is_some())
            .then_some(profile)
    }

    pub(super) fn poll_native_side_button_apply(&mut self, current: Option<UsbConnectionId>) {
        if self.native_buttons.checking_plate()
            && self
                .saved_side_button_apply
                .as_ref()
                .is_some_and(|saved| current == Some(saved.connection))
        {
            return;
        }
        if let Some(saved) = self.saved_side_button_apply.take() {
            let applying = current == Some(saved.connection)
                && self.native_service.as_ref().is_some_and(|config| {
                    self.native_buttons
                        .apply_edit(saved.connection, config, Some(saved.draft))
                });
            let detail = if applying {
                "Checking device readback."
            } else {
                "The draft or connection changed before Apply. Read assignments before trying again."
            };
            self.notices.push(
                if applying {
                    NoticeKind::Information
                } else {
                    NoticeKind::Failure
                },
                "Assignment saved to profile".into(),
                detail.into(),
                self.started.elapsed().as_millis() as u64,
            );
        }
        let Some((outcome, saved)) = self
            .native_buttons
            .poll_apply(current, self.native_service.as_ref())
        else {
            return;
        };
        let (kind, title, detail) = match outcome {
            SideButtonApplyOutcome::Verified { .. } => (
                NoticeKind::Success,
                if saved {
                    "Assignment saved and applied"
                } else {
                    "Assignment applied"
                },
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
        let detail = if saved && kind == NoticeKind::Failure {
            format!("The assignment is saved in the profile. {detail}")
        } else {
            detail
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
        if self.workspace_busy()
            || self.saved_side_button_apply.is_some()
            || (!applying && !self.native_buttons.edit_available())
        {
            return;
        }
        let save = self.saved_button_profile().and_then(|profile| {
            let (target, binding, draft) = self.native_buttons.draft_profile_key(id, profile)?;
            Some((
                WorkspaceEdit::SaveBoundNagaKey {
                    profile: profile.id,
                    target,
                    binding,
                },
                SavedKeyApply {
                    connection: id,
                    draft,
                },
            ))
        });
        let action = if save.is_some() && !applying {
            overlays::dock(
                ui,
                content,
                DockState::Unsaved {
                    changes: 1,
                    can_apply: true,
                },
                "",
            )
        } else {
            overlays::device_apply_dock(ui, content, applying)
        };
        match action {
            Some(DockAction::Discard) => self.native_buttons.discard_edit(),
            Some(DockAction::Apply) => {
                if let Some(config) = &self.native_service {
                    self.native_buttons.apply_edit(id, config, None);
                }
            }
            Some(DockAction::Save) => {
                if let Some((edit, apply)) = save {
                    let mut next = self.workspace.clone();
                    let result = next.edit(edit).map_err(Into::into).and_then(|result| {
                        self.begin_commit(next, AfterCommit::SideButtonSave(apply), result)
                    });
                    if let Err(error) = result {
                        self.workspace_failure("Could not save assignment", &error.to_string());
                    }
                }
            }
            _ => {}
        }
    }
}
