//! Native capture integration; all resident IO remains in the owned worker.
use super::*;
use crate::{
    recording_control::Control,
    recording_io::{RecordingIo, Worker},
    workspace_connection::ServiceConfig,
};

impl DesktopApp {
    pub fn configure_macro_recording(&mut self, config: ServiceConfig) {
        self.native_macro_service = Some(config);
    }

    pub fn attach_macro_recorder(
        &mut self,
        io: Box<dyn RecordingIo>,
        new_macro: bool,
    ) -> Result<(), String> {
        if self.native_macro_pending()
            || self.macro_editor.recording()
            || self.macro_editor.testing()
            || self.workspace_busy()
            || self.file_write_busy()
        {
            return Err("Finish the current operation before choosing a recording source".into());
        }
        self.native_recording = Some(Control::new(io, new_macro));
        self.native_recording_open = true;
        self.native_recording_focus = true;
        Ok(())
    }

    pub(super) fn choose_native_macro_source(&mut self, new_macro: bool) -> Result<(), String> {
        if self.native_macro_pending() {
            return Err("Wait for the previous recorder to close".into());
        }
        let config = self.native_macro_service.clone().ok_or("The recording service is unavailable. Reopen Razinux after resolving the session service error.")?;
        self.attach_macro_recorder(Box::new(Worker::open(config)?), new_macro)
    }

    pub fn start_native_macro_recording(&mut self) -> Result<(), String> {
        let now_us = self.macro_editor.now_us;
        self.native_recording
            .as_mut()
            .ok_or("Choose a recording source first")?
            .start(&mut self.macro_editor, &self.workspace, now_us)?;
        self.native_recording_open = false;
        Ok(())
    }

    pub fn native_macro_pending(&self) -> bool {
        self.native_recording.as_ref().is_some_and(|c| !c.closed())
    }

    /// Normal window close keeps repainting until capture cleanup is observed.
    pub fn guard_macro_close(&mut self) -> bool {
        self.native_recording_open = false;
        if let Some(control) = &mut self.native_recording {
            if !control.closed()
                && !control.closing()
                && let Err(error) = control.close()
            {
                self.macro_editor.error = Some(error);
            }
            return !control.closed();
        }
        false
    }

    pub(super) fn poll_native_macro(&mut self, now_us: u64) {
        self.macro_pages.native_enabled = self.native_macro_enabled;
        let Some(control) = &mut self.native_recording else {
            return;
        };
        control.poll(&mut self.macro_editor, now_us);
        self.macro_pages.native_status = control.status.clone();
        if control.closed() {
            if let Some(error) = control.error.clone() {
                self.macro_editor.error = Some(error.clone());
                self.notices.push(
                    NoticeKind::Information,
                    "Recording unavailable".into(),
                    error,
                    now_us / 1000,
                );
            }
            self.native_recording = None;
            self.native_recording_open = false;
            self.macro_pages.native_status = None;
            if let Some(route) = self.native_recording_navigation.take() {
                self.navigate(route);
            }
        }
    }

    pub(super) fn show_native_macro_dialog(&mut self, ui: &mut eframe::egui::Ui) {
        use crate::ui::screens::macros::recording::{self, Action};
        if !self.native_recording_open {
            return;
        }
        let interactive = !self.workspace_busy() && !self.file_write_busy() && !self.search_open;
        let Some(control) = &mut self.native_recording else {
            return;
        };
        let action = recording::show(ui, control, interactive, self.native_recording_focus);
        self.native_recording_focus = false;
        let result = match action {
            Some(Action::Start) => self.start_native_macro_recording(),
            Some(Action::Refresh) => self
                .native_recording
                .as_mut()
                .expect("recorder exists")
                .refresh(),
            Some(Action::Cancel) => {
                self.guard_macro_close();
                Ok(())
            }
            None => Ok(()),
        };
        if let Err(error) = result
            && let Some(control) = &mut self.native_recording
        {
            control.error = Some(error);
        }
    }
}
