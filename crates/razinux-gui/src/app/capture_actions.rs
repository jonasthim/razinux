//! Capture side effects and export acknowledgement are owned by the desktop.
use super::*;
use crate::ui::screens::capture::{AfterStop, Dialog};
impl DesktopApp {
    pub(super) fn open_capture(&mut self, device: DeviceId) {
        let now = self.started.elapsed().as_millis() as u64;
        if let Err(error) = self.begin_capture(device, now) {
            self.capture_pages.error = Some(error);
        }
    }
    pub(super) fn capture_action(&mut self, action: crate::ui::screens::capture::Action) {
        use crate::ui::screens::capture::Action;
        if self.search_open || self.workspace_busy() || self.file_write_busy() {
            return;
        }
        let now = self.started.elapsed().as_millis() as u64;
        let result = match action {
            Action::Start => {
                if let Route::Capture(id) = self.route {
                    self.begin_capture(id, now)
                } else {
                    Ok(())
                }
            }
            Action::StopAndSave => {
                self.stop_capture_and_export(now);
                Ok(())
            }
            Action::Cancel => {
                self.cancel_capture();
                Ok(())
            }
            Action::Mark => {
                let label = self.capture_pages.next_change.clone();
                let result = self.capture.mark(self.backend.as_mut(), now, &label);
                if result.is_ok() {
                    self.capture_pages.next_change.clear();
                }
                result
            }
            Action::Export => {
                self.capture_pages.open_export();
                Ok(())
            }
            Action::Discard => {
                self.capture_picker = None;
                self.capture_pages.epoch = self.capture_pages.epoch.wrapping_add(1);
                self.capture_pages.dialog = Some(Dialog::Discard);
                self.capture_pages.focus_cancel = true;
                Ok(())
            }
            Action::ConfirmDiscard => {
                let result = self.capture.discard_completed();
                if result.is_ok() {
                    self.capture_pages.close_dialog();
                }
                result
            }
            Action::CloseDialog => {
                self.capture_picker = None;
                self.capture_pages.close_dialog();
                Ok(())
            }
            Action::ChooseFile => {
                if self.capture_picker.is_none()
                    && matches!(self.capture_pages.dialog, Some(Dialog::Export { .. }))
                {
                    match crate::file_picker::Picker::start(
                        crate::file_picker::Selection::SaveCapture("razinux-capture.json".into()),
                    ) {
                        Ok(picker) => {
                            self.capture_picker = Some((self.capture_pages.epoch, picker));
                            self.capture_pages.picking = true;
                            self.capture_pages.error = None;
                            Ok(())
                        }
                        Err(error) => Err(error),
                    }
                } else {
                    Ok(())
                }
            }
            Action::Write => {
                if let Some(Dialog::Export { path, replace }) = &self.capture_pages.dialog {
                    self.write_capture(path.clone(), *replace)
                } else {
                    Ok(())
                }
            }
        };
        if let Err(error) = result {
            self.capture_pages.error = Some(error);
        }
    }
    pub fn file_write_busy(&self) -> bool {
        self.profile_file_busy() || self.capture_writer.is_some() || self.login_startup.pending()
    }
    pub fn begin_capture(&mut self, device: DeviceId, now_ms: u64) -> Result<(), String> {
        if self.workspace_busy() || self.file_write_busy() {
            return Err("Another save is in progress".into());
        }
        if self.capture.active() {
            return Err("Stop the current capture before starting another".into());
        }
        if self.capture.has_unsaved() {
            if let Some(id) = self.capture.snapshot().map(|c| c.device) {
                self.navigate(Route::Capture(id));
            }
            return Err("Export or discard the previous capture first".into());
        }
        let route = Route::Capture(device);
        self.navigate(route);
        if self.route != route {
            return Err("Finish the current operation before capturing".into());
        }
        self.capture.start(self.backend.as_mut(), device, now_ms)?;
        self.capture_picker = None;
        self.capture_pages.close_dialog();
        self.capture_pages.next_change.clear();
        Ok(())
    }
    fn resolve_capture_stop(&mut self) {
        if self.capture.active() {
            return;
        }
        if let Some(after) = self.capture_pages.after_stop.take() {
            match after {
                AfterStop::Export => {
                    if let Some(id) = self.capture.document().map(|d| d.capture.device) {
                        self.navigate(Route::Capture(id));
                        self.capture_pages.open_export();
                    }
                }
                AfterStop::Cancel => self.navigate(Route::Page(RailPage::Settings)),
            }
        }
    }
    pub fn poll_capture_tools(&mut self, now_ms: u64) {
        let _ = self.capture.poll(self.backend.as_mut(), now_ms);
        self.resolve_capture_stop();
        if let Some(result) = self.capture_writer.as_ref().and_then(|(_, job)| job.poll()) {
            let (id, _) = self.capture_writer.take().expect("writer checked");
            self.capture_export_finished(id, result);
        }
        if let Some((epoch, picker)) = &self.capture_picker {
            if *epoch != self.capture_pages.epoch
                || !matches!(self.capture_pages.dialog, Some(Dialog::Export { .. }))
            {
                self.capture_picker = None;
                self.capture_pages.picking = false;
            } else if let Some(result) = picker.poll() {
                self.capture_picker = None;
                self.capture_pages.picking = false;
                match result {
                    Ok(Some(path)) => match path.into_os_string().into_string() {
                        Ok(path) => {
                            if let Some(Dialog::Export {
                                path: slot,
                                replace,
                            }) = &mut self.capture_pages.dialog
                            {
                                *slot = path;
                                *replace = false;
                            }
                        }
                        Err(_) => {
                            self.capture_pages.error =
                                Some("Choose a capture file with a Unicode name".into())
                        }
                    },
                    Ok(None) => {}
                    Err(error) => self.capture_pages.error = Some(error),
                }
            }
        }
    }
    pub fn stop_capture_and_export(&mut self, now_ms: u64) {
        self.capture_pages.after_stop = Some(AfterStop::Export);
        let _ = self.capture.stop_at(self.backend.as_mut(), now_ms);
        self.resolve_capture_stop();
    }
    pub fn cancel_capture(&mut self) {
        self.capture_pages.after_stop = Some(AfterStop::Cancel);
        if self.capture.active() {
            let _ = self.capture.cancel(self.backend.as_mut());
        }
        self.resolve_capture_stop();
    }
    pub fn write_capture(&mut self, path: String, replace: bool) -> Result<(), String> {
        if self.file_write_busy() || self.capture.active() {
            return Err("Stop the capture and finish pending saves before exporting".into());
        }
        let id = self
            .capture
            .completed_id()
            .ok_or("No capture is available to export")?;
        let document = self
            .capture
            .document()
            .ok_or("No capture is available to export")?
            .clone();
        let job = crate::capture_files::WriteJob::start(path, document, replace)?;
        self.capture_picker = None;
        self.capture_pages.picking = false;
        self.capture_writer = Some((id, job));
        self.capture_pages.writing = true;
        self.capture_pages.error = None;
        Ok(())
    }
    fn capture_export_finished(&mut self, id: razinux_core::ProfileId, result: Result<(), String>) {
        self.capture_pages.writing = false;
        match result{
            Ok(()) if self.capture.ack_export(id)=>{
                self.capture_pages.close_dialog();
                self.notices.push(NoticeKind::Success,"Capture exported".into(),"The capture file was saved.".into(),self.started.elapsed().as_millis() as u64);
            },
            Ok(())=>self.capture_pages.error=Some("The exported file belongs to an earlier capture. The current capture is still unsaved.".into()),
            Err(error)=>self.capture_pages.error=Some(error),
        }
    }
    pub fn finish_capture_files(&mut self) {
        self.capture_picker = None;
        self.capture_pages.picking = false;
        if let Some((id, job)) = self.capture_writer.take() {
            self.capture_export_finished(id, job.finish());
        }
    }
    pub fn guard_capture_close(&mut self) -> bool {
        if self.capture_writer.is_some() {
            return false;
        }
        if self.capture.active() {
            self.capture_pages.after_stop = Some(AfterStop::Export);
            let now = self.started.elapsed().as_millis() as u64;
            let _ = self.capture.stop_at(self.backend.as_mut(), now);
            self.resolve_capture_stop();
        }
        if self.capture.active() || self.capture.has_unsaved() {
            if let Some(id) = self.capture.snapshot().map(|c| c.device) {
                self.navigate(Route::Capture(id));
            }
            if !self.capture.active() {
                self.capture_pages.open_export();
            }
            self.capture_pages.error =
                Some("Export or discard this capture before closing.".into());
            true
        } else {
            self.capture_picker = None;
            self.capture_pages.picking = false;
            false
        }
    }
}
