use super::Client;
use razinux_core::{
    ProfileId,
    ipc::*,
    recording::*,
    workspace::{MAX_STEPS, MacroStep},
};
use std::{
    io,
    time::{Duration, Instant},
};
impl Client {
    pub fn recording_sources(&mut self) -> io::Result<Vec<RecordingSource>> {
        let until = Instant::now() + Duration::from_secs(10);
        let (catalogue, count) =
            match self.request_before(RequestBody::RecordingSources {}, until)? {
                ResponseBody::RecordingSources { catalogue, count }
                    if !catalogue.is_nil() && usize::from(count) <= MAX_SOURCES =>
                {
                    (catalogue, count)
                }
                _ => return self.reject("Invalid recording catalogue header"),
            };
        let mut sources = Vec::with_capacity(usize::from(count));
        for offset in 0..count {
            match self.request_before(RequestBody::RecordingSource { catalogue, offset }, until)? {
                ResponseBody::RecordingSource {
                    catalogue: id,
                    offset: index,
                    source,
                } if id == catalogue
                    && index == offset
                    && source.valid()
                    && !sources.iter().any(|s: &RecordingSource| s.id == source.id) =>
                {
                    sources.push(source)
                }
                _ => return self.reject("Invalid recording source"),
            }
        }
        Ok(sources)
    }
    pub fn start_recording(&mut self, source: ProfileId, consent: bool) -> io::Result<ProfileId> {
        match self.request_before(
            RequestBody::RecordingStart { source, consent },
            Instant::now() + Duration::from_secs(2),
        )? {
            ResponseBody::RecordingStarted { recording } if !recording.is_nil() => Ok(recording),
            _ => self.reject("Invalid recording start response"),
        }
    }
    pub fn poll_recording(&mut self, recording: ProfileId) -> io::Result<RecordingStatus> {
        match self.request_before(
            RequestBody::RecordingPoll { recording },
            Instant::now() + Duration::from_secs(2),
        )? {
            ResponseBody::RecordingStatus(status)
                if status.id == recording
                    && !recording.is_nil()
                    && status.steps as usize <= MAX_STEPS =>
            {
                Ok(status)
            }
            _ => self.reject("Invalid recording status"),
        }
    }
    pub fn recording_steps(&mut self, completed: &RecordingStatus) -> io::Result<Vec<MacroStep>> {
        if completed.phase != RecordingPhase::Completed
            || completed.id.is_nil()
            || completed.steps as usize > MAX_STEPS
        {
            return self.reject("A validated completed recording status is required");
        }
        let recording = completed.id;
        let until = Instant::now() + Duration::from_secs(15);
        let mut result = Vec::new();
        let expected_total = completed.steps;
        loop {
            let offset = result.len() as u32;
            let (total, steps) = match self
                .request_before(RequestBody::RecordingSteps { recording, offset }, until)?
            {
                ResponseBody::RecordingSteps {
                    recording: id,
                    offset: index,
                    total,
                    steps,
                } if id == recording
                    && index == offset
                    && !id.is_nil()
                    && total as usize <= MAX_STEPS
                    && steps.len() <= STEP_PAGE
                    && expected_total == total
                    && steps.len()
                        == (total as usize).saturating_sub(result.len()).min(STEP_PAGE) =>
                {
                    (total, steps)
                }
                _ => return self.reject("Invalid completed recording page"),
            };
            result.extend(steps);
            if result.len() == total as usize {
                let value = razinux_core::workspace::Macro {
                    id: recording,
                    name: "Recording".into(),
                    steps: result,
                    run: razinux_core::workspace::RunMode::Once,
                    speed_pct: 100,
                    keep_delays: true,
                };
                if value.validate().is_err() || !valid_steps(&value.steps) {
                    return self.reject("Invalid completed recording steps");
                }
                return Ok(value.steps);
            }
        }
    }
    pub fn cancel_recording(&mut self, recording: ProfileId) -> io::Result<()> {
        match self.request_before(
            RequestBody::RecordingCancel { recording },
            Instant::now() + Duration::from_secs(2),
        )? {
            ResponseBody::RecordingCancelled {} => Ok(()),
            _ => self.reject("Invalid recording cancellation response"),
        }
    }
}

fn valid_steps(steps: &[MacroStep]) -> bool {
    use razinux_core::workspace::{MacroKey, StepAction};
    let mut held = std::collections::BTreeSet::new();
    if steps.first().is_some_and(|s| s.at_us != 0) {
        return false;
    }
    for step in steps {
        match step.action {
            StepAction::KeyDown(MacroKey::LinuxEvdev(code))
                if (1..=255).contains(&code) && code != 88 =>
            {
                if !held.insert(code) {
                    return false;
                }
            }
            StepAction::KeyUp(MacroKey::LinuxEvdev(code))
                if (1..=255).contains(&code) && code != 88 =>
            {
                if !held.remove(&code) {
                    return false;
                }
            }
            _ => return false,
        }
    }
    held.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_core::workspace::{MacroKey, StepAction};
    fn step(at_us: u64, code: u16, down: bool) -> MacroStep {
        MacroStep {
            at_us,
            action: if down {
                StepAction::KeyDown(MacroKey::LinuxEvdev(code))
            } else {
                StepAction::KeyUp(MacroKey::LinuxEvdev(code))
            },
        }
    }
    #[test]
    fn completed_results_require_balanced_linux_keys_without_reserved_controls() {
        assert!(valid_steps(&[]));
        assert!(valid_steps(&[step(0, 30, true), step(10, 30, false)]));
        for invalid in [
            vec![step(0, 30, true)],
            vec![step(0, 30, false)],
            vec![step(0, 30, true), step(1, 30, true), step(2, 30, false)],
            vec![step(1, 30, true), step(2, 30, false)],
            vec![step(0, 88, true), step(1, 88, false)],
            vec![step(0, 272, true), step(1, 272, false)],
            vec![MacroStep {
                at_us: 0,
                action: StepAction::DelayUs(1),
            }],
        ] {
            assert!(!valid_steps(&invalid));
        }
    }
}
