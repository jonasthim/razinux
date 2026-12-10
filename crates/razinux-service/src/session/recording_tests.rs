use super::*;

struct ReportSequence(std::collections::VecDeque<Read>);
impl Driver for ReportSequence {
    fn poll(&mut self, _: Instant, _: &AtomicBool) -> std::io::Result<Read> {
        Ok(self.0.pop_front().unwrap_or(Read::Pending {
            partial_frame: false,
        }))
    }
}
fn report_session() -> (Session, ProfileId) {
    let rows = [
        (110, 4, 4, 30),
        (120, 1, 30, 2),
        (130, 1, 30, 1),
        (140, 1, 88, 1),
    ];
    let frames = rows.map(|(at_us, event_type, code, value)| {
        Read::Frame(crate::recording::Frame {
            report_at_us: at_us,
            samples: vec![crate::recording::Sample {
                at_us,
                event_type,
                code,
                value,
            }],
        })
    });
    let now = Instant::now();
    let id = ProfileId::new_v4();
    let mut session = Session::new(Access::default());
    session.capture = Some(Capture {
        id,
        driver: Some(Box::new(ReportSequence(
            [
                Read::Waiting,
                Read::Started { at_us: 100 },
                frames[0].clone(),
                frames[1].clone(),
                frames[2].clone(),
                Read::Pending {
                    partial_frame: false,
                },
                frames[3].clone(),
            ]
            .into(),
        ))),
        lease: None,
        recorder: None,
        started: now,
        touched: now,
        last: 0,
        origin_us: 0,
        reports: 0,
        steps: None,
        encoded_steps: None,
        stop_trigger: StopTrigger::Key { code: 88 },
        stop_until: None,
        last_stop_clock: None,
    });
    (session, id)
}
#[test]
fn consumed_filtered_reports_advance_progress_without_inventing_macro_steps() {
    let (mut session, id) = report_session();
    for (reports, steps) in [
        (0, 0),
        (0, 0),
        (1, 0),
        (2, 0),
        (3, 1),
        (3, 1),
        (4, 2),
        (4, 2),
    ] {
        let ResponseBody::RecordingStatus(status) = session.handle(
            RequestBody::RecordingPoll { recording: id },
            &AtomicBool::new(false),
        ) else {
            panic!("expected recording status")
        };
        assert_eq!(status.steps, steps);
        assert_eq!(status.reports, reports);
    }
}
#[test]
fn consumed_report_counter_overflow_discards_the_capture() {
    let (mut session, id) = report_session();
    let cancel = AtomicBool::new(false);
    for _ in 0..2 {
        assert!(matches!(
            session.handle(RequestBody::RecordingPoll { recording: id }, &cancel),
            ResponseBody::RecordingStatus(_)
        ));
    }
    session.capture.as_mut().unwrap().reports = u64::MAX;
    assert!(matches!(
        session.handle(RequestBody::RecordingPoll { recording: id }, &cancel),
        ResponseBody::Error { .. }
    ));
    assert!(session.capture.is_none());
}

struct SlowRetirement {
    key_stop: bool,
}
impl Drop for SlowRetirement {
    fn drop(&mut self) {
        std::thread::sleep(Duration::from_millis(80));
    }
}
impl Driver for SlowRetirement {
    fn clock_us(&mut self, _: &AtomicBool) -> std::io::Result<u64> {
        Ok(200)
    }
    fn poll(&mut self, _: Instant, _: &AtomicBool) -> std::io::Result<Read> {
        Ok(if self.key_stop {
            Read::Frame(crate::recording::Frame {
                report_at_us: 200,
                samples: vec![crate::recording::Sample {
                    at_us: 200,
                    event_type: 1,
                    code: 88,
                    value: 1,
                }],
            })
        } else {
            Read::Pending {
                partial_frame: false,
            }
        })
    }
}
#[test]
fn final_retirement_cannot_erase_the_original_stop_or_duration_deadline() {
    for key_stop in [false, true] {
        let now = Instant::now();
        let id = ProfileId::new_v4();
        let mut session = Session::new(Access::default());
        session.capture = Some(Capture {
            id,
            driver: Some(Box::new(SlowRetirement { key_stop })),
            lease: None,
            recorder: Some(Recorder::new(100)),
            started: if key_stop {
                now - Duration::from_micros(MAX_DURATION_US) + Duration::from_millis(40)
            } else {
                now
            },
            touched: now,
            last: 100,
            origin_us: 100,
            reports: 0,
            steps: None,
            encoded_steps: None,
            stop_trigger: if key_stop {
                StopTrigger::Key { code: 88 }
            } else {
                StopTrigger::External {}
            },
            last_stop_clock: None,
            stop_until: if key_stop {
                None
            } else {
                Some(now + Duration::from_millis(40))
            },
        });
        assert!(matches!(
            session.handle(
                RequestBody::RecordingPoll { recording: id },
                &AtomicBool::new(false)
            ),
            ResponseBody::Error { .. }
        ));
        assert!(session.capture.is_none());
    }
}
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
        reports: 0,
        steps: None,
        encoded_steps: None,
        stop_trigger: StopTrigger::External {},
        last_stop_clock: None,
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
        reports: 0,
        steps: None,
        encoded_steps: None,
        stop_trigger: StopTrigger::External {},
        last_stop_clock: None,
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
        reports: 0,
        steps: None,
        encoded_steps: None,
        stop_trigger: StopTrigger::Key { code: 88 },
        last_stop_clock: None,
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
        reports: 0,
        steps: None,
        encoded_steps: None,
        stop_trigger: StopTrigger::Key { code: 88 },
        last_stop_clock: None,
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
        reports: 0,
        steps: None,
        encoded_steps: None,
        stop_trigger: StopTrigger::Key { code: 88 },
        last_stop_clock: None,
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
        reports: 0,
        steps: Some(vec![]),
        encoded_steps: Some(b"[]".to_vec()),
        stop_trigger: StopTrigger::Key { code: 88 },
        last_stop_clock: None,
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
        reports: 0,
        steps: None,
        encoded_steps: None,
        stop_trigger: StopTrigger::Key { code: 88 },
        last_stop_clock: None,
        stop_until: None,
    });
    session.expire(now);
    assert!(session.capture.is_none());
    assert!(!active.load(Ordering::Acquire));
}
