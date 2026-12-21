use super::{DesktopApp, workspace_actions::AfterCommit};
use crate::ui::{
    chrome,
    overlays::{self, DockAction},
    screens::{
        common, lighting,
        mouse::{SavedPerformanceEditors, saved_buttons, saved_performance},
        mouse_edit::{self, MouseEdit},
    },
    state::{DeviceSection, DockState, Route},
};
use eframe::egui::{Id, Pos2, Rect, Ui, Vec2};
use razinux_core::{
    ProfileId,
    device::DeviceId,
    inventory::{InventoryPhase, UsbConnection, UsbConnectionId},
    settings::Sensor,
    workspace::{
        ProfileBundle, SavedBrightnessSlider, SavedMouseLighting, SavedMousePerformance,
        SavedMousePerformanceLimits, SavedMousePerformanceSettings, SavedMouseScrollWheel,
        SavedNagaV2Wheel, Workspace, WorkspaceEdit,
    },
};

pub(super) fn saved_mouse_bindings(
    workspace: &Workspace,
    profile: ProfileId,
    device: DeviceId,
) -> Option<saved_buttons::Bindings<'_>> {
    let profile = workspace
        .profiles
        .iter()
        .find(|saved| saved.id == profile)?;
    let bindings = saved_buttons::Bindings {
        keys: profile.mouse_keys.get(&device).map_or(&[], Vec::as_slice),
        macros: profile.mouse_macros.get(&device).map_or(&[], Vec::as_slice),
        buttons: profile
            .mouse_buttons
            .get(&device)
            .map_or(&[], Vec::as_slice),
        holds: profile
            .mouse_layer_triggers
            .get(&device)
            .map_or(&[], Vec::as_slice),
        is_saved_naga: profile.is_saved_naga(device),
        is_saved_basilisk_v3: profile.is_saved_basilisk_v3(device),
        standard_macro_layout: profile.standard_mouse_macro_layout(device),
        paired_layer_hold_layout: profile.paired_layer_hold_layout(device),
    };
    (!bindings.keys.is_empty()
        || !bindings.macros.is_empty()
        || !bindings.holds.is_empty()
        || !bindings.buttons.is_empty())
    .then_some(bindings)
}

pub(super) fn saved_mouse_performance(
    workspace: &Workspace,
    profile: ProfileId,
    device: DeviceId,
) -> Option<(SavedMousePerformanceLimits, SavedMousePerformanceSettings)> {
    workspace.editable_mouse_performance(profile, device)
}

pub(super) fn saved_mouse_lighting(
    workspace: &Workspace,
    profile: ProfileId,
    device: DeviceId,
) -> Option<(SavedBrightnessSlider, SavedMouseLighting)> {
    workspace.editable_mouse_lighting(profile, device)
}

pub(super) struct LightingDraft {
    baseline: SavedMouseLighting,
    edited: SavedMouseLighting,
    effects: lighting::SavedEffectControls,
}

impl LightingDraft {
    fn new(saved: SavedMouseLighting) -> Self {
        Self {
            baseline: saved,
            edited: saved,
            effects: lighting::SavedEffectControls::default(),
        }
    }

    pub(super) fn change_count(&self) -> usize {
        usize::from(self.edited.brightness != self.baseline.brightness)
            + usize::from(self.edited.smart_dimming != self.baseline.smart_dimming)
            + usize::from(self.edited.quick_effect != self.baseline.quick_effect)
    }
}

pub(super) struct PerformanceDraft {
    baseline: SavedMousePerformanceSettings,
    edited: SavedMousePerformanceSettings,
    editors: SavedPerformanceEditors,
}

impl PerformanceDraft {
    fn new(saved: SavedMousePerformanceSettings) -> Self {
        Self {
            baseline: saved.clone(),
            edited: saved,
            editors: SavedPerformanceEditors::default(),
        }
    }

    pub(super) fn change_count(&self) -> usize {
        usize::from(self.edited.sensitivity != self.baseline.sensitivity)
            + usize::from(self.edited.polling_hz != self.baseline.polling_hz)
            + usize::from(self.edited.dual_rate != self.baseline.dual_rate)
            + usize::from(self.edited.scroll_wheel != self.baseline.scroll_wheel)
            + usize::from(self.edited.naga_v2_wheel != self.baseline.naga_v2_wheel)
            + usize::from(self.edited.sensor != self.baseline.sensor)
    }

    fn stage(&mut self, limits: SavedMousePerformanceLimits, edit: MouseEdit) {
        let mut next = self.edited.clone();
        match edit {
            MouseEdit::Polling(rate) => next.polling_hz = rate,
            MouseEdit::RestoreStage(index) => {
                if !next.set_stage_visibility(limits, index, true) {
                    return;
                }
            }
            MouseEdit::RemoveStage(index) if limits.minimum_visible_stages.is_some() => {
                if !next.set_stage_visibility(limits, index, false) {
                    return;
                }
            }
            edit => {
                let modes = next
                    .dual_rate
                    .as_mut()
                    .and_then(|settings| settings.independent_dpi_stages.as_mut());
                let sensitivity = &mut next.sensitivity;
                let active = sensitivity.active;
                if let Some(modes) = modes {
                    match edit {
                        MouseEdit::SeparateXY(separate) => {
                            modes[active] = separate;
                            if !separate {
                                sensitivity.stages[active][1] = sensitivity.stages[active][0];
                            }
                        }
                        edit => {
                            sensitivity.separate_xy = modes[active];
                            if !mouse_edit::edit_sensitivity(sensitivity, limits.max_stages, edit) {
                                return;
                            }
                        }
                    }
                    sensitivity.separate_xy = modes.contains(&true);
                } else if !mouse_edit::edit_sensitivity(sensitivity, limits.max_stages, edit) {
                    return;
                }
            }
        }
        if self.baseline.permits_edit(&next, limits) {
            self.edited = next;
        }
    }
    fn stage_scroll_wheel(
        &mut self,
        limits: SavedMousePerformanceLimits,
        wheel: SavedMouseScrollWheel,
    ) {
        let mut next = self.edited.clone();
        next.scroll_wheel = Some(wheel);
        if self.baseline.permits_edit(&next, limits) {
            self.edited = next;
        }
    }

    fn stage_naga_v2_wheel(
        &mut self,
        limits: SavedMousePerformanceLimits,
        wheel: SavedNagaV2Wheel,
    ) {
        let mut next = self.edited.clone();
        next.naga_v2_wheel = Some(Box::new(wheel));
        if self.baseline.permits_edit(&next, limits) {
            self.edited = next;
        }
    }

    fn stage_sensor(&mut self, limits: SavedMousePerformanceLimits, sensor: Sensor) {
        let mut next = self.edited.clone();
        next.sensor = Some(sensor);
        if self.baseline.permits_edit(&next, limits) {
            self.edited = next;
        }
    }

    fn stage_dpi_mode(&mut self, limits: SavedMousePerformanceLimits, enabled: bool) {
        let mut next = self.edited.clone();
        let Some(settings) = next.dual_rate.as_mut() else {
            return;
        };
        settings.dpi_stages_enabled = enabled;
        if !enabled && let Some(range) = limits.single_dpi_range {
            for stage in &mut next.sensitivity.stages {
                for dpi in stage {
                    *dpi = (*dpi).clamp(range.min, range.max);
                }
            }
        }
        if self.baseline.permits_edit(&next, limits) {
            self.edited = next;
        }
    }

    fn stage_dual_rate(
        &mut self,
        limits: SavedMousePerformanceLimits,
        stage: impl FnOnce(&mut SavedMousePerformance),
    ) {
        let mut next = self.edited.clone();
        let Some(settings) = next.dual_rate.as_mut() else {
            return;
        };
        stage(settings);
        if self.baseline.permits_edit(&next, limits) {
            self.edited = next;
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum GearMouseTarget {
    Existing(Route),
    New,
    Choose,
}

fn gear_mouse_target(workspace: &Workspace, product: u32) -> GearMouseTarget {
    use crate::ui::screens::profiles::{saved_mouse_choices, saved_mouse_route};
    let matches: Vec<_> = workspace
        .profiles
        .iter()
        .flat_map(|profile| {
            saved_mouse_choices(profile)
                .into_iter()
                .filter(move |(device, _)| {
                    profile
                        .imported_mice
                        .get(device)
                        .is_some_and(|mouse| mouse.matches_stock_product(product))
                })
                .map(move |(device, _)| (profile.id, saved_mouse_route(profile, device)))
        })
        .collect();
    let active: Vec<_> = matches
        .iter()
        .copied()
        .filter(|(profile, _)| Some(*profile) == workspace.active_profile)
        .collect();
    match (active.as_slice(), matches.as_slice()) {
        ([(_, route)], _) | ([], [(_, route)]) => GearMouseTarget::Existing(*route),
        ([], []) => GearMouseTarget::New,
        _ => GearMouseTarget::Choose,
    }
}

impl DesktopApp {
    pub(super) fn open_mouse_from_gear(&mut self, handle: UsbConnectionId) {
        use crate::ui::screens::profiles::{Dialog, ProfileSource, Tab};
        use crate::ui::state::{NoticeKind, RailPage};
        let Some((product, name)) = self
            .backend
            .inventory()
            .filter(|view| view.status.phase == InventoryPhase::Ready)
            .and_then(|view| view.usb_connections().ok())
            .and_then(|connections| {
                connections
                    .into_iter()
                    .find(|connection| connection.handle == handle)
            })
            .filter(|connection| !connection.supports_mouse_dpi_read())
            .and_then(|connection| {
                ProfileBundle::mouse_stock_for_usb(
                    connection.parent.vendor_id,
                    connection.parent.product_id,
                )
            })
        else {
            return;
        };
        match gear_mouse_target(&self.workspace, product) {
            GearMouseTarget::Existing(route) => self.navigate(route),
            target => {
                let route = Route::Page(RailPage::Profiles);
                self.navigate(route);
                if self.route != route {
                    return;
                }
                self.profile_pages.tab = Tab::Profiles;
                if target == GearMouseTarget::New {
                    let source = match product {
                        153 => ProfileSource::BasiliskV3Defaults,
                        175 => ProfileSource::CobraProDefaults,
                        182 => ProfileSource::DeathAdderV3ProDefaults,
                        194 => ProfileSource::DeathAdderV3ProHyperPollingDefaults,
                        _ => ProfileSource::MouseDefaults(product),
                    };
                    self.profile_pages.open(Dialog::New {
                        name: format!("{name} profile"),
                        description: String::new(),
                        source,
                    });
                } else {
                    self.notices.push(
                        NoticeKind::Information,
                        "Choose a saved profile".into(),
                        format!("Several saved profiles match {name}. Choose the profile to edit."),
                        self.started.elapsed().as_millis() as u64,
                    );
                }
            }
        }
    }

    pub(super) fn gear_saved_mouse_target(
        &self,
        connection: &UsbConnection,
        section: DeviceSection,
    ) -> Option<(ProfileId, DeviceId)> {
        let profile_id = self.workspace.active_profile?;
        let profile = self
            .workspace
            .profiles
            .iter()
            .find(|p| p.id == profile_id)?;
        let mut matches = profile.imported_mice.keys().copied().filter(|device| {
            (connection.supports_naga_dpi_read() && profile.is_saved_naga(*device))
                || (connection.supports_viper_mini_read() && profile.is_saved_viper_mini(*device))
        });
        let device = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
        let available = match section {
            DeviceSection::Buttons => {
                saved_mouse_bindings(&self.workspace, profile_id, device).is_some()
            }
            DeviceSection::Lighting => {
                saved_mouse_lighting(&self.workspace, profile_id, device).is_some()
            }
            _ => false,
        };
        available.then_some((profile_id, device))
    }

    pub(super) fn current_saved_mouse_buttons(&self) -> Option<(ProfileId, DeviceId)> {
        match self.route {
            Route::SavedMouseButtons(profile, device) => Some((profile, device)),
            Route::NativeButtons(_) => self.gear_saved_mouse,
            _ => None,
        }
    }

    pub(super) fn close_gear_saved_mouse(&mut self) {
        #[cfg(feature = "naga-lighting-editor")]
        if self.gear_saved_mouse.is_some() && matches!(self.route, Route::NativeLighting(_)) {
            self.native_reads.lighting.stop_preview();
        }
        if let Some(key) = self.gear_saved_mouse.take()
            && let Some(draft) = self.saved_mouse_buttons.get_mut(&key)
        {
            draft.dismiss_editor();
        }
    }

    pub(super) fn show_gear_saved_mouse_switch(
        &mut self,
        ui: &Ui,
        content: Rect,
        target: (ProfileId, DeviceId),
        #[cfg(feature = "naga-lighting-editor")] connection: Option<&UsbConnection>,
    ) {
        use crate::ui::{theme, widgets as w};
        let editing = self.gear_saved_mouse.is_some();
        let (handle, back, reserved, waiting) = match self.route {
            Route::NativeButtons(handle) => (
                handle,
                "Device assignments",
                w::segmented_width(ui, &["Base layer", "Second layer"]),
                self.native_reads.buttons.edit_active(),
            ),
            Route::NativeLighting(handle) => (
                handle,
                "Device brightness",
                if editing {
                    0.0
                } else {
                    w::button_width(ui, "Refresh brightness")
                },
                !editing && self.native_reads.lighting.writing(),
            ),
            _ => return,
        };
        let caption = if editing { back } else { "Edit saved settings" };
        let body = common::body_rect(content);
        let width = w::button_width(ui, caption);
        let gap = if reserved > 0.0 { theme::GAP } else { 0.0 };
        let rect = Rect::from_min_size(
            Pos2::new(
                body.right() - reserved - gap - width,
                body.top() + theme::metrics::CARD_PADDING,
            ),
            Vec2::new(width, theme::CONTROL_HEIGHT),
        );
        if w::button(
            ui,
            Id::unique(("gear-saved-mouse-toggle", handle, back)),
            rect,
            caption,
            w::ButtonKind::Normal,
            !waiting && !self.workspace_busy() && !self.saved_mouse_assignment_editor_open(),
        )
        .clicked()
        {
            if editing {
                self.close_gear_saved_mouse();
            } else {
                self.gear_saved_mouse = Some(target);
                #[cfg(feature = "naga-lighting-editor")]
                if self.route == Route::NativeLighting(handle)
                    && connection.is_some_and(UsbConnection::is_naga_lighting_lab_connection)
                    && self.native_reads.lighting.result(handle).is_none()
                    && let Some(config) = self.native_service.as_ref()
                {
                    self.native_reads.lighting.start(handle, config);
                }
            }
            ui.ctx().request_repaint();
        }
    }

    pub(super) fn saved_mouse_assignment_editor_open(&self) -> bool {
        let Some(key) = self.current_saved_mouse_buttons() else {
            return false;
        };
        self.saved_mouse_buttons
            .get(&key)
            .is_some_and(saved_buttons::Draft::editor_open)
    }

    pub(super) fn saved_mouse_side(&mut self, ui: &mut Ui, window: Rect) -> bool {
        let (profile, device, active) = match self.route {
            Route::SavedMouseButtons(profile, device) => (profile, device, DeviceSection::Buttons),
            Route::SavedMousePerformance(profile, device) => {
                (profile, device, DeviceSection::Performance)
            }
            Route::SavedMouseLighting(profile, device) => {
                (profile, device, DeviceSection::Lighting)
            }
            _ => return false,
        };
        let Some(profile) = self
            .workspace
            .profiles
            .iter()
            .find(|saved| saved.id == profile)
        else {
            return false;
        };
        let Some(model) = profile.saved_mouse_name(device) else {
            return false;
        };
        let sections: Vec<_> = [
            (
                DeviceSection::Performance,
                saved_mouse_performance(&self.workspace, profile.id, device).is_some(),
            ),
            (
                DeviceSection::Buttons,
                saved_mouse_bindings(&self.workspace, profile.id, device).is_some(),
            ),
            (
                DeviceSection::Lighting,
                saved_mouse_lighting(&self.workspace, profile.id, device).is_some(),
            ),
        ]
        .into_iter()
        .filter_map(|(section, available)| available.then_some(section))
        .collect();
        if let Some(route) =
            chrome::saved_mouse_side(ui, window, profile, device, model, active, &sections)
        {
            self.navigate(route);
        }
        true
    }

    pub(super) fn show_saved_mouse_buttons(
        &mut self,
        ui: &mut Ui,
        content: Rect,
        profile: ProfileId,
        device: DeviceId,
    ) {
        let page_id = Id::unique(("saved-mouse-buttons", profile, device));
        let Some(bindings) = saved_mouse_bindings(&self.workspace, profile, device) else {
            common::not_mapped_card(
                ui,
                common::body_rect(content),
                page_id,
                "Saved settings unavailable",
            );
            return;
        };
        let interactive = !self.workspace_busy() && !self.search_open;
        let profile_targets: Vec<_> = self
            .workspace
            .profiles
            .iter()
            .filter(|candidate| candidate.id != profile)
            .map(|candidate| (candidate.id, candidate.name.as_str()))
            .collect();
        let draft = self
            .saved_mouse_buttons
            .entry((profile, device))
            .or_insert_with(|| saved_buttons::Draft::new(bindings));
        draft.sync_clean(bindings);
        saved_buttons::show(
            ui,
            content,
            page_id,
            draft,
            &self.workspace.macros,
            &profile_targets,
            interactive,
        );
    }

    pub(super) fn show_saved_mouse_performance(
        &mut self,
        ui: &mut Ui,
        content: Rect,
        profile: ProfileId,
        device: DeviceId,
    ) {
        let id = Id::unique(("saved-mouse-performance", profile, device));
        let Some((limits, saved)) = saved_mouse_performance(&self.workspace, profile, device)
        else {
            common::not_mapped_card(
                ui,
                common::body_rect(content),
                id,
                "Saved settings unavailable",
            );
            return;
        };
        let interactive = !self.workspace_busy() && !self.search_open;
        let draft = self
            .saved_mouse_performance
            .entry((profile, device))
            .or_insert_with(|| PerformanceDraft::new(saved.clone()));
        if draft.change_count() == 0 && draft.baseline != saved {
            *draft = PerformanceDraft::new(saved);
        }
        let edits = ui
            .add_enabled_ui(interactive, |ui| {
                saved_performance(
                    ui,
                    content,
                    id,
                    device,
                    limits,
                    &draft.edited,
                    &mut draft.editors,
                )
            })
            .inner;
        if interactive {
            for edit in edits.mouse {
                draft.stage(limits, edit);
            }
            if let Some(enabled) = edits.dpi_stages_enabled {
                draft.stage_dpi_mode(limits, enabled);
            }
            if let Some(rate) = edits.wireless_polling {
                draft.stage_dual_rate(limits, |settings| settings.wireless_polling_hz = Some(rate));
            }
            if let Some(game) = edits.in_game_polling {
                draft.stage_dual_rate(limits, |settings| settings.in_game_polling = Some(game));
            }
            if let Some(rotation) = edits.rotation {
                draft.stage_dual_rate(limits, |settings| settings.rotation = Some(rotation));
            }
            if let Some(curve) = edits.dynamic_sensitivity {
                draft.stage_dual_rate(limits, |settings| {
                    settings.dynamic_sensitivity = Some(curve)
                });
            }
            if let Some(wheel) = edits.scroll_wheel {
                draft.stage_scroll_wheel(limits, wheel);
            }
            if let Some(wheel) = edits.naga_v2_wheel {
                draft.stage_naga_v2_wheel(limits, wheel);
            }
            if let Some(sensor) = edits.sensor {
                draft.stage_sensor(limits, sensor);
            }
        }
    }

    pub(super) fn show_saved_mouse_lighting(
        &mut self,
        ui: &mut Ui,
        content: Rect,
        profile: ProfileId,
        device: DeviceId,
        #[cfg(feature = "naga-lighting-editor")] preview: Option<UsbConnectionId>,
    ) {
        let id = Id::unique(("saved-mouse-lighting", profile, device));
        let Some((slider, saved)) = saved_mouse_lighting(&self.workspace, profile, device) else {
            common::not_mapped_card(
                ui,
                common::body_rect(content),
                id,
                "Saved settings unavailable",
            );
            return;
        };
        let interactive = !self.workspace_busy() && !self.search_open;
        let draft = self
            .saved_mouse_lighting
            .entry((profile, device))
            .or_insert_with(|| LightingDraft::new(saved));
        if draft.change_count() == 0 && draft.baseline != saved {
            *draft = LightingDraft::new(saved);
        }
        let previous = draft.edited;
        let mut edited = previous;
        let caption = "SAVED SETTINGS · PREVIEW UNAVAILABLE";
        #[cfg(feature = "naga-lighting-editor")]
        let caption = preview.map_or(caption, |handle| {
            self.native_reads
                .lighting
                .saved_preview_caption(handle, previous)
        });
        ui.add_enabled_ui(interactive, |ui| {
            lighting::show_saved_mouse(
                ui,
                content,
                id,
                slider,
                &mut edited,
                &mut draft.effects,
                lighting::SavedLightingContext {
                    preview_caption: caption,
                    device_brightness: self
                        .workspace
                        .application_mouse_product(profile, device)
                        .is_some(),
                },
            );
        });
        if interactive && draft.baseline.permits_edit(edited) {
            draft.edited = edited;
            #[cfg(feature = "naga-lighting-editor")]
            if let Some(handle) = preview {
                self.native_reads
                    .lighting
                    .queue_saved_preview(handle, previous, edited);
            }
        }
    }

    pub(super) fn saved_mouse_dock(
        &mut self,
        ui: &Ui,
        content: Rect,
        profile: ProfileId,
        device: DeviceId,
    ) {
        if self.workspace_busy() {
            return;
        }
        let key = (profile, device);
        let buttons = self.saved_mouse_buttons.get(&key);
        let performance = self.saved_mouse_performance.get(&key);
        let lighting = self.saved_mouse_lighting.get(&key);
        if buttons.is_some_and(saved_buttons::Draft::editor_open)
            || performance.is_some_and(|draft| draft.editors.is_open())
        {
            return;
        }
        let changes = buttons.map_or(0, saved_buttons::Draft::change_count)
            + performance.map_or(0, PerformanceDraft::change_count)
            + lighting.map_or(0, LightingDraft::change_count);
        if changes == 0 {
            return;
        }
        let device_defaults_changed = self
            .workspace
            .application_mouse_product(profile, device)
            .is_some()
            && (lighting.is_some_and(|draft| draft.baseline.brightness != draft.edited.brightness)
                || performance.is_some_and(|draft| draft.change_count() > 0));
        let action = overlays::dock_with_save_label(
            ui,
            content,
            DockState::Unsaved {
                changes,
                can_apply: false,
            },
            "",
            true,
            if device_defaults_changed {
                "Save settings"
            } else {
                "Save to profile"
            },
        );
        #[cfg(feature = "naga-lighting-editor")]
        if matches!(action, Some(DockAction::Discard | DockAction::Save))
            && self.gear_saved_mouse == Some(key)
            && matches!(self.route, Route::NativeLighting(_))
        {
            self.native_reads.lighting.stop_preview();
        }
        match action {
            Some(DockAction::Discard) => {
                if let Some(draft) = self.saved_mouse_buttons.get_mut(&key) {
                    draft.discard();
                }
                if let Some(draft) = self.saved_mouse_performance.get_mut(&key) {
                    draft.edited.clone_from(&draft.baseline);
                }
                if let Some(draft) = self.saved_mouse_lighting.get_mut(&key) {
                    *draft = LightingDraft::new(draft.baseline);
                }
            }
            Some(DockAction::Save) => {
                let bindings = buttons
                    .filter(|draft| draft.change_count() > 0)
                    .map(|draft| WorkspaceEdit::EditMouseBindings {
                        profile,
                        device,
                        changes: draft.changes(),
                    });
                let performance_edit =
                    performance
                        .filter(|draft| draft.change_count() > 0)
                        .map(|draft| WorkspaceEdit::EditSavedMousePerformance {
                            profile,
                            device,
                            expected: draft.baseline.clone(),
                            edited: draft.edited.clone(),
                        });
                let lighting_edit =
                    lighting
                        .filter(|draft| draft.change_count() > 0)
                        .map(|draft| WorkspaceEdit::EditSavedMouseLighting {
                            profile,
                            device,
                            expected: draft.baseline,
                            edited: draft.edited,
                        });
                let settings_changed = performance_edit.is_some() || lighting_edit.is_some();
                let mut next = self.workspace.clone();
                let result = (|| {
                    for edit in bindings
                        .into_iter()
                        .chain(performance_edit)
                        .chain(lighting_edit)
                    {
                        next.edit(edit)?;
                    }
                    self.begin_commit(
                        next,
                        AfterCommit::SavedMouseSettings {
                            profile,
                            device,
                            settings_changed,
                        },
                        razinux_core::workspace::EditResult {
                            profile: Some(profile),
                            macro_id: None,
                        },
                    )
                })();
                if let Err(error) = result {
                    self.workspace_failure("Could not save mouse settings", &error.to_string());
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod gear_mouse_tests {
    use super::*;
    use razinux_core::workspace::ImportConflict;

    #[test]
    fn gear_selection_respects_catalogue_variants_and_active_profile() {
        let mut workspace = Workspace::default();
        assert_eq!(gear_mouse_target(&workspace, 70), GearMouseTarget::New);
        let other = ProfileBundle::mouse_default_profile("Other Mamba Elite".into(), 108).unwrap();
        workspace
            .import_profile(other, ImportConflict::Reject)
            .unwrap();
        assert_eq!(gear_mouse_target(&workspace, 70), GearMouseTarget::New);
        let first = ProfileBundle::mouse_default_profile("First".into(), 70).unwrap();
        let first_device = *first.profile.imported_mice.keys().next().unwrap();
        let first_route =
            crate::ui::screens::profiles::saved_mouse_route(&first.profile, first_device);
        workspace
            .import_profile(first, ImportConflict::Reject)
            .unwrap();
        assert_eq!(
            gear_mouse_target(&workspace, 70),
            GearMouseTarget::Existing(first_route)
        );
        let second = ProfileBundle::mouse_default_profile("Second".into(), 70).unwrap();
        let second_id = second.profile.id;
        let second_device = *second.profile.imported_mice.keys().next().unwrap();
        let second_route =
            crate::ui::screens::profiles::saved_mouse_route(&second.profile, second_device);
        workspace
            .import_profile(second, ImportConflict::Reject)
            .unwrap();
        workspace.active_profile = None;
        assert_eq!(gear_mouse_target(&workspace, 70), GearMouseTarget::Choose);
        workspace.active_profile = Some(second_id);
        assert_eq!(
            gear_mouse_target(&workspace, 70),
            GearMouseTarget::Existing(second_route)
        );
        let extra = ProfileBundle::mouse_default_profile("Another entry".into(), 70).unwrap();
        let profile = workspace
            .profiles
            .iter_mut()
            .find(|profile| profile.id == second_id)
            .unwrap();
        profile.imported_mice.extend(extra.profile.imported_mice);
        profile.mouse_buttons.extend(extra.profile.mouse_buttons);
        profile.mouse_keys.extend(extra.profile.mouse_keys);
        assert_eq!(gear_mouse_target(&workspace, 70), GearMouseTarget::Choose);
    }
}
