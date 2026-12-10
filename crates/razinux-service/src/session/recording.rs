use crate::recording::{ADMISSION_TIMEOUT, Driver, Provider, Read, STOP_TIMEOUT, Source};
use razinux_core::{
    ProfileId,
    ipc::*,
    macro_runtime::Recorder,
    recording::*,
    workspace::{LinuxInputEvent, LinuxInputSample, LinuxRelativeAxis, MAX_DURATION_US, MacroStep},
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
const LIFETIME: Duration = Duration::from_secs(15);
fn encode_steps(steps: &[MacroStep]) -> Result<Vec<u8>, String> {
    struct Bounded(Vec<u8>);
    impl std::io::Write for Bounded {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if bytes.len() > MAX_RECORDING_BYTES - self.0.len() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Recording data exceeds its byte limit",
                ));
            }
            self.0.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut out = Bounded(Vec::new());
    serde_json::to_writer(&mut out, steps)
        .map_err(|e| format!("Recording encoding failed: {e}"))?;
    Ok(out.0)
}
#[derive(Clone, Default)]
pub(super) struct Access {
    provider: Option<Arc<dyn Provider>>,
    active: Arc<AtomicBool>,
}
impl Access {
    pub fn new(provider: Arc<dyn Provider>) -> Self {
        Self {
            provider: Some(provider),
            ..Self::default()
        }
    }
}
struct Lease(Arc<AtomicBool>);
impl Drop for Lease {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
struct Selected {
    info: RecordingSource,
    source: Box<dyn Source>,
}
struct Catalogue {
    id: ProfileId,
    started: Instant,
    sources: Vec<Selected>,
}
struct Capture {
    id: ProfileId,
    driver: Option<Box<dyn Driver>>,
    lease: Option<Lease>,
    recorder: Option<Recorder>,
    started: Instant,
    touched: Instant,
    last: u64,
    origin_us: u64,
    reports: u64,
    steps: Option<Vec<MacroStep>>,
    encoded_steps: Option<Vec<u8>>,
    stop_trigger: StopTrigger,
    stop_until: Option<Instant>,
    last_stop_clock: Option<u64>,
}
impl Capture {
    fn until(&self) -> Instant {
        let normal = self.started
            + if self.recorder.is_none() {
                ADMISSION_TIMEOUT
            } else {
                Duration::from_micros(MAX_DURATION_US)
            };
        self.stop_until.map_or(normal, |stop| normal.min(stop))
    }
    fn finish(&mut self, at_us: u64) -> Result<(), String> {
        if at_us < self.last || at_us < self.origin_us || at_us - self.origin_us > MAX_DURATION_US {
            return Err(
                "Finish clock is outside the recording interval; the draft was discarded".into(),
            );
        }
        let steps = self
            .recorder
            .as_mut()
            .expect("admitted recorder")
            .finish(at_us)?;
        self.encoded_steps = Some(encode_steps(&steps)?);
        self.steps = Some(steps);
        self.driver = None;
        self.lease = None;
        self.recorder = None;
        self.stop_until = None;
        Ok(())
    }
    fn status(&self) -> RecordingStatus {
        RecordingStatus {
            id: self.id,
            phase: if self.steps.is_some() {
                RecordingPhase::Completed
            } else if self.stop_until.is_some() {
                RecordingPhase::Stopping
            } else if self.recorder.is_some() {
                RecordingPhase::Recording
            } else {
                RecordingPhase::Waiting
            },
            stop: self.stop_trigger,
            reports: self.reports,
            steps: self.steps.as_ref().map_or_else(
                || self.recorder.as_ref().map_or(0, |r| r.steps().len()),
                Vec::len,
            ) as u32,
        }
    }
    fn poll(&mut self, cancel: &AtomicBool) -> Result<(), String> {
        if self.steps.is_some() {
            return Ok(());
        }
        let until = self.until();
        let result = self.poll_before(until, cancel);
        // Finalisation includes step cloning and driver retirement. It must not
        // erase the original budget before the service exposes Completed.
        if Instant::now() >= until || cancel.load(Ordering::Acquire) {
            return Err(
                "Recording completion expired or was cancelled; the draft was discarded".into(),
            );
        }
        result
    }
    fn poll_before(&mut self, until: Instant, cancel: &AtomicBool) -> Result<(), String> {
        if Instant::now() >= until {
            return Err("Recording duration limit exceeded".into());
        }
        let finish_boundary = if self.stop_until.is_some() {
            let clock = self
                .driver
                .as_mut()
                .expect("live driver")
                .clock_us(cancel)
                .map_err(|e| format!("Finish clock failed: {e}"))?;
            if clock < self.last
                || clock < self.origin_us
                || self.last_stop_clock.is_some_and(|last| clock < last)
                || clock - self.origin_us > MAX_DURATION_US
            {
                return Err(
                    "Finish clock regressed or exceeded duration; the draft was discarded".into(),
                );
            }
            if Instant::now() >= until || cancel.load(Ordering::Acquire) {
                return Err("Recording stop expired or was cancelled".into());
            }
            self.last_stop_clock = Some(clock);
            Some(clock)
        } else {
            None
        };
        let read = self
            .driver
            .as_mut()
            .expect("live driver")
            .poll(until, cancel)
            .map_err(|e| format!("Input recording failed: {e}"))?;
        if Instant::now() >= until || cancel.load(Ordering::Acquire) {
            return Err(
                "Recording deadline expired or service stopped; the draft was discarded".into(),
            );
        }
        match read {
            Read::Waiting if self.recorder.is_none() => {}
            Read::Started { at_us } if self.recorder.is_none() => {
                self.last = at_us;
                self.origin_us = at_us;
                self.recorder = Some(Recorder::new(at_us));
            }
            Read::Pending { partial_frame } if self.recorder.is_some() => {
                if !partial_frame && let Some(boundary) = finish_boundary {
                    self.finish(boundary)?;
                }
            }
            Read::Frame(frame) if self.recorder.is_some() => {
                let reports = self
                    .reports
                    .checked_add(1)
                    .ok_or("Recording report counter overflow; the draft was discarded")?;
                if frame.samples.len() > 4096
                    || frame.report_at_us < self.last
                    || frame.report_at_us.saturating_sub(self.origin_us) > MAX_DURATION_US
                {
                    return Err("Invalid recording frame".into());
                }
                let mut last = self.last;
                for sample in &frame.samples {
                    if sample.at_us < last || sample.at_us > frame.report_at_us {
                        return Err("Recording frame time regressed".into());
                    }
                    last = sample.at_us;
                }
                let mut samples = Vec::new();
                let mut stopped = false;
                for sample in frame.samples {
                    if sample.event_type == 4 && sample.code == 4 {
                        continue;
                    }
                    let event = if sample.event_type == 1
                        && (1..=0x2ff).contains(&sample.code)
                        && (0..=2).contains(&sample.value)
                    {
                        if self.stop_trigger == (StopTrigger::Key { code: sample.code }) {
                            if sample.value == 1 {
                                stopped = true;
                                break;
                            }
                            continue;
                        }
                        if sample.value == 2 {
                            continue;
                        }
                        LinuxInputEvent::Key {
                            code: sample.code,
                            down: sample.value == 1,
                        }
                    } else if sample.event_type == 2 {
                        let axis = LinuxRelativeAxis::from_linux_code(sample.code)
                            .ok_or("This relative axis is not mapped; the draft was discarded")?;
                        LinuxInputEvent::Relative {
                            axis,
                            value: sample.value,
                        }
                    } else {
                        return Err(
                            "This recorder cannot preserve that input; the draft was discarded"
                                .into(),
                        );
                    };
                    samples.push(LinuxInputSample {
                        at_us: sample.at_us,
                        event,
                    });
                }
                self.recorder
                    .as_mut()
                    .expect("recording")
                    .push_linux_frame(&samples, frame.report_at_us)?;
                self.last = frame.report_at_us;
                if stopped {
                    self.finish(frame.report_at_us)?;
                }
                self.reports = reports;
            }
            _ => {
                return Err(
                    "Input ended, was lost or changed recording state; the draft was discarded"
                        .into(),
                );
            }
        }
        Ok(())
    }
}
pub(super) struct Session {
    access: Access,
    catalogue: Option<Catalogue>,
    capture: Option<Capture>,
}
impl Session {
    pub fn new(access: Access) -> Self {
        Self {
            access,
            catalogue: None,
            capture: None,
        }
    }
    fn fail(&mut self, code: ErrorCode, message: impl Into<String>) -> ResponseBody {
        self.capture = None;
        self.catalogue = None;
        ResponseBody::Error {
            code,
            message: message.into().chars().take(1024).collect(),
        }
    }
    pub fn handle(&mut self, request: RequestBody, cancel: &AtomicBool) -> ResponseBody {
        let now = Instant::now();
        if cancel.load(Ordering::Acquire) {
            return self.fail(ErrorCode::Unavailable, "Service is stopping");
        }
        self.expire(now);
        let result = self.operation(request, cancel, now);
        if cancel.load(Ordering::Acquire) {
            return self.fail(ErrorCode::Unavailable, "Service is stopping");
        }
        let had_capture = self.capture.is_some();
        self.expire(Instant::now());
        if had_capture && self.capture.is_none() && result.is_ok() {
            return self.fail(ErrorCode::Expired, "Recording state expired");
        }
        match result {
            Ok(body) => body,
            Err((code, message)) => self.fail(code, message),
        }
    }
    pub fn expire(&mut self, now: Instant) {
        if self
            .catalogue
            .as_ref()
            .is_some_and(|c| now.saturating_duration_since(c.started) >= LIFETIME)
        {
            self.catalogue = None;
        }
        if self.capture.as_ref().is_some_and(|c| {
            (c.steps.is_some() && now.saturating_duration_since(c.touched) >= LIFETIME)
                || (c.steps.is_none() && now >= c.until())
        }) {
            self.capture = None;
        }
    }
    pub fn frame_deadline(&self, normal: Instant) -> Instant {
        self.capture
            .as_ref()
            .filter(|c| c.steps.is_none())
            .map_or(normal, |c| normal.min(c.until()))
    }
    pub fn live(&self) -> bool {
        self.capture.as_ref().is_some_and(|c| c.steps.is_none())
    }
    pub fn reject_unrelated(&mut self) -> ResponseBody {
        self.fail(ErrorCode::Busy, "Use a separate connection for unrelated work during recording; the draft was discarded")
    }
    fn operation(
        &mut self,
        request: RequestBody,
        cancel: &AtomicBool,
        now: Instant,
    ) -> Result<ResponseBody, (ErrorCode, String)> {
        let invalid = || {
            (
                ErrorCode::InvalidRequest,
                "Recording ticket, state or consent is invalid".into(),
            )
        };
        match request {
            RequestBody::RecordingSources {} => {
                if self.capture.is_some() {
                    return Err(invalid());
                }
                let provider = self.access.provider.as_ref().ok_or((
                    ErrorCode::Unavailable,
                    "Recording provider is not connected".into(),
                ))?;
                let sources = provider.sources(cancel).map_err(|e| {
                    (
                        ErrorCode::Unavailable,
                        format!("Input source metadata unavailable: {e}"),
                    )
                })?;
                if sources.len() > MAX_SOURCES {
                    return Err((ErrorCode::Limit, "Too many input sources".into()));
                }
                let mut selected = Vec::with_capacity(sources.len());
                for source in sources {
                    let info = RecordingSource {
                        id: ProfileId::new_v4(),
                        path: source.path().to_vec(),
                        name: source.name().map(<[u8]>::to_vec),
                    };
                    if !info.valid() {
                        return Err((
                            ErrorCode::Unavailable,
                            "Invalid input source metadata".into(),
                        ));
                    }
                    selected.push(Selected { info, source });
                }
                let id = ProfileId::new_v4();
                let count = selected.len() as u16;
                self.catalogue = Some(Catalogue {
                    id,
                    started: now,
                    sources: selected,
                });
                Ok(ResponseBody::RecordingSources {
                    catalogue: id,
                    count,
                })
            }
            RequestBody::RecordingSource { catalogue, offset } => {
                let c = self
                    .catalogue
                    .as_ref()
                    .filter(|c| c.id == catalogue)
                    .ok_or_else(invalid)?;
                let source = c
                    .sources
                    .get(usize::from(offset))
                    .ok_or_else(invalid)?
                    .info
                    .clone();
                Ok(ResponseBody::RecordingSource {
                    catalogue,
                    offset,
                    source,
                })
            }
            RequestBody::RecordingStart {
                source,
                consent,
                stop,
            } => {
                if !consent || !stop.valid() || self.capture.is_some() {
                    return Err(invalid());
                }
                let catalogue = self.catalogue.take().ok_or_else(invalid)?;
                let chosen = catalogue
                    .sources
                    .into_iter()
                    .find(|s| s.info.id == source)
                    .ok_or_else(invalid)?;
                if self
                    .access
                    .active
                    .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                    .is_err()
                {
                    return Err((ErrorCode::Busy, "Another recording is active".into()));
                }
                let lease = Lease(self.access.active.clone());
                let driver=chosen.source.open(cancel).map_err(|e|(ErrorCode::Unavailable,format!("Input access failed; check installer policy and active desktop session: {e}")))?;
                let id = ProfileId::new_v4();
                self.capture = Some(Capture {
                    id,
                    driver: Some(driver),
                    lease: Some(lease),
                    recorder: None,
                    started: now,
                    touched: now,
                    last: 0,
                    origin_us: 0,
                    reports: 0,
                    steps: None,
                    encoded_steps: None,
                    stop_trigger: stop,
                    stop_until: None,
                    last_stop_clock: None,
                });
                Ok(ResponseBody::RecordingStarted { recording: id })
            }
            RequestBody::RecordingStop { recording } => {
                let c = self
                    .capture
                    .as_mut()
                    .filter(|c| c.id == recording)
                    .ok_or_else(invalid)?;
                if c.steps.is_none() {
                    if c.recorder.is_none() {
                        return Err(invalid());
                    }
                    c.stop_until.get_or_insert(now + STOP_TIMEOUT);
                }
                c.touched = now;
                Ok(ResponseBody::RecordingStatus(c.status()))
            }
            RequestBody::RecordingPoll { recording } => {
                let c = self
                    .capture
                    .as_mut()
                    .filter(|c| c.id == recording)
                    .ok_or_else(invalid)?;
                c.poll(cancel)
                    .map_err(|message| (ErrorCode::Unavailable, message))?;
                c.touched = now;
                Ok(ResponseBody::RecordingStatus(c.status()))
            }
            RequestBody::RecordingChunk { recording, offset } => {
                let c = self
                    .capture
                    .as_mut()
                    .filter(|c| c.id == recording)
                    .ok_or_else(invalid)?;
                let bytes = c.encoded_steps.as_ref().ok_or_else(invalid)?;
                let offset_usize = offset as usize;
                if offset_usize > bytes.len() {
                    return Err(invalid());
                }
                c.touched = now;
                Ok(ResponseBody::RecordingChunk {
                    recording,
                    offset,
                    total: bytes.len() as u32,
                    bytes: bytes
                        [offset_usize..bytes.len().min(offset_usize + RECORDING_CHUNK_BYTES)]
                        .to_vec(),
                })
            }
            RequestBody::RecordingCancel { recording } => {
                if self.capture.as_ref().is_none_or(|c| c.id != recording) {
                    return Err(invalid());
                }
                self.capture = None;
                self.catalogue = None;
                Ok(ResponseBody::RecordingCancelled {})
            }
            _ => Err(invalid()),
        }
    }
}

#[cfg(test)]
#[path = "recording_tests.rs"]
mod tests;
