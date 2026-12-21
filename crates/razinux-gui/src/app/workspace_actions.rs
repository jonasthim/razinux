//! Publish editable intent only after its durable commit completes.
use super::*;
use crate::workspace_io::{Persistence, Snapshot, StoreEvent};
use razinux_core::{
    settings::DeviceSettings,
    workspace::{EditResult, ImportConflict, ProfileBundle, WorkspaceEdit, WorkspaceError},
};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitStatus {
    Complete,
    Pending,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceActionError {
    Invalid(WorkspaceError),
    Backend(BackendError),
    Storage(String),
    Busy,
    UnsavedChanges,
    NoProfile,
}
impl std::fmt::Display for WorkspaceActionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(e) => e.fmt(f),
            Self::Backend(e) => e.fmt(f),
            Self::Storage(e) => f.write_str(e),
            Self::Busy => f.write_str("A workspace operation is in progress"),
            Self::UnsavedChanges => {
                f.write_str("Discard or save changes before switching or replacing profiles")
            }
            Self::NoProfile => f.write_str("Create a profile before saving settings"),
        }
    }
}
impl std::error::Error for WorkspaceActionError {}
impl From<WorkspaceError> for WorkspaceActionError {
    fn from(e: WorkspaceError) -> Self {
        Self::Invalid(e)
    }
}
#[derive(Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Memory,
    Loading,
    Ready,
    Failed,
    Closed,
}
#[derive(Debug, Clone)]
pub struct ProfileApplication {
    pub profile: razinux_core::ProfileId,
    pub outcomes: Vec<(DeviceId, Result<ApplyReport, BackendError>)>,
}
pub(super) enum AfterCommit {
    MacroSave(razinux_core::workspace::Macro),
    MacroDelete,
    Created(Vec<(DeviceId, razinux_core::ProfileId, DeviceSettings)>),
    SavedMouseSettings {
        profile: razinux_core::ProfileId,
        device: DeviceId,
        settings_changed: bool,
    },
    SavedKeyboardSettings(razinux_core::ProfileId, DeviceId),
    SavedHeadsetAudio(razinux_core::ProfileId, DeviceId),
    SavedMatLighting(razinux_core::ProfileId, DeviceId),
    OpenPreset(Route, Option<razinux_core::inventory::UsbParent>),
    #[cfg(feature = "naga-side-button-editor")]
    SideButtonSave(super::native_side_button_actions::SavedKeyCommit),
    Edit,
    Activate,
    Save {
        device: DeviceId,
        profile: razinux_core::ProfileId,
        token: razinux_core::ProfileId,
        settings: DeviceSettings,
    },
}
struct Pending {
    next: Workspace,
    action: AfterCommit,
    result: EditResult,
    expected: u64,
}
#[derive(Default)]
pub(super) struct WorkspaceSession {
    store: Option<Box<dyn Persistence>>,
    phase: Phase,
    generation: Option<u64>,
    pending: Option<Pending>,
    restarting: bool,
    progress_notice: Option<u64>,
    error: Option<String>,
}
impl DesktopApp {
    pub fn workspace_error(&self) -> Option<&str> {
        self.workspace_session.error.as_deref()
    }
    pub fn workspace_busy(&self) -> bool {
        self.workspace_session.phase == Phase::Loading
            || self.workspace_session.pending.is_some()
            || self.workspace_session.restarting
    }

    pub(super) fn can_restart_resident(&self) -> bool {
        self.native_service.is_some()
            && self.workspace_session.store.is_some()
            && !self.workspace_busy()
            && !self.file_write_busy()
            && !self.capture.active()
            && !self.has_unsaved_drafts()
            && !self.native_macro_pending()
    }

    pub(super) fn restart_resident(&mut self) {
        if !self.can_restart_resident() {
            return;
        }
        let Some(store) = self.workspace_session.store.as_mut() else {
            return;
        };
        match store.restart_resident() {
            Ok(()) => {
                self.workspace_session.restarting = true;
                self.workspace_progress(
                    "Restarting resident",
                    "Reconnecting to the saved workspace",
                );
            }
            Err(error) => self.workspace_failure("Could not restart resident", &error),
        }
    }

    pub(super) fn saved_workspace_generation(&self) -> Option<u64> {
        if self.workspace_session.phase == Phase::Ready && !self.workspace_busy() {
            self.workspace_session.generation
        } else {
            None
        }
    }
    pub fn attach_workspace_store(&mut self, store: Box<dyn Persistence>) {
        if self.workspace_session.store.is_some() || self.has_unsaved_drafts() {
            self.workspace_failure(
                "Could not load workspace",
                "Finish the current workspace operation before opening storage",
            );
            return;
        }
        self.workspace_change = None;
        self.workspace_session = WorkspaceSession {
            store: Some(store),
            phase: Phase::Loading,
            ..Default::default()
        };
        self.workspace_progress("Loading workspace", "Waiting for workspace storage");
    }
    pub(super) fn retry_initial_workspace_load(&mut self) {
        if self.workspace_session.phase != Phase::Failed
            || self.workspace_session.generation.is_some()
            || self.workspace_session.pending.is_some()
            || self.has_unsaved_drafts()
            || self.native_macro_pending()
        {
            return;
        }
        let Some(store) = self.workspace_session.store.as_mut() else {
            return;
        };
        if store.retry_initial_load().is_ok() {
            self.workspace_session.phase = Phase::Loading;
            self.workspace_session.error = None;
            self.workspace_progress("Loading workspace", "Waiting for workspace storage");
        }
    }
    pub fn workspace_store_failed(&mut self, error: String) {
        self.clear_workspace_progress();
        self.workspace_session.phase = Phase::Failed;
        self.workspace_session.error = Some(error.clone());
        self.workspace_failure("Could not load workspace", &error);
    }
    pub fn poll_workspace(&mut self) {
        while let Some(event) = self.workspace_session.store.as_mut().and_then(|s| s.poll()) {
            self.store_event(event);
        }
    }
    pub fn finish_workspace(&mut self) {
        let events = self
            .workspace_session
            .store
            .as_mut()
            .map_or_else(Vec::new, |s| s.finish());
        for event in events {
            self.store_event(event);
        }
        if self.workspace_session.pending.take().is_some() {
            self.workspace_failure(
                "Could not save workspace",
                "The storage operation did not complete",
            );
        }
        self.workspace_session.phase = Phase::Closed;
    }
    fn restore_snapshot(&mut self, snapshot: Snapshot) -> Result<(), String> {
        snapshot
            .workspace
            .validate()
            .map_err(|error| error.to_string())?;
        if snapshot.generation == 0 || snapshot.generation > i64::MAX as u64 {
            return Err("Invalid workspace generation".into());
        }
        self.workspace = snapshot.workspace;
        self.workspace_session.generation = Some(snapshot.generation);
        self.workspace_session.phase = Phase::Ready;
        self.workspace_session.error = None;
        self.refresh_idle_drafts();
        Ok(())
    }

    fn store_event(&mut self, event: StoreEvent) {
        match event {
            StoreEvent::Loaded(result) if self.workspace_session.phase == Phase::Loading => {
                self.clear_workspace_progress();
                if let Err(error) = result.and_then(|snapshot| self.restore_snapshot(snapshot)) {
                    self.workspace_store_failed(error);
                }
            }
            StoreEvent::ResidentRestarted(result) if self.workspace_session.restarting => {
                self.workspace_session.restarting = false;
                self.clear_workspace_progress();
                match result.and_then(|snapshot| self.restore_snapshot(snapshot)) {
                    Ok(()) => {
                        self.home.setup = Some(self.backend.setup_checks());
                        self.notices.push(
                            NoticeKind::Success,
                            "Resident restarted".into(),
                            "Reopened the saved workspace.".into(),
                            self.started.elapsed().as_millis() as u64,
                        );
                    }
                    Err(error) => self.workspace_failure("Could not restart resident", &error),
                }
            }
            StoreEvent::Committed(result) => {
                self.clear_workspace_progress();
                if let Some(pending) = self.workspace_session.pending.take() {
                    match result {
                        Ok(generation) if Some(generation) == pending.expected.checked_add(1) => {
                            self.workspace_session.generation = Some(generation);
                            self.workspace_session.error = None;
                            self.finish_commit(pending.next, pending.action, pending.result);
                        }
                        Ok(_) => {
                            let error =
                                "Unexpected workspace generation; reload before saving again";
                            self.workspace_session.phase = Phase::Failed;
                            self.workspace_session.error = Some(error.into());
                            self.workspace_failure("Could not save workspace", error);
                        }
                        Err(error) => {
                            self.workspace_session.error = Some(error.clone());
                            self.workspace_failure("Could not save workspace", &error);
                        }
                    }
                }
            }
            StoreEvent::Stopped(error)
                if self.workspace_session.restarting
                    || (self.workspace_session.phase != Phase::Failed
                        && self.workspace_session.phase != Phase::Closed) =>
            {
                self.clear_workspace_progress();
                self.workspace_session.restarting = false;
                self.workspace_session.pending = None;
                self.workspace_session.phase = Phase::Failed;
                self.workspace_session.error = Some(error.clone());
                self.workspace_failure("Workspace storage stopped", &error);
            }
            _ => {}
        }
    }
    fn ensure_store_ready(&self) -> Result<(), WorkspaceActionError> {
        if self.workspace_busy() {
            return Err(WorkspaceActionError::Busy);
        }
        if !matches!(self.workspace_session.phase, Phase::Memory | Phase::Ready) {
            return Err(WorkspaceActionError::Storage(
                self.workspace_session
                    .error
                    .clone()
                    .unwrap_or("Workspace storage is unavailable".into()),
            ));
        }
        Ok(())
    }
    pub(super) fn begin_commit(
        &mut self,
        next: Workspace,
        action: AfterCommit,
        result: EditResult,
    ) -> Result<CommitStatus, WorkspaceActionError> {
        self.ensure_store_ready()?;
        self.workspace_change = None;
        if self.workspace_session.phase == Phase::Memory {
            self.finish_commit(next, action, result);
            return Ok(CommitStatus::Complete);
        }
        let expected = self
            .workspace_session
            .generation
            .ok_or_else(|| WorkspaceActionError::Storage("Workspace has not loaded".into()))?;
        self.workspace_session
            .store
            .as_mut()
            .ok_or_else(|| {
                WorkspaceActionError::Storage("Workspace storage is unavailable".into())
            })?
            .commit(expected, next.clone())
            .map_err(WorkspaceActionError::Storage)?;
        self.workspace_progress("Saving workspace", "Waiting for workspace storage");
        self.workspace_session.pending = Some(Pending {
            next,
            action,
            result,
            expected,
        });
        Ok(CommitStatus::Pending)
    }
    pub fn edit_workspace(
        &mut self,
        edit: WorkspaceEdit,
    ) -> Result<CommitStatus, WorkspaceActionError> {
        if let WorkspaceEdit::ActivateProfile(id) = edit {
            return self.activate_profile(id);
        }
        self.ensure_store_ready()?;
        let mut next = self.workspace.clone();
        let result = next.edit(edit)?;
        self.guard_replaced_drafts(&next)?;
        self.begin_commit(next, AfterCommit::Edit, result)
    }
    pub fn import_workspace_profile(
        &mut self,
        bundle: ProfileBundle,
        policy: ImportConflict,
    ) -> Result<CommitStatus, WorkspaceActionError> {
        self.commit_profile_bundle(bundle, policy, false)
    }
    pub(super) fn save_profile_preset(
        &mut self,
        mut bundle: ProfileBundle,
        description: String,
    ) -> Result<CommitStatus, WorkspaceActionError> {
        bundle.profile.description = description;
        self.commit_profile_bundle(bundle, ImportConflict::Reject, true)
    }
    fn commit_profile_bundle(
        &mut self,
        bundle: ProfileBundle,
        policy: ImportConflict,
        open_preset: bool,
    ) -> Result<CommitStatus, WorkspaceActionError> {
        self.ensure_store_ready()?;
        let mut next = self.workspace.clone();
        let profile = next.import_profile(bundle, policy)?;
        self.guard_replaced_drafts(&next)?;
        let after = if open_preset {
            let saved = next
                .profiles
                .iter()
                .find(|saved| saved.id == profile)
                .ok_or(WorkspaceError::Missing)?;
            let route = if let Some((&entry, _)) = saved.imported_mice.first_key_value() {
                crate::ui::screens::profiles::saved_mouse_route(saved, entry)
            } else if let Some((&entry, _)) = saved.imported_keyboards.first_key_value() {
                Route::SavedKeyboardKeys(profile, entry)
            } else if let Some((&entry, _)) = saved.imported_headsets.first_key_value() {
                Route::SavedHeadsetAudio(profile, entry)
            } else if let Some((&entry, _)) = saved.imported_mats.first_key_value() {
                Route::SavedMatLighting(profile, entry)
            } else {
                return Err(WorkspaceError::Missing.into());
            };
            let gear_parent = if let Route::SavedHeadsetAudio(_, entry) = route {
                let model = saved
                    .imported_headsets
                    .get(&entry)
                    .map(|headset| headset.model);
                self.gear_audio_origin
                    .as_ref()
                    .filter(|(epoch, parent)| {
                        *epoch == self.profile_pages.epoch
                            && razinux_core::audio_inventory::saved_usb_audio_model(parent) == model
                    })
                    .map(|(_, parent)| parent.clone())
            } else {
                None
            };
            AfterCommit::OpenPreset(route, gear_parent)
        } else {
            AfterCommit::Edit
        };
        self.begin_commit(
            next,
            after,
            EditResult {
                profile: Some(profile),
                macro_id: None,
            },
        )
    }
    pub fn save_current_as_profile(
        &mut self,
        name: String,
        description: String,
    ) -> Result<CommitStatus, WorkspaceActionError> {
        use std::collections::BTreeMap;
        self.ensure_store_ready()?;
        let active = self
            .workspace
            .profiles
            .iter()
            .find(|p| Some(p.id) == self.workspace.active_profile);
        let mut devices = active.map_or_else(BTreeMap::new, |p| p.devices.clone());
        let mut device_names = active.map_or_else(BTreeMap::new, |p| p.device_names.clone());
        let imported_mice = active.map_or_else(BTreeMap::new, |p| p.imported_mice.clone());
        let imported_keyboards =
            active.map_or_else(BTreeMap::new, |p| p.imported_keyboards.clone());
        let imported_headsets = active.map_or_else(BTreeMap::new, |p| p.imported_headsets.clone());
        let imported_mats = active.map_or_else(BTreeMap::new, |p| p.imported_mats.clone());
        let mouse_macros = active.map_or_else(BTreeMap::new, |p| p.mouse_macros.clone());
        let mouse_keys = active.map_or_else(BTreeMap::new, |p| p.mouse_keys.clone());
        let mouse_buttons = active.map_or_else(BTreeMap::new, |p| p.mouse_buttons.clone());
        let mouse_layer_triggers =
            active.map_or_else(BTreeMap::new, |p| p.mouse_layer_triggers.clone());
        for device in self.backend.devices() {
            if let Some(draft) = self.drafts.get(&device.id) {
                draft
                    .edited
                    .validate(&device)
                    .map_err(|e| WorkspaceActionError::Backend(BackendError::Invalid(e)))?;
                devices.insert(device.id, draft.edited.clone());
            } else if !devices.contains_key(&device.id)
                && let Ok(settings) = self.backend.read(device.id)
            {
                devices.insert(device.id, settings);
            }
            if devices.contains_key(&device.id) {
                device_names.insert(device.id, device.model);
            }
        }
        let mut captured = vec![];
        for (id, draft) in &self.drafts {
            draft
                .edited
                .validate_stored()
                .map_err(|e| WorkspaceActionError::Backend(BackendError::Invalid(e)))?;
            devices.insert(*id, draft.edited.clone());
            captured.push((*id, draft.retry_token(), draft.edited.clone()));
        }
        let mut next = self.workspace.clone();
        let result = next.edit(WorkspaceEdit::CreateProfile {
            name,
            description,
            devices,
            device_names,
            imported_mice,
            imported_keyboards,
            imported_headsets,
            imported_mats,
            mouse_macros,
            mouse_keys,
            mouse_buttons,
            mouse_layer_triggers,
        })?;
        next.edit(WorkspaceEdit::ActivateProfile(
            result.profile.ok_or(WorkspaceError::Missing)?,
        ))?;
        self.begin_commit(next, AfterCommit::Created(captured), result)
    }
    pub(super) fn guard_replaced_drafts(
        &self,
        next: &Workspace,
    ) -> Result<(), WorkspaceActionError> {
        use super::saved_mouse_actions::{
            saved_mouse_bindings, saved_mouse_lighting, saved_mouse_performance,
        };

        if self
            .saved_mouse_lighting
            .iter()
            .any(|(&(profile, device), draft)| {
                draft.change_count() > 0
                    && saved_mouse_lighting(next, profile, device)
                        != saved_mouse_lighting(&self.workspace, profile, device)
            })
        {
            return Err(WorkspaceActionError::UnsavedChanges);
        }

        if self
            .saved_mouse_performance
            .iter()
            .any(|(&(profile, device), draft)| {
                draft.change_count() > 0
                    && saved_mouse_performance(next, profile, device)
                        != saved_mouse_performance(&self.workspace, profile, device)
            })
        {
            return Err(WorkspaceActionError::UnsavedChanges);
        }

        if self
            .saved_mouse_buttons
            .iter()
            .any(|(&(profile, device), draft)| {
                draft.change_count() > 0
                    && (saved_mouse_bindings(next, profile, device)
                        != saved_mouse_bindings(&self.workspace, profile, device)
                        || draft
                            .staged_macro_targets()
                            .any(|target| !next.macros.iter().any(|item| item.id == target)))
            })
        {
            return Err(WorkspaceActionError::UnsavedChanges);
        }
        use super::saved_mat_actions::saved_mat;
        if self
            .saved_mat_lighting
            .iter()
            .any(|(&(profile, device), draft)| {
                draft.dirty()
                    && saved_mat(next, profile, device)
                        != saved_mat(&self.workspace, profile, device)
            })
        {
            return Err(WorkspaceActionError::UnsavedChanges);
        }
        use super::saved_keyboard_actions::saved_assignments;
        if self
            .saved_keyboard_keys
            .iter()
            .any(|(&(profile, device), draft)| {
                draft.dirty()
                    && saved_assignments(next, profile, device)
                        != saved_assignments(&self.workspace, profile, device)
            })
        {
            return Err(WorkspaceActionError::UnsavedChanges);
        }
        let active = |w: &Workspace| {
            w.profiles
                .iter()
                .find(|p| Some(p.id) == w.active_profile)
                .map(|p| p.devices.clone())
        };
        if (next.active_profile != self.workspace.active_profile
            || active(next) != active(&self.workspace))
            && self.has_unsaved_drafts()
        {
            return Err(WorkspaceActionError::UnsavedChanges);
        }
        Ok(())
    }
    fn has_unsaved_drafts(&self) -> bool {
        self.macro_editor.dirty()
            || self.macro_editor.recording()
            || self.macro_editor.testing()
            || self
                .saved_mouse_buttons
                .values()
                .any(|draft| draft.change_count() > 0)
            || self
                .saved_mouse_performance
                .values()
                .any(|draft| draft.change_count() > 0)
            || self
                .saved_mouse_lighting
                .values()
                .any(|draft| draft.change_count() > 0)
            || self.saved_mat_lighting.values().any(|draft| draft.dirty())
            || self.saved_keyboard_keys.values().any(|draft| draft.dirty())
            || self
                .drafts
                .values()
                .any(|d| d.dock(false) != DockState::Hidden)
    }
    pub fn activate_profile(
        &mut self,
        id: razinux_core::ProfileId,
    ) -> Result<CommitStatus, WorkspaceActionError> {
        self.ensure_store_ready()?;
        if !self.workspace.profiles.iter().any(|p| p.id == id) {
            return Err(WorkspaceError::Missing.into());
        }
        if self.has_unsaved_drafts() {
            return Err(WorkspaceActionError::UnsavedChanges);
        }
        let mut next = self.workspace.clone();
        let result = next.edit(WorkspaceEdit::ActivateProfile(id))?;
        self.begin_commit(next, AfterCommit::Activate, result)
    }
    pub fn save_device_to_profile(
        &mut self,
        id: DeviceId,
    ) -> Result<CommitStatus, WorkspaceActionError> {
        self.ensure_store_ready()?;
        let profile = self
            .workspace
            .active_profile
            .ok_or(WorkspaceActionError::NoProfile)?;
        let device = self
            .backend
            .devices()
            .into_iter()
            .find(|d| d.id == id)
            .ok_or(WorkspaceActionError::Backend(BackendError::NotFound))?;
        let draft = self
            .drafts
            .get(&id)
            .ok_or(WorkspaceActionError::Backend(BackendError::NotFound))?;
        draft
            .edited
            .validate(&device)
            .map_err(|e| WorkspaceActionError::Backend(BackendError::Invalid(e)))?;
        let action = AfterCommit::Save {
            device: id,
            profile,
            token: draft.retry_token(),
            settings: draft.edited.clone(),
        };
        let mut next = self.workspace.clone();
        let result = next.edit(WorkspaceEdit::SaveDevice {
            profile,
            device: id,
            settings: draft.edited.clone(),
            model: Some(device.model),
        })?;
        self.begin_commit(next, action, result)
    }
    fn finish_commit(&mut self, next: Workspace, action: AfterCommit, result: EditResult) {
        self.workspace_session.error = None;
        self.workspace = next;
        self.workspace_change = Some(result);
        match action {
            AfterCommit::MacroSave(saved) => {
                self.macro_pages.waiting = false;
                self.macro_editor.error = None;
                if let Some(draft) = &mut self.macro_editor.draft
                    && draft.edited.id == saved.id
                {
                    draft.saved = Some(saved);
                }
            }
            AfterCommit::MacroDelete => {
                self.macro_pages.waiting = false;
                self.macro_pages.dialog = None;
                self.refresh_idle_drafts();
                self.macro_editor.draft = None;
                self.macro_editor.selected = None;
                if let Err(error) = self.macro_editor.discard(&self.workspace) {
                    self.macro_editor.error = Some(error);
                }
            }
            AfterCommit::Edit => self.refresh_idle_drafts(),
            AfterCommit::OpenPreset(route, gear_parent) => {
                if self.route == Route::Page(RailPage::Profiles) {
                    if let Some(parent) = gear_parent {
                        self.open_saved_audio_from_gear(route, parent);
                    } else {
                        self.navigate(route);
                    }
                }
            }
            AfterCommit::SavedMatLighting(profile, device) => {
                self.saved_mat_lighting.remove(&(profile, device));
                self.notices.push(
                    NoticeKind::Success,
                    "Lighting saved to profile".into(),
                    "The saved lighting settings were updated.".into(),
                    self.started.elapsed().as_millis() as u64,
                );
            }
            AfterCommit::SavedHeadsetAudio(profile, device) => {
                if let Some(draft) = self.saved_headset_audio.get_mut(&(profile, device)) {
                    draft.mark_saved();
                }
                self.notices.push(
                    NoticeKind::Success,
                    "Audio saved to profile".into(),
                    "The saved audio settings were updated.".into(),
                    self.started.elapsed().as_millis() as u64,
                );
            }
            AfterCommit::SavedKeyboardSettings(profile, device) => {
                if let Some(draft) = self.saved_keyboard_keys.get_mut(&(profile, device)) {
                    draft.mark_saved();
                }
                self.notices.push(
                    NoticeKind::Success,
                    "Keyboard settings saved to profile".into(),
                    "The saved keyboard settings were updated.".into(),
                    self.started.elapsed().as_millis() as u64,
                );
            }
            AfterCommit::SavedMouseSettings {
                profile,
                device,
                settings_changed,
            } => {
                self.saved_mouse_buttons.remove(&(profile, device));
                self.saved_mouse_performance.remove(&(profile, device));
                self.saved_mouse_lighting.remove(&(profile, device));
                let (title, detail) = if settings_changed {
                    (
                        "Mouse settings saved to profile",
                        "The saved mouse settings were updated.",
                    )
                } else {
                    (
                        "Assignments saved to profile",
                        "The saved button assignments were updated.",
                    )
                };
                self.notices.push(
                    NoticeKind::Success,
                    title.into(),
                    detail.into(),
                    self.started.elapsed().as_millis() as u64,
                );
            }
            #[cfg(feature = "naga-side-button-editor")]
            AfterCommit::SideButtonSave(apply) => self.saved_side_button_commit = Some(apply),
            AfterCommit::Activate => {
                self.apply_profile_batch(None);
                self.drafts.clear();
                let route = self.route;
                self.navigate(route);
            }
            AfterCommit::Created(captured) => {
                self.apply_profile_batch(Some(captured));
            }
            AfterCommit::Save {
                device,
                profile,
                token,
                settings,
            } => {
                let Some(draft) = self.drafts.get_mut(&device) else {
                    return;
                };
                let unchanged = draft.retry_token() == token && draft.edited == settings;
                draft.acknowledge_saved(settings);
                if !unchanged {
                    self.workspace_failure(
                        "Earlier draft saved",
                        "Newer edits remain unsaved and were not applied",
                    );
                    return;
                }
                if let Some(saved) = self.workspace.profiles.iter_mut().find(|p| p.id == profile) {
                    let outcome = draft.save(device, saved, self.backend.as_mut());
                    self.record_apply_issue(&outcome);
                    let retry = self.retry_context(device, RetryKind::Save);
                    self.notice_apply(device, outcome, retry);
                }
            }
        }
    }
    fn apply_profile_batch(
        &mut self,
        captured: Option<Vec<(DeviceId, razinux_core::ProfileId, DeviceSettings)>>,
    ) {
        let Some(profile) = self
            .workspace
            .profiles
            .iter()
            .find(|p| Some(p.id) == self.workspace.active_profile)
            .cloned()
        else {
            return;
        };
        let mut outcomes = vec![];
        for (id, settings) in profile.devices {
            let capture = captured
                .as_ref()
                .and_then(|list| list.iter().find(|(device, _, _)| *device == id));
            let result = if let Some((_, token, previous)) = capture {
                if let Some(draft) = self.drafts.get_mut(&id) {
                    let same = draft.retry_token() == *token && draft.edited == *previous;
                    draft.acknowledge_saved(settings.clone());
                    if same {
                        let saved = self
                            .workspace
                            .profiles
                            .iter_mut()
                            .find(|p| p.id == profile.id)
                            .expect("committed profile exists");
                        draft.save(id, saved, self.backend.as_mut())
                    } else {
                        Err(BackendError::Stale)
                    }
                } else {
                    Err(BackendError::Stale)
                }
            } else {
                self.backend.apply(id, &settings)
            };
            self.record_apply_issue(&result);
            outcomes.push((id, result));
        }
        let total = outcomes.len();
        let applied = outcomes
            .iter()
            .filter(|(_, r)| {
                r.as_ref().is_ok_and(|r| {
                    r.capabilities
                        .iter()
                        .all(|c| c.outcome == ApplyOutcome::Applied)
                })
            })
            .count();
        let kind = if applied == total {
            NoticeKind::Success
        } else {
            NoticeKind::Failure
        };
        let imported = !profile.imported_mice.is_empty();
        let title = match (applied == total, imported) {
            (true, true) => "Profile activated",
            (true, false) => "Profile applied",
            (false, _) => "Some settings were not applied",
        };
        let mut detail = if total > 0 || !imported {
            format!("{applied} of {total} devices applied. Open Profiles for details.")
        } else {
            String::new()
        };
        if imported {
            if !detail.is_empty() {
                detail.push(' ');
            }
            let assigned = profile
                .imported_mice
                .values()
                .any(|mouse| mouse.target.is_some());
            detail.push_str(if assigned {
                "Imported mouse settings were kept for later."
            } else {
                "Unassigned mouse settings were kept for later."
            });
        }
        self.notices.push(
            kind,
            title.into(),
            detail,
            self.started.elapsed().as_millis() as u64,
        );
        self.profile_pages.tab = crate::ui::screens::profiles::Tab::Profiles;
        self.profile_application = Some(ProfileApplication {
            profile: profile.id,
            outcomes,
        });
    }
    fn refresh_idle_drafts(&mut self) {
        let active = self
            .workspace
            .profiles
            .iter()
            .find(|p| Some(p.id) == self.workspace.active_profile);
        for (id, draft) in &mut self.drafts {
            if draft.dock(false) == DockState::Hidden
                && let Some(settings) = active.and_then(|p| p.devices.get(id))
                && *settings != draft.edited
            {
                *draft = Draft::new(settings.clone());
            }
        }
    }
    fn record_apply_issue(&mut self, outcome: &Result<ApplyReport, BackendError>) {
        let error = match outcome {
            Err(error) => Some(error.to_string()),
            Ok(report)
                if report
                    .capabilities
                    .iter()
                    .any(|c| c.outcome != ApplyOutcome::Applied) =>
            {
                Some("Some device settings were not applied".into())
            }
            _ => None,
        };
        if let Some(error) = error {
            self.workspace_session.error = Some(error);
        }
    }
    fn workspace_progress(&mut self, title: &str, message: &str) {
        self.clear_workspace_progress();
        self.workspace_session.progress_notice = Some(self.notices.push(
            NoticeKind::Information,
            title.into(),
            message.into(),
            self.started.elapsed().as_millis() as u64,
        ));
    }
    fn clear_workspace_progress(&mut self) {
        if let Some(notice) = self.workspace_session.progress_notice.take() {
            self.notices.dismiss(notice);
        }
    }
    pub(super) fn workspace_failure(&mut self, title: &str, error: &str) {
        self.workspace_session.error = Some(error.into());
        self.notices.push(
            NoticeKind::Failure,
            title.into(),
            error.into(),
            self.started.elapsed().as_millis() as u64,
        );
    }
}
