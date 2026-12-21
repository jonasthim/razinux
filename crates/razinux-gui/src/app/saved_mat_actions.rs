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
    inventory::{InventoryPhase, UsbConnectionId},
    workspace::{ImportedMatProfile, SavedMatModel, Workspace, WorkspaceEdit},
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GearMatTarget {
    Existing(ProfileId, DeviceId),
    New,
    Choose,
}

fn gear_mat_target(workspace: &Workspace, model: SavedMatModel) -> GearMatTarget {
    let matching: Vec<_> = workspace
        .profiles
        .iter()
        .flat_map(|profile| {
            profile
                .imported_mats
                .iter()
                .filter(move |(_, mat)| mat.model == model)
                .map(move |(&device, _)| (profile.id, device))
        })
        .collect();
    let active: Vec<_> = matching
        .iter()
        .copied()
        .filter(|(profile, _)| Some(*profile) == workspace.active_profile)
        .collect();
    match (active.as_slice(), matching.as_slice()) {
        ([(profile, device)], _) | ([], [(profile, device)]) => {
            GearMatTarget::Existing(*profile, *device)
        }
        ([], []) => GearMatTarget::New,
        _ => GearMatTarget::Choose,
    }
}

impl DesktopApp {
    pub(super) fn open_mat_from_gear(&mut self, handle: UsbConnectionId) {
        use crate::ui::screens::profiles::{Dialog, ProfileSource, Tab};
        use crate::ui::state::{NoticeKind, RailPage};
        let Some(model) = self
            .backend
            .inventory()
            .filter(|view| view.status.phase == InventoryPhase::Ready)
            .and_then(|view| view.usb_connections().ok())
            .and_then(|connections| {
                connections
                    .into_iter()
                    .find(|connection| connection.handle == handle)
            })
            .and_then(|connection| {
                SavedMatModel::from_usb(connection.parent.vendor_id, connection.parent.product_id)
            })
        else {
            return;
        };
        match gear_mat_target(&self.workspace, model) {
            GearMatTarget::Existing(profile, device) => {
                self.navigate(Route::SavedMatLighting(profile, device))
            }
            target => {
                let route = Route::Page(RailPage::Profiles);
                self.navigate(route);
                if self.route != route {
                    return;
                }
                self.profile_pages.tab = Tab::Profiles;
                if target == GearMatTarget::New {
                    self.profile_pages.open(Dialog::New {
                        name: format!("{} profile", model.name()),
                        description: String::new(),
                        source: ProfileSource::MatDefaults(model),
                    });
                } else {
                    self.notices.push(
                        NoticeKind::Information,
                        "Choose a saved profile".into(),
                        format!(
                            "Several saved profiles match {}. Choose the profile to edit.",
                            model.name()
                        ),
                        self.started.elapsed().as_millis() as u64,
                    );
                }
            }
        }
    }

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

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_core::workspace::{ImportConflict, ProfileBundle};

    #[test]
    fn gear_selection_matches_only_the_model_and_prefers_the_unique_active_profile() {
        let mut workspace = Workspace::default();
        let model = SavedMatModel::StriderChroma;
        assert_eq!(gear_mat_target(&workspace, model), GearMatTarget::New);
        let other = ProfileBundle::mat_default_profile("Other".into(), SavedMatModel::FireflyV2);
        let other_profile = workspace
            .import_profile(other, ImportConflict::Reject)
            .unwrap();
        assert_eq!(gear_mat_target(&workspace, model), GearMatTarget::New);
        let first = ProfileBundle::mat_default_profile("First".into(), model);
        let first_device = *first.profile.imported_mats.keys().next().unwrap();
        let first = workspace
            .import_profile(first, ImportConflict::Reject)
            .unwrap();
        assert_eq!(
            gear_mat_target(&workspace, model),
            GearMatTarget::Existing(first, first_device)
        );
        let second = ProfileBundle::mat_default_profile("Second".into(), model);
        let second_device = *second.profile.imported_mats.keys().next().unwrap();
        let second = workspace
            .import_profile(second, ImportConflict::Reject)
            .unwrap();
        assert_eq!(workspace.active_profile, Some(other_profile));
        assert_eq!(gear_mat_target(&workspace, model), GearMatTarget::Choose);
        workspace
            .edit(WorkspaceEdit::ActivateProfile(second))
            .unwrap();
        assert_eq!(
            gear_mat_target(&workspace, model),
            GearMatTarget::Existing(second, second_device)
        );
        let mut duplicate = ProfileBundle::mat_default_profile("Duplicate".into(), model);
        let (&id, settings) = duplicate.profile.imported_mats.first_key_value().unwrap();
        let settings = settings.clone();
        duplicate
            .profile
            .imported_mats
            .insert(DeviceId::new_v4(), settings);
        assert!(duplicate.profile.imported_mats.contains_key(&id));
        let duplicate = workspace
            .import_profile(duplicate, ImportConflict::Reject)
            .unwrap();
        workspace
            .edit(WorkspaceEdit::ActivateProfile(duplicate))
            .unwrap();
        assert_eq!(gear_mat_target(&workspace, model), GearMatTarget::Choose);
    }
}
