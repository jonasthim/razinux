use super::{DesktopApp, workspace_actions::AfterCommit};
use crate::{
    native_buttons::{ApplyOrigin, ButtonDock},
    ui::{
        overlays::{self, DockAction},
        screens::home::native::escaped,
        state::{DockState, NoticeKind},
    },
};
use eframe::egui::{Rect, Ui};
use razinux_core::{
    inventory::UsbConnectionId,
    ipc::{SideButtonApplyDraft, SideButtonApplyOutcome},
    workspace::{SavedProfile, WorkspaceEdit},
};

pub(super) struct SavedKeyCommit {
    connection: UsbConnectionId,
    draft: SideButtonApplyDraft,
    already_applied: bool,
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
            .imported_mice
            .values()
            .any(|mouse| mouse.target.is_some())
            .then_some(profile)
    }

    pub(super) fn poll_native_side_button_apply(&mut self, current: Option<UsbConnectionId>) {
        if self.native_reads.buttons.checking_plate()
            && self
                .saved_side_button_commit
                .as_ref()
                .is_some_and(|saved| !saved.already_applied && current == Some(saved.connection))
        {
            return;
        }
        if let Some(saved) = self.saved_side_button_commit.take() {
            let (kind, detail) = if saved.already_applied {
                self.native_reads
                    .buttons
                    .acknowledge_trial(saved.connection, saved.draft);
                (NoticeKind::Success, "Saved the verified assignment.")
            } else if current == Some(saved.connection)
                && self.native_service.as_ref().is_some_and(|config| {
                    self.native_reads.buttons.apply_edit(
                        saved.connection,
                        config,
                        ApplyOrigin::Saved(saved.draft),
                    )
                })
            {
                (NoticeKind::Information, "Checking device readback.")
            } else {
                (
                    NoticeKind::Failure,
                    "The draft or connection changed before Apply. Refresh assignments before trying again.",
                )
            };
            self.notices.push(
                kind,
                "Assignment saved to profile".into(),
                detail.into(),
                self.started.elapsed().as_millis() as u64,
            );
        }
        let Some((outcome, origin)) = self
            .native_reads
            .buttons
            .poll_apply(current, self.native_service.as_ref())
        else {
            return;
        };
        let (kind, title, detail) = match outcome {
            SideButtonApplyOutcome::Verified { .. } => (
                NoticeKind::Success,
                match origin {
                    ApplyOrigin::Saved(_) => "Assignment saved and applied",
                    ApplyOrigin::Discard => "Previous assignment restored",
                    ApplyOrigin::Trial(_) => "Assignment applied",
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
                "Refresh assignments before editing again.".into(),
            ),
            SideButtonApplyOutcome::Unconfirmed { .. } => (
                NoticeKind::Failure,
                "Assignment change unconfirmed",
                "Refresh assignments before editing again.".into(),
            ),
        };
        let (title, detail) = match origin {
            ApplyOrigin::Saved(_) if kind == NoticeKind::Failure => (
                title,
                format!("The assignment is saved in the profile. {detail}"),
            ),
            ApplyOrigin::Discard if kind == NoticeKind::Failure => {
                ("Could not restore assignment", detail)
            }
            _ => (title, detail),
        };
        self.notices.push(
            kind,
            title.into(),
            detail,
            self.started.elapsed().as_millis() as u64,
        );
    }

    pub(super) fn native_side_button_dock(&mut self, ui: &Ui, content: Rect, id: UsbConnectionId) {
        let Some(dock) = self.native_reads.buttons.dock(id) else {
            return;
        };
        if self.workspace_busy()
            || self.saved_side_button_commit.is_some()
            || (dock != ButtonDock::Applying && !self.native_reads.buttons.edit_available())
        {
            return;
        }
        let save = self.saved_button_profile().and_then(|profile| {
            let (target, binding, draft) = self.native_reads.buttons.profile_key(id, profile)?;
            Some((
                profile.id,
                WorkspaceEdit::SaveBoundNagaKey {
                    profile: profile.id,
                    target,
                    binding,
                },
                SavedKeyCommit {
                    connection: id,
                    draft,
                    already_applied: matches!(dock, ButtonDock::Trial(_)),
                },
            ))
        });
        let action = match dock {
            ButtonDock::Trial(Some(profile)) => {
                let name = self
                    .workspace
                    .profiles
                    .iter()
                    .find(|saved| saved.id == profile)
                    .map_or("profile", |saved| saved.name.as_str());
                overlays::dock_with_save(
                    ui,
                    content,
                    DockState::AppliedNotSaved,
                    name,
                    save.is_some(),
                )
            }
            ButtonDock::Trial(None) => overlays::assignment_restore_dock(ui, content),
            ButtonDock::Draft if save.is_some() => overlays::dock(
                ui,
                content,
                DockState::Unsaved {
                    changes: 1,
                    can_apply: true,
                },
                "",
            ),
            _ => overlays::device_apply_dock(ui, content, dock == ButtonDock::Applying),
        };
        match action {
            Some(DockAction::Discard) if matches!(dock, ButtonDock::Trial(_)) => {
                if let Some(config) = &self.native_service {
                    self.native_reads
                        .buttons
                        .apply_edit(id, config, ApplyOrigin::Discard);
                }
            }
            Some(DockAction::Discard) => self.native_reads.buttons.discard_edit(),
            Some(DockAction::Apply) => {
                if let Some(config) = &self.native_service {
                    let profile = save.map(|(profile, _, _)| profile).or_else(|| {
                        if self.native_reads.buttons.pending_key_identity(id) {
                            self.saved_button_profile().map(|profile| profile.id)
                        } else {
                            None
                        }
                    });
                    self.native_reads
                        .buttons
                        .apply_edit(id, config, ApplyOrigin::Trial(profile));
                }
            }
            Some(DockAction::Save) => {
                if let Some((_, edit, apply)) = save {
                    let mut next = self.workspace.clone();
                    let result = next.edit(edit).map_err(Into::into).and_then(|result| {
                        self.guard_replaced_drafts(&next)?;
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
