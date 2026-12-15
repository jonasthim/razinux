use super::{DesktopApp, workspace_actions::AfterCommit};
use crate::ui::{
    chrome,
    overlays::{self, DockAction},
    screens::{
        common,
        mouse::{saved_buttons, saved_performance},
        mouse_edit::{self, MouseEdit},
    },
    state::{DeviceSection, DockState, Route},
};
use eframe::egui::{Id, Rect, Ui};
use razinux_core::{
    ProfileId,
    device::DeviceId,
    workspace::{
        SavedMousePerformanceLimits, SavedMousePerformanceSettings, Workspace, WorkspaceEdit,
    },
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

pub(super) fn saved_mouse_performance(
    workspace: &Workspace,
    profile: ProfileId,
    device: DeviceId,
) -> Option<(SavedMousePerformanceLimits, SavedMousePerformanceSettings)> {
    workspace
        .profiles
        .iter()
        .find(|saved| saved.id == profile)?
        .imported_mice
        .get(&device)?
        .editable_performance()
}

pub(super) struct PerformanceDraft {
    baseline: SavedMousePerformanceSettings,
    edited: SavedMousePerformanceSettings,
}

impl PerformanceDraft {
    fn new(saved: SavedMousePerformanceSettings) -> Self {
        Self {
            baseline: saved.clone(),
            edited: saved,
        }
    }

    pub(super) fn change_count(&self) -> usize {
        usize::from(self.edited.sensitivity != self.baseline.sensitivity)
            + usize::from(self.edited.polling_hz != self.baseline.polling_hz)
            + usize::from(self.edited.dual_rate != self.baseline.dual_rate)
    }

    fn stage(&mut self, limits: SavedMousePerformanceLimits, edit: MouseEdit) {
        let mut next = self.edited.clone();
        match edit {
            MouseEdit::Polling(rate) => next.polling_hz = rate,
            edit => {
                if !mouse_edit::edit_sensitivity(&mut next.sensitivity, limits.max_stages, edit) {
                    return;
                }
            }
        }
        if self.baseline.permits_edit(&next, limits) {
            self.edited = next;
        }
    }
    fn stage_wireless(&mut self, limits: SavedMousePerformanceLimits, rate: u16) {
        let mut next = self.edited.clone();
        let Some(settings) = next.dual_rate.as_mut() else {
            return;
        };
        settings.wireless_polling_hz = rate;
        if self.baseline.permits_edit(&next, limits) {
            self.edited = next;
        }
    }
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
        let (profile, device, active) = match self.route {
            Route::SavedMouseButtons(profile, device) => (profile, device, DeviceSection::Buttons),
            Route::SavedMousePerformance(profile, device) => {
                (profile, device, DeviceSection::Performance)
            }
            _ => return false,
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
        let buttons = saved_mouse_bindings(&self.workspace, profile.id, device).is_some();
        let performance = saved_mouse_performance(&self.workspace, profile.id, device).is_some();
        let sections: &[_] = match (buttons, performance) {
            (true, true) => &[DeviceSection::Performance, DeviceSection::Buttons],
            (true, false) => &[DeviceSection::Buttons],
            (false, true) => &[DeviceSection::Performance],
            (false, false) => &[],
        };
        if let Some(route) =
            chrome::saved_mouse_side(ui, window, profile, device, model, active, sections)
        {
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

    pub(super) fn show_saved_mouse_performance(
        &mut self,
        ui: &mut Ui,
        content: Rect,
        profile: ProfileId,
        device: DeviceId,
    ) {
        let id = Id::unique(("saved-mouse-performance", profile, device));
        let Some((limits, saved)) = saved_mouse_performance(&self.workspace, profile, device)
        else {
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
            .saved_mouse_performance
            .entry((profile, device))
            .or_insert_with(|| PerformanceDraft::new(saved.clone()));
        if draft.change_count() == 0 && draft.baseline != saved {
            *draft = PerformanceDraft::new(saved);
        }
        let (edits, wireless) = ui
            .add_enabled_ui(interactive, |ui| {
                saved_performance(ui, content, id, device, limits, &draft.edited)
            })
            .inner;
        if interactive {
            for edit in edits {
                draft.stage(limits, edit);
            }
            if let Some(rate) = wireless {
                draft.stage_wireless(limits, rate);
            }
        }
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
        let key = (profile, device);
        let buttons = self.saved_mouse_buttons.get(&key);
        let performance = self.saved_mouse_performance.get(&key);
        if buttons.is_some_and(saved_buttons::Draft::editor_open) {
            return;
        }
        let changes = buttons.map_or(0, saved_buttons::Draft::change_count)
            + performance.map_or(0, PerformanceDraft::change_count);
        if changes == 0 {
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
            Some(DockAction::Discard) => {
                if let Some(draft) = self.saved_mouse_buttons.get_mut(&key) {
                    draft.discard();
                }
                if let Some(draft) = self.saved_mouse_performance.get_mut(&key) {
                    draft.edited.clone_from(&draft.baseline);
                }
            }
            Some(DockAction::Save) => {
                let bindings = buttons
                    .filter(|draft| draft.change_count() > 0)
                    .map(|draft| WorkspaceEdit::EditMouseBindings {
                        profile,
                        device,
                        changes: draft.changes(),
                    });
                let performance_edit =
                    performance
                        .filter(|draft| draft.change_count() > 0)
                        .map(|draft| WorkspaceEdit::EditSavedMousePerformance {
                            profile,
                            device,
                            expected: draft.baseline.clone(),
                            edited: draft.edited.clone(),
                        });
                let performance = performance_edit.is_some();
                let mut next = self.workspace.clone();
                let result = (|| {
                    for edit in bindings.into_iter().chain(performance_edit) {
                        next.edit(edit)?;
                    }
                    self.begin_commit(
                        next,
                        AfterCommit::SavedMouseSettings {
                            profile,
                            device,
                            performance,
                        },
                        razinux_core::workspace::EditResult {
                            profile: Some(profile),
                            macro_id: None,
                        },
                    )
                })();
                if let Err(error) = result {
                    self.workspace_failure("Could not save mouse settings", &error.to_string());
                }
            }
            _ => {}
        }
    }
}
