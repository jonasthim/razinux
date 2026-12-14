use crate::{native_read::ConnectionRead, workspace_connection::ServiceConfig};
use razinux_core::{inventory::UsbConnectionId, ipc::ViperButtonObservation};
use razinux_service::session::Client;
#[cfg(feature = "viper-button-write-lab")]
use {
    crate::workspace_connection::check_cancel,
    razinux_core::ipc::{ViperButtonApplyOutcome as Outcome, ViperButtonEdit as Edit},
    std::time::{Duration, Instant},
};

struct Readout {
    observation: ViperButtonObservation,
    #[cfg(feature = "viper-button-write-lab")]
    editing_enabled: bool,
}

#[derive(Default)]
pub(crate) struct Buttons {
    read: ConnectionRead<Readout>,
    #[cfg(feature = "viper-button-write-lab")]
    draft: Option<(UsbConnectionId, Edit)>,
    #[cfg(feature = "viper-button-write-lab")]
    apply: ConnectionRead<Outcome>,
}

impl Buttons {
    pub fn pending(&self) -> bool {
        self.read.pending()
    }

    pub fn result(&self, id: UsbConnectionId) -> Option<Result<&ViperButtonObservation, &str>> {
        self.read
            .result(id)
            .map(|result| result.map(|read| &read.observation))
    }

    pub fn start(&mut self, id: UsbConnectionId, config: &ServiceConfig) {
        self.read.start(
            id,
            config,
            "Viper Mini button",
            Client::start_viper_button_read,
            |client, id, job| {
                Ok(client
                    .poll_viper_button_read(id, job)?
                    .map(|observation| Readout {
                        observation,
                        #[cfg(feature = "viper-button-write-lab")]
                        editing_enabled: client.viper_button_apply_available(id).unwrap_or(false),
                    }))
            },
        );
    }

    pub fn clear(&mut self) {
        self.read.clear();
        #[cfg(feature = "viper-button-write-lab")]
        {
            self.apply.clear();
            self.draft = None;
        }
    }

    pub fn poll_read(&mut self, current: Option<UsbConnectionId>) {
        self.read.poll(current);
    }
}

#[cfg(feature = "viper-button-write-lab")]
impl Buttons {
    fn available(&self, id: UsbConnectionId) -> Option<Edit> {
        let read = self.read.result(id)?.ok()?;
        if !read.editing_enabled {
            return None;
        }
        Edit::from_observation(&read.observation)
    }

    pub fn edit_active(&self) -> bool {
        self.draft.is_some() || self.apply.pending()
    }

    pub fn edit_choice(&self, id: UsbConnectionId) -> Option<Edit> {
        let next = self.available(id)?;
        Some(match (next, self.dock(id).is_some()) {
            (Edit::Apply, false) | (Edit::Restore, true) => Edit::Restore,
            (Edit::Restore, false) | (Edit::Apply, true) => Edit::Apply,
        })
    }

    pub fn stage(&mut self, id: UsbConnectionId, edit: Edit) {
        if !self.apply.pending() {
            self.draft = (self.available(id) == Some(edit)).then_some((id, edit));
        }
    }

    pub fn dock(&self, id: UsbConnectionId) -> Option<bool> {
        self.draft
            .filter(|(target, _)| *target == id)
            .map(|_| self.apply.pending())
    }

    pub fn discard(&mut self) {
        if !self.apply.pending() {
            self.draft = None;
        }
    }

    pub fn start_apply(&mut self, id: UsbConnectionId, config: &ServiceConfig) {
        let Some((target, edit)) = self.draft else {
            return;
        };
        if id != target || self.available(id) != Some(edit) {
            return;
        }
        self.apply.start_with(
            id,
            config,
            "viper-button-apply",
            move |client, cancelled| {
                let job = client
                    .start_viper_button_apply(id, edit)
                    .map_err(|error| error.to_string())?;
                let deadline = Instant::now() + Duration::from_secs(15);
                while Instant::now() < deadline {
                    check_cancel(Some(cancelled))?;
                    if let Some(outcome) = client
                        .poll_viper_button_apply(id, job, edit)
                        .map_err(|error| error.to_string())?
                    {
                        return Ok(outcome);
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err("The Viper Mini button edit timed out".into())
            },
        );
    }

    pub fn applying(&self) -> bool {
        self.apply.pending()
    }

    pub fn poll_apply(&mut self, current: Option<UsbConnectionId>) -> Option<Outcome> {
        if self
            .draft
            .is_some_and(|(target, _)| Some(target) != current)
        {
            self.draft = None;
        }
        self.apply.poll(current);
        let id = current?;
        let result = self.apply.take_result(id)?;
        let (_, edit) = self.draft.take()?;
        let mut outcome = result.unwrap_or_else(|message| Outcome::Unconfirmed { message });
        if let Outcome::Verified { report } = &outcome {
            let mut verified = false;
            self.read.update_current(id, |reading| {
                verified = edit.record_verified(&mut reading.observation, report);
            });
            if verified {
                return Some(outcome);
            }
            outcome = Outcome::Unconfirmed {
                message: "The displayed assignment changed during Apply".into(),
            };
        }
        self.read.clear();
        Some(outcome)
    }
}
