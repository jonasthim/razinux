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
    audio_inventory::saved_usb_audio_model,
    device::DeviceId,
    inventory::UsbParent,
    workspace::{ImportedHeadsetProfile, WorkspaceEdit},
};

pub(super) struct Draft {
    base: ImportedHeadsetProfile,
    edited: ImportedHeadsetProfile,
    page: headset::SavedAudioPage,
}

impl Draft {
    fn new(headset: &ImportedHeadsetProfile) -> Self {
        Self {
            base: headset.clone(),
            edited: headset.clone(),
            page: Default::default(),
        }
    }

    pub(super) fn mark_saved(&mut self) {
        self.base.clone_from(&self.edited);
    }

    fn dirty(&self) -> bool {
        self.base != self.edited
    }
}

impl DesktopApp {
    pub(super) fn open_audio_from_gear(&mut self, parent: UsbParent) {
        use crate::ui::screens::profiles::{Dialog, ProfileSource, Tab};
        use crate::ui::state::RailPage;
        let Some(model) = saved_usb_audio_model(&parent) else {
            return;
        };
        if !self
            .leviathan_playback
            .gear_devices()
            .iter()
            .any(|device| device.parent.same_connection(&parent))
        {
            self.notices.push(
                crate::ui::state::NoticeKind::Information,
                "Audio connection unavailable".into(),
                "Rescan Gear to choose a current connection.".into(),
                self.started.elapsed().as_millis() as u64,
            );
            return;
        }
        let matching: Vec<_> = self
            .workspace
            .profiles
            .iter()
            .flat_map(|profile| {
                profile
                    .imported_headsets
                    .iter()
                    .filter(move |(_, device)| device.model == model)
                    .map(move |(&device, _)| (profile.id, device))
            })
            .collect();
        let active: Vec<_> = matching
            .iter()
            .copied()
            .filter(|(profile, _)| Some(*profile) == self.workspace.active_profile)
            .collect();
        let selected = match (active.as_slice(), matching.as_slice()) {
            ([entry], _) => Some(*entry),
            ([], [entry]) => Some(*entry),
            _ => None,
        };
        if let Some((profile, device)) = selected {
            self.open_saved_audio_from_gear(Route::SavedHeadsetAudio(profile, device), parent);
        } else {
            self.navigate(Route::Page(RailPage::Profiles));
            if self.route == Route::Page(RailPage::Profiles) {
                self.profile_pages.tab = Tab::Profiles;
                self.profile_pages.open(Dialog::New {
                    name: format!("{} audio", model.name()),
                    description: String::new(),
                    source: ProfileSource::AudioDefaults(model),
                });
                self.gear_audio_origin = Some((self.profile_pages.epoch, parent));
            }
        }
    }

    pub(super) fn open_saved_audio_from_gear(&mut self, route: Route, parent: UsbParent) {
        self.navigate(route);
        if self.route == route {
            self.leviathan_playback.restrict_to_gear_parent(parent);
        }
    }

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
        if self.leviathan_playback.gear_parent_selected()
            && let Some(config) = self.native_service.as_ref()
        {
            self.leviathan_playback.refresh(config, ui.ctx());
        }
        if let Some(route) = chrome::saved_headset_side(
            ui,
            window,
            profile,
            device,
            headset.model,
            self.leviathan_playback.gear_connection(),
        ) {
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
        let Some(headset) = self
            .workspace
            .profiles
            .iter()
            .find(|saved| saved.id == profile)
            .and_then(|saved| saved.imported_headsets.get(&device))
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
            .or_insert_with(|| Draft::new(headset));
        if !draft.dirty() && &draft.base != headset {
            draft.base.clone_from(headset);
            draft.edited.clone_from(headset);
        }
        headset::show_saved_audio(
            ui,
            content,
            profile,
            device,
            &mut draft.edited,
            &mut draft.page,
            headset::SavedAudioOptions {
                interactive,
                live_playback: self.native_service.is_some(),
            },
        );
        if draft.page == headset::SavedAudioPage::LivePlayback
            && let Some(config) = self.native_service.as_ref()
        {
            headset::show_live_playback(
                ui,
                content,
                &mut self.leviathan_playback,
                config,
                &draft.base,
                interactive,
                draft.dirty(),
            );
        }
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
                let edit = WorkspaceEdit::EditSavedHeadsetAudio {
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
                    self.workspace_failure("Could not save audio settings", &error.to_string());
                }
            }
            _ => {}
        }
    }
}
