use super::*;
use crate::profile_files::{ImportDocument, SynapseImport, SynapseRecord};
use crate::ui::screens::profiles::{Action, Dialog, ProfileSource, Tab};
use razinux_core::{
    inventory::{InventoryPhase, UsbConnection, UsbConnectionId},
    ipc::NagaIdentityKey,
    synapse4::Synapse4File,
    workspace::{ProfileBundle, WorkspaceEdit, WorkspaceError},
};
use razinux_service::session::Client;

pub(super) struct NagaAssignment {
    profile: razinux_core::ProfileId,
    entry: DeviceId,
    connection: UsbConnectionId,
    generation: u64,
    read: crate::native_read::ConnectionRead<NagaIdentityKey>,
}

fn prepare_profile_with_links(
    prepare: impl Fn(bool) -> std::io::Result<ProfileBundle>,
) -> Result<(ProfileBundle, Option<String>), String> {
    match prepare(true) {
        Ok(draft) => Ok((draft, None)),
        Err(link_error) => prepare(false)
            .map(|draft| (draft, Some(link_error.to_string())))
            .map_err(|error| error.to_string()),
    }
}

impl DesktopApp {
    pub fn profile_file_busy(&self) -> bool {
        self.profile_writer.is_some()
    }
    fn export_finished(&mut self, result: Result<(), String>) {
        self.profile_pages.writing = false;
        match result {
            Ok(()) => {
                self.profile_pages.dialog = None;
                self.profile_pages.error = None;
                self.notices.push(
                    NoticeKind::Success,
                    "Profile exported".into(),
                    "The profile file was saved.".into(),
                    self.started.elapsed().as_millis() as u64,
                );
            }
            Err(error) => self.profile_pages.error = Some(error),
        }
    }
    pub fn finish_profile_files(&mut self) {
        self.profile_picker = None;
        if let Some(writer) = self.profile_writer.take() {
            self.export_finished(writer.finish());
        }
    }
    fn can_pick_window(&self) -> bool {
        self.route == Route::Page(RailPage::Profiles)
            && self.profile_pages.tab == Tab::Rules
            && self.profile_pages.dialog.is_none()
            && !self.search_open
            && !self.workspace_busy()
            && !self.file_write_busy()
            && self.workspace.fallback_profile.is_some()
    }

    fn picker_notice(&mut self, title: &str, detail: String) {
        self.notices.push(
            NoticeKind::Partial,
            title.into(),
            detail,
            self.started.elapsed().as_millis() as u64,
        );
    }

    pub fn guard_window_pick_close(&mut self) -> bool {
        let Some(picker) = &mut self.window_picker else {
            return false;
        };
        picker.draft_epoch = None;
        if picker.cancel_x11() {
            self.window_picker = None;
            return false;
        }
        if picker.close_warned {
            return false;
        }
        picker.close_warned = true;
        self.picker_notice(
            "Window selection in progress",
            "Press Escape to end KWin window selection, or close Razinux again to quit. If KWin is still waiting after quitting, press Escape.".into(),
        );
        true
    }

    fn poll_window_picker(&mut self) {
        let eligible = self.can_pick_window();
        let Some(picker) = &mut self.window_picker else {
            return;
        };
        // KWin keeps the input grab even if its caller disconnects. Retain the single
        // outstanding request until KWin replies, even after this draft becomes stale.
        if !eligible || picker.draft_epoch != Some(self.profile_pages.epoch) {
            picker.draft_epoch = None;
            picker.cancel_x11();
        }
        let current = picker.draft_epoch.is_some();
        let result = picker.poll();
        if let Some(result) = result {
            self.window_picker = None;
            match result {
                Ok(Some(class)) if current => {
                    if let Some(profile) = self.workspace.fallback_profile {
                        self.profile_pages.new_rule(profile, class);
                    }
                }
                Err(error) => self.picker_notice("Window selection unavailable", error),
                _ => {}
            }
        }
    }

    pub(super) fn poll_profile_page(&mut self) {
        self.poll_window_picker();
        self.poll_naga_assignment();
        if self.profile_pages.synapse_import.as_ref().is_some_and(|source| {
            !matches!(&self.profile_pages.dialog, Some(Dialog::Import { path, .. }) if *path == source.path)
        }) {
            self.profile_pages.synapse_import = None;
        }
        if let Some(result) = self.profile_writer.as_ref().and_then(|job| job.poll()) {
            self.profile_writer = None;
            self.export_finished(result);
        }
        if let Some((epoch, picker)) = &self.profile_picker {
            if *epoch != self.profile_pages.epoch
                || !matches!(
                    self.profile_pages.dialog,
                    Some(Dialog::Import { .. } | Dialog::Export { .. })
                )
            {
                self.profile_picker = None;
                self.profile_pages.picking = false;
            } else if let Some(result) = picker.poll() {
                self.profile_picker = None;
                self.profile_pages.picking = false;
                match result {
                    Ok(Some(path)) => match path.to_str() {
                        Some(path) => {
                            let path = path.to_owned();
                            match &mut self.profile_pages.dialog {
                                Some(Dialog::Import {
                                    path: slot, bundle, ..
                                }) => {
                                    *slot = path.clone();
                                    *bundle = None;
                                    self.start_profile_read(path);
                                }
                                Some(Dialog::Export {
                                    path: slot,
                                    replace,
                                    ..
                                }) => {
                                    *slot = path;
                                    *replace = false;
                                }
                                _ => {}
                            }
                        }
                        None => {
                            self.profile_pages.error =
                                Some("Choose a profile file with a Unicode name".into())
                        }
                    },
                    Ok(None) => {}
                    Err(error) => self.profile_pages.error = Some(error),
                }
            }
        }
        if let Some((epoch, job)) = &self.profile_reader {
            if *epoch != self.profile_pages.epoch
                || !matches!(&self.profile_pages.dialog, Some(Dialog::Import { path,.. }) if path==job.path())
            {
                self.profile_reader = None;
                self.profile_pages.loading = false;
            } else if let Some(result) = job.poll() {
                self.profile_reader = None;
                self.profile_pages.loading = false;
                match result {
                    Ok(ImportDocument::Razinux(bundle)) => {
                        if let Some(Dialog::Import { bundle: slot, .. }) =
                            &mut self.profile_pages.dialog
                        {
                            *slot = Some(*bundle);
                        }
                        self.profile_pages.error = None;
                    }
                    Ok(ImportDocument::Synapse(file)) => {
                        if let Some(Dialog::Import { path, .. }) = &self.profile_pages.dialog {
                            self.profile_pages.synapse_import =
                                Some(SynapseImport::new(path.clone(), file));
                            self.prepare_synapse_record(0);
                        }
                    }
                    Err(error) => self.profile_pages.error = Some(error),
                }
            }
        }
        if self.profile_pages.waiting && !self.workspace_busy() {
            self.profile_pages.waiting = false;
            if self.workspace_change.take().is_some() {
                self.profile_pages.dialog = None;
                self.profile_pages.error = None;
            } else {
                self.profile_pages.error = self.workspace_error().map(str::to_owned);
            }
        }
    }
    fn start_profile_read(&mut self, path: String) {
        // A new explicit choice supersedes the earlier read. Dropping its
        // receiver is safe: file reads have no side effects.
        self.profile_reader = None;
        self.profile_pages.synapse_import = None;
        if let Some(Dialog::Import { bundle, .. }) = &mut self.profile_pages.dialog {
            *bundle = None;
        }
        match crate::profile_files::ReadJob::start(path) {
            Ok(job) => {
                self.profile_reader = Some((self.profile_pages.epoch, job));
                self.profile_pages.loading = true;
                self.profile_pages.error = None;
            }
            Err(error) => self.profile_pages.error = Some(error),
        }
    }

    fn prepare_synapse_record(&mut self, index: usize) {
        let Some(source) = &mut self.profile_pages.synapse_import else {
            return;
        };
        let Some(Dialog::Import { path, bundle, .. }) = &mut self.profile_pages.dialog else {
            return;
        };
        if *path != source.path {
            return;
        }
        let Some(choice) = source.choices.get(index) else {
            return;
        };
        source.selected = index;
        *bundle = None;
        source.macro_draft = None;
        source.linked_macro_warning = None;
        source.skipped_key_assignments = 0;
        source.skipped_button_assignments = 0;
        source.skipped_macro_assignments = 0;
        let index = match choice.record {
            SynapseRecord::Macro(index) => {
                match source.file.draft_standard_macro(index) {
                    Ok(draft) => {
                        source.macro_draft = Some(draft);
                        self.profile_pages.error = None;
                    }
                    Err(error) => self.profile_pages.error = Some(error.to_string()),
                }
                return;
            }
            SynapseRecord::Profile(index) => index,
        };
        if razinux_core::workspace::SavedMatModel::from_product(source.file.product_id).is_some() {
            match source.file.draft_mat_profile(index) {
                Ok(draft) => {
                    *bundle = Some(draft);
                    self.profile_pages.error = None;
                }
                Err(error) => self.profile_pages.error = Some(error.to_string()),
            }
            return;
        }
        if razinux_core::workspace::SavedHeadsetModel::from_product(source.file.product_id)
            .is_some()
        {
            match source.file.draft_headset_profile(index) {
                Ok(draft) => {
                    *bundle = Some(draft);
                    self.profile_pages.error = None;
                }
                Err(error) => self.profile_pages.error = Some(error.to_string()),
            }
            return;
        }
        if razinux_core::workspace::DigitalKeyboardModel::from_product(source.file.product_id)
            .is_some()
        {
            match source.file.draft_digital_keyboard_family_profile(index) {
                Ok(import) => {
                    *bundle = Some(import.bundle);
                    source.skipped_key_assignments = import.skipped_assignments;
                    self.profile_pages.error = None;
                }
                Err(error) => self.profile_pages.error = Some(error.to_string()),
            }
            return;
        }
        if source.file.product_id == razinux_core::synapse4::BLACKWIDOW_V4_PROFILE_PRODUCT {
            match source.file.draft_blackwidow_v4_profile(index) {
                Ok(import) => {
                    *bundle = Some(import.bundle);
                    source.skipped_key_assignments = import.skipped_assignments;
                    self.profile_pages.error = None;
                }
                Err(error) => self.profile_pages.error = Some(error.to_string()),
            }
            return;
        }
        if razinux_core::workspace::AnalogKeyboardModel::from_product(source.file.product_id)
            .is_some()
        {
            match source.file.draft_huntsman_profile_report(index) {
                Ok(import) => {
                    *bundle = Some(import.bundle);
                    source.skipped_macro_assignments = import.skipped_macro_assignments;
                    source.skipped_key_assignments = import.skipped_key_assignments;
                    self.profile_pages.error = None;
                }
                Err(error) => self.profile_pages.error = Some(error.to_string()),
            }
            return;
        }
        use razinux_core::synapse4::{
            BASILISK_V3_PROFILE_PRODUCT, COBRA_PRO_PROFILE_PRODUCT,
            DEATHADDER_V3_PRO_HYPERPOLLING_PROFILE_PRODUCT, DEATHADDER_V3_PRO_PROFILE_PRODUCT,
            LEGACY_PRO_MOUSE_PROFILE_PRODUCTS, NAGA_V2_HYPERSPEED_PROFILE_PRODUCT,
            NAGA_V2_PRO_PROFILE_PRODUCT, OROCHI_V2_PROFILE_PRODUCTS, VIPER_MINI_PROFILE_PRODUCT,
            VIPER_V3_PRO_PROFILE_PRODUCT,
        };
        if source.file.product_id
            == razinux_core::synapse4::DEATHADDER_V3_HYPERSPEED_PROFILE_PRODUCT
        {
            match source.file.draft_deathadder_v3_hyperspeed_profile(index) {
                Ok(import) => {
                    *bundle = Some(import.bundle);
                    source.skipped_button_assignments = import.skipped_assignments;
                    source.skipped_macro_assignments = import.skipped_macro_assignments;
                    self.profile_pages.error = None;
                }
                Err(error) => self.profile_pages.error = Some(error.to_string()),
            }
            return;
        }
        if LEGACY_PRO_MOUSE_PROFILE_PRODUCTS.contains(&source.file.product_id) {
            match source.file.draft_legacy_pro_mouse_profile(index) {
                Ok(import) => {
                    *bundle = Some(import.bundle);
                    source.skipped_button_assignments = import.skipped_button_assignments;
                    source.skipped_macro_assignments = import.skipped_macro_assignments;
                    self.profile_pages.error = None;
                }
                Err(error) => self.profile_pages.error = Some(error.to_string()),
            }
            return;
        }
        if source.file.product_id == NAGA_V2_HYPERSPEED_PROFILE_PRODUCT
            || OROCHI_V2_PROFILE_PRODUCTS.contains(&source.file.product_id)
        {
            match source.file.draft_hyperspeed_mouse_profile(index) {
                Ok(import) => {
                    *bundle = Some(import.bundle);
                    source.skipped_button_assignments = import.skipped_button_assignments;
                    source.skipped_macro_assignments = import.skipped_macro_assignments;
                    self.profile_pages.error = None;
                }
                Err(error) => self.profile_pages.error = Some(error.to_string()),
            }
            return;
        }
        if source.file.product_id == NAGA_V2_PRO_PROFILE_PRODUCT {
            match source.file.draft_naga_v2_pro_profile(index) {
                Ok(import) => {
                    *bundle = Some(import.bundle);
                    source.skipped_button_assignments = import.skipped_button_assignments;
                    self.profile_pages.error = None;
                }
                Err(error) => self.profile_pages.error = Some(error.to_string()),
            }
            return;
        }
        let mouse_import = match source.file.product_id {
            BASILISK_V3_PROFILE_PRODUCT => {
                Some(source.file.draft_basilisk_v3_profile_report(index))
            }
            VIPER_MINI_PROFILE_PRODUCT => Some(source.file.draft_viper_mini_profile_report(index)),
            VIPER_V3_PRO_PROFILE_PRODUCT => {
                Some(source.file.draft_viper_v3_pro_profile_report(index))
            }
            DEATHADDER_V3_PRO_PROFILE_PRODUCT | DEATHADDER_V3_PRO_HYPERPOLLING_PROFILE_PRODUCT => {
                Some(source.file.draft_deathadder_v3_pro_profile_report(index))
            }
            _ => None,
        };
        if let Some(result) = mouse_import {
            match result {
                Ok(import) => {
                    *bundle = Some(import.bundle);
                    source.skipped_macro_assignments = import.skipped_macro_assignments;
                    self.profile_pages.error = None;
                }
                Err(error) => self.profile_pages.error = Some(error.to_string()),
            }
            return;
        }
        let prepared = (|| {
            if source.file.product_id == COBRA_PRO_PROFILE_PRODUCT {
                return prepare_profile_with_links(|with_macros| {
                    if with_macros {
                        source.file.draft_cobra_pro_profile_with_macros(index)
                    } else {
                        source.file.draft_cobra_pro_profile(index)
                    }
                });
            }
            let template = self
                .workspace
                .active_profile
                .map(|active| self.workspace.export_profile(active))
                .transpose()
                .map_err(|error| error.to_string())?;
            let target = template.and_then(|candidate| {
                Synapse4File::naga_template_device(&candidate.profile)
                    .map(|device| (device, candidate))
            });
            let prepare = |with_macros| match &target {
                Some((device, template)) if with_macros => source
                    .file
                    .draft_naga_wired_profile_with_macros(index, *device, template.clone()),
                Some((device, template)) => {
                    source
                        .file
                        .draft_naga_wired_profile(index, *device, template.clone())
                }
                None => source
                    .file
                    .draft_unbound_naga_wired_profile(index, with_macros),
            };
            prepare_profile_with_links(prepare)
        })();
        match prepared {
            Ok((draft, link_warning)) => {
                *bundle = Some(draft);
                source.linked_macro_warning = link_warning;
                self.profile_pages.error = None;
            }
            Err(error) => self.profile_pages.error = Some(error),
        }
    }

    pub(super) fn wired_profile_targets(&self) -> Vec<UsbConnection> {
        if self.native_service.is_none() {
            return Vec::new();
        }
        self.backend
            .inventory()
            .filter(|view| view.status.phase == InventoryPhase::Ready)
            .and_then(|view| view.usb_connections().ok())
            .unwrap_or_default()
            .into_iter()
            .filter(UsbConnection::supports_naga_wired_identity_read)
            .collect()
    }

    fn start_naga_assignment(
        &mut self,
        profile: razinux_core::ProfileId,
        entry: DeviceId,
        connection: UsbConnectionId,
    ) -> Result<(), &'static str> {
        let config = self
            .native_service
            .as_ref()
            .ok_or("Device control is unavailable")?;
        let generation = self
            .saved_workspace_generation()
            .ok_or("The saved workspace is unavailable")?;
        if !self
            .wired_profile_targets()
            .iter()
            .any(|target| target.handle == connection)
        {
            return Err("The selected wired Naga Pro is no longer connected");
        }
        let mut read = crate::native_read::ConnectionRead::default();
        read.start(
            connection,
            config,
            "Naga Pro identity",
            Client::start_naga_identity_read,
            Client::poll_naga_identity_read,
        );
        self.naga_assignment = Some(NagaAssignment {
            profile,
            entry,
            connection,
            generation,
            read,
        });
        Ok(())
    }

    fn poll_naga_assignment(&mut self) {
        let Some(mut pending) = self.naga_assignment.take() else {
            return;
        };
        let title = "Could not assign profile";
        if self.saved_workspace_generation() != Some(pending.generation) {
            self.workspace_failure(title, "The workspace changed during the identity read");
            return;
        }
        if !self
            .wired_profile_targets()
            .iter()
            .any(|target| target.handle == pending.connection)
        {
            self.workspace_failure(title, "The selected wired Naga Pro is no longer connected");
            return;
        }
        pending.read.poll(Some(pending.connection));
        let Some(result) = pending.read.take_result(pending.connection) else {
            self.naga_assignment = Some(pending);
            return;
        };
        let target = match result {
            Ok(target) => target,
            Err(error) => {
                self.workspace_failure(title, &error);
                return;
            }
        };
        let Some(mouse) = self
            .workspace
            .profiles
            .iter()
            .find(|profile| profile.id == pending.profile)
            .and_then(|profile| profile.imported_mice.get(&pending.entry))
        else {
            self.workspace_failure(title, "The imported profile entry no longer exists");
            return;
        };
        if mouse.target == Some(target) {
            self.notices.push(
                NoticeKind::Success,
                "Profile already assigned".into(),
                "The profile is assigned to this wired Naga Pro.".into(),
                self.started.elapsed().as_millis() as u64,
            );
        } else if let Err(error) = self.edit_workspace(WorkspaceEdit::AssignImportedNaga {
            profile: pending.profile,
            entry: pending.entry,
            target,
        }) {
            self.workspace_failure(title, &error.to_string());
        }
    }

    pub(super) fn profile_actions(&mut self, actions: Vec<Action>) {
        if self.workspace_busy()
            || self.file_write_busy()
            || self.search_open
            || self.naga_assignment.is_some()
        {
            return;
        }
        for action in actions {
            let result = match action {
                Action::Activate(id) => self.activate_profile(id),
                Action::EditSavedMouse(profile, device) => {
                    if let Some(saved) = self
                        .workspace
                        .profiles
                        .iter()
                        .find(|saved| saved.id == profile)
                    {
                        self.navigate(crate::ui::screens::profiles::saved_mouse_route(
                            saved, device,
                        ));
                    }
                    break;
                }
                Action::EditSavedKeyboard(profile, device) => {
                    self.navigate(Route::SavedKeyboardKeys(profile, device));
                    break;
                }
                Action::EditSavedMat(profile, device) => {
                    self.navigate(Route::SavedMatLighting(profile, device));
                    break;
                }
                Action::EditSavedHeadset(profile, device) => {
                    self.navigate(Route::SavedHeadsetAudio(profile, device));
                    break;
                }
                Action::AssignNaga(profile, entry, connection) => {
                    if let Err(error) = self.start_naga_assignment(profile, entry, connection) {
                        self.workspace_failure("Could not assign profile", error);
                    }
                    break;
                }
                Action::Create {
                    name,
                    description,
                    source,
                } => match source {
                    ProfileSource::CurrentSettings => {
                        self.save_current_as_profile(name, description)
                    }
                    ProfileSource::NagaDefaults => self.save_profile_preset(
                        ProfileBundle::naga_default_profile(name),
                        description,
                    ),
                    ProfileSource::ViperMiniDefaults => self.save_profile_preset(
                        ProfileBundle::viper_mini_default_profile(name),
                        description,
                    ),
                    ProfileSource::BasiliskV3Defaults => self.save_profile_preset(
                        ProfileBundle::basilisk_v3_default_profile(name),
                        description,
                    ),
                    ProfileSource::CobraProDefaults => self.save_profile_preset(
                        ProfileBundle::cobra_pro_default_profile(name),
                        description,
                    ),
                    ProfileSource::DeathAdderV3ProDefaults => self.save_profile_preset(
                        ProfileBundle::deathadder_v3_pro_default_profile(name),
                        description,
                    ),
                    ProfileSource::DeathAdderV3ProHyperPollingDefaults => self.save_profile_preset(
                        ProfileBundle::deathadder_v3_pro_hyperpolling_default_profile(name),
                        description,
                    ),
                    ProfileSource::HuntsmanV3ProDefaults => self.save_profile_preset(
                        ProfileBundle::huntsman_v3_pro_default_profile(name),
                        description,
                    ),
                    ProfileSource::MouseDefaults(product) => {
                        ProfileBundle::mouse_default_profile(name, product)
                            .ok_or(WorkspaceError::Missing.into())
                            .and_then(|bundle| self.save_profile_preset(bundle, description))
                    }
                    ProfileSource::KeyboardDefaults(product) => {
                        ProfileBundle::keyboard_default_profile(name, product)
                            .ok_or(WorkspaceError::Missing.into())
                            .and_then(|bundle| self.save_profile_preset(bundle, description))
                    }
                    ProfileSource::MatDefaults(model) => self.save_profile_preset(
                        ProfileBundle::mat_default_profile(name, model),
                        description,
                    ),
                    ProfileSource::AudioDefaults(model) => {
                        ProfileBundle::headset_default_profile(name, model)
                            .ok_or(WorkspaceError::Missing.into())
                            .and_then(|bundle| self.save_profile_preset(bundle, description))
                    }
                },
                Action::Edit(edit) => self.edit_workspace(edit),
                Action::Import(bundle, policy) => self.import_workspace_profile(bundle, policy),
                Action::Load(path) => {
                    self.start_profile_read(path);
                    continue;
                }
                Action::SelectSynapseRecord(index) => {
                    self.prepare_synapse_record(index);
                    continue;
                }
                Action::PickWindow => {
                    if self.window_picker.is_none() && self.can_pick_window() {
                        match crate::window_picker::WindowPicker::start(self.profile_pages.epoch) {
                            Ok(picker) => self.window_picker = Some(picker),
                            Err(error) => {
                                self.picker_notice("Could not start window selection", error)
                            }
                        }
                    }
                    continue;
                }
                Action::ChooseFile => {
                    let selection = match &self.profile_pages.dialog {
                        Some(Dialog::Import { .. }) => crate::file_picker::Selection::Open,
                        Some(Dialog::Export { bundle, .. }) => crate::file_picker::Selection::Save(
                            format!("{}.json", bundle.profile.name.replace(['/', '\\'], "_")),
                        ),
                        _ => continue,
                    };
                    if self.profile_picker.is_none() {
                        match crate::file_picker::Picker::start(selection) {
                            Ok(picker) => {
                                self.profile_picker = Some((self.profile_pages.epoch, picker));
                                self.profile_pages.picking = true;
                                self.profile_pages.error = None;
                            }
                            Err(error) => self.profile_pages.error = Some(error),
                        }
                    }
                    continue;
                }
                Action::BeginExport(id) => {
                    match self.workspace.export_profile(id) {
                        Ok(bundle) => self.profile_pages.open(Dialog::Export {
                            path: String::new(),
                            bundle,
                            replace: false,
                        }),
                        Err(error) => {
                            self.workspace_failure("Could not export profile", &error.to_string())
                        }
                    }
                    continue;
                }
                Action::Write(path, bundle, replace) => {
                    match crate::profile_files::WriteJob::start(path, bundle, replace) {
                        Ok(job) => {
                            self.profile_writer = Some(job);
                            self.profile_pages.writing = true;
                            self.profile_pages.error = None;
                        }
                        Err(error) => self.profile_pages.error = Some(error),
                    }
                    continue;
                }
            };
            match result {
                Ok(CommitStatus::Pending) => {
                    if self.profile_pages.dialog.is_some() {
                        self.profile_pages.waiting = true;
                    }
                }
                Ok(CommitStatus::Complete) => {
                    self.profile_pages.dialog = None;
                    self.profile_pages.error = None;
                    self.workspace_change = None;
                }
                Err(error) => {
                    if self.profile_pages.dialog.is_some() {
                        self.profile_pages.error = Some(error.to_string());
                    } else {
                        self.workspace_failure("Could not change profile", &error.to_string());
                    }
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn pending_window() -> (
        DesktopApp,
        std::sync::mpsc::Sender<crate::window_picker::Selection>,
    ) {
        let mut app = DesktopApp::demo();
        app.navigate(Route::Page(RailPage::Profiles));
        app.profile_pages.tab = Tab::Rules;
        let (send, receive) = std::sync::mpsc::channel();
        app.window_picker = Some(crate::window_picker::WindowPicker::pending(
            app.profile_pages.epoch,
            receive,
        ));
        (app, send)
    }

    #[test]
    fn window_selection_opens_an_editable_draft_and_only_save_persists_it() {
        let (mut app, send) = pending_window();
        let initial = app.workspace.rules.len();
        let class = format!("Org.Example.{}", "界".repeat(130));
        send.send(Ok(Some(class.clone()))).unwrap();
        app.poll_profile_page();
        let Some(Dialog::Rule(rule)) = &mut app.profile_pages.dialog else {
            panic!("missing rule draft")
        };
        assert_eq!(rule.window_class, class);
        assert_eq!(rule.label.chars().count(), 128);
        assert_eq!(Some(rule.profile), app.workspace.fallback_profile);
        assert_eq!(app.workspace.rules.len(), initial);
        rule.label = "My application".into();
        let edit = razinux_core::workspace::WorkspaceEdit::PutRule(rule.clone());
        app.profile_actions(vec![Action::Edit(edit)]);
        assert!(
            app.workspace
                .rules
                .iter()
                .any(|r| r.window_class == class && r.label == "My application")
        );
    }

    #[test]
    fn replaced_rule_draft_discards_older_window_selection() {
        let (mut app, send) = pending_window();
        app.profile_pages
            .new_rule(app.workspace.fallback_profile.unwrap(), "MyDraft".into());
        app.poll_profile_page();
        assert!(app.window_picker.is_some());
        send.send(Ok(Some("OldSelection".into()))).unwrap();
        app.poll_profile_page();
        assert!(app.window_picker.is_none());
        assert!(
            matches!(&app.profile_pages.dialog, Some(Dialog::Rule(r)) if r.window_class == "MyDraft")
        );
    }

    #[test]
    fn cancellation_and_explicit_close_do_not_create_rules_or_trap_quit() {
        let (mut app, send) = pending_window();
        send.send(Ok(None)).unwrap();
        app.poll_profile_page();
        assert!(app.profile_pages.dialog.is_none());

        let (mut app, send) = pending_window();
        let original = app.workspace.rules.clone();
        assert!(app.guard_window_pick_close());
        assert!(
            !app.guard_window_pick_close(),
            "a second close may proceed to the remaining close guards"
        );
        app.poll_profile_page();
        assert!(
            app.window_picker.is_some(),
            "keep the compositor request alive while the app stays open"
        );
        send.send(Ok(Some("Late".into()))).unwrap();
        app.poll_profile_page();
        assert!(app.window_picker.is_none());
        assert!(app.profile_pages.dialog.is_none());
        assert_eq!(app.workspace.rules, original);
    }

    #[test]
    fn a_new_file_choice_replaces_an_older_read_without_publishing_stale_results() {
        use razinux_core::workspace::ImportConflict;
        let mut app = DesktopApp::demo();
        let bundle = app
            .workspace
            .export_profile(app.workspace.profiles[0].id)
            .unwrap();
        let file = std::env::temp_dir().join(format!(
            "razinux-new-choice-{}.json",
            razinux_core::ProfileId::new_v4()
        ));
        crate::profile_files::write_profile(&file, &bundle, false).unwrap();
        app.profile_pages.open(Dialog::Import {
            path: "/missing-old-choice.json".into(),
            bundle: None,
            policy: ImportConflict::KeepBoth,
        });
        app.start_profile_read("/missing-old-choice.json".into());
        if let Some(Dialog::Import { path, .. }) = &mut app.profile_pages.dialog {
            *path = file.to_str().unwrap().into();
        }
        app.start_profile_read(file.to_str().unwrap().into());
        let deadline = Instant::now() + std::time::Duration::from_secs(3);
        while app.profile_pages.loading {
            assert!(Instant::now() < deadline);
            app.poll_profile_page();
            std::thread::yield_now();
        }
        assert!(app.profile_pages.error.is_none());
        assert!(
            matches!(&app.profile_pages.dialog, Some(Dialog::Import { bundle: Some(actual), .. }) if actual == &bundle)
        );
        std::fs::remove_file(file).unwrap();
    }
}
