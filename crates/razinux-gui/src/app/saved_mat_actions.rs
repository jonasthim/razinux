use super::{DesktopApp, workspace_actions::AfterCommit};
use crate::ui::{
    chrome,
    overlays::{self, DockAction},
    screens::{common, lighting},
    state::{DockState, Route},
};
use eframe::egui::{Id, Rect, Ui};
use razinux_core::{
    ProfileId,
    device::DeviceId,
    workspace::{ImportedMatProfile, Workspace, WorkspaceEdit},
};

pub(super) struct Draft {
    base: ImportedMatProfile,
    edited: ImportedMatProfile,
    effects: lighting::SavedEffectControls,
}

impl Draft {
    fn new(mat: &ImportedMatProfile) -> Self {
        Self {
            base: mat.clone(),
            edited: mat.clone(),
            effects: Default::default(),
        }
    }

    pub(super) fn dirty(&self) -> bool {
        self.base != self.edited
    }
}

pub(super) fn saved_mat(
    workspace: &Workspace,
    profile: ProfileId,
    device: DeviceId,
) -> Option<&ImportedMatProfile> {
    workspace
        .profiles
        .iter()
        .find(|saved| saved.id == profile)?
        .imported_mats
        .get(&device)
}

impl DesktopApp {
    pub(super) fn saved_mat_side(&mut self, ui: &mut Ui, window: Rect) -> bool {
        let Route::SavedMatLighting(profile, device) = self.route else {
            return false;
        };
        let Some(profile) = self
            .workspace
            .profiles
            .iter()
            .find(|saved| saved.id == profile)
        else {
            return false;
        };
        let Some(mat) = profile.imported_mats.get(&device) else {
            return false;
        };
        if let Some(route) = chrome::saved_mat_side(ui, window, profile, device, mat.model) {
            self.navigate(route);
        }
        true
    }

    pub(super) fn show_saved_mat_lighting(
        &mut self,
        ui: &mut Ui,
        content: Rect,
        profile: ProfileId,
        device: DeviceId,
    ) {
        let id = Id::unique(("saved-mat-lighting", profile, device));
        let Some(mat) = saved_mat(&self.workspace, profile, device) else {
            common::not_mapped_card(
                ui,
                common::body_rect(content),
                id,
                "Saved settings unavailable",
            );
            return;
        };
        let interactive = !self.workspace_busy() && !self.search_open;
        let draft = self
            .saved_mat_lighting
            .entry((profile, device))
            .or_insert_with(|| Draft::new(mat));
        if !draft.dirty() && &draft.base != mat {
            *draft = Draft::new(mat);
        }
        let mut edited = draft.edited.clone();
        ui.add_enabled_ui(interactive, |ui| {
            lighting::show_saved_mat(ui, content, id, &mut edited, &mut draft.effects)
        });
        if interactive && draft.base.permits_edit(&edited) {
            draft.edited = edited;
        }
    }

    pub(super) fn saved_mat_dock(
        &mut self,
        ui: &Ui,
        bounds: Rect,
        profile: ProfileId,
        device: DeviceId,
    ) {
        if self.workspace_busy() {
            return;
        }
        let Some(draft) = self.saved_mat_lighting.get_mut(&(profile, device)) else {
            return;
        };
        if !draft.dirty() {
            return;
        }
        match overlays::dock(
            ui,
            bounds,
            DockState::Unsaved {
                changes: 1,
                can_apply: false,
            },
            "",
        ) {
            Some(DockAction::Discard) => *draft = Draft::new(&draft.base),
            Some(DockAction::Save) => {
                let mut next = self.workspace.clone();
                let result = next
                    .edit(WorkspaceEdit::EditSavedMatLighting {
                        profile,
                        device,
                        expected: draft.base.clone(),
                        edited: draft.edited.clone(),
                    })
                    .map_err(Into::into)
                    .and_then(|result| {
                        self.begin_commit(
                            next,
                            AfterCommit::SavedMatLighting(profile, device),
                            result,
                        )
                    });
                if let Err(error) = result {
                    self.workspace_failure("Could not save lighting settings", &error.to_string());
                }
            }
            _ => {}
        }
    }
}
