use super::*;
#[test]
fn duplicate_stop_never_renews_server_or_peer_deadlines_and_expiry_releases_lease() {
    let now = Instant::now();
    let id = ProfileId::new_v4();
    let active = Arc::new(AtomicBool::new(true));
    let mut session = Session::new(Access::default());
    session.capture = Some(Capture {
        id,
        driver: None,
        lease: Some(Lease(active.clone())),
        recorder: Some(Recorder::new(100)),
        started: now,
        touched: now,
        last: 100,
        origin_us: 100,
        steps: None,
        stop_trigger: StopTrigger::External {},
        stop_until: None,
    });
    let cancel = AtomicBool::new(false);
    assert!(matches!(
        session.operation(RequestBody::RecordingStop { recording: id }, &cancel, now),
        Ok(ResponseBody::RecordingStatus(_))
    ));
    let first = session.capture.as_ref().unwrap().until();
    assert_eq!(first, now + STOP_TIMEOUT);
    session
        .operation(
            RequestBody::RecordingStop { recording: id },
            &cancel,
            now + Duration::from_secs(1),
        )
        .unwrap();
    assert_eq!(session.capture.as_ref().unwrap().until(), first);
    assert_eq!(session.frame_deadline(now + Duration::from_secs(5)), first);
    session.expire(first);
    assert!(session.capture.is_none());
    assert!(!active.load(Ordering::Acquire));
}
struct SlowClock;
impl Driver for SlowClock {
    fn poll(&mut self, _: Instant, _: &AtomicBool) -> std::io::Result<Read> {
        panic!("expired clock must not poll capture")
    }
    fn clock_us(&mut self, _: &AtomicBool) -> std::io::Result<u64> {
        std::thread::sleep(Duration::from_millis(80));
        Ok(200)
    }
}
#[test]
fn stopping_clock_work_cannot_cross_the_original_deadline_and_publish_a_draft() {
    let now = Instant::now();
    let mut capture = Capture {
        id: ProfileId::new_v4(),
        driver: Some(Box::new(SlowClock)),
        lease: None,
        recorder: Some(Recorder::new(100)),
        started: now,
        touched: now,
        last: 100,
        origin_us: 100,
        steps: None,
        stop_trigger: StopTrigger::External {},
        stop_until: Some(now + Duration::from_millis(40)),
    };
    assert!(capture.poll(&AtomicBool::new(false)).is_err());
    assert!(capture.steps.is_none());
}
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
        stop_trigger: StopTrigger::Key { code: 88 },
        stop_until: None,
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
    fn poll(&mut self, _: Instant, _: &AtomicBool) -> std::io::Result<Read> {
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
    let start = Instant::now() - Duration::from_micros(MAX_DURATION_US) + Duration::from_millis(40);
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
        stop_trigger: StopTrigger::Key { code: 88 },
        stop_until: None,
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
        stop_trigger: StopTrigger::Key { code: 88 },
        stop_until: None,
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
        stop_trigger: StopTrigger::Key { code: 88 },
        stop_until: None,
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
        stop_trigger: StopTrigger::Key { code: 88 },
        stop_until: None,
    });
    session.expire(now);
    assert!(session.capture.is_none());
    assert!(!active.load(Ordering::Acquire));
}
