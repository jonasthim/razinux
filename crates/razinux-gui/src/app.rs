//! Native application; all device operations cross the core backend trait.
use crate::ui::{state::*, theme};
use razinux_core::{backend::*, device::DeviceId, mock::MockBackend, workspace::SavedProfile};
use std::{collections::BTreeMap, time::Instant};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileSwitchError {
    NotFound,
    UnsavedChanges,
}
pub type SwitchOutcomes = Vec<(DeviceId, Result<ApplyReport, BackendError>)>;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetryError {
    Stale,
    Backend(BackendError),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetryResult {
    Applied(ApplyReport),
    Discarded,
}
pub struct DesktopApp {
    pub home: crate::ui::screens::home::HomeState,
    pub backend: Box<dyn DeviceBackend>,
    pub profiles: Vec<SavedProfile>,
    pub active_profile: razinux_core::ProfileId,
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
        let profiles = backend.profiles().to_vec();
        let active_profile = backend.active_profile;
        Self {
            home: Default::default(),
            backend: Box::new(backend),
            profiles,
            active_profile,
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
    pub fn activate_profile(
        &mut self,
        id: razinux_core::ProfileId,
    ) -> Result<SwitchOutcomes, ProfileSwitchError> {
        let profile = self
            .profiles
            .iter()
            .find(|p| p.id == id)
            .ok_or(ProfileSwitchError::NotFound)?;
        if self
            .drafts
            .values()
            .any(|d| d.dock(false) != DockState::Hidden)
        {
            return Err(ProfileSwitchError::UnsavedChanges);
        }
        let mut outcomes = vec![];
        for (&device, settings) in &profile.devices {
            outcomes.push((device, self.backend.apply(device, settings)));
        }
        self.active_profile = id;
        self.drafts.clear();
        Ok(outcomes)
    }
}
impl DesktopApp {
    pub fn home_action(&mut self, action: crate::ui::screens::home::HomeAction) {
        use crate::ui::screens::home::HomeAction;
        match action {
            HomeAction::Configure(id) => self.navigate(Route::Device(id, DeviceSection::Overview)),
            HomeAction::Setup => self.navigate(Route::Setup),
            HomeAction::Catalogue => self.navigate(Route::Page(RailPage::Devices)),
            HomeAction::Manage => self.navigate(Route::Page(RailPage::Profiles)),
            HomeAction::Capture(id) => self.navigate(Route::Capture(id)),
            HomeAction::Back => self.navigate(Route::Page(RailPage::Gear)),
            HomeAction::CheckAgain => self.home.setup = Some(self.backend.setup_checks()),
            HomeAction::Rescan => {
                let (kind, title, message) = match self.backend.rescan() {
                    Ok(devices) => (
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
    }
    pub fn navigate(&mut self, route: Route) {
        if route == Route::Setup {
            self.home.setup = Some(self.backend.setup_checks());
        }
        if let Route::Device(id, _) = route
            && !self.drafts.contains_key(&id)
        {
            let saved = self
                .profiles
                .iter()
                .find(|p| p.id == self.active_profile)
                .and_then(|p| p.devices.get(&id))
                .cloned()
                .or_else(|| self.backend.read(id).ok());
            if let Some(settings) = saved {
                self.drafts.insert(id, Draft::new(settings));
            }
        }
        self.route = route;
    }
    pub fn retry_context(&self, id: DeviceId, kind: RetryKind) -> Option<RetryAction> {
        let draft = self.drafts.get(&id)?;
        Some(RetryAction {
            device: id,
            profile: self.active_profile,
            draft_token: draft.retry_token(),
            kind,
            settings: draft.edited.clone(),
        })
    }
    pub fn retry(&mut self, action: &RetryAction) -> Result<RetryResult, RetryError> {
        if self.active_profile != action.profile {
            return Err(RetryError::Stale);
        }
        let draft = self
            .drafts
            .get_mut(&action.device)
            .filter(|d| d.retry_token() == action.draft_token && d.edited == action.settings)
            .ok_or(RetryError::Stale)?;
        match action.kind {
            RetryKind::Apply => draft
                .apply(action.device, self.backend.as_mut())
                .map(RetryResult::Applied)
                .map_err(RetryError::Backend),
            RetryKind::Save => {
                let profile = self
                    .profiles
                    .iter_mut()
                    .find(|p| p.id == action.profile)
                    .ok_or(RetryError::Stale)?;
                draft
                    .save(action.device, profile, self.backend.as_mut())
                    .map(RetryResult::Applied)
                    .map_err(RetryError::Backend)
            }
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
        use crate::ui::{
            chrome,
            overlays::{self, DockAction},
            theme::{FontRole, metrics as m, shell as s},
            widgets as w,
        };
        use eframe::egui::{self, Id, Pos2, Rect, Stroke, Vec2};
        let window = ui.max_rect();
        ui.painter()
            .rect_filled(window, egui::CornerRadius::ZERO, theme::BASE);
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::K)) {
            self.search_open = true;
        }
        let action = chrome::title(ui, window, &self.profiles, self.active_profile);
        if let Some(profile) = action.profile {
            match self.activate_profile(profile) {
                Ok(outcomes) => {
                    for (id, result) in outcomes {
                        self.notice_apply(id, result, None);
                    }
                }
                Err(error) => {
                    self.notices.push(
                        NoticeKind::Failure,
                        "Could not switch profile".into(),
                        match error {
                            ProfileSwitchError::NotFound => "Profile not found",
                            ProfileSwitchError::UnsavedChanges => {
                                "Discard or save changes before switching profiles"
                            }
                        }
                        .into(),
                        self.started.elapsed().as_millis() as u64,
                    );
                }
            }
        }
        if action.search {
            self.search_open = true;
        }
        if let Some(route) = chrome::rail(ui, window, self.route) {
            self.navigate(route);
        }
        let devices = self.backend.devices();
        let device = match self.route {
            Route::Device(id, _) => devices.into_iter().find(|d| d.id == id),
            _ => None,
        };
        let side = if let (Some(device), Route::Device(_, section)) = (&device, self.route) {
            if let Some(route) = chrome::side(ui, window, device, section) {
                self.navigate(route);
            }
            theme::SIDE_PANE
        } else {
            s::ZERO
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
            Route::Setup => "Give Razinux access to your devices",
            Route::Capture(_) => "Capture mode",
        };
        let page_action = match self.route {
            Route::Page(RailPage::Gear) => {
                let gear = crate::ui::screens::home::inventory(self.backend.as_ref());
                let profile = self
                    .profiles
                    .iter()
                    .find(|p| p.id == self.active_profile)
                    .map_or("", |p| p.name.as_str());
                crate::ui::screens::home::show(ui, content, &mut self.home.view, &gear, profile)
            }
            Route::Setup => crate::ui::screens::setup::show(ui, content, self.home.setup.as_ref()),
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
        if let Some(action) = page_action {
            self.home_action(action);
        }
        // Product screen bodies are added in the handoff's subsequent steps.
        if let Some(device) = device
            && let Some(draft) = self.drafts.get(&device.id)
        {
            let name = self
                .profiles
                .iter()
                .find(|p| p.id == self.active_profile)
                .map_or("", |p| p.name.as_str());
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
                        if let Some(profile) = self
                            .profiles
                            .iter_mut()
                            .find(|p| p.id == self.active_profile)
                        {
                            let result = draft.save(id, profile, self.backend.as_mut());
                            let retry = self.retry_context(id, RetryKind::Save);
                            self.notice_apply(id, result, retry);
                        }
                    }
                }
            }
        }
        let now = self.started.elapsed().as_millis() as u64;
        self.notices.expire(now);
        if let Some(action) = overlays::notices(ui, window, &mut self.notices) {
            match self.retry(&action) {
                Ok(RetryResult::Applied(report)) => {
                    let retry = self.retry_context(action.device, action.kind);
                    self.notice_apply(action.device, Ok(report), retry);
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
                    let retry = self.retry_context(action.device, action.kind);
                    self.notice_apply(action.device, Err(error), retry);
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
            let frame = egui::Frame::new()
                .fill(theme::MODAL)
                .stroke(Stroke::new(m::HAIRLINE, theme::LINE_STRONG))
                .corner_radius(m::DIALOG_RADIUS)
                .inner_margin(m::DIALOG_PADDING)
                .shadow(theme::dialog_shadow());
            let response = egui::Modal::new(Id::unique("search-palette"))
                .backdrop_color(theme::scrim())
                .frame(frame)
                .show(ui.ctx(), |ui| {
                    ui.set_width(m::SEARCH_WIDTH - m::DIALOG_PADDING * 2.);
                    ui.label(
                        egui::RichText::new("Search devices, settings and actions")
                            .font(FontRole::Hint.id())
                            .color(theme::MUTED),
                    );
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut self.search_query)
                            .desired_width(ui.available_width())
                            .font(FontRole::OverviewValue.id()),
                    );
                    response.request_focus();
                });
            if response.should_close() {
                self.search_open = false;
            }
        }
    }
}
impl eframe::App for DesktopApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.home.view.save(storage);
    }
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _: &mut eframe::Frame) {
        self.show(ui);
    }
}
