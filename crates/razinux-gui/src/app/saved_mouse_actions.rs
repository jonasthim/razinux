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
    workspace::{MouseKeyBinding, Workspace, WorkspaceEdit},
};

pub(super) fn saved_mouse_keys(
    workspace: &Workspace,
    profile: ProfileId,
    device: DeviceId,
) -> Option<&[MouseKeyBinding]> {
    workspace
        .profiles
        .iter()
        .find(|saved| saved.id == profile)?
        .mouse_keys
        .get(&device)
        .filter(|keys| !keys.is_empty())
        .map(Vec::as_slice)
}

impl DesktopApp {
    pub(super) fn saved_mouse_keyboard_editor_open(&self) -> bool {
        let Route::SavedMouseButtons(profile, device) = self.route else {
            return false;
        };
        self.saved_mouse_buttons
            .get(&(profile, device))
            .is_some_and(saved_buttons::Draft::keyboard_editor_open)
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
        let Some(keys) = saved_mouse_keys(&self.workspace, profile, device) else {
            common::not_mapped_card(
                ui,
                common::body_rect(content),
                page_id,
                "Saved settings unavailable",
            );
            return;
        };
        let interactive = !self.workspace_busy() && !self.search_open;
        let draft = self
            .saved_mouse_buttons
            .entry((profile, device))
            .or_insert_with(|| saved_buttons::Draft::new(keys));
        draft.sync_clean(keys);
        saved_buttons::show(ui, content, page_id, draft, interactive);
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
        if changes == 0 || draft.keyboard_editor_open() {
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
                let edit = WorkspaceEdit::EditMouseKeys {
                    profile,
                    device,
                    changes: draft.changes(),
                };
                let result = next.edit(edit).map_err(Into::into).and_then(|result| {
                    self.begin_commit(next, AfterCommit::SavedMouseKeys(profile, device), result)
                });
                if let Err(error) = result {
                    self.workspace_failure("Could not save assignments", &error.to_string());
                }
            }
            _ => {}
        }
    }
}
