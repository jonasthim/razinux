//! Read-only discovery cache scoped to the current USB connection generation.
use super::DesktopApp;
use crate::{
    native_buttons::ButtonRead,
    native_dpi::DpiRead,
    native_lighting::LightingRead,
    native_power::PowerRead,
    native_read::ConnectionRead,
    native_receiver_links::ReceiverLink,
    ui::{screens::home::HomeAction, state::Route},
    workspace_connection::ServiceConfig,
};
use eframe::egui;
use razinux_core::{
    inventory::{NAGA_PRO_RECEIVER_PID, UsbConnection, UsbConnectionId},
    ipc::{DpiObservation, NagaBatteryObservation, NagaOnboardObservation, NagaSensorObservation},
};
use razinux_service::session::Client;
use std::{collections::BTreeMap, time::Duration};

fn is_viper_button(action: &HomeAction) -> bool {
    #[cfg(feature = "viper-button-read-lab")]
    {
        matches!(action, HomeAction::ReadViperAssignments(_))
    }
    #[cfg(not(feature = "viper-button-read-lab"))]
    {
        let _ = action;
        false
    }
}

fn is_wheel_effect(action: &HomeAction) -> bool {
    #[cfg(feature = "naga-wired-wheel-lighting-trial")]
    {
        matches!(action, HomeAction::ReadWheelEffect(_))
    }
    #[cfg(not(feature = "naga-wired-wheel-lighting-trial"))]
    {
        let _ = action;
        false
    }
}

#[derive(Default)]
pub(super) struct DeviceReads {
    pub dpi: DpiRead,
    pub buttons: ButtonRead,
    pub lighting: LightingRead,
    pub onboard: ConnectionRead<NagaOnboardObservation>,
    pub battery: ConnectionRead<NagaBatteryObservation>,
    pub power: PowerRead,
    pub sensor: ConnectionRead<NagaSensorObservation>,
    attempted: Vec<HomeAction>,
    identity_requested: bool,
}

impl DeviceReads {
    pub fn other_than_buttons_pending(&self) -> bool {
        self.dpi.pending()
            || self.dpi.editing()
            || self.lighting.pending()
            || self.lighting.editing()
            || self.onboard.pending()
            || self.battery.pending()
            || self.power.pending()
            || self.power.edit_active()
            || self.sensor.pending()
    }

    pub fn pending(&self) -> bool {
        self.other_than_buttons_pending()
            || self.buttons.pending()
            || self.buttons.checking_plate()
            || self.buttons.edit_active()
    }

    fn poll_background(&mut self, id: UsbConnectionId, config: Option<&ServiceConfig>) {
        let current = Some(id);
        self.dpi.poll(|handle| id == handle);
        self.buttons.update(
            current,
            config,
            false,
            #[cfg(feature = "naga-side-button-editor")]
            false,
        );
        self.lighting.poll(current);
        self.onboard.poll(current);
        self.battery.poll(current);
        self.power.poll(current);
        self.sensor.poll(current);
    }

    fn next_action(
        &self,
        connection: &UsbConnection,
        verify_identity: bool,
        route: Option<Route>,
    ) -> Option<HomeAction> {
        let id = connection.handle;
        let mut reads = Vec::new();
        if connection.supports_mouse_dpi_read()
            && (self.dpi.result().is_none()
                || verify_identity
                    && !self.identity_requested
                    && self.dpi.wired_identity(id).is_none())
        {
            reads.push(HomeAction::ReadSensitivity(id));
        }
        if connection.supports_naga_power_read() && self.power.result(id).is_none() {
            reads.push(HomeAction::ReadPower(id));
        }
        if connection.supports_naga_sensor_read() && self.sensor.result(id).is_none() {
            reads.push(HomeAction::ReadSensor(id));
        }
        #[cfg(feature = "viper-button-read-lab")]
        if connection.supports_viper_button_lab_read() && self.buttons.viper.result(id).is_none() {
            reads.push(HomeAction::ReadViperAssignments(id));
        }
        if connection.supports_naga_button_read() && self.buttons.result(id).is_none() {
            reads.push(HomeAction::ReadAssignments(id));
        }
        #[cfg(feature = "naga-wired-wheel-lighting-trial")]
        if connection.is_naga_wheel_lighting_trial_connection()
            && !self.lighting.wheel_trial.has_readback(id)
            && self.lighting.wheel_trial.status().is_none()
        {
            reads.push(HomeAction::ReadWheelEffect(id));
        }
        if connection.supports_mouse_lighting_read() && self.lighting.result(id).is_none() {
            reads.push(HomeAction::ReadLighting(id));
        }
        if connection.supports_naga_effect_read() && self.lighting.effect_result(id).is_none() {
            reads.push(HomeAction::ReadEffects(id));
        }
        if connection.supports_naga_battery_read() && self.battery.result(id).is_none() {
            reads.push(HomeAction::ReadBattery(id));
        }
        if connection.supports_naga_onboard_read() && self.onboard.result(id).is_none() {
            reads.push(HomeAction::ReadOnboard(id));
        }
        reads.sort_by_key(|action| match route {
            Some(Route::NativeButtons(_)) => {
                !matches!(action, HomeAction::ReadAssignments(_)) && !is_viper_button(action)
            }
            Some(Route::NativeLighting(_)) => {
                !matches!(
                    action,
                    HomeAction::ReadLighting(_) | HomeAction::ReadEffects(_)
                ) && !is_wheel_effect(action)
            }
            Some(Route::NativeDevice(_)) => !matches!(
                action,
                HomeAction::ReadBattery(_) | HomeAction::ReadOnboard(_)
            ),
            _ => false,
        });
        reads.into_iter().find(|action| {
            !self.attempted.contains(action)
                || matches!(action, HomeAction::ReadSensitivity(_))
                    && verify_identity
                    && !self.identity_requested
        })
    }

    pub fn start_read_action(
        &mut self,
        action: HomeAction,
        config: &ServiceConfig,
        verify_identity: bool,
    ) {
        match action {
            HomeAction::ReadSensitivity(id) => {
                self.identity_requested = verify_identity;
                self.dpi.start(id, config, verify_identity);
            }
            HomeAction::ReadPower(id) => self.power.start(id, config),
            HomeAction::ReadSensor(id) => self.sensor.start(
                id,
                config,
                "sensor",
                Client::start_naga_sensor_read,
                Client::poll_naga_sensor_read,
            ),
            HomeAction::ReadAssignments(id) => self.buttons.start(id, config),
            #[cfg(feature = "viper-button-read-lab")]
            HomeAction::ReadViperAssignments(id) => self.buttons.start_viper(id, config),
            #[cfg(feature = "naga-wired-wheel-lighting-trial")]
            HomeAction::ReadWheelEffect(id) => self.lighting.wheel_trial.read(id, config),
            HomeAction::ReadLighting(id) => self.lighting.start(id, config),
            HomeAction::ReadEffects(id) => self.lighting.start_effects(id, config),
            HomeAction::ReadBattery(id) => self.battery.start(
                id,
                config,
                "battery",
                Client::start_naga_battery_read,
                Client::poll_naga_battery_read,
            ),
            HomeAction::ReadOnboard(id) => self.onboard.start(
                id,
                config,
                "onboard",
                Client::start_naga_onboard_read,
                Client::poll_naga_onboard_read,
            ),
            _ => unreachable!("discovery dispatch only accepts read actions"),
        }
    }

    /// Leaving a view discards editor drafts. If a hardware operation was
    /// in progress, retire its read state rather than treating it as current.
    pub(super) fn leave_view(&mut self) {
        if self.buttons.edit_active()
            || self.lighting.writing()
            || self.power.edit_active()
            || self.dpi.pending() && !self.dpi.reading()
        {
            self.attempted.clear();
        }
        if self.dpi.pending() && !self.dpi.reading() {
            self.dpi = DpiRead::default();
        } else {
            self.dpi.leave_view();
        }
        if self.buttons.edit_active() {
            self.buttons = ButtonRead::default();
        }
        if self.lighting.writing() {
            self.lighting = LightingRead::default();
        } else {
            self.lighting.leave_view();
        }
        if self.power.edit_active() {
            self.power = PowerRead::default();
        }
    }
}

/// The Gear page only displays cached performance data and pending status.
#[derive(Default)]
pub(crate) struct GearDpi {
    readings: BTreeMap<UsbConnectionId, Result<DpiObservation, String>>,
    reading: Option<UsbConnectionId>,
}

impl GearDpi {
    pub fn gear_result(&self, handle: UsbConnectionId) -> Option<Result<&DpiObservation, &String>> {
        self.readings.get(&handle).map(Result::as_ref)
    }
    pub fn selected(&self) -> Option<UsbConnectionId> {
        self.reading
    }
    pub fn reading(&self) -> bool {
        self.reading.is_some()
    }
}

impl DesktopApp {
    pub(super) fn switch_native_read_handle(&mut self, target: Option<UsbConnectionId>) {
        if self.native_read_handle == target {
            return;
        }
        let mut previous = std::mem::take(&mut self.native_reads);
        previous.leave_view();
        if let Some(id) = self.native_read_handle.take() {
            self.native_read_cache.insert(id, previous);
        }
        if let Some(id) = target {
            self.native_reads = self.native_read_cache.remove(&id).unwrap_or_default();
            self.native_read_handle = Some(id);
        }
    }

    pub(super) fn invalidate_native_reads(&mut self) {
        self.native_reads = DeviceReads::default();
        self.native_read_handle = None;
        self.native_read_cache.clear();
    }

    pub(super) fn native_prefetch_pending(&self) -> bool {
        self.native_reads.pending() || self.native_read_cache.values().any(DeviceReads::pending)
    }

    pub(super) fn update_native_discovery(
        &mut self,
        connections: &[UsbConnection],
        refreshing: bool,
        context: &egui::Context,
    ) {
        let active = self.native_read_handle;
        self.native_read_cache
            .retain(|id, _| connections.iter().any(|group| group.handle == *id));
        for (id, cached) in &mut self.native_read_cache {
            cached.poll_background(*id, self.native_service.as_ref());
        }
        let can_start = !refreshing && !self.workspace_busy() && !self.native_prefetch_pending();
        #[cfg(feature = "keyboard-onboard-key-write-lab")]
        let can_start = can_start && !self.native_keyboard.pending();
        #[cfg(feature = "naga-onboard-profile-write-lab")]
        let can_start = can_start
            && !self.native_onboard_selection.pending()
            && active.is_none_or(|id| self.native_onboard_selection.draft(id).is_none());

        let previously_linked = connections
            .iter()
            .filter(|group| {
                group.parent.product_id == NAGA_PRO_RECEIVER_PID
                    && self.native_receiver_links.last_observed_state(group.handle)
                        == ReceiverLink::Active
            })
            .map(|group| group.handle)
            .collect::<Vec<_>>();
        self.native_receiver_links
            .update(connections, self.native_service.as_ref(), can_start);
        let invalid_receiver = |id| {
            connections.iter().any(|group| {
                group.handle == id
                    && group.parent.product_id == NAGA_PRO_RECEIVER_PID
                    && match self.native_receiver_links.last_observed_state(id) {
                        ReceiverLink::Inactive => true,
                        ReceiverLink::Unknown => previously_linked.contains(&id),
                        ReceiverLink::Active => false,
                    }
            })
        };
        self.native_read_cache
            .retain(|id, _| !invalid_receiver(*id));
        if active.is_some_and(invalid_receiver) {
            self.native_reads = DeviceReads::default();
        }

        if !can_start || self.native_receiver_links.pending() {
            context.request_repaint_after(Duration::from_millis(100));
            return;
        }
        let Some(config) = self.native_service.clone() else {
            return;
        };
        let matched = self.native_receiver_links.matching_receivers(connections);
        let candidates = connections.iter().filter(|group| {
            group.supports_mouse_dpi_read()
                && (group.parent.product_id != NAGA_PRO_RECEIVER_PID
                    || self.native_receiver_links.state(group.handle) == ReceiverLink::Active
                    || Some(group.handle) == active
                        && self.native_receiver_links.state(group.handle) == ReceiverLink::Unknown)
                && (Some(group.handle) == active
                    || !matched.values().any(|receiver| *receiver == group.handle))
        });
        let mut work = Vec::new();
        let route = self.route;
        for connection in candidates {
            let id = connection.handle;
            let verify_identity = self.requires_wired_read_identity(id);
            let reads = if active == Some(id) {
                &mut self.native_reads
            } else {
                self.native_read_cache.entry(id).or_default()
            };
            if let Some(action) = reads.next_action(
                connection,
                verify_identity,
                (active == Some(id)).then_some(route),
            ) {
                work.push((id, verify_identity, action));
            }
        }
        work.sort_by_key(|(id, _, action)| {
            (
                Some(*id) != active,
                !matches!(action, HomeAction::ReadSensitivity(_)),
            )
        });
        if let Some((id, verify_identity, action)) = work.into_iter().next() {
            let reads = if active == Some(id) {
                &mut self.native_reads
            } else {
                self.native_read_cache
                    .get_mut(&id)
                    .expect("candidate exists")
            };
            reads.attempted.push(action.clone());
            reads.start_read_action(action, &config, verify_identity);
            context.request_repaint_after(Duration::from_millis(100));
        }
    }

    pub(super) fn gear_dpi(&self) -> GearDpi {
        let mut summary = GearDpi::default();
        for (id, reads) in self
            .native_read_cache
            .iter()
            .map(|(id, reads)| (*id, reads))
            .chain(self.native_read_handle.map(|id| (id, &self.native_reads)))
        {
            if let Some(result) = reads.dpi.result() {
                summary
                    .readings
                    .insert(id, result.cloned().map_err(Clone::clone));
            }
            if reads.dpi.reading() {
                summary.reading = Some(id);
            }
        }
        summary
    }
}
