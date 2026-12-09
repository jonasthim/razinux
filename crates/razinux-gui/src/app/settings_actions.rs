use super::*;
impl DesktopApp {
    pub(super) fn settings_action(
        &mut self,
        action: crate::ui::screens::settings::Action,
        ctx: &eframe::egui::Context,
    ) {
        use crate::ui::screens::settings::Action;
        if self.workspace_busy() || self.file_write_busy() || self.search_open {
            return;
        }
        match action {
            Action::Accent(accent) => self.set_ui_accent(accent, ctx),
            Action::AppSwitch(value) => {
                if let Err(error) = self.edit_workspace(
                    razinux_core::workspace::WorkspaceEdit::SetAppSwitching(value),
                ) {
                    self.workspace_failure("Could not save preference", &error.to_string());
                }
            }
            Action::CheckAgain => self.home.setup = Some(self.backend.setup_checks()),
            Action::Fix => self.navigate(Route::Setup),
            Action::StartCapture(device) => self.open_capture(device),
            Action::ExportCapture => {
                if let Some(device) = self.capture.document().map(|d| d.capture.device) {
                    self.navigate(Route::Capture(device));
                    self.capture_pages.open_export();
                }
            }
        }
    }
}
