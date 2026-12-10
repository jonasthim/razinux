//! One worker epoch owns native capture; only validated completion edits a draft.
use crate::{
    macro_editor::MacroEditor,
    recording_io::{Command, Event, RecordingIo},
};
use razinux_core::{
    ProfileId,
    recording::{MAX_SOURCES, RecordingPhase, RecordingSource, RecordingStatus, StopTrigger},
    workspace::{LinuxInputEvent, MAX_STEPS, MacroStep, StepAction, Workspace},
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Choosing,
    Capturing,
    Stopping,
    Cancelling,
    Terminal,
}
pub struct Control {
    // Never replaced: a late event cannot enter a newer worker's operation.
    io: Box<dyn RecordingIo>,
    new_macro: bool,
    stage: Stage,
    requested_stop: Option<StopTrigger>,
    closing: bool,
    closed: bool,
    pub sources: Vec<RecordingSource>,
    pub selected: Option<ProfileId>,
    pub consent: bool,
    pub stop: StopTrigger,
    pub status: Option<RecordingStatus>,
    pub error: Option<String>,
    pub loading: bool,
}
impl Control {
    pub fn new(io: Box<dyn RecordingIo>, new_macro: bool) -> Self {
        Self {
            io,
            new_macro,
            stage: Stage::Choosing,
            requested_stop: None,
            closing: false,
            closed: false,
            sources: vec![],
            selected: None,
            consent: false,
            stop: StopTrigger::External {},
            status: None,
            error: None,
            loading: true,
        }
    }
    fn choosing(&self) -> bool {
        self.stage == Stage::Choosing && !self.loading && !self.closing && !self.closed
    }
    pub fn refresh(&mut self) -> Result<(), String> {
        if !self.choosing() {
            return Err("Wait for the current recording operation".into());
        }
        self.io.command(Command::Refresh)?;
        self.sources.clear();
        self.selected = None;
        self.consent = false;
        self.loading = true;
        self.error = None;
        Ok(())
    }
    pub fn select(&mut self, id: ProfileId) -> Result<(), String> {
        if !self.choosing() || !self.sources.iter().any(|source| source.id == id) {
            return Err("Select an available source from the current catalogue".into());
        }
        if self.selected != Some(id) {
            self.consent = false;
        }
        self.selected = Some(id);
        Ok(())
    }
    pub fn start(
        &mut self,
        editor: &mut MacroEditor,
        workspace: &Workspace,
        now_us: u64,
    ) -> Result<(), String> {
        if !self.choosing() || !self.consent || !self.stop.valid() {
            return Err("Select a source and consent before recording".into());
        }
        let source = self
            .selected
            .filter(|id| self.sources.iter().any(|source| source.id == *id))
            .ok_or("Select an available source from the current catalogue")?;
        editor.begin_native_recording(workspace, self.new_macro, now_us)?;
        if let Err(error) = self.io.command(Command::Start {
            source,
            consent: true,
            stop: self.stop,
        }) {
            editor.cancel_native_recording();
            self.error = Some(error.clone());
            return Err(error);
        }
        self.requested_stop = Some(self.stop);
        self.stage = Stage::Capturing;
        self.error = None;
        Ok(())
    }
    pub fn stop(&mut self) -> Result<(), String> {
        if self.stage != Stage::Capturing
            || self.closing
            || self
                .status
                .as_ref()
                .is_none_or(|status| status.phase != RecordingPhase::Recording)
        {
            return Err("Wait for recording admission, or cancel".into());
        }
        self.io.command(Command::Stop)?;
        self.stage = Stage::Stopping;
        Ok(())
    }
    pub fn cancel(&mut self) -> Result<(), String> {
        if !self.active() || self.closing {
            return Err("No recording is active".into());
        }
        // The worker may already have queued completion and closed its command
        // channel. Local discard intent must win even when sending fails.
        self.stage = Stage::Cancelling;
        self.io.command(Command::Cancel)
    }
    pub fn close(&mut self) -> Result<(), String> {
        if self.closed || self.closing {
            return Ok(());
        }
        // Even a disconnected/full queue must not let late completion commit.
        self.closing = true;
        self.io.command(Command::Close)
    }
    pub fn active(&self) -> bool {
        matches!(
            self.stage,
            Stage::Capturing | Stage::Stopping | Stage::Cancelling
        )
    }
    pub fn closing(&self) -> bool {
        self.closing && !self.closed
    }
    pub fn closed(&self) -> bool {
        self.closed
    }
    fn fail(&mut self, editor: &mut MacroEditor, message: String) {
        editor.cancel_native_recording();
        self.stage = Stage::Terminal;
        self.error = Some(message);
        self.loading = false;
        let _ = self.close();
    }
    fn accept_status(&self, status: &RecordingStatus) -> bool {
        if status.id.is_nil()
            || Some(status.stop) != self.requested_stop
            || status.steps as usize > MAX_STEPS
            || (status.phase == RecordingPhase::Waiting
                && (status.steps != 0 || status.reports != 0))
            || (status.phase == RecordingPhase::Completed
                && status.stop == (StopTrigger::External {})
                && self.stage != Stage::Stopping)
        {
            return false;
        }
        self.status.as_ref().is_none_or(|previous| {
            previous.id == status.id
                && previous.steps <= status.steps
                && previous.reports <= status.reports
                && rank(previous.phase) <= rank(status.phase)
                && (previous.phase != RecordingPhase::Completed || previous == status)
        })
    }
    pub fn poll(&mut self, editor: &mut MacroEditor, now_us: u64) {
        if self.closed {
            return;
        }
        if self.closing || self.stage == Stage::Cancelling {
            editor.cancel_native_recording();
        }
        // Keep GUI-frame work bounded even for a misbehaving injected port.
        for _ in 0..32 {
            let Some(event) = self.io.poll() else {
                break;
            };
            match event {
                Event::Closed => {
                    if self.active() && !self.closing && self.stage != Stage::Cancelling {
                        self.error = Some("Recording worker closed before completion".into());
                    }
                    editor.cancel_native_recording();
                    self.stage = Stage::Terminal;
                    self.loading = false;
                    self.closed = true;
                    break;
                }
                Event::Failed(error) => self.fail(editor, error),
                _ if self.closing || self.stage == Stage::Terminal => {}
                Event::Catalogue(sources) => {
                    let mut ids = BTreeSet::new();
                    if self.stage != Stage::Choosing
                        || sources.len() > MAX_SOURCES
                        || sources
                            .iter()
                            .any(|source| !source.valid() || !ids.insert(source.id))
                    {
                        self.fail(editor, "Invalid recording source catalogue".into());
                        continue;
                    }
                    self.sources = sources;
                    self.selected = None;
                    self.consent = false;
                    self.loading = false;
                    self.error = None;
                }
                Event::Status(status) => {
                    if self.stage == Stage::Cancelling {
                        continue;
                    }
                    if !self.active() || !self.accept_status(&status) {
                        self.fail(
                            editor,
                            "Recording status identity or progress changed".into(),
                        );
                        continue;
                    }
                    if status.phase == RecordingPhase::Recording {
                        editor.native_status(now_us);
                    }
                    self.status = Some(status);
                }
                Event::Completed { recording, steps } => {
                    if self.stage == Stage::Cancelling {
                        continue;
                    }
                    let valid = self.status.as_ref().is_some_and(|status| {
                        status.id == recording
                            && status.phase == RecordingPhase::Completed
                            && status.steps as usize == steps.len()
                            && valid_native_steps(&steps, status.stop)
                    });
                    if !valid {
                        self.fail(editor, "Invalid completed recording data".into());
                        continue;
                    }
                    match editor.complete_native_recording(steps) {
                        Ok(()) => self.stage = Stage::Terminal,
                        Err(error) => self.fail(editor, error),
                    }
                }
                Event::Cancelled => {
                    editor.cancel_native_recording();
                    self.stage = Stage::Terminal;
                }
            }
        }
    }
}
fn rank(phase: RecordingPhase) -> u8 {
    match phase {
        RecordingPhase::Waiting => 0,
        RecordingPhase::Recording => 1,
        RecordingPhase::Stopping => 2,
        RecordingPhase::Completed => 3,
    }
}
fn valid_native_steps(steps: &[MacroStep], stop: StopTrigger) -> bool {
    if steps.first().is_some_and(|step| match &step.action {
        StepAction::LinuxInputFrame(frame) => frame.samples.first().is_none_or(|s| s.at_us != 0),
        _ => true,
    }) {
        return false;
    }
    let mut held = BTreeSet::new();
    for step in steps {
        let StepAction::LinuxInputFrame(frame) = &step.action else {
            return false;
        };
        for sample in &frame.samples {
            if let LinuxInputEvent::Key { code, down } = sample.event {
                if stop == (StopTrigger::Key { code }) {
                    return false;
                }
                let changed = if down {
                    held.insert(code)
                } else {
                    held.remove(&code)
                };
                if !changed {
                    return false;
                }
            }
        }
    }
    held.is_empty()
}
