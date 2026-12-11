use super::*;
impl DesktopApp {
    pub(super) fn poll_login_startup(&mut self) {
        if let Some(Err(error)) = self.login_startup.poll() {
            self.workspace_failure("Could not change start at login", &error);
        }
    }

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
            Action::SystemTray(enabled) => self.preferences.set_tray(enabled),
            Action::LoginStartup(value) => {
                if let Err(error) = self.login_startup.set(value) {
                    self.workspace_failure("Could not change start at login", &error);
                }
            }
            Action::AppSwitch(value) => {
                if let Err(error) = self.edit_workspace(
                    razinux_core::workspace::WorkspaceEdit::SetAppSwitching(value),
                ) {
                    self.workspace_failure("Could not save preference", &error.to_string());
                }
            }
            Action::RestartResident => self.restart_resident(),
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
