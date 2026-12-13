use super::{DpiRead, ServiceConfig, UsbConnectionId, check_cancel};
use razinux_core::{
    device::Range,
    ipc::{DpiApplyChange, DpiApplyDraft, DpiApplyOutcome, DpiStage, DpiStageBank},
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
    change: Option<DpiApplyChange>,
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
        match self.editor.change.as_ref()? {
            DpiApplyChange::ActiveStage { dpi } => Some(*dpi),
            DpiApplyChange::StageBank { .. } => None,
        }
    }

    pub fn sensitivity_draft_active(&self) -> bool {
        self.editor.change.is_some()
    }

    pub fn saved_bank_preview(&self) -> Option<DpiStageBank> {
        let DpiApplyChange::StageBank { active, stages } = self.editor.change.as_ref()? else {
            return None;
        };
        Some(DpiStageBank {
            class_id: 1,
            active_stage: (*active + 1) as u8,
            stages: stages
                .iter()
                .zip(1..)
                .map(|(&[x, y], id)| DpiStage { id, x, y, z: 0 })
                .collect(),
            padding_bytes: 0,
        })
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
            self.editor.change = (value != result.bank.stages[active].x)
                .then_some(DpiApplyChange::ActiveStage { dpi: value });
        }
    }

    pub fn saved_sensitivity_edit(&self, sensitivity: &Sensitivity) -> Option<DpiApplyChange> {
        if self.sensitivity_draft_active() || !self.can_edit_sensitivity() {
            return None;
        }
        let result = self.result.as_ref()?.as_ref().ok()?;
        result.range?;
        let change = DpiApplyChange::StageBank {
            active: sensitivity.active,
            stages: sensitivity.stages.clone(),
        };
        let draft = DpiApplyDraft {
            baseline: result.observation.bank.clone(),
            change,
        };
        draft.plan().ok()?;
        Some(draft.change)
    }

    pub fn stage_saved_sensitivity(&mut self, sensitivity: &Sensitivity) {
        if let Some(change) = self.saved_sensitivity_edit(sensitivity) {
            self.editor.change = Some(change);
        }
    }

    pub fn discard_edit(&mut self) {
        self.editor.change = None;
    }

    pub fn apply_edit(
        &mut self,
        handle: UsbConnectionId,
        config: &ServiceConfig,
    ) -> Result<(), String> {
        if self.pending() || self.selected != Some(handle) {
            return Err("Read sensitivity stages before applying an edit.".into());
        }
        let Some(Ok(observation)) = self.result() else {
            return Err("Read sensitivity stages before applying an edit.".into());
        };
        let Some(change) = self.editor.change.clone() else {
            return Err("There is no sensitivity change to apply.".into());
        };
        let draft = DpiApplyDraft {
            baseline: observation.bank.clone(),
            change,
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
        !self.pending() && !matches!(self.editor.change, Some(DpiApplyChange::StageBank { .. }))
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
