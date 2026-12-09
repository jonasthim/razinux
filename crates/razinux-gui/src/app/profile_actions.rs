use super::*;
use crate::ui::screens::profiles::{Action, Dialog};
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
    pub(super) fn poll_profile_page(&mut self) {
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
                    Ok(bundle) => {
                        if let Some(Dialog::Import { bundle: slot, .. }) =
                            &mut self.profile_pages.dialog
                        {
                            *slot = Some(bundle);
                        }
                        self.profile_pages.error = None;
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
    pub(super) fn profile_actions(&mut self, actions: Vec<Action>) {
        if self.workspace_busy() || self.profile_file_busy() || self.search_open {
            return;
        }
        for action in actions {
            let result = match action {
                Action::Activate(id) => self.activate_profile(id),
                Action::Create(name, description) => {
                    self.save_current_as_profile(name, description)
                }
                Action::Edit(edit) => self.edit_workspace(edit),
                Action::Import(bundle, policy) => self.import_workspace_profile(bundle, policy),
                Action::Load(path) => {
                    self.start_profile_read(path);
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
