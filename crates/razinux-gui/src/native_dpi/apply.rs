use super::{DpiRead, ServiceConfig, UsbConnectionId, check_cancel};
use razinux_core::{
    device::Range,
    ipc::{DpiApplyDraft, DpiApplyOutcome},
    settings::Sensitivity,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

struct ApplyJob {
    handle: UsbConnectionId,
    stop: Arc<AtomicBool>,
    worker: JoinHandle<DpiApplyOutcome>,
}

#[derive(Default)]
pub(super) struct Editor {
    value: Option<u16>,
    job: Option<ApplyJob>,
}

impl Drop for Editor {
    fn drop(&mut self) {
        if let Some(job) = &self.job {
            job.stop.store(true, Ordering::Release);
        }
    }
}

impl DpiRead {
    pub fn applying(&self) -> bool {
        self.editor.job.is_some()
    }

    pub fn editor_range(&self) -> Option<Range> {
        let result = self.result.as_ref()?.as_ref().ok()?;
        result
            .range
            .filter(|_| DpiApplyDraft::supports_baseline(&result.observation.bank))
    }

    pub fn edit_value(&self) -> Option<u16> {
        self.editor.value
    }

    pub fn set_edit(&mut self, value: u16) {
        if !self.can_edit_sensitivity()
            || !self
                .editor_range()
                .is_some_and(|range| range.contains(value))
        {
            return;
        }
        if let Some(Ok(result)) = self.result() {
            let active = usize::from(result.bank.active_stage - 1);
            self.editor.value = (value != result.bank.stages[active].x).then_some(value);
        }
    }

    pub fn saved_sensitivity_edit(&self, sensitivity: &Sensitivity) -> Option<u16> {
        if self.edit_value().is_some() || !self.can_edit_sensitivity() || sensitivity.separate_xy {
            return None;
        }
        let bank = &self.result()?.ok()?.bank;
        let active = usize::from(bank.active_stage.checked_sub(1)?);
        if active != sensitivity.active || bank.stages.len() != sensitivity.stages.len() {
            return None;
        }
        if bank
            .stages
            .iter()
            .zip(&sensitivity.stages)
            .enumerate()
            .any(|(index, (row, axes))| index != active && [row.x, row.y] != *axes)
        {
            return None;
        }
        let [x, y] = sensitivity.stages.get(active).copied()?;
        let observed = bank.stages.get(active)?;
        (x == y && x != observed.x && self.editor_range()?.contains(x)).then_some(x)
    }

    pub fn discard_edit(&mut self) {
        self.editor.value = None;
    }

    pub fn apply_edit(
        &mut self,
        handle: UsbConnectionId,
        config: &ServiceConfig,
    ) -> Result<(), String> {
        if !self.can_edit_sensitivity()
            || self.selected != Some(handle)
            || self.editor_range().is_none()
        {
            return Err("Read sensitivity stages before applying an edit.".into());
        }
        let Some(Ok(observation)) = self.result() else {
            return Err("Read sensitivity stages before applying an edit.".into());
        };
        let Some(dpi) = self.editor.value else {
            return Err("There is no sensitivity change to apply.".into());
        };
        let draft = DpiApplyDraft {
            baseline: observation.bank.clone(),
            dpi,
        };
        draft
            .plan()
            .map_err(|error| format!("Invalid sensitivity draft. {error:?}"))?;

        let stop = Arc::new(AtomicBool::new(false));
        let cancelled = stop.clone();
        let config = config.clone();
        let worker = thread::Builder::new()
            .name("razinux-dpi-apply".into())
            .spawn(move || {
                let result = config
                    .connect_existing_cancellable(&cancelled)
                    .and_then(|client| check_cancel(Some(&cancelled)).map(|()| client));
                let mut client = match result {
                    Ok(client) => client,
                    Err(message) => return DpiApplyOutcome::BeforeWrite { message },
                };
                let job = match client.start_dpi_apply(handle, &draft) {
                    Ok(job) => job,
                    Err(error) => return uncertain(&error.to_string()),
                };
                let deadline = Instant::now() + Duration::from_secs(15);
                loop {
                    if cancelled.load(Ordering::Acquire) || Instant::now() >= deadline {
                        return uncertain("The sensitivity edit was not confirmed.");
                    }
                    match client.poll_dpi_apply(handle, job, &draft) {
                        Ok(Some(outcome)) => return outcome,
                        Ok(None) => thread::sleep(Duration::from_millis(100)),
                        Err(error) => return uncertain(&error.to_string()),
                    }
                }
            })
            .map_err(|error| error.to_string())?;
        self.editor.job = Some(ApplyJob {
            handle,
            stop,
            worker,
        });
        Ok(())
    }

    pub fn can_edit_sensitivity(&self) -> bool {
        #[cfg(feature = "naga-polling-write-lab")]
        if self.polling_edit().is_some() {
            return false;
        }
        !self.pending()
    }

    pub fn poll_apply(&mut self) -> Option<DpiApplyOutcome> {
        if !self
            .editor
            .job
            .as_ref()
            .is_some_and(|job| job.worker.is_finished())
        {
            return None;
        }
        let job = self.editor.job.take().expect("active DPI Apply");
        let outcome = job
            .worker
            .join()
            .unwrap_or_else(|_| uncertain("The sensitivity worker stopped."));
        if self.selected == Some(job.handle) {
            match &outcome {
                DpiApplyOutcome::Verified { bank } => {
                    if let Some(Ok(result)) = self.result.as_mut() {
                        result.observation.bank = bank.clone();
                    }
                    self.discard_edit();
                }
                DpiApplyOutcome::BaselineChanged {} | DpiApplyOutcome::Unconfirmed { .. } => {
                    self.clear()
                }
                DpiApplyOutcome::BeforeWrite { .. } => {}
            }
        }
        Some(outcome)
    }
}

fn uncertain(message: &str) -> DpiApplyOutcome {
    DpiApplyOutcome::Unconfirmed {
        message: message.into(),
    }
}
