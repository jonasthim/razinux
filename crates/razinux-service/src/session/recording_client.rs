use super::{Client, recording_control::Control};
use razinux_core::{ProfileId, ipc::*, recording::*, workspace::MacroStep};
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
    pub fn start_recording(
        &mut self,
        source: ProfileId,
        consent: bool,
        stop: StopTrigger,
    ) -> io::Result<ProfileId> {
        if !consent || source.is_nil() || !stop.valid() || self.recording.is_some() {
            return self.reject("Invalid recording start or active socket session");
        }
        match self.request_before(
            RequestBody::RecordingStart {
                source,
                consent,
                stop,
            },
            Instant::now() + Duration::from_secs(2),
        )? {
            ResponseBody::RecordingStarted { recording } if !recording.is_nil() => {
                self.recording = Some(Control::new(recording, stop));
                Ok(recording)
            }
            _ => self.reject("Invalid recording start response"),
        }
    }
    fn owned_recording(&mut self, id: ProfileId) -> io::Result<Control> {
        match self.recording {
            Some(c) if c.id == id && !id.is_nil() => Ok(c),
            _ => self.reject("No matching recording on this socket"),
        }
    }
    fn accept_recording_status(
        &mut self,
        expected: Control,
        status: RecordingStatus,
    ) -> io::Result<RecordingStatus> {
        match expected.accept(&status) {
            Some(next) => {
                self.recording = Some(next);
                Ok(status)
            }
            None => self.reject("Recording identity, trigger, phase or count changed"),
        }
    }
    pub fn stop_recording(&mut self, recording: ProfileId) -> io::Result<RecordingStatus> {
        let mut control = self.owned_recording(recording)?;
        if control.phase == RecordingPhase::Waiting {
            return self.reject("Cancel a recording that has not been admitted");
        }
        if control.phase == RecordingPhase::Completed {
            return Ok(control.status());
        }
        let until = *control
            .stop_until
            .get_or_insert(Instant::now() + crate::recording::STOP_TIMEOUT);
        self.recording = Some(control);
        match self.request_before(RequestBody::RecordingStop { recording }, until)? {
            ResponseBody::RecordingStatus(status) => self.accept_recording_status(control, status),
            _ => self.reject("Invalid recording Stop response"),
        }
    }
    pub fn poll_recording(&mut self, recording: ProfileId) -> io::Result<RecordingStatus> {
        let control = self.owned_recording(recording)?;
        match self.request_before(
            RequestBody::RecordingPoll { recording },
            Instant::now() + Duration::from_secs(2),
        )? {
            ResponseBody::RecordingStatus(status) => self.accept_recording_status(control, status),
            _ => self.reject("Invalid recording status"),
        }
    }
    pub fn recording_steps(&mut self, completed: &RecordingStatus) -> io::Result<Vec<MacroStep>> {
        let control = self.owned_recording(completed.id)?;
        if control.phase != RecordingPhase::Completed || *completed != control.status() {
            return self.reject("The completed status must have been observed on this socket");
        }
        let recording = completed.id;
        let until = Instant::now() + Duration::from_secs(15);
        let mut result = Vec::new();
        let mut expected_bytes = None;
        loop {
            let offset = result.len() as u32;
            let (total, bytes) = match self
                .request_before(RequestBody::RecordingChunk { recording, offset }, until)?
            {
                ResponseBody::RecordingChunk {
                    recording: id,
                    offset: index,
                    total,
                    bytes,
                } if id == recording
                    && !id.is_nil()
                    && index == offset
                    && total > 0
                    && total as usize <= MAX_RECORDING_BYTES
                    && expected_bytes.is_none_or(|old| old == total)
                    && result.len() < total as usize
                    && bytes.len()
                        == (total as usize - result.len()).min(RECORDING_CHUNK_BYTES) =>
                {
                    (total, bytes)
                }
                _ => return self.reject("Invalid completed recording chunk"),
            };
            expected_bytes = Some(total);
            result.extend(bytes);
            if result.len() == total as usize {
                let steps: Vec<MacroStep> = match serde_json::from_slice(&result) {
                    Ok(steps) => steps,
                    Err(_) => return self.reject("Invalid completed recording data"),
                };
                if steps.len() != completed.steps as usize {
                    return self.reject("Completed recording count changed");
                }
                let value = razinux_core::workspace::Macro {
                    id: recording,
                    name: "Recording".into(),
                    steps,
                    run: razinux_core::workspace::RunMode::Once,
                    speed_pct: 100,
                    keep_delays: true,
                };
                if value.validate().is_err() || !valid_steps(&value.steps, completed.stop) {
                    return self.reject("Invalid completed recording steps");
                }
                return Ok(value.steps);
            }
        }
    }
    pub fn cancel_recording(&mut self, recording: ProfileId) -> io::Result<()> {
        self.owned_recording(recording)?;
        match self.request_before(
            RequestBody::RecordingCancel { recording },
            Instant::now() + Duration::from_secs(2),
        )? {
            ResponseBody::RecordingCancelled {} => {
                self.recording = None;
                Ok(())
            }
            _ => self.reject("Invalid recording cancellation response"),
        }
    }
}

fn valid_steps(steps: &[MacroStep], stop: StopTrigger) -> bool {
    use razinux_core::workspace::{LinuxInputEvent, StepAction};
    let mut held = std::collections::BTreeSet::new();
    if steps.first().is_some_and(|s| match &s.action {
        StepAction::LinuxInputFrame(frame) => {
            frame.samples.first().is_none_or(|sample| sample.at_us != 0)
        }
        _ => true,
    }) {
        return false;
    }
    let mut previous = 0;
    for step in steps {
        let StepAction::LinuxInputFrame(frame) = &step.action else {
            return false;
        };
        if frame.validate(step.at_us, previous).is_err() {
            return false;
        }
        previous = step.at_us;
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

#[cfg(test)]
mod tests {
    use super::*;
    use razinux_core::workspace::{LinuxInputEvent, LinuxInputFrame, LinuxInputSample, StepAction};
    fn step(at_us: u64, code: u16, down: bool) -> MacroStep {
        MacroStep {
            at_us,
            action: StepAction::LinuxInputFrame(LinuxInputFrame {
                samples: vec![LinuxInputSample {
                    at_us,
                    event: LinuxInputEvent::Key { code, down },
                }],
            }),
        }
    }
    #[test]
    fn completed_results_require_balanced_linux_keys_without_reserved_controls() {
        assert!(valid_steps(&[], StopTrigger::Key { code: 88 }));
        assert!(valid_steps(
            &[step(0, 30, true), step(10, 30, false)],
            StopTrigger::Key { code: 88 }
        ));
        for invalid in [
            vec![step(0, 30, true)],
            vec![step(0, 30, false)],
            vec![step(0, 30, true), step(1, 30, true), step(2, 30, false)],
            vec![step(1, 30, true), step(2, 30, false)],
            vec![step(0, 88, true), step(1, 88, false)],
            vec![step(0, 768, true), step(1, 768, false)],
            vec![MacroStep {
                at_us: 0,
                action: StepAction::DelayUs(1),
            }],
        ] {
            assert!(!valid_steps(&invalid, StopTrigger::Key { code: 88 }));
        }
    }
}
