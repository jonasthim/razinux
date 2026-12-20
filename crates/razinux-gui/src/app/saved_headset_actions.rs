use super::{DesktopApp, workspace_actions::AfterCommit};
use crate::ui::{
    chrome,
    overlays::{self, DockAction},
    screens::{common, headset},
    state::{DockState, Route},
};
use eframe::egui::{Id, Rect, Ui};
use razinux_core::{
    ProfileId,
    device::DeviceId,
    workspace::{SavedHeadsetEqualizer, WorkspaceEdit},
};

pub(super) struct Draft {
    base: SavedHeadsetEqualizer,
    edited: SavedHeadsetEqualizer,
}

impl Draft {
    fn new(equalizer: &SavedHeadsetEqualizer) -> Self {
        Self {
            base: equalizer.clone(),
            edited: equalizer.clone(),
        }
    }

    fn dirty(&self) -> bool {
        self.base != self.edited
    }
}

impl DesktopApp {
    pub(super) fn saved_headset_side(&mut self, ui: &mut Ui, window: Rect) -> bool {
        let Route::SavedHeadsetAudio(profile, device) = self.route else {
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
        let Some(headset) = profile.imported_headsets.get(&device) else {
            return false;
        };
        if let Some(route) =
            chrome::saved_headset_side(ui, window, profile, device, headset.model.name())
        {
            self.navigate(route);
        }
        true
    }

    pub(super) fn show_saved_headset_audio(
        &mut self,
        ui: &mut Ui,
        content: Rect,
        profile: ProfileId,
        device: DeviceId,
    ) {
        let Some(equalizer) = self
            .workspace
            .profiles
            .iter()
            .find(|saved| saved.id == profile)
            .and_then(|saved| saved.imported_headsets.get(&device))
            .map(|headset| &headset.playback_equalizer)
        else {
            common::not_mapped_card(
                ui,
                common::body_rect(content),
                Id::unique("saved-headset-missing"),
                "Saved settings unavailable",
            );
            return;
        };
        let interactive = !self.workspace_busy() && !self.search_open;
        let draft = self
            .saved_headset_audio
            .entry((profile, device))
            .or_insert_with(|| Draft::new(equalizer));
        if !draft.dirty() && &draft.base != equalizer {
            *draft = Draft::new(equalizer);
        }
        headset::show_saved_audio(ui, content, profile, device, &mut draft.edited, interactive);
    }

    pub(super) fn saved_headset_dock(
        &mut self,
        ui: &Ui,
        bounds: Rect,
        profile: ProfileId,
        device: DeviceId,
    ) {
        if self.workspace_busy() {
            return;
        }
        let Some(draft) = self.saved_headset_audio.get_mut(&(profile, device)) else {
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
            Some(DockAction::Discard) => draft.edited.clone_from(&draft.base),
            Some(DockAction::Save) => {
                let edit = WorkspaceEdit::EditSavedHeadsetEqualizer {
                    profile,
                    device,
                    expected: draft.base.clone(),
                    edited: draft.edited.clone(),
                };
                let mut next = self.workspace.clone();
                let result = next.edit(edit).map_err(Into::into).and_then(|result| {
                    self.begin_commit(
                        next,
                        AfterCommit::SavedHeadsetAudio(profile, device),
                        result,
                    )
                });
                if let Err(error) = result {
                    self.workspace_failure("Could not save equaliser", &error.to_string());
                }
            }
            _ => {}
        }
    }
}
