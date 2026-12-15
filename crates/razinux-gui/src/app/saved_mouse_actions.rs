use super::{DesktopApp, workspace_actions::AfterCommit};
use crate::ui::{
    chrome,
    overlays::{self, DockAction},
    screens::{common, mouse::saved_buttons},
    state::{DockState, Route},
};
use eframe::egui::{Id, Rect, Ui};
use razinux_core::{
    ProfileId,
    device::DeviceId,
    workspace::{Workspace, WorkspaceEdit},
};

pub(super) fn saved_mouse_bindings(
    workspace: &Workspace,
    profile: ProfileId,
    device: DeviceId,
) -> Option<saved_buttons::Bindings<'_>> {
    let profile = workspace
        .profiles
        .iter()
        .find(|saved| saved.id == profile)?;
    let bindings = saved_buttons::Bindings {
        keys: profile.mouse_keys.get(&device).map_or(&[], Vec::as_slice),
        macros: profile.mouse_macros.get(&device).map_or(&[], Vec::as_slice),
        buttons: profile
            .mouse_buttons
            .get(&device)
            .map_or(&[], Vec::as_slice),
        holds: profile
            .mouse_layer_triggers
            .get(&device)
            .map_or(&[], Vec::as_slice),
        is_saved_naga: profile.is_saved_naga(device),
        is_saved_basilisk_v3: profile.is_saved_basilisk_v3(device),
        standard_macro_layout: profile.standard_mouse_macro_layout(device),
        paired_layer_hold_layout: profile.paired_layer_hold_layout(device),
    };
    (!bindings.keys.is_empty()
        || !bindings.macros.is_empty()
        || !bindings.holds.is_empty()
        || !bindings.buttons.is_empty())
    .then_some(bindings)
}

impl DesktopApp {
    pub(super) fn saved_mouse_assignment_editor_open(&self) -> bool {
        let Route::SavedMouseButtons(profile, device) = self.route else {
            return false;
        };
        self.saved_mouse_buttons
            .get(&(profile, device))
            .is_some_and(saved_buttons::Draft::editor_open)
    }

    pub(super) fn saved_mouse_side(&mut self, ui: &mut Ui, window: Rect) -> bool {
        let Route::SavedMouseButtons(profile, device) = self.route else {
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
        let Some(model) = profile.saved_mouse_name(device) else {
            return false;
        };
        if let Some(route) = chrome::saved_mouse_side(ui, window, profile, device, model) {
            self.navigate(route);
        }
        true
    }

    pub(super) fn show_saved_mouse_buttons(
        &mut self,
        ui: &mut Ui,
        content: Rect,
        profile: ProfileId,
        device: DeviceId,
    ) {
        let page_id = Id::unique(("saved-mouse-buttons", profile, device));
        let Some(bindings) = saved_mouse_bindings(&self.workspace, profile, device) else {
            common::not_mapped_card(
                ui,
                common::body_rect(content),
                page_id,
                "Saved settings unavailable",
            );
            return;
        };
        let interactive = !self.workspace_busy() && !self.search_open;
        let profile_targets: Vec<_> = self
            .workspace
            .profiles
            .iter()
            .filter(|candidate| candidate.id != profile)
            .map(|candidate| (candidate.id, candidate.name.as_str()))
            .collect();
        let draft = self
            .saved_mouse_buttons
            .entry((profile, device))
            .or_insert_with(|| saved_buttons::Draft::new(bindings));
        draft.sync_clean(bindings);
        saved_buttons::show(
            ui,
            content,
            page_id,
            draft,
            &self.workspace.macros,
            &profile_targets,
            interactive,
        );
    }

    pub(super) fn saved_mouse_dock(
        &mut self,
        ui: &Ui,
        content: Rect,
        profile: ProfileId,
        device: DeviceId,
    ) {
        if self.workspace_busy() {
            return;
        }
        let Some(draft) = self.saved_mouse_buttons.get_mut(&(profile, device)) else {
            return;
        };
        let changes = draft.change_count();
        if changes == 0 || draft.editor_open() {
            return;
        }
        match overlays::dock(
            ui,
            content,
            DockState::Unsaved {
                changes,
                can_apply: false,
            },
            "",
        ) {
            Some(DockAction::Discard) => draft.discard(),
            Some(DockAction::Save) => {
                let mut next = self.workspace.clone();
                let edit = WorkspaceEdit::EditMouseBindings {
                    profile,
                    device,
                    changes: draft.changes(),
                };
                let result = next.edit(edit).map_err(Into::into).and_then(|result| {
                    self.begin_commit(
                        next,
                        AfterCommit::SavedMouseBindings(profile, device),
                        result,
                    )
                });
                if let Err(error) = result {
                    self.workspace_failure("Could not save assignments", &error.to_string());
                }
            }
            _ => {}
        }
    }
}
