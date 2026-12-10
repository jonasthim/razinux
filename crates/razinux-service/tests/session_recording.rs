use razinux_core::{
    ProfileId,
    recording::RecordingPhase,
    workspace::{MacroKey, StepAction},
};
use razinux_service::{
    recording::{Driver, Frame, Provider, Read, Sample, Source},
    session::{Client, Server, Shutdown},
};
use std::{
    collections::VecDeque,
    fs, io,
    os::unix::fs::DirBuilderExt,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

struct Fixture {
    opens: Arc<AtomicUsize>,
    drops: Arc<AtomicUsize>,
    rows: Vec<Read>,
}
struct Selected {
    opens: Arc<AtomicUsize>,
    drops: Arc<AtomicUsize>,
    rows: Vec<Read>,
}
struct Capture {
    drops: Arc<AtomicUsize>,
    rows: VecDeque<Read>,
}
impl Drop for Capture {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}
impl Driver for Capture {
    fn poll(&mut self, _: Instant, _: &AtomicBool) -> io::Result<Read> {
        Ok(self.rows.pop_front().unwrap_or(Read::Pending {
            partial_frame: false,
        }))
    }
}
impl Source for Selected {
    fn path(&self) -> &[u8] {
        b"/dev/authored-key-source"
    }
    fn name(&self) -> Option<&[u8]> {
        Some(b"Authored key source")
    }
    fn open(self: Box<Self>, _: &AtomicBool) -> io::Result<Box<dyn Driver>> {
        self.opens.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(Capture {
            drops: self.drops,
            rows: self.rows.into(),
        }))
    }
}
impl Provider for Fixture {
    fn sources(&self, _: &AtomicBool) -> io::Result<Vec<Box<dyn Source>>> {
        Ok(vec![Box::new(Selected {
            opens: self.opens.clone(),
            drops: self.drops.clone(),
            rows: self.rows.clone(),
        })])
    }
}
struct Running {
    root: PathBuf,
    stop: Shutdown,
    thread: Option<thread::JoinHandle<io::Result<()>>>,
    opens: Arc<AtomicUsize>,
    drops: Arc<AtomicUsize>,
}
impl Running {
    fn new(rows: Vec<Read>) -> Self {
        let root = std::env::temp_dir().join(format!("rz-recording-rpc-{}", ProfileId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let opens = Arc::new(AtomicUsize::new(0));
        let drops = Arc::new(AtomicUsize::new(0));
        let server = Server::bind(&root)
            .unwrap()
            .with_recording(Arc::new(Fixture {
                opens: opens.clone(),
                drops: drops.clone(),
                rows,
            }));
        let stop = server.shutdown_handle();
        let thread = Some(thread::spawn(move || server.run()));
        Self {
            root,
            stop,
            thread,
            opens,
            drops,
        }
    }
    fn client(&self) -> Client {
        Client::connect(&self.root).unwrap()
    }
    fn start(&self, c: &mut Client) -> ProfileId {
        let s = c.recording_sources().unwrap();
        assert_eq!(s.len(), 1);
        c.start_recording(
            s[0].id,
            true,
            razinux_core::recording::StopTrigger::Key { code: 88 },
        )
        .unwrap()
    }
    fn await_drops(&self, count: usize) {
        let until = Instant::now() + Duration::from_secs(3);
        while self.drops.load(Ordering::SeqCst) < count {
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(5));
        }
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        self.stop.stop().unwrap();
        self.thread.take().unwrap().join().unwrap().unwrap();
        fs::remove_dir_all(&self.root).unwrap();
    }
}
fn sample(at_us: u64, code: u16, value: i32) -> Sample {
    Sample {
        at_us,
        event_type: 1,
        code,
        value,
    }
}
fn frame(rows: Vec<Sample>) -> Read {
    Read::Frame(Frame {
        report_at_us: rows.last().unwrap().at_us,
        samples: rows,
    })
}
fn key(code: u16) -> MacroKey {
    MacroKey::LinuxEvdev(code)
}

fn read_steps(
    c: &mut Client,
    id: ProfileId,
) -> io::Result<Vec<razinux_core::workspace::MacroStep>> {
    let completed = c.poll_recording(id)?;
    Ok(project_keys(c.recording_steps(&completed)?))
}
// These older regressions concern key ownership/timing. Frame grouping is
// asserted directly by session_recording_stop's native report cases.
fn project_keys(
    steps: Vec<razinux_core::workspace::MacroStep>,
) -> Vec<razinux_core::workspace::MacroStep> {
    use razinux_core::workspace::{LinuxInputEvent, MacroStep};
    steps
        .into_iter()
        .flat_map(|step| {
            let StepAction::LinuxInputFrame(frame) = step.action else {
                panic!("missing native frame")
            };
            frame.samples.into_iter().map(|sample| {
                let LinuxInputEvent::Key { code, down } = sample.event else {
                    panic!("unexpected non-key sample")
                };
                MacroStep {
                    at_us: sample.at_us,
                    action: if down {
                        StepAction::KeyDown(key(code))
                    } else {
                        StepAction::KeyUp(key(code))
                    },
                }
            })
        })
        .collect()
}

#[test]
fn explicit_consent_and_connection_ticket_precede_every_open() {
    let r = Running::new(vec![]);
    let mut a = r.client();
    let mut b = r.client();
    let source = a.recording_sources().unwrap().remove(0);
    assert_eq!(r.opens.load(Ordering::SeqCst), 0);
    assert!(
        b.start_recording(
            source.id,
            true,
            razinux_core::recording::StopTrigger::Key { code: 88 }
        )
        .is_err()
    );
    assert!(
        a.start_recording(
            source.id,
            false,
            razinux_core::recording::StopTrigger::Key { code: 88 }
        )
        .is_err()
    );
    assert_eq!(r.opens.load(Ordering::SeqCst), 0);
    let mut c = r.client();
    let id = r.start(&mut c);
    assert!(!id.is_nil());
    assert_eq!(r.opens.load(Ordering::SeqCst), 1);
    assert!(
        c.start_recording(
            source.id,
            true,
            razinux_core::recording::StopTrigger::Key { code: 88 }
        )
        .is_err()
    );
    r.await_drops(1);
    assert_eq!(r.opens.load(Ordering::SeqCst), 1);
}
#[test]
fn global_exclusion_disconnect_and_shutdown_release_owned_capture() {
    let r = Running::new(vec![Read::Waiting]);
    let mut a = r.client();
    let _id = r.start(&mut a);
    let mut b = r.client();
    let s = b.recording_sources().unwrap().remove(0);
    assert!(
        b.start_recording(
            s.id,
            true,
            razinux_core::recording::StopTrigger::Key { code: 88 }
        )
        .is_err()
    );
    drop(a);
    r.await_drops(1);
    let mut c = r.client();
    let id = r.start(&mut c);
    assert_eq!(c.poll_recording(id).unwrap().phase, RecordingPhase::Waiting);
    r.stop.stop().unwrap();
    r.await_drops(2);
    assert!(c.poll_recording(id).is_err());
}
#[test]
fn stop_preserves_prefix_and_balances_held_keys_without_stop_or_suffix() {
    let r = Running::new(vec![
        Read::Waiting,
        Read::Started { at_us: 100 },
        frame(vec![
            sample(110, 30, 1),
            sample(111, 30, 2),
            sample(120, 48, 1),
            sample(130, 88, 1),
            sample(140, 46, 1),
        ]),
    ]);
    let mut c = r.client();
    let id = r.start(&mut c);
    assert_eq!(c.poll_recording(id).unwrap().phase, RecordingPhase::Waiting);
    assert_eq!(
        c.poll_recording(id).unwrap().phase,
        RecordingPhase::Recording
    );
    let done = c.poll_recording(id).unwrap();
    assert_eq!(done.phase, RecordingPhase::Completed);
    assert_eq!(done.steps, 2);
    let steps = read_steps(&mut c, id).unwrap();
    assert_eq!(
        steps.iter().map(|s| s.at_us).collect::<Vec<_>>(),
        [0, 10, 30, 30]
    );
    assert_eq!(
        steps.iter().map(|s| s.action.clone()).collect::<Vec<_>>(),
        [
            StepAction::KeyDown(key(30)),
            StepAction::KeyDown(key(48)),
            StepAction::KeyUp(key(30)),
            StepAction::KeyUp(key(48))
        ]
    );
    assert_eq!(r.drops.load(Ordering::SeqCst), 1);
}
#[test]
fn lost_unsupported_and_backdated_input_never_return_partial_success() {
    for bad in [
        Read::Ended,
        Read::Frame(Frame {
            report_at_us: 120,
            samples: vec![Sample {
                at_us: 120,
                event_type: 2,
                code: 3,
                value: 1,
            }],
        }),
        frame(vec![sample(99, 30, 1)]),
        frame(vec![sample(120, 768, 1)]),
        frame(vec![sample(120, 30, 3)]),
    ] {
        let r = Running::new(vec![
            Read::Started { at_us: 100 },
            frame(vec![sample(110, 30, 1)]),
            bad,
        ]);
        let mut c = r.client();
        let id = r.start(&mut c);
        c.poll_recording(id).unwrap();
        c.poll_recording(id).unwrap();
        assert!(c.poll_recording(id).is_err());
        assert!(read_steps(&mut c, id).is_err());
        r.await_drops(1);
    }
}
#[test]
fn completed_frame_spans_byte_chunks_and_cancel_discards_it() {
    let rows = (0..100)
        .flat_map(|i| [sample(110 + i * 2, 30, 1), sample(111 + i * 2, 30, 0)])
        .chain([sample(400, 88, 1)])
        .collect();
    let r = Running::new(vec![Read::Started { at_us: 100 }, frame(rows)]);
    let mut c = r.client();
    let id = r.start(&mut c);
    c.poll_recording(id).unwrap();
    assert_eq!(c.poll_recording(id).unwrap().steps, 1);
    let steps = read_steps(&mut c, id).unwrap();
    assert_eq!(steps.len(), 200);
    assert_eq!(steps.last().unwrap().at_us, 199);
    c.cancel_recording(id).unwrap();
    assert!(read_steps(&mut c, id).is_err());
}

#[test]
fn stop_after_duration_limit_discards_instead_of_clipping_releases() {
    let r = Running::new(vec![
        Read::Started { at_us: 100 },
        frame(vec![sample(110, 30, 1)]),
        frame(vec![sample(
            110 + razinux_core::workspace::MAX_DURATION_US + 1,
            88,
            1,
        )]),
    ]);
    let mut c = r.client();
    let id = r.start(&mut c);
    c.poll_recording(id).unwrap();
    c.poll_recording(id).unwrap();
    assert!(c.poll_recording(id).is_err());
    r.await_drops(1);
}

#[test]
fn auxiliary_scans_unowned_releases_and_repeat_do_not_invent_steps() {
    let r = Running::new(vec![
        Read::Started { at_us: 100 },
        frame(vec![
            Sample {
                at_us: 110,
                event_type: 4,
                code: 4,
                value: 0x70004,
            },
            sample(111, 30, 0),
            sample(112, 30, 2),
            sample(113, 88, 0),
            sample(114, 88, 2),
            sample(115, 88, 1),
        ]),
    ]);
    let mut c = r.client();
    let id = r.start(&mut c);
    c.poll_recording(id).unwrap();
    assert_eq!(c.poll_recording(id).unwrap().steps, 0);
    assert!(read_steps(&mut c, id).unwrap().is_empty());
}
#[test]
fn malformed_frames_and_state_transitions_discard_the_draft() {
    for bad in [
        Read::Started { at_us: 120 },
        Read::Waiting,
        Read::Frame(Frame {
            report_at_us: 119,
            samples: vec![sample(120, 30, 1)],
        }),
        frame(vec![sample(120, 30, 1), sample(119, 30, 0)]),
        Read::Frame(Frame {
            report_at_us: 120,
            samples: vec![sample(120, 30, 2); 4097],
        }),
    ] {
        let r = Running::new(vec![Read::Started { at_us: 100 }, bad]);
        let mut c = r.client();
        let id = r.start(&mut c);
        c.poll_recording(id).unwrap();
        assert!(c.poll_recording(id).is_err());
        r.await_drops(1);
    }
}
#[test]
fn recorded_sample_limit_discards_instead_of_returning_a_truncated_macro() {
    let mut rows = vec![Read::Started { at_us: 100 }];
    for chunk in 0..16 {
        rows.push(frame(
            (0..4096)
                .map(|i| sample(110 + chunk * 4096 + i, 30, if i % 2 == 0 { 1 } else { 0 }))
                .collect(),
        ));
    }
    rows.push(frame(vec![sample(110 + 65536, 30, 1)]));
    let r = Running::new(rows);
    let mut c = r.client();
    let id = r.start(&mut c);
    c.poll_recording(id).unwrap();
    for i in 0..16 {
        assert_eq!(c.poll_recording(id).unwrap().steps, i + 1);
    }
    assert!(c.poll_recording(id).is_err());
    r.await_drops(1);
}
