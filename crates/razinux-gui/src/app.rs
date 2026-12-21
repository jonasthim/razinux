//! Native application; all device operations cross the core backend trait.
use crate::ui::{state::*, theme};
use razinux_core::{
    backend::*,
    device::DeviceId,
    ipc::{AssignmentLayer, ForegroundProfile},
    mock::MockBackend,
    workspace::Workspace,
};
use std::{collections::BTreeMap, time::Instant};
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetryError {
    Workspace(WorkspaceActionError),
    Stale,
    Backend(BackendError),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetryResult {
    Pending,
    WorkspaceSaved,
    Applied(ApplyReport),
    Discarded,
    PreviewChanged,
}
pub struct DesktopApp {
    pub search_pages: crate::search::PageState,
    pub settings_pages: crate::ui::screens::settings::PageState,
    pub preferences: crate::preferences::UiPreferences,
    login_startup: crate::login_startup::Control,
    tray_description: Option<&'static str>,
    pub capture: crate::capture_control::CaptureControl,
    pub capture_pages: crate::ui::screens::capture::PageState,
    capture_writer: Option<(razinux_core::ProfileId, crate::capture_files::WriteJob)>,
    capture_picker: Option<(u64, crate::file_picker::Picker)>,
    pub catalogue_pages: crate::ui::screens::catalogue::PageState,
    pub macro_editor: crate::macro_editor::MacroEditor,
    pub macro_pages: crate::ui::screens::macros::PageState,
    pub native_recording: Option<crate::recording_control::Control>,
    native_macro_test: Option<crate::native_macro_test::TestRun>,
    native_macro_enabled: bool,
    native_dpi: crate::native_dpi::DpiRead,
    automatic_native_reads: Vec<crate::ui::screens::home::HomeAction>,
    #[cfg(feature = "keyboard-onboard-key-write-lab")]
    native_keyboard: crate::native_keyboard::SlotPage,
    native_buttons: crate::native_buttons::ButtonRead,
    gear_saved_mouse: Option<(razinux_core::ProfileId, DeviceId)>,
    saved_mat_lighting: BTreeMap<(razinux_core::ProfileId, DeviceId), saved_mat_actions::Draft>,
    saved_headset_audio:
        BTreeMap<(razinux_core::ProfileId, DeviceId), saved_headset_actions::Draft>,
    saved_keyboard_keys:
        BTreeMap<(razinux_core::ProfileId, DeviceId), saved_keyboard_actions::Draft>,
    saved_mouse_performance:
        BTreeMap<(razinux_core::ProfileId, DeviceId), saved_mouse_actions::PerformanceDraft>,
    saved_mouse_lighting:
        BTreeMap<(razinux_core::ProfileId, DeviceId), saved_mouse_actions::LightingDraft>,
    saved_mouse_buttons: BTreeMap<
        (razinux_core::ProfileId, DeviceId),
        crate::ui::screens::mouse::saved_buttons::Draft,
    >,
    #[cfg(feature = "naga-side-button-editor")]
    saved_side_button_commit: Option<native_side_button_actions::SavedKeyCommit>,
    native_lighting: crate::native_lighting::LightingRead,
    native_onboard: crate::native_read::ConnectionRead<razinux_core::ipc::NagaOnboardObservation>,
    #[cfg(feature = "naga-onboard-profile-write-lab")]
    native_onboard_selection: crate::native_onboard::Selection,
    native_battery: crate::native_read::ConnectionRead<razinux_core::ipc::NagaBatteryObservation>,
    native_power: crate::native_power::PowerRead,
    native_sensor: crate::ui::screens::mouse::native_performance::SensorRead,
    native_button_layer: AssignmentLayer,
    native_receiver_links: crate::native_receiver_links::ReceiverLinks,
    naga_assignment: Option<profile_actions::NagaAssignment>,
    native_service: Option<crate::workspace_connection::ServiceConfig>,
    foreground: crate::native_foreground::Read,
    audio_playback: crate::native_playback::Control,
    gear_audio_origin: Option<(u64, razinux_core::inventory::UsbParent)>,
    native_recording_open: bool,
    native_recording_focus: bool,
    native_macro_navigation: Option<Route>,
    profile_reader: Option<(u64, crate::profile_files::ReadJob)>,
    profile_writer: Option<crate::profile_files::WriteJob>,
    window_picker: Option<crate::window_picker::WindowPicker>,
    profile_picker: Option<(u64, crate::file_picker::Picker)>,
    workspace_session: workspace_actions::WorkspaceSession,
    pub profile_application: Option<ProfileApplication>,
    pub profile_pages: crate::ui::screens::profiles::PageState,
    pub workspace_change: Option<razinux_core::workspace::EditResult>,
    pub home: crate::ui::screens::home::HomeState,
    pub keyboard_pages: BTreeMap<DeviceId, crate::ui::screens::keyboard::PageState>,
    pub headset_pages: BTreeMap<DeviceId, crate::ui::screens::common::DevicePageState>,
    pub mouse_pages: BTreeMap<DeviceId, crate::ui::screens::common::DevicePageState>,
    pub backend: Box<dyn DeviceBackend>,
    pub workspace: Workspace,
    pub route: Route,
    pub drafts: BTreeMap<DeviceId, Draft>,
    pub notices: Notices,
    pub search_open: bool,
    pub search_query: String,
    pub started: Instant,
}
impl DesktopApp {
    pub fn demo() -> Self {
        let backend = MockBackend::new();
        let workspace = Workspace {
            profiles: backend.profiles().to_vec(),
            macros: backend.macros().to_vec(),
            rules: backend.app_rules().to_vec(),
            active_profile: Some(backend.active_profile),
            fallback_profile: Some(backend.active_profile),
            app_switching: true,
            mouse_device_defaults: Default::default(),
        };
        Self::with_workspace(Box::new(backend), workspace)
    }
    pub fn native(backend: Box<dyn DeviceBackend>) -> Self {
        let mut app = Self::with_workspace(backend, Workspace::default());
        app.native_macro_enabled = true;
        app
    }
    fn with_workspace(backend: Box<dyn DeviceBackend>, workspace: Workspace) -> Self {
        Self {
            search_pages: Default::default(),
            settings_pages: Default::default(),
            preferences: Default::default(),
            login_startup: Default::default(),
            tray_description: None,
            capture: Default::default(),
            capture_pages: Default::default(),
            capture_writer: None,
            capture_picker: None,
            catalogue_pages: Default::default(),
            macro_editor: Default::default(),
            macro_pages: Default::default(),
            native_recording: None,
            native_macro_test: None,
            native_macro_enabled: false,
            native_dpi: Default::default(),
            automatic_native_reads: Vec::new(),
            #[cfg(feature = "keyboard-onboard-key-write-lab")]
            native_keyboard: Default::default(),
            native_buttons: Default::default(),
            gear_saved_mouse: None,
            saved_mouse_lighting: BTreeMap::new(),
            saved_mouse_buttons: BTreeMap::new(),
            saved_mouse_performance: BTreeMap::new(),
            saved_headset_audio: BTreeMap::new(),
            saved_mat_lighting: BTreeMap::new(),
            saved_keyboard_keys: BTreeMap::new(),
            #[cfg(feature = "naga-side-button-editor")]
            saved_side_button_commit: None,
            native_lighting: Default::default(),
            native_onboard: Default::default(),
            #[cfg(feature = "naga-onboard-profile-write-lab")]
            native_onboard_selection: Default::default(),
            native_battery: Default::default(),
            native_power: Default::default(),
            native_sensor: Default::default(),
            native_button_layer: AssignmentLayer::Normal,
            native_receiver_links: Default::default(),
            naga_assignment: None,
            native_service: None,
            audio_playback: Default::default(),
            gear_audio_origin: None,
            foreground: Default::default(),
            native_recording_open: false,
            native_recording_focus: false,
            native_macro_navigation: None,
            profile_reader: None,
            profile_writer: None,
            profile_picker: None,
            window_picker: None,
            workspace_session: Default::default(),
            workspace_change: None,
            profile_application: None,
            profile_pages: Default::default(),
            home: Default::default(),
            mouse_pages: BTreeMap::new(),
            headset_pages: BTreeMap::new(),
            keyboard_pages: BTreeMap::new(),
            backend,
            workspace,
            route: Route::Page(RailPage::Gear),
            drafts: BTreeMap::new(),
            notices: Notices::default(),
            search_open: false,
            search_query: String::new(),
            started: Instant::now(),
        }
    }
    pub fn configure(ctx: &eframe::egui::Context) {
        theme::install(ctx, theme::Accent::default());
        egui_extras::install_image_loaders(ctx);
    }
}
impl DesktopApp {
    pub fn configure_native_service(&mut self, config: crate::workspace_connection::ServiceConfig) {
        self.native_service = Some(config);
    }

    pub fn configure_login_startup(&mut self) {
        self.login_startup.configure();
    }

    pub fn set_tray_description(&mut self, description: &'static str) {
        self.tray_description = Some(description);
    }

    pub fn stop_window_previews(&mut self) {
        for (id, draft) in &mut self.drafts {
            if let Err(error) = draft.stop_preview(*id, self.backend.as_mut()) {
                eprintln!("Could not restore lighting for {id} on exit: {error}");
            }
        }
    }

    /// Close guards must be able to finish even if the compositor skips drawing.
    pub fn poll_window_close(&mut self) {
        self.poll_workspace();
        self.poll_profile_page();
        self.poll_login_startup();
        let now = self.started.elapsed();
        self.poll_capture_tools(now.as_millis() as u64);
        self.poll_native_macro(now.as_micros() as u64);
        self.poll_native_macro_test();
    }

    fn has_enabled_app_rules(&self) -> bool {
        self.workspace.rules.iter().any(|rule| rule.enabled)
    }

    fn foreground_note(&self) -> Option<String> {
        self.native_service.as_ref()?;
        if !self.workspace.app_switching {
            return Some("App switching is off.".into());
        }
        if !self.has_enabled_app_rules() {
            return Some("No enabled application rules.".into());
        }
        let observation = self.saved_workspace_generation().map_or_else(
            || {
                if self.workspace_busy() {
                    ForegroundProfile::Waiting
                } else {
                    ForegroundProfile::Unavailable
                }
            },
            |generation| self.foreground.status(generation),
        );
        Some(match observation {
            ForegroundProfile::Disabled => "App switching is off.".into(),
            ForegroundProfile::NoEnabledRules => "No enabled application rules.".into(),
            ForegroundProfile::WorkspaceChanged => {
                "Saved application rules changed. Reopen Razinux to reload them.".into()
            }
            ForegroundProfile::Waiting => "Waiting for focused app information.".into(),
            ForegroundProfile::Unavailable => {
                "Focused app information is unavailable on this desktop.".into()
            }
            ForegroundProfile::Resolved { profile } => profile
                .and_then(|id| {
                    self.workspace
                        .profiles
                        .iter()
                        .find(|profile| profile.id == id)
                })
                .map_or_else(
                    || "No profile selected for the focused app.".into(),
                    |profile| {
                        format!(
                            "Focused app profile · {}. Device application is pending.",
                            profile.name
                        )
                    },
                ),
        })
    }

    fn requires_wired_read_identity(&self, id: razinux_core::inventory::UsbConnectionId) -> bool {
        self.workspace.profiles.iter().any(|profile| {
            Some(profile.id) == self.workspace.active_profile
                && profile
                    .imported_mice
                    .values()
                    .any(|mouse| mouse.target.is_some())
        }) && self
            .wired_profile_targets()
            .iter()
            .any(|target| target.handle == id)
    }

    fn native_section_reads_pending(&self) -> bool {
        #[cfg(feature = "keyboard-onboard-key-write-lab")]
        if self.native_keyboard.pending() {
            return true;
        }
        self.native_power.pending()
            || self.native_power.edit_active()
            || self.native_sensor.pending()
            || self.native_buttons.pending()
            || self.native_buttons.checking_plate()
            || self.native_buttons.edit_active()
            || self.native_lighting.pending()
            || self.native_onboard.pending()
            || self.native_battery.pending()
    }

    fn read_native_page_automatically(
        &mut self,
        connection: Option<&razinux_core::inventory::UsbConnection>,
    ) {
        use crate::ui::screens::home::HomeAction;
        let Some(connection) = connection else {
            self.automatic_native_reads.clear();
            return;
        };
        if self.native_service.is_none()
            || self.workspace_busy()
            || self.native_dpi.pending()
            || self.native_receiver_links.pending()
            || self.native_section_reads_pending()
        {
            return;
        }
        let id = connection.handle;
        let mut reads = Vec::new();
        match self.route {
            Route::NativePerformance(_) => {
                if self.native_dpi.selected() != Some(id)
                    || self
                        .native_dpi
                        .result()
                        .is_none_or(|result| result.is_err())
                    || (self.requires_wired_read_identity(id)
                        && self.native_dpi.wired_identity(id).is_none())
                {
                    reads.push(HomeAction::ReadSensitivity(id));
                }
                if connection.supports_naga_power_read() && self.native_power.result(id).is_none() {
                    reads.push(HomeAction::ReadPower(id));
                }
                if connection.supports_naga_sensor_read() && self.native_sensor.result(id).is_none()
                {
                    reads.push(HomeAction::ReadSensor(id));
                }
            }
            #[cfg(feature = "viper-button-read-lab")]
            Route::NativeButtons(_)
                if self.gear_saved_mouse.is_none()
                    && connection.supports_viper_button_lab_read()
                    && self.native_buttons.viper.result(id).is_none() =>
            {
                reads.push(HomeAction::ReadViperAssignments(id));
            }
            Route::NativeButtons(_)
                if self.gear_saved_mouse.is_none()
                    && connection.supports_naga_button_read()
                    && self.native_buttons.result(id).is_none() =>
            {
                reads.push(HomeAction::ReadAssignments(id));
            }
            Route::NativeLighting(_) if self.gear_saved_mouse.is_none() => {
                #[cfg(feature = "naga-wired-wheel-lighting-trial")]
                if connection.is_naga_wheel_lighting_trial_connection()
                    && !self.native_lighting.wheel_trial.has_readback(id)
                    && self.native_lighting.wheel_trial.status().is_none()
                {
                    reads.push(HomeAction::ReadWheelEffect(id));
                }
                if self.native_lighting.result(id).is_none() {
                    reads.push(HomeAction::ReadLighting(id));
                }
                if connection.supports_naga_effect_read()
                    && self.native_lighting.effect_result(id).is_none()
                {
                    reads.push(HomeAction::ReadEffects(id));
                }
            }
            Route::NativeDevice(_) => {
                if connection.supports_naga_battery_read()
                    && self.native_battery.result(id).is_none()
                {
                    reads.push(HomeAction::ReadBattery(id));
                }
                if connection.supports_naga_onboard_read()
                    && self.native_onboard.result(id).is_none()
                {
                    reads.push(HomeAction::ReadOnboard(id));
                }
            }
            _ => {}
        }
        if let Some(action) = reads
            .into_iter()
            .find(|action| !self.automatic_native_reads.contains(action))
        {
            self.automatic_native_reads.push(action.clone());
            self.home_action(action);
        }
    }

    pub fn home_action(&mut self, action: crate::ui::screens::home::HomeAction) {
        if self.workspace_busy() {
            return;
        }
        use crate::ui::screens::home::HomeAction;
        match action {
            HomeAction::Configure(id) => self.navigate(Route::Device(id, DeviceSection::Overview)),
            HomeAction::ConfigureAudio(parent) => self.open_audio_from_gear(parent),
            HomeAction::ConfigureSavedMouse(handle) => self.open_mouse_from_gear(handle),
            HomeAction::ConfigureSavedKeyboard(handle) => self.open_keyboard_from_gear(handle),
            HomeAction::ConfigureSavedMat(handle) => self.open_mat_from_gear(handle),
            HomeAction::OpenPerformance(id) => {
                #[cfg(feature = "keyboard-onboard-key-write-lab")]
                if self.keyboard_slot_connected(id) {
                    self.navigate(Route::NativeKeyboardKeys(id));
                    return;
                }
                self.navigate(Route::NativePerformance(id));
            }
            HomeAction::ReadSensitivity(id) => {
                if !self.native_power.pending()
                    && !self.native_power.edit_active()
                    && !self.native_sensor.pending()
                    && let Some(config) = self.native_service.as_ref()
                {
                    let verify_identity = self.requires_wired_read_identity(id);
                    self.native_dpi.start(id, config, verify_identity);
                }
            }
            HomeAction::ReadAssignments(id) => {
                if self.route == Route::NativeButtons(id)
                    && let Some(config) = self.native_service.as_ref()
                {
                    self.native_buttons.start(id, config);
                }
            }
            #[cfg(feature = "viper-button-read-lab")]
            HomeAction::ReadViperAssignments(id) => {
                if self.route == Route::NativeButtons(id)
                    && let Some(config) = self.native_service.as_ref()
                {
                    self.native_buttons.start_viper(id, config);
                }
            }
            HomeAction::ReadLighting(id) => {
                if self.route == Route::NativeLighting(id)
                    && let Some(config) = self.native_service.as_ref()
                {
                    self.native_lighting.start(id, config);
                }
            }
            HomeAction::ReadEffects(id) => {
                if self.route == Route::NativeLighting(id)
                    && let Some(config) = self.native_service.as_ref()
                {
                    self.native_lighting.start_effects(id, config);
                }
            }
            #[cfg(feature = "naga-wired-wheel-lighting-trial")]
            HomeAction::ReadWheelEffect(id) => {
                if self.route == Route::NativeLighting(id)
                    && !self.native_lighting.pending()
                    && let Some(config) = self.native_service.as_ref()
                {
                    self.native_lighting.wheel_trial.read(id, config);
                }
            }
            HomeAction::ReadOnboard(id) => {
                if self.route == Route::NativeDevice(id)
                    && !self.native_battery.pending()
                    && let Some(config) = self.native_service.as_ref()
                {
                    #[cfg(feature = "naga-onboard-profile-write-lab")]
                    {
                        if self.native_onboard_selection.applying() {
                            return;
                        }
                        self.native_onboard_selection.discard();
                    }
                    use razinux_service::session::Client;
                    self.native_onboard.start(
                        id,
                        config,
                        "onboard",
                        Client::start_naga_onboard_read,
                        Client::poll_naga_onboard_read,
                    );
                }
            }
            HomeAction::ReadBattery(id) => {
                if self.route == Route::NativeDevice(id)
                    && !self.native_onboard.pending()
                    && let Some(config) = self.native_service.as_ref()
                {
                    use razinux_service::session::Client;
                    self.native_battery.start(
                        id,
                        config,
                        "battery",
                        Client::start_naga_battery_read,
                        Client::poll_naga_battery_read,
                    );
                }
            }
            HomeAction::ReadReceiverFirmware(id) => {
                if self.route == Route::Page(RailPage::Gear)
                    && !self.native_dpi.pending()
                    && let Some(config) = self.native_service.as_ref()
                {
                    self.native_receiver_links.read_firmware(id, config);
                }
            }
            HomeAction::ReadPower(id) => {
                if self.route == Route::NativePerformance(id)
                    && !self.native_dpi.pending()
                    && !self.native_sensor.pending()
                    && let Some(config) = self.native_service.as_ref()
                {
                    self.native_power.start(id, config);
                }
            }
            HomeAction::ReadSensor(id) => {
                if self.route == Route::NativePerformance(id)
                    && !self.native_dpi.pending()
                    && !self.native_power.pending()
                    && !self.native_power.edit_active()
                    && let Some(config) = self.native_service.as_ref()
                {
                    use razinux_service::session::Client;
                    self.native_sensor.start(
                        id,
                        config,
                        "sensor",
                        Client::start_naga_sensor_read,
                        Client::poll_naga_sensor_read,
                    );
                }
            }
            HomeAction::Setup => self.navigate(Route::Setup),
            HomeAction::Catalogue => self.navigate(Route::Page(RailPage::Devices)),
            HomeAction::Manage => self.navigate(Route::Page(RailPage::Profiles)),
            HomeAction::Capture(id) => self.open_capture(id),
            HomeAction::Back => self.navigate(Route::Page(RailPage::Gear)),
            HomeAction::CheckAgain => self.home.setup = Some(self.backend.setup_checks()),
            HomeAction::Rescan => {
                self.audio_playback.refresh_gear();
                self.native_receiver_links.clear();
                self.native_dpi.clear_gear();
                self.native_dpi.clear();
                self.retry_initial_workspace_load();
                let (kind, title, message) = match self.backend.rescan() {
                    Ok(RescanOutcome::Queued) => (
                        NoticeKind::Information,
                        "Refresh queued",
                        "Waiting for the service inventory observation".into(),
                    ),
                    Ok(RescanOutcome::Complete(devices)) => (
                        NoticeKind::Information,
                        "Scan complete",
                        format!(
                            "{} devices connected",
                            devices.iter().filter(|d| d.connected).count()
                        ),
                    ),
                    Err(error) => (
                        NoticeKind::Failure,
                        "Could not rescan devices",
                        error.to_string(),
                    ),
                };
                self.notices.push(
                    kind,
                    title.into(),
                    message,
                    self.started.elapsed().as_millis() as u64,
                );
            }
        }
    }
    pub fn restore_preferences(&mut self, storage: Option<&dyn eframe::Storage>) {
        self.home.view = crate::ui::screens::home::HomeView::load(storage);
        self.preferences = crate::preferences::UiPreferences::load(storage);
        if let Some(error) = self.preferences.error() {
            self.notices.push(
                NoticeKind::Information,
                "Theme preference preserved".into(),
                error.into(),
                self.started.elapsed().as_millis() as u64,
            );
        }
    }
    pub fn set_ui_accent(&mut self, accent: theme::Accent, ctx: &eframe::egui::Context) {
        self.preferences.set_accent(accent);
        theme::apply_accent(ctx, accent);
    }
    pub fn navigate(&mut self, route: Route) {
        if self.workspace_busy() || self.file_write_busy() {
            return;
        }
        if route != self.route && self.native_macro_pending() {
            self.native_macro_navigation = Some(route);
            self.guard_macro_close();
            return;
        }
        let route = if let Route::Capture(requested) = route {
            if (self.capture.active() || self.capture.has_unsaved())
                && let Some(current) = self.capture.snapshot().map(|c| c.device)
                && current != requested
            {
                self.notices.push(
                    NoticeKind::Information,
                    "Previous capture retained".into(),
                    "Export or discard it before starting another capture.".into(),
                    self.started.elapsed().as_millis() as u64,
                );
                Route::Capture(current)
            } else {
                route
            }
        } else {
            route
        };
        if self.capture.active()
            && route != self.route
            && !matches!(route,Route::Capture(id) if self.capture.snapshot().is_some_and(|c|c.device==id))
            && self
                .capture
                .stop_at(
                    self.backend.as_mut(),
                    self.started.elapsed().as_millis() as u64,
                )
                .is_err()
        {
            return;
        }
        if route != self.route
            && let Err(error) = self
                .macro_editor
                .stop_recording(self.macro_editor.now_us)
                .and_then(|_| self.macro_editor.stop_test())
        {
            self.macro_editor.error = Some(error);
            return;
        }
        if route != self.route
            && let Route::Device(id, _) = self.route
            && let Some(draft) = self.drafts.get_mut(&id)
            && let Err(error) = draft.stop_preview(id, self.backend.as_mut())
        {
            self.preview_failure(id, RetryKind::StopPreview, &error);
            return;
        }
        if matches!(route, Route::Setup | Route::Page(RailPage::Settings)) {
            self.home.setup = Some(self.backend.setup_checks());
        }
        if let Route::Device(id, _) = route
            && !self.drafts.contains_key(&id)
        {
            let saved = self
                .workspace
                .profiles
                .iter()
                .find(|p| Some(p.id) == self.workspace.active_profile)
                .and_then(|p| p.devices.get(&id))
                .cloned()
                .or_else(|| self.backend.read(id).ok());
            if let Some(settings) = saved {
                self.drafts.insert(id, Draft::new(settings));
            }
        }
        let carry_native_read = match (self.route, route) {
            (Route::Page(RailPage::Gear), Route::NativePerformance(handle))
            | (Route::NativePerformance(handle), Route::Page(RailPage::Gear)) => {
                self.native_dpi.selected() == Some(handle)
            }
            (
                Route::NativePerformance(from)
                | Route::NativeButtons(from)
                | Route::NativeLighting(from)
                | Route::NativeDevice(from),
                Route::NativePerformance(to)
                | Route::NativeButtons(to)
                | Route::NativeLighting(to)
                | Route::NativeDevice(to),
            ) => from == to,
            _ => false,
        };
        if self.route != route {
            self.automatic_native_reads.clear();
            if route == Route::Page(RailPage::Gear) {
                self.native_dpi.clear_gear();
            }
            if let Some(key) = self.current_saved_mouse_buttons()
                && let Some(draft) = self.saved_mouse_buttons.get_mut(&key)
            {
                draft.dismiss_editor();
            }
            self.gear_saved_mouse = None;
            self.gear_audio_origin = None;
            self.audio_playback.clear_gear_parent();
            if route == Route::Page(RailPage::Settings) {
                self.login_startup.refresh();
            }
            #[cfg(any(
                feature = "naga-polling-write-lab",
                feature = "viper-polling-write-lab"
            ))]
            if matches!(self.route, Route::NativePerformance(_)) {
                self.native_dpi.leave_polling_page();
            }
            if !carry_native_read {
                self.native_dpi.clear();
            }
            self.native_buttons.clear();
            self.native_lighting.clear();
            self.native_onboard.clear();
            #[cfg(feature = "naga-onboard-profile-write-lab")]
            self.native_onboard_selection.discard();
            self.native_battery.clear();
            self.native_receiver_links.clear();
            self.native_power.clear();
            self.native_sensor.clear();
            self.native_button_layer = AssignmentLayer::Normal;
        }
        if route != self.route
            && let Some(picker) = &mut self.window_picker
        {
            picker.draft_epoch = None;
        }
        self.route = route;
    }
    pub fn retry_context(&self, id: DeviceId, kind: RetryKind) -> Option<RetryAction> {
        let draft = self.drafts.get(&id)?;
        Some(RetryAction {
            device: id,
            profile: self.workspace.active_profile,
            draft_token: draft.retry_token(),
            kind,
            settings: draft.edited.clone(),
        })
    }
    pub fn retry(&mut self, action: &RetryAction) -> Result<RetryResult, RetryError> {
        if self.workspace_busy() {
            return Err(RetryError::Backend(BackendError::Busy));
        }
        if self.workspace.active_profile != action.profile {
            return Err(RetryError::Stale);
        }
        if action.kind == RetryKind::Save {
            self.drafts
                .get(&action.device)
                .filter(|d| d.retry_token() == action.draft_token && d.edited == action.settings)
                .ok_or(RetryError::Stale)?;
            return self
                .save_device_to_profile(action.device)
                .map(|status| {
                    if status == CommitStatus::Pending {
                        RetryResult::Pending
                    } else {
                        RetryResult::WorkspaceSaved
                    }
                })
                .map_err(RetryError::Workspace);
        }
        let draft = self
            .drafts
            .get_mut(&action.device)
            .filter(|d| d.retry_token() == action.draft_token && d.edited == action.settings)
            .ok_or(RetryError::Stale)?;
        match action.kind {
            RetryKind::Preview => {
                if self.route != Route::Device(action.device, DeviceSection::Lighting) {
                    return Err(RetryError::Stale);
                }
                draft
                    .preview(action.device, self.backend.as_mut())
                    .map(|()| RetryResult::PreviewChanged)
                    .map_err(RetryError::Backend)
            }
            RetryKind::StopPreview => draft
                .stop_preview(action.device, self.backend.as_mut())
                .map(|()| RetryResult::PreviewChanged)
                .map_err(RetryError::Backend),
            RetryKind::Apply => draft
                .apply(action.device, self.backend.as_mut())
                .map(RetryResult::Applied)
                .map_err(RetryError::Backend),
            RetryKind::Save => Err(RetryError::Stale),
            RetryKind::Discard => draft
                .discard(action.device, self.backend.as_mut())
                .map(|()| RetryResult::Discarded)
                .map_err(RetryError::Backend),
        }
    }
    fn notice_apply(
        &mut self,
        id: DeviceId,
        result: Result<ApplyReport, BackendError>,
        retry: Option<RetryAction>,
    ) {
        let now = self.started.elapsed().as_millis() as u64;
        let name = self
            .backend
            .devices()
            .into_iter()
            .find(|d| d.id == id)
            .map_or_else(String::new, |d| d.model);
        let kind = report_kind(&result);
        let (title, message) = match kind {
            NoticeKind::Success => (
                format!("Applied to {name}"),
                "Demonstration settings applied.".into(),
            ),
            NoticeKind::Partial => (
                format!("{name} partly applied"),
                "Some settings are not mapped yet.".into(),
            ),
            NoticeKind::Failure => {
                let message = match result {
                    Err(error) => error.to_string(),
                    Ok(report) => report
                        .capabilities
                        .iter()
                        .filter_map(|c| match &c.outcome {
                            ApplyOutcome::Failed(message) => Some(message.as_str()),
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                        .join("; "),
                };
                (format!("Could not write to {name}"), message)
            }
            NoticeKind::Information => {
                unreachable!("apply reports do not generate informational notices")
            }
        };
        let failure = kind == NoticeKind::Failure;
        let notice = self.notices.push(kind, title, message, now);
        if failure
            && let Some(retry) = retry
            && let Some(n) = self.notices.items.iter_mut().find(|n| n.id == notice)
        {
            n.retry = Some(retry);
        }
    }
    pub fn show(&mut self, ui: &mut eframe::egui::Ui) {
        self.backend.poll();
        self.audio_playback.poll(ui.ctx());
        #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
        self.poll_native_dpi_apply(ui.ctx());
        if self.backend.inventory().is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(100));
        }
        theme::apply_accent(ui.ctx(), self.preferences.accent());
        self.poll_workspace();
        let foreground_target = if self.route == Route::Page(RailPage::Profiles)
            && self.profile_pages.tab == crate::ui::screens::profiles::Tab::Rules
            && self.workspace.app_switching
            && self.has_enabled_app_rules()
        {
            self.native_service
                .as_ref()
                .zip(self.saved_workspace_generation())
        } else {
            None
        };
        self.foreground.update(foreground_target, ui.ctx());
        self.poll_profile_page();
        self.poll_login_startup();
        self.poll_capture_tools(self.started.elapsed().as_millis() as u64);
        self.macro_frame(ui);
        if self.profile_pages.loading
            || self.window_picker.is_some()
            || self.profile_pages.picking
            || self.naga_assignment.is_some()
            || self.file_write_busy()
            || self.capture.active()
            || self.capture_pages.picking
            || self.macro_editor.recording()
            || self.macro_editor.testing()
            || self.native_macro_pending()
        {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(50));
        }
        let notice_opacity = ui.opacity();
        if self.workspace_busy() || self.file_write_busy() {
            ui.disable();
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(50));
        }
        use crate::ui::{
            chrome,
            overlays::{self, DockAction},
            screens::mouse::{native_buttons, native_device, native_lighting, native_performance},
            theme::{FontRole, metrics as m, shell as s},
            widgets as w,
        };
        use eframe::egui::{self, Pos2, Rect, Vec2};
        let window = ui.max_rect();
        ui.painter()
            .rect_filled(window, egui::CornerRadius::ZERO, theme::BASE);
        if (self.search_open || self.can_open_search())
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::K))
        {
            if self.search_open {
                self.search_pages.focus = true;
            } else {
                self.open_search();
            }
        }
        let action = chrome::title(
            ui,
            window,
            &self.workspace.profiles,
            self.workspace.active_profile,
            self.can_open_search(),
            self.backend.inventory(),
        );
        if let Some(profile) = action.profile
            && let Err(error) = self.activate_profile(profile)
        {
            self.workspace_failure("Could not switch profile", &error.to_string());
        }
        if action.search {
            self.open_search();
        }
        let rail_route = if matches!(self.route, Route::SavedHeadsetAudio(..))
            && self.audio_playback.gear_parent_selected()
        {
            Route::Page(RailPage::Gear)
        } else {
            self.route
        };
        if let Some(route) = chrome::rail(ui, window, rail_route) {
            self.navigate(route);
        }
        let devices = self.backend.devices();
        let device = match self.route {
            Route::Device(id, _) => devices.into_iter().find(|d| d.id == id),
            _ => None,
        };
        use razinux_core::inventory::InventoryPhase;
        let inventory_phase = self.backend.inventory().map(|view| view.status.phase);
        let native_page = match self.route {
            Route::NativePerformance(handle) => Some((handle, DeviceSection::Performance)),
            Route::NativeButtons(handle) => Some((handle, DeviceSection::Buttons)),
            Route::NativeLighting(handle) => Some((handle, DeviceSection::Lighting)),
            Route::NativeDevice(handle) => Some((handle, DeviceSection::Device)),
            _ => None,
        };
        let native_connection = match (native_page, self.backend.inventory()) {
            (Some((handle, section)), Some(view)) if view.status.phase == InventoryPhase::Ready => {
                view.usb_connections().ok().and_then(|connections| {
                    connections.into_iter().find(|group| {
                        group.handle == handle
                            && match section {
                                DeviceSection::Buttons => group.supports_mouse_button_read(),
                                DeviceSection::Lighting => group.supports_mouse_lighting_read(),
                                DeviceSection::Device => {
                                    group.supports_naga_onboard_read()
                                        || group.supports_naga_battery_read()
                                }
                                _ => group.supports_mouse_dpi_read(),
                            }
                    })
                })
            }
            _ => None,
        };
        let current = native_connection
            .as_ref()
            .map(|connection| connection.handle);
        let gear_saved_target = native_page.and_then(|(_, section)| {
            self.gear_saved_mouse_target(native_connection.as_ref()?, section)
        });
        if self.gear_saved_mouse != gear_saved_target {
            self.close_gear_saved_mouse();
        }
        if self.route != Route::Page(RailPage::Gear) {
            // Navigation cancels Gear-only work; continue reaping its readers
            // before starting new device-tab reads on the same connection.
            self.native_receiver_links.update(&[], None, false);
        }
        #[cfg(feature = "keyboard-onboard-key-write-lab")]
        let native_keyboard = self.poll_native_keyboard(ui.ctx());
        if native_page.is_some() {
            self.native_dpi.poll(|handle| current == Some(handle));
        }
        #[cfg(any(
            feature = "naga-polling-write-lab",
            feature = "viper-polling-write-lab"
        ))]
        self.poll_native_polling_apply(ui.ctx());
        let buttons_connection =
            current.filter(|handle| self.route == Route::NativeButtons(*handle));
        #[cfg(feature = "naga-side-button-editor")]
        self.poll_native_side_button_apply(buttons_connection);
        #[cfg(feature = "viper-button-write-lab")]
        self.poll_viper_button_apply(buttons_connection, ui.ctx());
        #[cfg(feature = "naga-side-button-editor")]
        let check_saved_button_identity = self.saved_button_profile().is_some();
        if let Some(after) = self.native_buttons.update(
            buttons_connection,
            self.native_service.as_ref(),
            ui.input(|input| input.focused),
            #[cfg(feature = "naga-side-button-editor")]
            check_saved_button_identity,
        ) {
            ui.ctx().request_repaint_after(after);
        }
        let lighting_connection =
            current.filter(|handle| self.route == Route::NativeLighting(*handle));
        self.native_lighting.poll(lighting_connection);
        let device_connection = current.filter(|handle| self.route == Route::NativeDevice(*handle));
        self.native_onboard.poll(device_connection);
        self.native_battery.poll(device_connection);
        #[cfg(feature = "naga-onboard-profile-write-lab")]
        self.poll_native_onboard_selection(
            device_connection.filter(|_| {
                native_connection.as_ref().is_some_and(
                    razinux_core::inventory::UsbConnection::is_naga_onboard_lab_connection,
                )
            }),
            ui.ctx(),
        );
        let power_connection =
            current.filter(|handle| self.route == Route::NativePerformance(*handle));
        self.native_power.poll(power_connection);
        self.native_sensor.poll(power_connection.filter(|_| {
            native_connection
                .as_ref()
                .is_some_and(|group| group.supports_naga_sensor_read())
        }));
        #[cfg(feature = "naga-power-write-lab")]
        self.poll_native_power_apply(power_connection);
        #[cfg(feature = "naga-lighting-editor")]
        self.poll_native_lighting_apply(ui.ctx());
        if self.native_onboard.pending()
            || self.native_battery.pending()
            || self.native_power.pending()
            || self.native_sensor.pending()
        {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(100));
        }
        self.read_native_page_automatically(native_connection.as_ref());
        let native_mouse = native_page.map(|(handle, _)| {
            let dpi = (self.native_dpi.selected() == Some(handle))
                .then(|| self.native_dpi.result())
                .flatten()
                .and_then(Result::ok);
            let has_lighting_readback = matches!(self.native_lighting.result(handle), Some(Ok(_)))
                || matches!(self.native_lighting.effect_result(handle), Some(Ok(_)));
            #[cfg(feature = "naga-wired-wheel-lighting-trial")]
            let has_lighting_readback =
                has_lighting_readback || self.native_lighting.wheel_trial.has_readback(handle);
            let mut device = native_performance::sidebar_device(
                handle,
                native_connection.as_ref(),
                dpi.is_some(),
                self.native_buttons.has_readback(handle),
                has_lighting_readback,
                matches!(self.native_onboard.result(handle), Some(Ok(_))),
            );
            let onboard = self.native_onboard.result(handle).and_then(Result::ok);
            let mut firmware = dpi.map(|observation| observation.firmware);
            use razinux_core::device::{CapLevel, Capability};
            if self.route == Route::NativePerformance(handle)
                && matches!(self.native_power.result(handle), Some(Ok(_)))
            {
                device
                    .capabilities
                    .insert(Capability::Power, CapLevel::Partial);
            }
            if matches!(self.native_sensor.result(handle), Some(Ok(_))) {
                device
                    .capabilities
                    .insert(Capability::LiftOff, CapLevel::Partial);
            }
            if self.route == Route::NativeDevice(handle) {
                let battery = self.native_battery.result(handle).and_then(Result::ok);
                device.battery_pct = battery.map(|observation| observation.percent());
                firmware = battery
                    .map(|observation| observation.firmware)
                    .or_else(|| onboard.map(|observation| observation.firmware))
                    .or(firmware);
                let level = if battery.is_some() {
                    CapLevel::Partial
                } else {
                    CapLevel::NotYet
                };
                device.capabilities.insert(Capability::Battery, level);
            }
            device.firmware = onboard
                .and_then(|observation| observation.extended_firmware)
                .map(|[major, minor, internal, reserved]| {
                    format!("{major}.{minor}.{internal}.{reserved}")
                })
                .or_else(|| firmware.map(|[major, minor]| format!("{major}.{minor}")));
            device
        });
        let side = if let (Some(device), Route::Device(_, section)) = (&device, self.route) {
            let colour = self
                .drafts
                .get(&device.id)
                .map(|d| crate::ui::screens::common::colour(&d.edited));
            if let Some(route) = chrome::side(ui, window, device, section, colour) {
                self.navigate(route);
            }
            theme::SIDE_PANE
        } else if self.saved_mouse_side(ui, window)
            || self.saved_keyboard_side(ui, window)
            || self.saved_headset_side(ui, window)
            || self.saved_mat_side(ui, window)
        {
            theme::SIDE_PANE
        } else if let (Some((_, active)), Some(device)) = (native_page, &native_mouse) {
            let mut available = vec![DeviceSection::Performance];
            let has_buttons = native_connection
                .as_ref()
                .is_some_and(|group| group.supports_mouse_button_read());
            let has_lighting = native_connection
                .as_ref()
                .is_some_and(|group| group.supports_mouse_lighting_read());
            let has_device_read = native_connection.as_ref().is_some_and(|group| {
                group.supports_naga_onboard_read() || group.supports_naga_battery_read()
            });
            if has_buttons || active == DeviceSection::Buttons {
                available.push(DeviceSection::Buttons);
            }
            if has_lighting || active == DeviceSection::Lighting {
                available.push(DeviceSection::Lighting);
            }
            if has_device_read || active == DeviceSection::Device {
                available.push(DeviceSection::Device);
            }
            if let Some(route) = chrome::native_mouse_side(ui, window, device, active, &available) {
                self.navigate(route);
            }
            theme::SIDE_PANE
        } else {
            s::ZERO
        };
        #[cfg(feature = "keyboard-onboard-key-write-lab")]
        let side = if let Some(device) = &native_keyboard {
            if let Some(route) = chrome::native_keyboard_side(ui, window, device) {
                self.navigate(route);
            }
            theme::SIDE_PANE
        } else {
            side
        };
        let content = Rect::from_min_max(
            Pos2::new(
                window.left() + theme::RAIL + side,
                window.top() + theme::TITLE_BAR,
            ),
            window.max,
        );
        let title = match self.route {
            Route::Page(page) => match page {
                RailPage::Gear => "Your gear",
                RailPage::Profiles => "Profiles",
                RailPage::Macros => "Macros",
                RailPage::Devices => "Supported devices",
                RailPage::Settings => "Settings and diagnostics",
            },
            Route::Device(_, section) => section.label(),
            Route::SavedMouseButtons(..) => "Buttons",
            Route::SavedMousePerformance(..) => "Performance",
            Route::SavedMouseLighting(..) | Route::SavedMatLighting(..) => "Lighting",
            Route::SavedKeyboardKeys(..) => "Keys",
            Route::SavedKeyboardOverview(..) => "Overview",
            Route::SavedKeyboardLighting(..) => "Lighting",
            Route::SavedHeadsetAudio(..) => "Audio",
            Route::NativePerformance(_) => "Performance",
            Route::NativeButtons(_) => "Buttons",
            Route::NativeLighting(_) => "Lighting",
            Route::NativeDevice(_) => "Device",
            #[cfg(feature = "keyboard-onboard-key-write-lab")]
            Route::NativeKeyboardKeys(_) => "Keys",
            Route::Setup => "Give Razinux access to your devices",
            Route::Capture(_) => "Capture mode",
        };
        let mut settings_actions = vec![];
        let mut capture_actions = vec![];
        let mut catalogue_route = None;
        let mut profile_actions = vec![];
        let mut macro_actions = vec![];
        let mut device_actions = vec![];
        let page_action = match self.route {
            Route::Page(RailPage::Gear) => {
                let gear = crate::ui::screens::home::inventory(self.backend.as_ref());
                let profile = self
                    .workspace
                    .profiles
                    .iter()
                    .find(|p| Some(p.id) == self.workspace.active_profile)
                    .map_or("No profile", |p| p.name.as_str());
                if let Some(inventory) = self.backend.inventory() {
                    if let Some(config) = self.native_service.as_ref() {
                        self.audio_playback.refresh(config, ui.ctx());
                    }
                    let audio = self.audio_playback.gear_devices();
                    let can_start_reads =
                        !self.workspace_busy() && !self.native_section_reads_pending();
                    crate::ui::screens::home::native::show(
                        ui,
                        content,
                        crate::ui::screens::home::native::GearSource {
                            view: inventory,
                            profile,
                            audio: &audio,
                            audio_error: self.audio_playback.observation_error(),
                            config: self.native_service.as_ref(),
                            can_start_reads,
                        },
                        &mut self.native_dpi,
                        &mut self.native_receiver_links,
                    )
                } else {
                    crate::ui::screens::home::show(ui, content, &mut self.home.view, &gear, profile)
                }
            }
            Route::Page(RailPage::Settings) => {
                let devices = self.backend.devices();
                let available = devices
                    .iter()
                    .filter(|d| self.backend.capture_available(d.id))
                    .map(|d| d.id)
                    .collect::<Vec<_>>();
                let data = crate::ui::screens::settings::Data {
                    restart_available: self.can_restart_resident(),
                    preferences: &self.preferences,
                    login_startup: self.login_startup.status(),
                    tray_description: self.tray_description,
                    workspace: &self.workspace,
                    setup: self.home.setup.as_ref(),
                    devices: &devices,
                    capture_available: &available,
                    capture: &self.capture,
                    demonstration: self.backend.catalogue().demonstration,
                    interactive: !self.search_open
                        && !self.workspace_busy()
                        && !self.file_write_busy(),
                };
                settings_actions = crate::ui::screens::settings::show(
                    ui,
                    content,
                    &data,
                    &mut self.settings_pages,
                );
                None
            }
            Route::Capture(id) => {
                let devices = self.backend.devices();
                let selected = id;
                let data = crate::ui::screens::capture::Data {
                    requested_device: id,
                    control: &self.capture,
                    device: devices.iter().find(|d| d.id == selected),
                    available: self.backend.capture_available(selected),
                    now_ms: self.started.elapsed().as_millis() as u64,
                    interactive: !self.search_open
                        && !self.file_write_busy()
                        && !self.workspace_busy(),
                };
                capture_actions =
                    crate::ui::screens::capture::show(ui, content, &data, &mut self.capture_pages);
                None
            }
            Route::Page(RailPage::Devices) => {
                let interactive = !self.search_open && !self.workspace_busy();
                catalogue_route = crate::ui::screens::catalogue::show(
                    ui,
                    content,
                    &self.backend.catalogue(),
                    &mut self.catalogue_pages,
                    interactive,
                );
                None
            }
            Route::Page(RailPage::Profiles) => {
                let devices = self.backend.devices();
                let foreground_note = self.foreground_note();
                let wired_naga = self.wired_profile_targets();
                let data = crate::ui::screens::profiles::Data {
                    workspace: &self.workspace,
                    devices: &devices,
                    application: self.profile_application.as_ref(),
                    picking_window: self.window_picker.is_some(),
                    foreground_note: foreground_note.as_deref(),
                    wired_naga: &wired_naga,
                    busy: self.workspace_busy()
                        || self.file_write_busy()
                        || self.naga_assignment.is_some(),
                    interactive: !self.search_open,
                };
                profile_actions =
                    crate::ui::screens::profiles::show(ui, content, &data, &mut self.profile_pages);
                None
            }
            Route::Page(RailPage::Macros) => {
                if self.macro_editor.draft.is_none()
                    && let Some(id) = self.workspace.macros.first().map(|m| m.id)
                {
                    let _ = self.macro_editor.select(&self.workspace, id);
                }
                let interactive = !self.search_open && !self.workspace_busy();
                macro_actions = crate::ui::screens::macros::show(
                    ui,
                    content,
                    &self.workspace,
                    &self.backend.devices(),
                    &mut self.macro_editor,
                    &mut self.macro_pages,
                    interactive,
                );
                None
            }
            Route::Setup => crate::ui::screens::setup::show(ui, content, self.home.setup.as_ref()),
            Route::SavedMouseButtons(profile, device) => {
                self.show_saved_mouse_buttons(ui, content, profile, device);
                None
            }
            Route::SavedMousePerformance(profile, device) => {
                self.show_saved_mouse_performance(ui, content, profile, device);
                None
            }
            Route::SavedMouseLighting(profile, device) => {
                self.show_saved_mouse_lighting(
                    ui,
                    content,
                    profile,
                    device,
                    #[cfg(feature = "naga-lighting-editor")]
                    None,
                );
                None
            }
            Route::SavedKeyboardKeys(profile, device)
            | Route::SavedKeyboardOverview(profile, device)
            | Route::SavedKeyboardLighting(profile, device) => {
                self.show_saved_keyboard(ui, content, profile, device);
                None
            }
            Route::SavedMatLighting(profile, device) => {
                self.show_saved_mat_lighting(ui, content, profile, device);
                None
            }
            Route::SavedHeadsetAudio(profile, device) => {
                self.show_saved_headset_audio(ui, content, profile, device);
                None
            }
            Route::NativePerformance(handle) => {
                let saved = self.native_dpi.wired_identity(handle).and_then(|identity| {
                    let profile = self
                        .workspace
                        .profiles
                        .iter()
                        .find(|profile| Some(profile.id) == self.workspace.active_profile)?;
                    profile
                        .imported_mice
                        .values()
                        .find(|mouse| mouse.target == Some(identity))
                });
                native_performance::show(
                    ui,
                    content,
                    native_connection.as_ref(),
                    inventory_phase,
                    (&mut self.native_dpi, saved),
                    (&mut self.native_power, &self.native_sensor),
                    self.native_service.is_some(),
                )
            }
            Route::NativeButtons(_) => {
                if let Some((profile, device)) = self.gear_saved_mouse {
                    self.show_saved_mouse_buttons(ui, content, profile, device);
                    None
                } else {
                    #[cfg(feature = "naga-side-button-editor")]
                    let saved = self.saved_button_profile().and_then(|profile| {
                        let connection = native_connection.as_ref()?;
                        self.native_buttons.saved_key(connection.handle, profile)
                    });
                    native_buttons::show(
                        ui,
                        content,
                        native_connection.as_ref(),
                        inventory_phase,
                        &mut self.native_buttons,
                        self.native_service.is_some(),
                        native_buttons::LayerSelection {
                            layer: &mut self.native_button_layer,
                            #[cfg(feature = "naga-side-button-editor")]
                            saved,
                        },
                    )
                }
            }
            Route::NativeLighting(_) => {
                if let Some((profile, device)) = self.gear_saved_mouse {
                    self.show_saved_mouse_lighting(
                        ui,
                        content,
                        profile,
                        device,
                        #[cfg(feature = "naga-lighting-editor")]
                        lighting_connection.filter(|_| {
                            native_connection.as_ref().is_some_and(
                            razinux_core::inventory::UsbConnection::is_naga_lighting_lab_connection,
                        )
                        }),
                    );
                    None
                } else {
                    native_lighting::show(
                        ui,
                        content,
                        native_connection.as_ref(),
                        inventory_phase,
                        &mut self.native_lighting,
                        self.native_service.is_some(),
                    )
                }
            }
            Route::NativeDevice(_) => native_mouse.as_ref().and_then(|device| {
                native_device::show(
                    ui,
                    content,
                    device,
                    inventory_phase,
                    (&self.native_onboard, &self.native_battery),
                    native_connection
                        .as_ref()
                        .filter(|_| self.native_service.is_some()),
                    #[cfg(feature = "naga-onboard-profile-write-lab")]
                    &mut self.native_onboard_selection,
                )
            }),
            #[cfg(feature = "keyboard-onboard-key-write-lab")]
            Route::NativeKeyboardKeys(_) => {
                if let Some(device) = &native_keyboard {
                    self.show_native_keyboard(ui, window, content, device);
                }
                None
            }
            Route::Device(_, section)
                if device.as_ref().is_some_and(|d| {
                    matches!(
                        d.kind,
                        razinux_core::device::DeviceKind::Mouse
                            | razinux_core::device::DeviceKind::Keyboard
                            | razinux_core::device::DeviceKind::Headset
                    )
                }) =>
            {
                if let Some(device) = &device
                    && let Some(draft) = self.drafts.get(&device.id)
                {
                    let profile = self
                        .workspace
                        .profiles
                        .iter()
                        .find(|p| Some(p.id) == self.workspace.active_profile)
                        .map_or("No profile", |p| p.name.as_str());
                    let data = crate::ui::screens::common::PageData {
                        device,
                        settings: &draft.edited,
                        profile,
                        macros: &self.workspace.macros,
                        interactive: !self.search_open && !self.workspace_busy(),
                    };
                    device_actions = if device.kind == razinux_core::device::DeviceKind::Keyboard {
                        crate::ui::screens::keyboard::show(
                            ui,
                            content,
                            &data,
                            section,
                            self.keyboard_pages.entry(device.id).or_default(),
                        )
                    } else if device.kind == razinux_core::device::DeviceKind::Headset {
                        crate::ui::screens::headset::show(
                            ui,
                            content,
                            &data,
                            section,
                            self.headset_pages.entry(device.id).or_default(),
                        )
                    } else {
                        crate::ui::screens::mouse::show(
                            ui,
                            content,
                            &data,
                            section,
                            self.mouse_pages.entry(device.id).or_default(),
                        )
                    };
                }
                None
            }
            _ => {
                w::text(
                    ui,
                    content.min
                        + Vec2::new(
                            if side > s::ZERO {
                                m::PAGE_PAD_X
                            } else {
                                m::FULL_PAGE_PAD_X
                            },
                            m::PAGE_PAD_Y,
                        ),
                    title,
                    FontRole::PageTitle,
                    theme::TEXT,
                );
                None
            }
        };
        self.profile_actions(profile_actions);
        for action in macro_actions {
            self.macro_action(action, ui.ctx());
        }
        if self.route == Route::Page(RailPage::Macros)
            && self.macro_editor.dirty()
            && !self.macro_editor.recording()
            && self.macro_pages.dialog.is_none()
            && !self.search_open
            && let Some(action) = overlays::macro_dock(
                ui,
                Rect::from_min_max(
                    Pos2::new(window.left() + theme::RAIL, content.top()),
                    window.max,
                ),
            )
        {
            let action = match action {
                DockAction::Save => crate::ui::screens::macros::Action::Save,
                _ => crate::ui::screens::macros::Action::Discard,
            };
            self.macro_action(action, ui.ctx());
        }
        for action in settings_actions {
            self.settings_action(action, ui.ctx());
        }
        if !self.search_open {
            if let Some(target) = gear_saved_target {
                self.show_gear_saved_mouse_switch(
                    ui,
                    content,
                    target,
                    #[cfg(feature = "naga-lighting-editor")]
                    native_connection.as_ref(),
                );
            }
            let bounds = Rect::from_min_max(
                Pos2::new(window.left() + theme::RAIL, content.top()),
                window.max,
            );
            if let Some((profile, device)) = self.gear_saved_mouse {
                self.saved_mouse_dock(ui, bounds, profile, device);
            }
            match self.route {
                Route::SavedMouseButtons(profile, device)
                | Route::SavedMousePerformance(profile, device)
                | Route::SavedMouseLighting(profile, device) => {
                    self.saved_mouse_dock(ui, bounds, profile, device)
                }
                Route::SavedKeyboardKeys(profile, device)
                | Route::SavedKeyboardOverview(profile, device)
                | Route::SavedKeyboardLighting(profile, device) => {
                    self.saved_keyboard_dock(ui, bounds, profile, device)
                }
                Route::SavedMatLighting(profile, device) => {
                    self.saved_mat_dock(ui, bounds, profile, device)
                }
                Route::SavedHeadsetAudio(profile, device) => {
                    self.saved_headset_dock(ui, bounds, profile, device)
                }
                _ => {}
            }
        }
        for action in capture_actions {
            self.capture_action(action);
        }
        if let Some(route) = catalogue_route
            && !self.search_open
        {
            self.navigate(route);
        }
        if let Some(action) = page_action
            && !self.search_open
        {
            self.home_action(action);
        }
        #[cfg(feature = "naga-lighting-editor")]
        self.poll_native_lighting_preview(
            lighting_connection.filter(|handle| self.route == Route::NativeLighting(*handle)),
        );
        if self.native_lighting.pending() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(100));
        }
        #[cfg(any(
            feature = "naga-dpi-editor",
            feature = "viper-dpi-write-lab",
            feature = "naga-polling-write-lab",
            feature = "viper-polling-write-lab",
            feature = "naga-power-write-lab",
        ))]
        if let Some(connection) = &native_connection
            && self.route == Route::NativePerformance(connection.handle)
            && !self.search_open
        {
            let bounds = Rect::from_min_max(
                Pos2::new(window.left() + theme::RAIL, content.top()),
                window.max,
            );
            #[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
            self.native_dpi_dock(ui, bounds, connection.handle);
            #[cfg(any(
                feature = "naga-polling-write-lab",
                feature = "viper-polling-write-lab"
            ))]
            self.native_polling_dock(ui, bounds, connection.handle);
            #[cfg(feature = "naga-power-write-lab")]
            self.native_power_dock(ui, bounds, connection.handle);
        }
        #[cfg(feature = "naga-onboard-profile-write-lab")]
        if let Some(handle) = device_connection
            && self.route == Route::NativeDevice(handle)
            && !self.search_open
        {
            let bounds = Rect::from_min_max(
                Pos2::new(window.left() + theme::RAIL, content.top()),
                window.max,
            );
            self.native_onboard_dock(ui, bounds, handle);
        }
        #[cfg(any(
            feature = "naga-side-button-editor",
            feature = "viper-button-write-lab"
        ))]
        if let Some(handle) = buttons_connection
            && self.route == Route::NativeButtons(handle)
            && !self.search_open
            && self.gear_saved_mouse.is_none()
        {
            let bounds = Rect::from_min_max(
                Pos2::new(window.left() + theme::RAIL, content.top()),
                window.max,
            );
            #[cfg(feature = "naga-side-button-editor")]
            self.native_side_button_dock(ui, bounds, handle);
            #[cfg(feature = "viper-button-write-lab")]
            self.viper_button_dock(ui, bounds, handle);
        }
        #[cfg(feature = "naga-lighting-editor")]
        if let Some(connection) = &native_connection
            && self.route == Route::NativeLighting(connection.handle)
            && !self.search_open
            && self.gear_saved_mouse.is_none()
        {
            self.native_lighting_dock(
                ui,
                Rect::from_min_max(
                    Pos2::new(window.left() + theme::RAIL, content.top()),
                    window.max,
                ),
                connection,
            );
        }
        #[cfg(feature = "naga-wired-wheel-lighting-trial")]
        if let Some(connection) = &native_connection
            && connection.is_naga_wheel_lighting_trial_connection()
            && self.route == Route::NativeLighting(connection.handle)
            && !self.search_open
            && self.gear_saved_mouse.is_none()
        {
            let applying = self.native_lighting.wheel_trial.applying();
            #[cfg(feature = "naga-wired-brightness-trial")]
            let brightness_dock = self
                .native_lighting
                .dock(
                    connection.handle,
                    razinux_core::ipc::BrightnessTarget::NagaProWheelTrial,
                )
                .is_some();
            #[cfg(not(feature = "naga-wired-brightness-trial"))]
            let brightness_dock = false;
            if !brightness_dock
                && (applying
                    || (self.native_lighting.wheel_trial.has_draft()
                        && !self.native_lighting.pending()))
            {
                let bounds = Rect::from_min_max(
                    Pos2::new(window.left() + theme::RAIL, content.top()),
                    window.max,
                );
                match crate::ui::overlays::device_apply_dock_with_validation(
                    ui,
                    bounds,
                    applying,
                    self.native_lighting.wheel_trial.can_apply(),
                ) {
                    Some(crate::ui::overlays::DockAction::Discard) => {
                        self.native_lighting.wheel_trial.discard()
                    }
                    Some(crate::ui::overlays::DockAction::Apply) => {
                        if let Some(config) = self.native_service.as_ref() {
                            self.native_lighting
                                .wheel_trial
                                .apply(connection.handle, config);
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some(device) = &device
            && !self.search_open
        {
            use crate::ui::screens::common::PageAction;
            for action in device_actions {
                let result = match action {
                    PageAction::Open(section) => {
                        self.navigate(Route::Device(device.id, section));
                        Ok(false)
                    }
                    PageAction::Edit(edit) => self.mouse_edit(device.id, edit),
                    PageAction::Keyboard(edit) => self.keyboard_edit(device.id, edit),
                    PageAction::SavedDigitalKey { .. }
                    | PageAction::SavedKeyboardStage(_)
                    | PageAction::SavedKeyRapidTrigger(_)
                    | PageAction::SavedRapidTriggerSync(_)
                    | PageAction::SavedSnapTap(_)
                    | PageAction::SavedGameMode(_)
                    | PageAction::SavedContinuousRapidTrigger(_) => Ok(false),
                    PageAction::Layer(edit) => self.layer_edit(device.id, edit),
                    PageAction::Light(targets, edit) => {
                        self.lighting_edit(device.id, &targets, edit)
                    }
                    PageAction::EditSaved => {
                        if device.kind == razinux_core::device::DeviceKind::Keyboard {
                            self.keyboard_pages.entry(device.id).or_default().edit_saved = true
                        } else if device.kind == razinux_core::device::DeviceKind::Headset {
                            self.headset_pages.entry(device.id).or_default().edit_saved = true;
                        } else {
                            self.mouse_pages.entry(device.id).or_default().edit_saved = true;
                        }
                        Ok(false)
                    }
                    PageAction::Rescan => {
                        self.home_action(crate::ui::screens::home::HomeAction::Rescan);
                        Ok(false)
                    }
                    PageAction::Catalogue => {
                        self.navigate(Route::Page(RailPage::Devices));
                        Ok(false)
                    }
                    PageAction::Capture => {
                        self.open_capture(device.id);
                        Ok(false)
                    }
                };
                if let Err(BackendError::Invalid(error)) = result {
                    self.notices.push(
                        NoticeKind::Failure,
                        "Could not edit settings".into(),
                        error.to_string(),
                        self.started.elapsed().as_millis() as u64,
                    );
                }
            }
        }
        if let Some(device) = device
            && let Some(draft) = self.drafts.get(&device.id)
        {
            let name = self
                .workspace
                .profiles
                .iter()
                .find(|p| Some(p.id) == self.workspace.active_profile)
                .map_or("No profile", |p| p.name.as_str());
            if let Some(action) = overlays::dock(
                ui,
                Rect::from_min_max(
                    Pos2::new(window.left() + theme::RAIL, content.top()),
                    window.max,
                ),
                draft.dock(device.connected),
                name,
            ) {
                let id = device.id;
                let draft = self.drafts.get_mut(&id).expect("draft exists");

                match action {
                    DockAction::Discard => {
                        if let Err(error) = draft.discard(id, self.backend.as_mut()) {
                            let retry = self.retry_context(id, RetryKind::Discard);
                            self.notice_apply(id, Err(error), retry);
                        }
                    }
                    DockAction::Apply => {
                        let result = draft.apply(id, self.backend.as_mut());
                        let retry = self.retry_context(id, RetryKind::Apply);
                        self.notice_apply(id, result, retry);
                    }
                    DockAction::Save => {
                        if let Err(error) = self.save_device_to_profile(id) {
                            self.workspace_failure("Could not save profile", &error.to_string());
                        }
                    }
                }
            }
        }
        let now = self.started.elapsed().as_millis() as u64;
        self.notices.expire(now);
        ui.set_opacity(notice_opacity);
        if let Some(action) = overlays::notices(ui, window, &mut self.notices) {
            match self.retry(&action) {
                Ok(RetryResult::Pending | RetryResult::WorkspaceSaved) => {}
                Err(RetryError::Workspace(error)) => {
                    self.workspace_failure("Could not save workspace", &error.to_string())
                }
                Ok(RetryResult::Applied(report)) => {
                    let retry = self.retry_context(action.device, action.kind);
                    self.notice_apply(action.device, Ok(report), retry);
                }
                Ok(RetryResult::PreviewChanged) => {
                    self.notices.push(
                        NoticeKind::Information,
                        if action.kind == RetryKind::StopPreview {
                            "Lighting preview ended"
                        } else {
                            "Lighting preview updated"
                        }
                        .into(),
                        "Demonstration backend; no physical device write.".into(),
                        now,
                    );
                }
                Ok(RetryResult::Discarded) => {
                    self.notices.push(
                        NoticeKind::Information,
                        "Changes discarded".into(),
                        "Previous settings restored.".into(),
                        now,
                    );
                }
                Err(RetryError::Backend(error)) => {
                    if matches!(action.kind, RetryKind::Preview | RetryKind::StopPreview) {
                        self.preview_failure(action.device, action.kind, &error)
                    } else {
                        let retry = self.retry_context(action.device, action.kind);
                        self.notice_apply(action.device, Err(error), retry);
                    }
                }
                Err(RetryError::Stale) => {
                    self.notices.push(
                        NoticeKind::Information,
                        "Changes replaced".into(),
                        "This retry no longer belongs to the current draft or profile.".into(),
                        now,
                    );
                }
            }
        }
        if !self.notices.items.is_empty() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(100));
        }
        if self.search_open {
            let entries = crate::search::entries(&self.backend.devices(), &self.workspace);
            let result = crate::ui::screens::search::show(
                ui,
                &mut self.search_query,
                &mut self.search_pages,
                &entries,
            );
            if result.close {
                self.search_open = false;
            } else if let Some(command) = result.command
                && let Err(error) = self.execute_search(command)
            {
                self.search_pages.error = Some(error);
            }
        }
        self.show_native_macro_dialog(ui);
    }
}
impl eframe::App for DesktopApp {
    fn raw_input_hook(&mut self, ctx: &eframe::egui::Context, input: &mut eframe::egui::RawInput) {
        use eframe::egui::{Event, Key, ViewportCommand};
        if self.macro_editor.recording() && ctx.memory(|m| m.focused().is_none()) {
            return;
        }
        // NativeOptions keeps physical key edges available even for Ctrl+V
        // with an empty clipboard. Normal editing still uses egui's standard
        // clipboard events and its own native clipboard provider.
        let mut events = Vec::with_capacity(input.events.len());
        for event in input.events.drain(..) {
            match event {
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } if key == Key::Copy || (modifiers.command_only() && key == Key::C) => {
                    events.push(Event::Copy)
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } if key == Key::Cut || (modifiers.command_only() && key == Key::X) => {
                    events.push(Event::Cut)
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } if key == Key::Paste || (modifiers.command_only() && key == Key::V) => {
                    ctx.send_viewport_cmd(ViewportCommand::RequestPaste)
                }
                other => events.push(other),
            }
        }
        input.events = events;
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.guard_macro_close();
        if let Some(test) = self.native_macro_test.take()
            && let Some(Err(error)) = test.finish()
        {
            eprintln!("Macro test cleanup on exit: {error}");
        }
        if let Err(error) = self
            .macro_editor
            .stop_recording(self.macro_editor.now_us)
            .and_then(|_| self.macro_editor.stop_test())
        {
            eprintln!("Macro cleanup on exit: {error}");
        }
        if self.capture.active() {
            let _ = self.capture.stop_at(
                self.backend.as_mut(),
                self.started.elapsed().as_millis() as u64,
            );
        }
        self.finish_capture_files();
        if let Some(Err(error)) = self.login_startup.finish() {
            eprintln!("Login preference on exit: {error}");
        }
        if let Some(error) = &self.capture_pages.error {
            eprintln!("Capture file operation on exit: {error}");
        }
        self.finish_profile_files();
        if let Some(error) = &self.profile_pages.error {
            eprintln!("Profile file operation on exit: {error}");
        }
        self.finish_workspace();
        if let Some(error) = self.workspace_error() {
            eprintln!("Workspace storage on exit: {error}");
        }
        self.stop_window_previews();
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.home.view.save(storage);
        self.preferences.save(storage);
    }
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _: &mut eframe::Frame) {
        self.show(ui);
    }
}

mod device_actions;
#[cfg(any(feature = "naga-dpi-editor", feature = "viper-dpi-write-lab"))]
mod native_dpi_actions;
#[cfg(feature = "keyboard-onboard-key-write-lab")]
mod native_keyboard_actions;
#[cfg(feature = "naga-lighting-editor")]
mod native_lighting_actions;
#[cfg(feature = "naga-onboard-profile-write-lab")]
mod native_onboard_actions;
#[cfg(any(
    feature = "naga-polling-write-lab",
    feature = "viper-polling-write-lab"
))]
mod native_polling_actions;
#[cfg(feature = "naga-power-write-lab")]
mod native_power_actions;
#[cfg(feature = "naga-side-button-editor")]
mod native_side_button_actions;
#[cfg(feature = "viper-button-write-lab")]
mod viper_button_actions;

mod saved_headset_actions;
mod saved_keyboard_actions;
mod saved_mat_actions;
mod saved_mouse_actions;
mod workspace_actions;
pub use workspace_actions::{CommitStatus, ProfileApplication, WorkspaceActionError};

mod macro_actions;
mod native_recording;
mod profile_actions;

mod capture_actions;

mod settings_actions;

mod search_actions;
