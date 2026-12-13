use crate::{native_read::ConnectionRead, workspace_connection::ServiceConfig};
use razinux_core::{inventory::UsbConnectionId, ipc::NagaButtonObservation};
use razinux_service::session::Client;
use std::time::{Duration, Instant};

#[cfg(feature = "naga-side-button-write-lab")]
mod edit;

const CHECK_INTERVAL: Duration = Duration::from_secs(5);
const REPAINT_WHILE_READING: Duration = Duration::from_millis(100);

struct Watch {
    handle: UsbConnectionId,
    status: Option<u8>,
    next_check: Instant,
}

#[derive(Default)]
pub(crate) struct ButtonRead {
    assignments: ConnectionRead<Readout>,
    sideplate: ConnectionRead<u8>,
    watch: Option<Watch>,
    #[cfg(feature = "naga-side-button-write-lab")]
    editor: edit::Editor,
}

struct Readout {
    observation: NagaButtonObservation,
    #[cfg(feature = "naga-side-button-write-lab")]
    editing_enabled: bool,
}

impl ButtonRead {
    pub fn pending(&self) -> bool {
        self.assignments.pending()
    }

    pub fn checking_plate(&self) -> bool {
        self.sideplate.pending()
    }

    pub fn result(&self, id: UsbConnectionId) -> Option<Result<&NagaButtonObservation, &str>> {
        self.assignments
            .result(id)
            .map(|result| result.map(|read| &read.observation))
    }

    pub fn clear(&mut self) {
        self.assignments.clear();
        self.sideplate.clear();
        self.watch = None;
        #[cfg(feature = "naga-side-button-write-lab")]
        self.editor.clear();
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
                    editing_enabled: client.side_button_apply_available(id).unwrap_or(false),
                }))
            },
        );
    }

    pub fn start(&mut self, id: UsbConnectionId, config: &ServiceConfig) {
        if self.pending() || self.checking_plate() || self.edit_active() {
            return;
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
        let reading = self.pending();
        let checking = self.checking_plate();
        self.assignments.poll(current);
        self.sideplate.poll(current);
        if self.pending() || self.checking_plate() {
            return Some(REPAINT_WHILE_READING);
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
        #[cfg(feature = "naga-side-button-write-lab")]
        return self.editor.draft.is_some()
            || self.editor.apply.pending()
            || self.editor.keyboard.is_some();

        #[cfg(not(feature = "naga-side-button-write-lab"))]
        false
    }
}
