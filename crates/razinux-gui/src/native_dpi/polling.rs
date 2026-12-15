use super::{DpiRead, ServiceConfig, UsbConnectionId, check_cancel};
use razinux_core::ipc::{DpiObservation, PollingApplyDraft, PollingApplyOutcome, PollingRate};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

struct Job {
    handle: UsbConnectionId,
    cancel: Arc<AtomicBool>,
    worker: JoinHandle<PollingApplyOutcome>,
}

#[derive(Default)]
pub(super) struct Editor {
    target: Option<PollingRate>,
    job: Option<Job>,
}

impl Editor {
    pub(super) fn clear(&mut self) {
        self.target = None;
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Release);
        }
    }
}

impl DpiRead {
    pub fn polling_options(&self) -> Option<([PollingRate; 3], PollingRate)> {
        let result = self.result.as_ref()?.as_ref().ok()?;
        let rates = result.polling_rates?;
        let observed = observed_rate(&result.observation)?;
        rates
            .contains(&observed)
            .then_some((rates, self.polling.target.unwrap_or(observed)))
    }

    pub fn polling_applying(&self) -> bool {
        self.polling.job.is_some()
    }

    pub fn polling_edit(&self) -> Option<PollingRate> {
        self.polling.target
    }

    pub fn can_edit_polling(&self) -> bool {
        #[cfg(any(feature = "naga-dpi-write-lab", feature = "viper-dpi-write-lab"))]
        if self.sensitivity_draft_active() {
            return false;
        }
        !self.pending()
    }

    pub fn set_polling_edit(&mut self, rate: PollingRate) {
        if !self.can_edit_polling()
            || !self
                .polling_options()
                .is_some_and(|(rates, _)| rates.contains(&rate))
        {
            return;
        }
        if let Some(Ok(observation)) = self.result() {
            self.polling.target = (Some(rate) != observed_rate(observation)).then_some(rate);
        }
    }

    pub fn saved_polling_edit(&self, hertz: u16) -> Option<PollingRate> {
        if self.polling_edit().is_some() || !self.can_edit_polling() {
            return None;
        }
        let (rates, observed) = self.polling_options()?;
        rates
            .into_iter()
            .find(|rate| rate.hertz() == hertz && *rate != observed)
    }

    pub fn discard_polling_edit(&mut self) {
        if !self.polling_applying() {
            self.polling.target = None;
        }
    }

    pub fn leave_polling_page(&mut self) {
        if self.polling_applying() {
            self.clear();
        } else {
            self.discard_polling_edit();
        }
    }

    pub fn apply_polling_edit(
        &mut self,
        handle: UsbConnectionId,
        config: &ServiceConfig,
    ) -> Result<(), String> {
        if self.selected != Some(handle)
            || !self.can_edit_polling()
            || self.polling_options().is_none()
        {
            return Err("Read the current polling rate before applying an edit.".into());
        }
        let Some(target) = self.polling.target else {
            return Err("There is no polling-rate change to apply.".into());
        };
        let Some(baseline) = self.result().and_then(Result::ok).and_then(observed_rate) else {
            return Err("Read the current polling rate before applying an edit.".into());
        };
        let draft = PollingApplyDraft { baseline, target };
        if !draft.is_change() {
            return Err("The polling rate is unchanged.".into());
        }
        let cancel = Arc::new(AtomicBool::new(false));
        let cancelled = cancel.clone();
        let config = config.clone();
        let worker = thread::Builder::new()
            .name("razinux-polling-apply".into())
            .spawn(move || {
                let result = config
                    .connect_existing_cancellable(&cancelled)
                    .and_then(|client| check_cancel(Some(&cancelled)).map(|()| client));
                let mut client = match result {
                    Ok(client) => client,
                    Err(message) => return PollingApplyOutcome::BeforeWrite { message },
                };
                let job = match client.start_polling_apply(handle, &draft) {
                    Ok(job) => job,
                    Err(error) => return uncertain(error.to_string()),
                };
                let deadline = Instant::now() + Duration::from_secs(15);
                loop {
                    if cancelled.load(Ordering::Acquire) || Instant::now() >= deadline {
                        return uncertain("The polling-rate edit was not confirmed.");
                    }
                    match client.poll_polling_apply(handle, job, &draft) {
                        Ok(Some(outcome)) => return outcome,
                        Ok(None) => thread::sleep(Duration::from_millis(100)),
                        Err(error) => return uncertain(error.to_string()),
                    }
                }
            })
            .map_err(|error| error.to_string())?;
        self.polling.job = Some(Job {
            handle,
            cancel,
            worker,
        });
        Ok(())
    }

    pub fn poll_polling_apply(&mut self) -> Option<PollingApplyOutcome> {
        if !self
            .polling
            .job
            .as_ref()
            .is_some_and(|job| job.worker.is_finished())
        {
            return None;
        }
        let job = self.polling.job.take().expect("finished polling Apply");
        let outcome = job
            .worker
            .join()
            .unwrap_or_else(|_| uncertain("The polling-rate worker stopped."));
        if self.selected != Some(job.handle) || job.cancel.load(Ordering::Acquire) {
            return None;
        }
        match &outcome {
            PollingApplyOutcome::Verified { rate } => {
                if let Some(Ok(result)) = self.result.as_mut() {
                    if result.observation.device_polling_rate.is_some() {
                        result.observation.device_polling_rate = Some(*rate);
                    } else {
                        result.observation.profile_one_polling_rate = Some(*rate);
                    }
                }
                self.discard_polling_edit();
            }
            PollingApplyOutcome::BaselineChanged {} | PollingApplyOutcome::Unconfirmed { .. } => {
                self.clear()
            }
            PollingApplyOutcome::BeforeWrite { .. } => {}
        }
        Some(outcome)
    }
}

fn observed_rate(observation: &DpiObservation) -> Option<PollingRate> {
    observation
        .device_polling_rate
        .or(observation.profile_one_polling_rate)
}

fn uncertain(message: impl Into<String>) -> PollingApplyOutcome {
    PollingApplyOutcome::Unconfirmed {
        message: message.into(),
    }
}
