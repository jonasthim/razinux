use super::{LightingRead, ServiceConfig, UsbConnectionId};
use crate::workspace_connection::check_cancel;
use razinux_core::ipc::{
    BrightnessDraft, BrightnessTarget, LightingApplyDraft, LightingApplyOutcome,
    NagaLightingObservation, brightness_percent,
};
use std::{
    num::NonZeroU8,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

struct ApplyJob {
    handle: UsbConnectionId,
    draft: LightingApplyDraft,
    cancel: Arc<AtomicBool>,
    worker: JoinHandle<LightingApplyOutcome>,
}

struct Undo {
    handle: UsbConnectionId,
    edit: BrightnessDraft,
    applied: NagaLightingObservation,
}

#[derive(Default)]
pub(super) struct Editor {
    selected: Option<(UsbConnectionId, NonZeroU8)>,
    change: Option<(UsbConnectionId, NonZeroU8, u8)>,
    undo: Option<Undo>,
    job: Option<ApplyJob>,
}

impl Drop for Editor {
    fn drop(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Release);
        }
    }
}

impl Editor {
    pub(super) fn clear_draft(&mut self) {
        self.selected = None;
        self.change = None;
    }

    pub(super) fn forget_undo(&mut self, handle: UsbConnectionId) {
        if self.undo.as_ref().is_some_and(|undo| undo.handle == handle) {
            self.undo = None;
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum LightingDock {
    Draft,
    Applying,
    Applied,
    Restoring,
}

impl LightingRead {
    pub fn applying(&self) -> bool {
        self.editor.job.is_some()
    }

    pub fn editing_enabled(&self, handle: UsbConnectionId) -> bool {
        matches!(self.read.result(handle), Some(Ok(read)) if read.lab_enabled && !read.observation.samples.is_empty())
    }

    pub fn selected_zone(&self, handle: UsbConnectionId) -> Option<NonZeroU8> {
        let observation = self.result(handle)?.ok()?;
        self.editor
            .selected
            .filter(|(id, region)| {
                *id == handle && observation.samples.iter().any(|s| s.region.id == *region)
            })
            .map(|(_, region)| region)
            .or_else(|| observation.samples.first().map(|sample| sample.region.id))
    }

    pub fn select_zone(&mut self, handle: UsbConnectionId, region: NonZeroU8) {
        if self.pending() || self.editor.change.is_some() || !self.editing_enabled(handle) {
            return;
        }
        if self.result(handle).is_some_and(|result| {
            result.is_ok_and(|value| value.samples.iter().any(|s| s.region.id == region))
        }) {
            self.editor.selected = Some((handle, region));
        }
    }

    pub fn draft_value(&self, handle: UsbConnectionId) -> Option<u8> {
        self.editor
            .change
            .filter(|(id, _, _)| *id == handle)
            .map(|(_, _, value)| value)
    }

    pub fn set_brightness(&mut self, handle: UsbConnectionId, region: NonZeroU8, value: u8) {
        if self.pending()
            || !self.editing_enabled(handle)
            || self.selected_zone(handle) != Some(region)
            || !BrightnessDraft::LAB_RANGE.contains(u16::from(value))
        {
            return;
        }
        if let Some(Ok(read)) = self.result(handle)
            && let Some(sample) = read
                .samples
                .iter()
                .find(|sample| sample.region.id == region)
        {
            self.editor.change =
                (brightness_percent(sample.raw) != value).then_some((handle, region, value));
        }
    }

    pub fn discard_draft(&mut self, handle: UsbConnectionId) {
        if !self.pending() && self.draft_value(handle).is_some() {
            self.editor.change = None;
        }
    }

    pub fn dock(&self, handle: UsbConnectionId) -> Option<LightingDock> {
        if let Some(job) = &self.editor.job {
            return (job.handle == handle).then_some(match job.draft {
                LightingApplyDraft::Set { .. } => LightingDock::Applying,
                LightingApplyDraft::Restore { .. } => LightingDock::Restoring,
            });
        }
        if self.pending() || !self.editing_enabled(handle) {
            None
        } else if self.draft_value(handle).is_some() {
            Some(LightingDock::Draft)
        } else if self.editor.undo.as_ref().is_some_and(|undo| {
            undo.handle == handle && self.result(handle) == Some(Ok(&undo.applied))
        }) {
            Some(LightingDock::Applied)
        } else {
            None
        }
    }

    pub(super) fn recheck_editor(&mut self, current: Option<UsbConnectionId>) {
        if self
            .editor
            .change
            .is_some_and(|(handle, _, _)| current != Some(handle) || !self.editing_enabled(handle))
        {
            self.editor.clear_draft();
        }
        if self.editor.undo.as_ref().is_some_and(|undo| {
            self.result(undo.handle)
                .is_some_and(|result| result != Ok(&undo.applied))
        }) {
            self.editor.undo = None;
        }
    }

    pub fn apply_edit(
        &mut self,
        handle: UsbConnectionId,
        config: &ServiceConfig,
        phase: LightingDock,
        model: BrightnessTarget,
    ) -> Result<(), String> {
        if self.pending() || !self.editing_enabled(handle) {
            return Err("Read the current brightness before applying a change.".into());
        }
        let Some(Ok(observation)) = self.result(handle) else {
            return Err("Read the current brightness before applying a change.".into());
        };
        let draft = match phase {
            LightingDock::Draft => {
                let Some((id, region, percent)) = self.editor.change else {
                    return Err("There is no brightness change to apply.".into());
                };
                if id != handle {
                    return Err("The brightness draft belongs to another device connection.".into());
                }
                LightingApplyDraft::Set {
                    edit: BrightnessDraft {
                        baseline: observation.clone(),
                        region,
                        percent,
                    },
                }
            }
            LightingDock::Applied => {
                let undo = self
                    .editor
                    .undo
                    .as_ref()
                    .filter(|undo| undo.handle == handle && &undo.applied == observation)
                    .ok_or("Read the current brightness before restoring it.")?;
                LightingApplyDraft::Restore {
                    edit: undo.edit.clone(),
                    applied: undo.applied.clone(),
                }
            }
            LightingDock::Applying | LightingDock::Restoring => return Ok(()),
        };
        draft
            .plan(model)
            .map_err(|error| format!("Invalid brightness draft. {error:?}"))?;

        let cancel = Arc::new(AtomicBool::new(false));
        let stopped = cancel.clone();
        let config = config.clone();
        let request = draft.clone();
        let worker = thread::Builder::new()
            .name("razinux-lighting-apply".into())
            .spawn(move || {
                let mut client = match config
                    .connect_existing_cancellable(&stopped)
                    .and_then(|client| check_cancel(Some(&stopped)).map(|()| client))
                {
                    Ok(client) => client,
                    Err(message) => return LightingApplyOutcome::BeforeWrite { message },
                };
                let job = match client.start_lighting_apply(handle, &request) {
                    Ok(job) => job,
                    Err(error) => return unconfirmed(error.to_string()),
                };
                let deadline = Instant::now() + Duration::from_secs(15);
                while Instant::now() < deadline && !stopped.load(Ordering::Acquire) {
                    match client.poll_lighting_apply(handle, job, &request, model) {
                        Ok(Some(outcome)) => return outcome,
                        Ok(None) => thread::sleep(Duration::from_millis(100)),
                        Err(error) => return unconfirmed(error.to_string()),
                    }
                }
                unconfirmed("The brightness change was not confirmed.")
            })
            .map_err(|error| error.to_string())?;
        self.editor.job = Some(ApplyJob {
            handle,
            draft,
            cancel,
            worker,
        });
        Ok(())
    }

    pub fn poll_apply(&mut self) -> Option<(LightingApplyOutcome, bool)> {
        if !self
            .editor
            .job
            .as_ref()
            .is_some_and(|job| job.worker.is_finished())
        {
            return None;
        }
        let ApplyJob {
            handle,
            draft,
            worker,
            ..
        } = self.editor.job.take().expect("active lighting Apply");
        let outcome = worker
            .join()
            .unwrap_or_else(|_| unconfirmed("The brightness worker stopped."));
        let restored = matches!(draft, LightingApplyDraft::Restore { .. });
        match &outcome {
            LightingApplyOutcome::Verified { observation } => {
                self.read
                    .update_current(handle, |reading| reading.observation = observation.clone());
                self.editor.change = None;
                self.editor.undo = match draft {
                    LightingApplyDraft::Set { edit } => Some(Undo {
                        handle,
                        edit,
                        applied: observation.clone(),
                    }),
                    LightingApplyDraft::Restore { .. } => None,
                };
            }
            LightingApplyOutcome::BaselineChanged {} | LightingApplyOutcome::Unconfirmed { .. } => {
                if self.result(handle).is_some() {
                    self.clear();
                }
                self.editor.forget_undo(handle);
            }
            LightingApplyOutcome::BeforeWrite { .. } => (),
        }
        Some((outcome, restored))
    }
}

fn unconfirmed(message: impl Into<String>) -> LightingApplyOutcome {
    LightingApplyOutcome::Unconfirmed {
        message: message.into(),
    }
}
