use super::*;
use crate::native_macro_test::{TestOutcome, TestRun};
use crate::ui::screens::macros::{Action, Dialog};
use razinux_core::workspace::WorkspaceEdit;
impl DesktopApp {
    pub fn save_macro(&mut self) -> Result<CommitStatus, WorkspaceActionError> {
        if self.macro_editor.recording() || self.macro_editor.testing() {
            return Err(WorkspaceActionError::Busy);
        }
        let value = self
            .macro_editor
            .draft
            .as_ref()
            .ok_or(razinux_core::workspace::WorkspaceError::Missing)?
            .edited
            .clone();
        let mut next = self.workspace.clone();
        let result = next.edit(WorkspaceEdit::PutMacro(value.clone()))?;
        self.begin_commit(
            next,
            workspace_actions::AfterCommit::MacroSave(value),
            result,
        )
    }
    pub fn delete_macro(
        &mut self,
        id: razinux_core::ProfileId,
    ) -> Result<CommitStatus, WorkspaceActionError> {
        if self.macro_editor.recording() || self.macro_editor.testing() || self.macro_editor.dirty()
        {
            return Err(WorkspaceActionError::UnsavedChanges);
        }
        let mut next = self.workspace.clone();
        let result = next.edit(WorkspaceEdit::DeleteMacro { id, unassign: true })?;
        self.guard_replaced_drafts(&next)?;
        self.begin_commit(next, workspace_actions::AfterCommit::MacroDelete, result)
    }
    pub(super) fn macro_frame(&mut self, ui: &mut eframe::egui::Ui) {
        if self.macro_pages.waiting && !self.workspace_busy() {
            self.macro_pages.waiting = false;
            self.macro_editor.error = self.workspace_error().map(str::to_owned);
        }
        use crate::ui::theme::{macros as p, metrics as m};
        let (now, focused, modifiers, events) = ui.input(|i| {
            (
                frame_time_us(i.time),
                i.focused,
                i.modifiers,
                i.events.clone(),
            )
        });
        let now = match now {
            Ok(now) => now,
            Err(error) => {
                self.guard_macro_close();
                let _ = self.macro_editor.stop_recording(self.macro_editor.now_us);
                let _ = self.macro_editor.stop_test();
                self.macro_editor.error = Some(error);
                return;
            }
        };
        self.poll_native_macro(now);
        self.poll_native_macro_test();
        if !self.native_macro_pending()
            && let Some(route) = self.native_macro_navigation.take()
        {
            self.navigate(route);
        }
        let controls = ui.ctx().memory(|m| m.focused().is_some());
        let window = ui.max_rect();
        let region = eframe::egui::Rect::from_min_max(
            window.min
                + eframe::egui::vec2(
                    theme::RAIL + theme::SIDE_PANE + m::PAGE_PAD_X,
                    theme::TITLE_BAR
                        + m::PAGE_PAD_Y
                        + p::HEADER_HEIGHT
                        + theme::GAP
                        + p::BANNER_HEIGHT
                        + theme::GAP,
                ),
            window.max - eframe::egui::vec2(m::PAGE_PAD_X, m::PAGE_PAD_Y),
        );
        if self.macro_editor.recording() && !controls {
            ui.input_mut(|i| {
                i.events.retain(|e| {
                    !matches!(
                        e,
                        eframe::egui::Event::Key { .. }
                            | eframe::egui::Event::Text(_)
                            | eframe::egui::Event::Copy
                            | eframe::egui::Event::Cut
                            | eframe::egui::Event::Paste(_)
                    )
                })
            });
        }
        let result = self
            .macro_editor
            .capture(&events, modifiers, now, focused, controls, region);
        if let Err(error) = result {
            self.guard_macro_close();
            let _ = self.macro_editor.stop_recording(now);
            let _ = self.macro_editor.stop_test();
            self.macro_editor.error = Some(error);
        }
    }

    fn start_native_macro_test(&mut self) -> Result<(), String> {
        if self.native_macro_pending()
            || self.macro_editor.recording()
            || self.macro_editor.testing()
        {
            return Err("Finish the current macro operation before starting another".into());
        }
        let draft = self
            .macro_editor
            .draft
            .as_ref()
            .ok_or("Select a macro first")?;
        if self.macro_editor.dirty() || !self.workspace.macros.contains(&draft.edited) {
            return Err("Save the macro before testing it".into());
        }
        if draft.edited.steps.is_empty() {
            return Err("Add a step before testing the macro".into());
        }
        let generation = self
            .saved_workspace_generation()
            .ok_or("The saved workspace is unavailable")?;
        let config = self
            .native_service
            .clone()
            .ok_or("The playback service is unavailable")?;
        self.native_macro_test = Some(TestRun::start(config, draft.edited.id, generation)?);
        self.macro_editor.native_testing = true;
        self.poll_native_macro_test();
        Ok(())
    }

    pub(super) fn poll_native_macro_test(&mut self) {
        let Some(test) = &mut self.native_macro_test else {
            return;
        };
        let Some(result) = test.poll() else {
            self.macro_pages.native_test_feedback = Some(test.status());
            return;
        };
        self.native_macro_test = None;
        self.macro_editor.native_testing = false;
        self.macro_pages.native_test_feedback = match result {
            Ok(TestOutcome::Completed) => Some("Test complete."),
            Ok(TestOutcome::Stopped) => Some("Test stopped."),
            Err(message) => {
                self.macro_editor.error = Some(format!("Could not test macro. {message}"));
                None
            }
        };
    }

    pub(super) fn macro_action(&mut self, action: Action, ctx: &eframe::egui::Context) {
        if self.workspace_busy() || self.file_write_busy() || self.search_open {
            return;
        }
        let now = self.macro_editor.now_us;
        if !matches!(action, Action::StopTest) {
            self.macro_pages.native_test_feedback = None;
        }
        let result = match action {
            Action::Select(id) => self.macro_editor.select(&self.workspace, id),
            Action::New(true) if self.native_macro_enabled => self.choose_native_macro_source(true),
            Action::New(record) => self.macro_editor.new_macro(&self.workspace, now, record),
            Action::Record if self.native_macro_enabled => self.choose_native_macro_source(false),
            Action::Record => self.macro_editor.record(now),
            Action::StopRecord if self.macro_editor.native_recording() => self
                .native_recording
                .as_mut()
                .ok_or_else(|| "Native recorder is unavailable".to_owned())
                .and_then(|c| c.stop()),
            Action::StopRecord => self.macro_editor.stop_recording(now),
            Action::CancelRecord if self.macro_editor.native_recording() => self
                .native_recording
                .as_mut()
                .ok_or_else(|| "Native recorder is unavailable".to_owned())
                .and_then(|c| c.cancel()),
            Action::CancelRecord => {
                self.macro_editor.cancel_recording();
                Ok(())
            }
            Action::Test if self.native_macro_enabled => self.start_native_macro_test(),
            Action::Test => self.macro_editor.test_once(now),
            Action::StopTest if self.native_macro_enabled => {
                if let Some(test) = &self.native_macro_test {
                    test.stop();
                }
                Ok(())
            }
            Action::StopTest => self.macro_editor.stop_test(),
            Action::Discard => self.macro_editor.discard(&self.workspace),
            Action::Save => self
                .save_macro()
                .map(|s| {
                    self.macro_pages.waiting = s == CommitStatus::Pending;
                })
                .map_err(|e| e.to_string()),
            Action::Delete(id) => self
                .delete_macro(id)
                .map(|s| {
                    self.macro_pages.waiting = s == CommitStatus::Pending;
                })
                .map_err(|e| e.to_string()),
            Action::Remove(index) => self.macro_editor.remove_step(index),
            Action::Replace(index, step) => {
                let result = self.macro_editor.replace_step(index, step);
                if result.is_ok() {
                    self.macro_pages.dialog = None;
                }
                result
            }
            Action::Duplicate(id) => {
                let source = self.workspace.macros.iter().find(|m| m.id == id).cloned();
                match source {
                    Some(source) => self
                        .macro_editor
                        .new_macro(&self.workspace, now, false)
                        .map(|_| {
                            if let Some(draft) = &mut self.macro_editor.draft {
                                let new_id = draft.edited.id;
                                draft.edited = source;
                                draft.edited.id = new_id;
                                draft.edited.name = format!("{} copy", draft.edited.name);
                            }
                        }),
                    None => Err("Macro no longer exists".into()),
                }
            }
            Action::Link(target) => {
                self.navigate(target.route);
                if self.route == target.route
                    && let Route::SavedKeyboardKeys(profile, device) = target.route
                {
                    self.focus_saved_keyboard_key(profile, device, target.layer, target.key);
                } else if self.route == target.route
                    && let Route::Device(device, section) = target.route
                {
                    let offline = self
                        .backend
                        .devices()
                        .iter()
                        .any(|d| d.id == device && !d.connected);
                    if section == DeviceSection::Buttons {
                        let page = self.mouse_pages.entry(device).or_default();
                        page.layer = target.layer;
                        page.focus_button = target.button;
                        page.edit_saved |= offline;
                    } else if section == DeviceSection::Keys {
                        let page = self.keyboard_pages.entry(device).or_default();
                        page.layer = target.layer;
                        page.selected_key = target.key;
                        page.edit_saved |= offline;
                    }
                }
                Ok(())
            }
        };
        match result {
            Ok(()) => {
                self.macro_editor.error = None;
                if matches!(self.macro_pages.dialog, Some(Dialog::Delete(_)))
                    && !self.workspace_busy()
                {
                    self.macro_pages.dialog = None;
                }
                if self.macro_editor.recording()
                    && let Some(id) = ctx.memory(|m| m.focused())
                {
                    ctx.memory_mut(|m| m.surrender_focus(id));
                }
            }
            Err(error) => self.macro_editor.error = Some(error.to_string()),
        }
    }
}

// Toolkit events share a frame clock: this preserves its nearest microsecond,
// not an independently measured hardware timestamp for each event.
fn frame_time_us(seconds: f64) -> Result<u64, String> {
    let micros = (seconds * 1_000_000.).round();
    if !seconds.is_finite() || seconds < 0. || !micros.is_finite() || micros >= u64::MAX as f64 {
        return Err("Invalid macro frame time".into());
    }
    Ok(micros as u64)
}

#[cfg(test)]
mod clock_tests {
    use super::*;
    #[test]
    fn frame_clock_is_explicit_microseconds_and_rejects_invalid_values() {
        assert_eq!(frame_time_us(1.010166).unwrap(), 1_010_166);
        assert_eq!(frame_time_us(0.).unwrap(), 0);
        for invalid in [-1., f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX] {
            assert!(frame_time_us(invalid).is_err());
        }
    }
}
