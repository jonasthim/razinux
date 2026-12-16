use super::{DpiRead, Readout, ServiceConfig, UsbConnectionId, check_cancel};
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

impl Readout {
    fn dpi_apply_range(&self) -> Option<Range> {
        let range = self.range?;
        let bank = &self.observation.bank;
        #[cfg(feature = "viper-dpi-write-lab")]
        if self.observation.firmware == [1, 3] && range == DpiApplyDraft::VIPER_RANGE {
            return DpiApplyDraft::supports_viper_baseline(bank).then_some(range);
        }
        #[cfg(feature = "naga-dpi-wired-trial")]
        if range == DpiApplyDraft::WIRED_TRIAL_RANGE {
            return (self.observation.wired_trial_ready
                && DpiApplyDraft::supports_wired_trial_baseline(bank))
            .then_some(range);
        }
        (self.observation.firmware == [2, 1]
            && range == DpiApplyDraft::LAB_RANGE
            && DpiApplyDraft::supports_baseline(bank))
        .then_some(range)
    }

    fn dpi_apply_draft(&self, change: DpiApplyChange) -> Option<DpiApplyDraft> {
        self.dpi_apply_range()?;
        let baseline = self.observation.bank.clone();
        #[cfg(feature = "viper-dpi-write-lab")]
        let change = if self.range == Some(DpiApplyDraft::VIPER_RANGE) {
            let active_stage = usize::from(baseline.active_stage - 1);
            let levels = match change {
                DpiApplyChange::ActiveStage { dpi } => {
                    let mut levels = std::array::from_fn(|index| baseline.stages[index].x);
                    levels[active_stage] = dpi;
                    levels
                }
                DpiApplyChange::StageBank { active, stages } => {
                    let stages: [[u16; 2]; 5] = stages.try_into().ok()?;
                    if active != active_stage || stages.iter().any(|[x, y]| x != y) {
                        return None;
                    }
                    stages.map(|[x, _]| x)
                }
                DpiApplyChange::ViperStageBank { levels } => levels,
            };
            DpiApplyChange::ViperStageBank { levels }
        } else {
            change
        };
        let draft = DpiApplyDraft { baseline, change };
        #[cfg(feature = "naga-dpi-wired-trial")]
        if self.range == Some(DpiApplyDraft::WIRED_TRIAL_RANGE) {
            draft.wired_trial_plan().ok()?;
            return Some(draft);
        }
        draft.validate().ok()?;
        Some(draft)
    }
}

impl DpiRead {
    pub fn applying(&self) -> bool {
        self.editor.job.is_some()
    }

    pub fn editor_range(&self) -> Option<Range> {
        self.result.as_ref()?.as_ref().ok()?.dpi_apply_range()
    }

    pub fn edit_value(&self) -> Option<u16> {
        match self.editor.change.as_ref()? {
            DpiApplyChange::ActiveStage { dpi } => Some(*dpi),
            _ => None,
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
        result.dpi_apply_draft(change.clone())?;
        Some(change)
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
        let Some(Ok(result)) = self.result.as_ref() else {
            return Err("Read sensitivity stages before applying an edit.".into());
        };
        let Some(change) = self.editor.change.clone() else {
            return Err("There is no sensitivity change to apply.".into());
        };
        let draft = result
            .dpi_apply_draft(change)
            .ok_or("Invalid sensitivity draft.")?;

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
        #[cfg(any(
            feature = "naga-polling-write-lab",
            feature = "viper-polling-write-lab"
        ))]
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

#[cfg(all(test, feature = "naga-dpi-wired-trial"))]
#[test]
fn wired_dpi_trial_editor_requires_live_admission_and_accepts_only_one_stage_edit() {
    use razinux_core::ipc::DpiObservation;
    let mut read = Readout {
        observation: DpiObservation {
            firmware: [2, 1],
            mode: [0, 0],
            bank: DpiStageBank {
                class_id: 1,
                active_stage: 3,
                stages: [400, 800, 1600, 3200, 6400]
                    .into_iter()
                    .zip(1..)
                    .map(|(dpi, id)| DpiStage {
                        id,
                        x: dpi,
                        y: dpi,
                        z: 0,
                    })
                    .collect(),
                padding_bytes: 42,
            },
            profile_one_polling_rate: None,
            device_polling_rate: None,
            wired_trial_ready: false,
        },
        range: Some(DpiApplyDraft::WIRED_TRIAL_RANGE),
        wired_identity: None,
        #[cfg(any(
            feature = "naga-polling-write-lab",
            feature = "viper-polling-write-lab"
        ))]
        polling_rates: None,
    };
    let change = DpiApplyChange::ActiveStage { dpi: 1650 };
    assert_eq!(read.dpi_apply_range(), None);
    assert!(read.dpi_apply_draft(change.clone()).is_none());
    read.observation.wired_trial_ready = true;
    assert_eq!(
        read.dpi_apply_range(),
        Some(DpiApplyDraft::WIRED_TRIAL_RANGE)
    );
    assert_eq!(read.dpi_apply_draft(change.clone()).unwrap().change, change);
    assert!(
        read.dpi_apply_draft(DpiApplyChange::ActiveStage { dpi: 1700 })
            .is_none()
    );
    assert!(
        read.dpi_apply_draft(DpiApplyChange::StageBank {
            active: 0,
            stages: vec![[1600, 1600]]
        })
        .is_none()
    );
    read.observation.bank.active_stage = 4;
    assert!(read.dpi_apply_range().is_none());
}
