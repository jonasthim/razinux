use crate::{native_read::ConnectionRead, workspace_connection::ServiceConfig};
#[cfg(feature = "naga-side-button-write-lab")]
use razinux_core::{device::NagaIdentityKey, ipc::SideButtonApplyScope};
use razinux_core::{inventory::UsbConnectionId, ipc::NagaButtonObservation};
use razinux_service::session::Client;
use std::time::{Duration, Instant};

#[cfg(feature = "naga-side-button-write-lab")]
mod edit;
#[cfg(feature = "naga-side-button-write-lab")]
pub(crate) use edit::{ApplyOrigin, ButtonDock};

#[cfg(feature = "viper-button-read-lab")]
mod viper;

const CHECK_INTERVAL: Duration = Duration::from_secs(5);
const REPAINT_WHILE_READING: Duration = Duration::from_millis(100);

struct Watch {
    handle: UsbConnectionId,
    status: Option<u8>,
    next_check: Instant,
}

#[derive(Default)]
pub(crate) struct ButtonRead {
    #[cfg(feature = "viper-button-read-lab")]
    pub(crate) viper: viper::Buttons,
    assignments: ConnectionRead<Readout>,
    sideplate: ConnectionRead<u8>,
    watch: Option<Watch>,
    #[cfg(feature = "naga-side-button-write-lab")]
    editor: edit::Editor,
    #[cfg(feature = "naga-side-button-write-lab")]
    wired_identity: ConnectionRead<NagaIdentityKey>,
}

struct Readout {
    observation: NagaButtonObservation,
    #[cfg(feature = "naga-side-button-write-lab")]
    apply_scope: SideButtonApplyScope,
}

impl ButtonRead {
    pub fn pending(&self) -> bool {
        #[cfg(feature = "viper-button-read-lab")]
        if self.viper.pending() {
            return true;
        }
        self.assignments.pending()
    }

    #[cfg(feature = "viper-button-read-lab")]
    pub fn start_viper(&mut self, id: UsbConnectionId, config: &ServiceConfig) {
        if !self.pending() && !self.checking_plate() && !self.edit_active() {
            self.viper.start(id, config);
        }
    }

    pub fn checking_plate(&self) -> bool {
        self.sideplate.pending()
    }

    pub fn result(&self, id: UsbConnectionId) -> Option<Result<&NagaButtonObservation, &str>> {
        self.assignments
            .result(id)
            .map(|result| result.map(|read| &read.observation))
    }

    pub fn has_readback(&self, id: UsbConnectionId) -> bool {
        #[cfg(feature = "viper-button-read-lab")]
        if matches!(self.viper.result(id), Some(Ok(_))) {
            return true;
        }
        matches!(self.result(id), Some(Ok(_)))
    }

    pub fn clear(&mut self) {
        #[cfg(feature = "viper-button-read-lab")]
        self.viper.clear();
        self.assignments.clear();
        self.sideplate.clear();
        self.watch = None;
        #[cfg(feature = "naga-side-button-write-lab")]
        {
            self.editor.clear();
            self.wired_identity.clear();
        }
    }

    fn read_assignments(&mut self, id: UsbConnectionId, config: &ServiceConfig) {
        self.assignments.start(
            id,
            config,
            "button",
            Client::start_naga_button_read,
            |client, id, job| {
                let Some(observation) = client.poll_naga_button_read(id, job)? else {
                    return Ok(None);
                };
                Ok(Some(Readout {
                    observation,
                    #[cfg(feature = "naga-side-button-write-lab")]
                    apply_scope: client.side_button_apply_scope(id).unwrap_or_default(),
                }))
            },
        );
    }

    pub fn start(&mut self, id: UsbConnectionId, config: &ServiceConfig) {
        if self.pending() || self.checking_plate() || self.edit_active() {
            return;
        }
        #[cfg(feature = "naga-side-button-write-lab")]
        if self
            .wired_identity
            .result(id)
            .is_some_and(|result| result.is_err())
        {
            self.wired_identity.clear();
        }
        let status = self
            .result(id)
            .and_then(Result::ok)
            .map(|observation| observation.sideplate_status);
        self.watch = Some(Watch {
            handle: id,
            status,
            next_check: Instant::now() + CHECK_INTERVAL,
        });
        self.read_assignments(id, config);
    }

    pub fn update(
        &mut self,
        current: Option<UsbConnectionId>,
        config: Option<&ServiceConfig>,
        focused: bool,
        #[cfg(feature = "naga-side-button-write-lab")] check_saved_identity: bool,
    ) -> Option<Duration> {
        if self
            .watch
            .as_ref()
            .is_some_and(|watch| current != Some(watch.handle))
        {
            self.clear();
        }
        #[cfg(feature = "naga-side-button-write-lab")]
        if self.editor.apply.pending() && current.is_some() {
            return Some(REPAINT_WHILE_READING);
        }
        #[cfg(feature = "viper-button-read-lab")]
        self.viper.poll_read(current);
        let reading = self.assignments.pending();
        let checking = self.checking_plate();
        self.assignments.poll(current);
        self.sideplate.poll(current);
        #[cfg(feature = "naga-side-button-write-lab")]
        self.wired_identity.poll(current);
        if self.pending() || self.checking_plate() {
            return Some(REPAINT_WHILE_READING);
        }
        #[cfg(feature = "naga-side-button-write-lab")]
        if reading {
            self.discard_stale_trial();
        }
        #[cfg(feature = "naga-side-button-write-lab")]
        if self.wired_trial_awaits_restore() {
            // The input observer owns the device lock during the trial tap.
            // Apply and Discard still get fresh context in their own worker.
            return None;
        }
        let watch = self.watch.as_mut()?;
        let now = Instant::now();
        if reading {
            if let Some(Ok(observation)) = self.assignments.result(watch.handle) {
                watch.status = Some(observation.observation.sideplate_status);
            }
            watch.next_check = now + CHECK_INTERVAL;
        }

        let active_config = config.filter(|_| focused);
        if checking {
            let id = watch.handle;
            watch.next_check = now + CHECK_INTERVAL;
            if let Some(Ok(raw)) = self.sideplate.result(id) {
                if watch.status != Some(*raw) {
                    self.assignments.clear();
                    #[cfg(feature = "naga-side-button-write-lab")]
                    self.editor.clear();
                    watch.status = None;
                    if let Some(config) = active_config {
                        watch.status = Some(*raw);
                        self.read_assignments(id, config);
                        return Some(REPAINT_WHILE_READING);
                    }
                }
            } else {
                // A failed probe cannot confirm that the displayed rows
                // still belong to the same plate and receiver link.
                self.assignments.clear();
                #[cfg(feature = "naga-side-button-write-lab")]
                self.editor.clear();
                watch.status = None;
            }
        }

        let config = active_config?;
        #[cfg(feature = "naga-side-button-write-lab")]
        if check_saved_identity
            && self.wired_identity.result(watch.handle).is_none()
            && self.assignments.result(watch.handle).is_some_and(|result| {
                result.is_ok_and(|read| read.apply_scope == SideButtonApplyScope::UsbLab)
            })
        {
            self.wired_identity.start(
                watch.handle,
                config,
                "button profile identity",
                Client::start_naga_identity_read,
                Client::poll_naga_identity_read,
            );
            if self.wired_identity.pending() {
                return Some(REPAINT_WHILE_READING);
            }
        }
        let due = watch.next_check.saturating_duration_since(now);
        if !due.is_zero() {
            return Some(due);
        }
        watch.next_check = now + CHECK_INTERVAL;
        self.sideplate.start(
            watch.handle,
            config,
            "sideplate",
            Client::start_naga_sideplate_read,
            Client::poll_naga_sideplate_read,
        );
        Some(REPAINT_WHILE_READING)
    }

    pub fn edit_active(&self) -> bool {
        #[cfg(feature = "viper-button-write-lab")]
        if self.viper.edit_active() {
            return true;
        }

        #[cfg(feature = "naga-side-button-write-lab")]
        return self.editor.draft.is_some()
            || self.editor.apply.pending()
            || self.editor.keyboard.is_some()
            || self.editor.repeat_click.is_some();

        #[cfg(not(feature = "naga-side-button-write-lab"))]
        false
    }
}
