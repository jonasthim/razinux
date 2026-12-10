use crate::recording::{ADMISSION_TIMEOUT, Driver, Provider, Read, Source};
use razinux_core::{
    ProfileId,
    ipc::*,
    macro_runtime::Recorder,
    recording::*,
    workspace::{MAX_DURATION_US, MacroKey, MacroStep, StepAction},
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
const LIFETIME: Duration = Duration::from_secs(15);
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
    steps: Option<Vec<MacroStep>>,
}
impl Capture {
    fn until(&self) -> Instant {
        self.started
            + if self.recorder.is_none() {
                ADMISSION_TIMEOUT
            } else {
                Duration::from_micros(MAX_DURATION_US)
            }
    }
    fn status(&self) -> RecordingStatus {
        RecordingStatus {
            id: self.id,
            phase: if self.steps.is_some() {
                RecordingPhase::Completed
            } else if self.recorder.is_some() {
                RecordingPhase::Recording
            } else {
                RecordingPhase::Waiting
            },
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
        if Instant::now() >= until {
            return Err("Recording duration limit exceeded".into());
        }
        let read = self
            .driver
            .as_mut()
            .expect("live driver")
            .poll(cancel)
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
            Read::Pending if self.recorder.is_some() => {}
            Read::Frame(frame) if self.recorder.is_some() => {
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
                let recorder = self.recorder.as_mut().expect("recording");
                for sample in frame.samples {
                    if sample.event_type == 4 && sample.code == 4 {
                        continue;
                    }
                    if sample.event_type != 1
                        || !(1..=255).contains(&sample.code)
                        || !(0..=2).contains(&sample.value)
                    {
                        return Err(
                            "This key recorder cannot preserve that input; the draft was discarded"
                                .into(),
                        );
                    }
                    if sample.code == 88 {
                        if sample.value == 1 {
                            self.steps = Some(recorder.finish(sample.at_us)?);
                            self.driver = None;
                            self.lease = None;
                            self.recorder = None;
                            return Ok(());
                        }
                        continue;
                    }
                    if sample.value == 2 {
                        continue;
                    }
                    let key = MacroKey::LinuxEvdev(sample.code);
                    let action = if sample.value == 1 {
                        StepAction::KeyDown(key)
                    } else {
                        StepAction::KeyUp(key)
                    };
                    recorder.push(action, sample.at_us)?;
                }
                self.last = frame.report_at_us;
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
            RequestBody::RecordingStart { source, consent } => {
                if !consent || self.capture.is_some() {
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
                    steps: None,
                });
                Ok(ResponseBody::RecordingStarted { recording: id })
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
            RequestBody::RecordingSteps { recording, offset } => {
                let c = self
                    .capture
                    .as_mut()
                    .filter(|c| c.id == recording)
                    .ok_or_else(invalid)?;
                let steps = c.steps.as_ref().ok_or_else(invalid)?;
                let offset_usize = offset as usize;
                if offset_usize > steps.len() {
                    return Err(invalid());
                }
                c.touched = now;
                Ok(ResponseBody::RecordingSteps {
                    recording,
                    offset,
                    total: steps.len() as u32,
                    steps: steps[offset_usize..steps.len().min(offset_usize + STEP_PAGE)].to_vec(),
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
mod tests {
    use super::*;
    #[test]
    fn peer_frame_deadlines_keep_the_original_arm_budget_then_allow_capture() {
        let now = Instant::now();
        let started = now - Duration::from_millis(500);
        let mut session = Session::new(Access::default());
        session.capture = Some(Capture {
            id: ProfileId::new_v4(),
            driver: None,
            lease: None,
            recorder: None,
            started,
            touched: now,
            last: 0,
            origin_us: 0,
            steps: None,
        });
        assert_eq!(
            session.frame_deadline(now + super::super::FRAME_TIMEOUT),
            started + ADMISSION_TIMEOUT
        );
        session.capture.as_mut().unwrap().touched = now + Duration::from_millis(100);
        assert_eq!(
            session.frame_deadline(now + super::super::FRAME_TIMEOUT),
            started + ADMISSION_TIMEOUT
        );
        session.capture.as_mut().unwrap().recorder = Some(Recorder::new(100));
        assert_eq!(
            session.frame_deadline(now + super::super::FRAME_TIMEOUT),
            now + super::super::FRAME_TIMEOUT
        );
    }
    struct DelayedStop;
    impl Driver for DelayedStop {
        fn poll(&mut self, _: &AtomicBool) -> std::io::Result<Read> {
            std::thread::sleep(Duration::from_millis(80));
            Ok(Read::Frame(crate::recording::Frame {
                report_at_us: 120,
                samples: vec![crate::recording::Sample {
                    at_us: 120,
                    event_type: 1,
                    code: 88,
                    value: 1,
                }],
            }))
        }
    }
    #[test]
    fn a_final_driver_poll_cannot_complete_after_the_resident_deadline() {
        let start =
            Instant::now() - Duration::from_micros(MAX_DURATION_US) + Duration::from_millis(40);
        let mut capture = Capture {
            id: ProfileId::new_v4(),
            driver: Some(Box::new(DelayedStop)),
            lease: None,
            recorder: Some(Recorder::new(100)),
            started: start,
            touched: start,
            last: 100,
            origin_us: 100,
            steps: None,
        };
        assert!(capture.poll(&AtomicBool::new(false)).is_err());
        assert!(capture.steps.is_none());
    }
    #[test]
    fn waiting_expiry_releases_the_original_admission_lease() {
        let now = Instant::now();
        let active = Arc::new(AtomicBool::new(true));
        let mut session = Session::new(Access::default());
        session.capture = Some(Capture {
            id: ProfileId::new_v4(),
            driver: Some(Box::new(DelayedStop)),
            lease: Some(Lease(active.clone())),
            recorder: None,
            started: now - Duration::from_secs(3),
            touched: now,
            last: 0,
            origin_us: 0,
            steps: None,
        });
        session.expire(now);
        assert!(session.capture.is_none());
        assert!(!active.load(Ordering::Acquire));
    }
    #[test]
    fn expiry_releases_catalogue_and_finished_data_on_other_service_requests() {
        let now = Instant::now();
        let mut session = Session::new(Access::default());
        session.catalogue = Some(Catalogue {
            id: ProfileId::new_v4(),
            started: now - LIFETIME,
            sources: vec![],
        });
        session.capture = Some(Capture {
            id: ProfileId::new_v4(),
            driver: None,
            lease: None,
            recorder: None,
            started: now,
            touched: now - LIFETIME,
            last: 0,
            origin_us: 0,
            steps: Some(vec![]),
        });
        session.expire(now);
        assert!(session.catalogue.is_none());
        assert!(session.capture.is_none());
    }
    #[test]
    fn live_duration_expiry_releases_service_exclusion_even_without_recording_poll() {
        let now = Instant::now();
        let access = Access::default();
        access.active.store(true, Ordering::Release);
        let active = access.active.clone();
        let mut session = Session::new(access);
        session.capture = Some(Capture {
            id: ProfileId::new_v4(),
            driver: None,
            lease: Some(Lease(active.clone())),
            recorder: Some(Recorder::new(100)),
            started: now - Duration::from_micros(MAX_DURATION_US),
            touched: now,
            last: 0,
            origin_us: 0,
            steps: None,
        });
        session.expire(now);
        assert!(session.capture.is_none());
        assert!(!active.load(Ordering::Acquire));
    }
}
