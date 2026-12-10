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
    pub reports: u64,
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
            reports: 0,
            stop_until: None,
        }
    }
    pub fn status(self) -> RecordingStatus {
        RecordingStatus {
            id: self.id,
            phase: self.phase,
            steps: self.steps,
            reports: self.reports,
            stop: self.stop,
        }
    }
    pub fn accept(mut self, status: &RecordingStatus) -> Option<Self> {
        if status.id != self.id
            || status.stop != self.stop
            || !status.stop.valid()
            || status.steps as usize > MAX_STEPS
            || (status.phase == RecordingPhase::Waiting
                && (status.steps != 0 || status.reports != 0))
            || status.steps < self.steps
            || status.reports < self.reports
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
            || (self.phase == RecordingPhase::Completed
                && (status.steps != self.steps || status.reports != self.reports))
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
        self.reports = status.reports;
        if status.phase == RecordingPhase::Completed {
            self.stop_until = None;
        }
        Some(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reported(id: ProfileId, phase: RecordingPhase, reports: u64) -> RecordingStatus {
        serde_json::from_value(serde_json::json!({
            "id": id, "phase": phase, "steps": 0, "reports": reports,
            "stop": {"kind": "key", "code": 88}
        }))
        .unwrap()
    }
    #[test]
    fn report_progress_is_required_in_status_documents() {
        let value = serde_json::json!({
            "id": ProfileId::new_v4(), "phase": "waiting", "steps": 0,
            "stop": {"kind": "external"}
        });
        assert!(serde_json::from_value::<RecordingStatus>(value).is_err());
    }
    #[test]
    fn report_progress_cannot_regress_or_change_after_completion() {
        let id = ProfileId::new_v4();
        let control = Control::new(id, StopTrigger::Key { code: 88 });
        assert!(
            control
                .accept(&reported(id, RecordingPhase::Waiting, 1))
                .is_none()
        );
        let control = control
            .accept(&reported(id, RecordingPhase::Recording, 7))
            .unwrap();
        assert_eq!(control.status().reports, 7);
        assert!(
            control
                .accept(&reported(id, RecordingPhase::Recording, 6))
                .is_none()
        );
        let completed = reported(id, RecordingPhase::Completed, 9);
        let control = control.accept(&completed).unwrap();
        assert_eq!(control.status(), completed);
        assert!(
            control
                .accept(&reported(id, RecordingPhase::Completed, 10))
                .is_none()
        );
        assert_eq!(control.accept(&completed).unwrap().status(), completed);
    }
    #[test]
    fn regressing_report_count_is_rejected_even_without_new_steps() {
        let id = ProfileId::new_v4();
        let mut control = Control::new(id, StopTrigger::Key { code: 88 });
        control.phase = RecordingPhase::Recording;
        control.reports = 7;
        assert!(
            control
                .accept(&reported(id, RecordingPhase::Recording, 6))
                .is_none()
        );
    }
    #[test]
    fn completed_report_count_is_immutable_even_without_new_steps() {
        let id = ProfileId::new_v4();
        let mut control = Control::new(id, StopTrigger::Key { code: 88 });
        control.phase = RecordingPhase::Completed;
        control.reports = 9;
        assert!(
            control
                .accept(&reported(id, RecordingPhase::Completed, 10))
                .is_none()
        );
    }
}
