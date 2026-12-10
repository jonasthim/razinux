//! Socket-owned recording state, distinct from durable macro data.
use razinux_core::{
    ProfileId,
    recording::{RecordingPhase, RecordingStatus, StopTrigger},
    workspace::MAX_STEPS,
};
use std::time::Instant;
#[derive(Clone, Copy)]
pub(super) struct Control {
    pub id: ProfileId,
    pub stop: StopTrigger,
    pub phase: RecordingPhase,
    pub steps: u32,
    pub stop_until: Option<Instant>,
}
fn rank(phase: RecordingPhase) -> u8 {
    match phase {
        RecordingPhase::Waiting => 0,
        RecordingPhase::Recording => 1,
        RecordingPhase::Stopping => 2,
        RecordingPhase::Completed => 3,
    }
}
impl Control {
    pub fn new(id: ProfileId, stop: StopTrigger) -> Self {
        Self {
            id,
            stop,
            phase: RecordingPhase::Waiting,
            steps: 0,
            stop_until: None,
        }
    }
    pub fn status(self) -> RecordingStatus {
        RecordingStatus {
            id: self.id,
            phase: self.phase,
            steps: self.steps,
            stop: self.stop,
        }
    }
    pub fn accept(mut self, status: &RecordingStatus) -> Option<Self> {
        if status.id != self.id
            || status.stop != self.stop
            || !status.stop.valid()
            || status.steps as usize > MAX_STEPS
            || (status.phase == RecordingPhase::Waiting && status.steps != 0)
            || status.steps < self.steps
            || rank(status.phase) < rank(self.phase)
            || (self.phase == RecordingPhase::Waiting
                && !matches!(
                    status.phase,
                    RecordingPhase::Waiting | RecordingPhase::Recording
                ))
            || (status.phase == RecordingPhase::Completed
                && self.phase != RecordingPhase::Completed
                && self.stop == (StopTrigger::External {})
                && self.stop_until.is_none())
            || (self.phase == RecordingPhase::Completed && status.steps != self.steps)
            || (status.phase == RecordingPhase::Stopping && self.stop_until.is_none())
            || (self.stop_until.is_some()
                && !matches!(
                    status.phase,
                    RecordingPhase::Stopping | RecordingPhase::Completed
                ))
        {
            return None;
        }
        self.phase = status.phase;
        self.steps = status.steps;
        if status.phase == RecordingPhase::Completed {
            self.stop_until = None;
        }
        Some(self)
    }
}
