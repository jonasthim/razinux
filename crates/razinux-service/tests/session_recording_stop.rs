use razinux_core::{
    ProfileId,
    recording::{RecordingPhase, StopTrigger},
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
    rows: Vec<Read>,
    clocks: Vec<u64>,
    opens: Arc<AtomicUsize>,
    drops: Arc<AtomicUsize>,
}
struct Selected(Fixture);
struct Capture {
    rows: VecDeque<Read>,
    clocks: VecDeque<u64>,
    drops: Arc<AtomicUsize>,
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
    fn clock_us(&mut self, _: &AtomicBool) -> io::Result<u64> {
        Ok(self.clocks.pop_front().unwrap_or(2000))
    }
}
impl Source for Selected {
    fn path(&self) -> &[u8] {
        b"/dev/authored-stop"
    }
    fn name(&self) -> Option<&[u8]> {
        None
    }
    fn open(self: Box<Self>, _: &AtomicBool) -> io::Result<Box<dyn Driver>> {
        self.0.opens.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(Capture {
            rows: self.0.rows.into(),
            clocks: self.0.clocks.into(),
            drops: self.0.drops,
        }))
    }
}
impl Provider for Fixture {
    fn sources(&self, _: &AtomicBool) -> io::Result<Vec<Box<dyn Source>>> {
        Ok(vec![Box::new(Selected(Fixture {
            rows: self.rows.clone(),
            clocks: self.clocks.clone(),
            opens: self.opens.clone(),
            drops: self.drops.clone(),
        }))])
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
    fn new(rows: Vec<Read>, clocks: Vec<u64>) -> Self {
        let root = std::env::temp_dir().join(format!("rz-stop-{}", ProfileId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let opens = Arc::new(AtomicUsize::new(0));
        let drops = Arc::new(AtomicUsize::new(0));
        let server = Server::bind(&root)
            .unwrap()
            .with_workspace(
                razinux_service::workspace_repository::Repository::open(
                    &root.join("workspace.sqlite3"),
                )
                .unwrap(),
            )
            .with_recording(Arc::new(Fixture {
                rows,
                clocks,
                opens: opens.clone(),
                drops: drops.clone(),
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
    fn start(&self, trigger: StopTrigger) -> (Client, ProfileId) {
        let mut c = Client::connect(&self.root).unwrap();
        let source = c.recording_sources().unwrap().remove(0);
        let id = c.start_recording(source.id, true, trigger).unwrap();
        (c, id)
    }
    fn dropped(&self) {
        let until = Instant::now() + Duration::from_secs(3);
        while self.drops.load(Ordering::SeqCst) != 1 {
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
fn frame(values: &[(u64, u16, i32)]) -> Read {
    Read::Frame(Frame {
        report_at_us: values.last().unwrap().0,
        samples: values
            .iter()
            .map(|&(at_us, code, value)| Sample {
                at_us,
                event_type: 1,
                code,
                value,
            })
            .collect(),
    })
}
fn external() -> StopTrigger {
    StopTrigger::External {}
}
fn key(code: u16) -> MacroKey {
    MacroKey::LinuxEvdev(code)
}

#[test]
fn stop_drains_queued_frames_waits_for_partial_and_publishes_only_completion() {
    let r = Running::new(
        vec![
            Read::Started { at_us: 100 },
            frame(&[(110, 30, 1)]),
            Read::Pending {
                partial_frame: true,
            },
            frame(&[(120, 30, 0)]),
            Read::Pending {
                partial_frame: false,
            },
        ],
        vec![130, 140, 150, 160],
    );
    let (mut c, id) = r.start(external());
    assert_eq!(
        c.poll_recording(id).unwrap().phase,
        RecordingPhase::Recording
    );
    assert_eq!(
        c.stop_recording(id).unwrap().phase,
        RecordingPhase::Stopping
    );
    for count in [1, 1, 2] {
        let s = c.poll_recording(id).unwrap();
        assert_eq!((s.phase, s.steps), (RecordingPhase::Stopping, count));
    }
    let done = c.poll_recording(id).unwrap();
    assert_eq!((done.phase, done.steps), (RecordingPhase::Completed, 2));
    let steps = project_keys(c.recording_steps(&done).unwrap());
    assert_eq!(steps[0].action, StepAction::KeyDown(key(30)));
    assert_eq!(steps[1].at_us, 10);
    assert_eq!(c.stop_recording(id).unwrap(), done);
    r.dropped();
}
#[test]
fn external_stop_balances_held_inputs_at_the_pre_read_clock() {
    let r = Running::new(
        vec![
            Read::Started { at_us: 100 },
            frame(&[(110, 30, 1)]),
            Read::Pending {
                partial_frame: false,
            },
        ],
        vec![200],
    );
    let (mut c, id) = r.start(external());
    c.poll_recording(id).unwrap();
    c.poll_recording(id).unwrap();
    c.stop_recording(id).unwrap();
    let done = c.poll_recording(id).unwrap();
    let steps = project_keys(c.recording_steps(&done).unwrap());
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[1].at_us, 90);
    assert_eq!(steps[1].action, StepAction::KeyUp(key(30)));
    r.dropped();
}

#[test]
fn stopping_clocks_cannot_regress_even_above_the_last_input_report() {
    let r = Running::new(
        vec![
            Read::Started { at_us: 100 },
            frame(&[(110, 30, 1)]),
            Read::Pending {
                partial_frame: true,
            },
            Read::Pending {
                partial_frame: false,
            },
        ],
        vec![300, 200],
    );
    let (mut c, id) = r.start(external());
    c.poll_recording(id).unwrap();
    c.poll_recording(id).unwrap();
    c.stop_recording(id).unwrap();
    assert_eq!(
        c.poll_recording(id).unwrap().phase,
        RecordingPhase::Stopping
    );
    assert!(c.poll_recording(id).is_err());
    r.dropped();
}

#[test]
fn unrelated_storage_cannot_hold_a_stopping_driver_past_its_deadline() {
    let r = Running::new(vec![Read::Started { at_us: 100 }], vec![]);
    let (mut c, id) = r.start(external());
    c.poll_recording(id).unwrap();
    let db = rusqlite::Connection::open(r.root.join("workspace.sqlite3")).unwrap();
    db.execute_batch("BEGIN EXCLUSIVE").unwrap();
    c.stop_recording(id).unwrap();
    thread::sleep(Duration::from_millis(900));
    let began = Instant::now();
    let result = c.load_workspace();
    let retired = r.drops.load(Ordering::SeqCst) == 1;
    db.execute_batch("ROLLBACK").unwrap();
    assert!(result.is_err());
    assert!(
        retired,
        "blocking storage retained capture after the client returned"
    );
    assert!(
        began.elapsed() < Duration::from_secs(1),
        "unrelated storage ran on capture socket"
    );
}
#[test]
fn external_trigger_preserves_f12_buttons_and_advanced_linux_codes() {
    let rows = [
        (110, 88, 1),
        (111, 272, 1),
        (112, 656, 1),
        (113, 767, 1),
        (120, 88, 0),
        (121, 272, 0),
        (122, 656, 0),
        (123, 767, 0),
    ];
    let r = Running::new(
        vec![
            Read::Started { at_us: 100 },
            frame(&rows),
            Read::Pending {
                partial_frame: false,
            },
        ],
        vec![200],
    );
    let (mut c, id) = r.start(external());
    c.poll_recording(id).unwrap();
    assert_eq!(c.poll_recording(id).unwrap().steps, 1);
    c.stop_recording(id).unwrap();
    let done = c.poll_recording(id).unwrap();
    let steps = project_keys(c.recording_steps(&done).unwrap());
    assert_eq!(steps.len(), 8);
    assert_eq!(steps[0].action, StepAction::KeyDown(key(88)));
    assert_eq!(steps[2].action, StepAction::KeyDown(key(656)));
    assert_eq!(steps[7].at_us, 13);
}
#[test]
fn configured_button_stop_excludes_only_its_control_and_later_samples() {
    let r = Running::new(
        vec![
            Read::Started { at_us: 100 },
            frame(&[(110, 30, 1), (120, 272, 1), (130, 30, 0)]),
        ],
        vec![],
    );
    let (mut c, id) = r.start(StopTrigger::Key { code: 272 });
    c.poll_recording(id).unwrap();
    let done = c.poll_recording(id).unwrap();
    let steps = project_keys(c.recording_steps(&done).unwrap());
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[1].at_us, 20);
    assert_eq!(steps[1].action, StepAction::KeyUp(key(30)));
}
#[test]
fn stop_before_admission_and_invalid_triggers_open_no_new_stream() {
    let r = Running::new(vec![Read::Waiting], vec![]);
    let (mut c, id) = r.start(external());
    assert!(c.stop_recording(id).is_err());
    r.dropped();
    for code in [0, 768] {
        let mut c = Client::connect(&r.root).unwrap();
        let s = c.recording_sources().unwrap().remove(0);
        assert!(
            c.start_recording(s.id, true, StopTrigger::Key { code })
                .is_err()
        );
    }
    assert_eq!(r.opens.load(Ordering::SeqCst), 1);
}
#[test]
fn stop_clock_regression_or_overflowing_duration_discards_the_draft() {
    for clock in [109, u64::MAX] {
        let r = Running::new(
            vec![
                Read::Started { at_us: 100 },
                frame(&[(110, 30, 1)]),
                Read::Pending {
                    partial_frame: false,
                },
            ],
            vec![clock],
        );
        let (mut c, id) = r.start(external());
        c.poll_recording(id).unwrap();
        c.poll_recording(id).unwrap();
        c.stop_recording(id).unwrap();
        assert!(c.poll_recording(id).is_err());
        r.dropped();
    }
}
// Preserve old flat key-policy assertions while direct native tests check grouping.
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
fn native_frame(report_at_us: u64, rows: &[(u64, u16, u16, i32)]) -> Read {
    Read::Frame(Frame {
        report_at_us,
        samples: rows
            .iter()
            .map(|&(at_us, event_type, code, value)| Sample {
                at_us,
                event_type,
                code,
                value,
            })
            .collect(),
    })
}
fn as_native(
    step: &razinux_core::workspace::MacroStep,
) -> &razinux_core::workspace::LinuxInputFrame {
    let StepAction::LinuxInputFrame(frame) = &step.action else {
        panic!("lost native report grouping")
    };
    frame
}
#[test]
fn relative_recording_keeps_six_axes_and_groups_synthetic_held_release() {
    use razinux_core::workspace::{LinuxInputEvent as E, LinuxRelativeAxis as A};
    let r = Running::new(
        vec![
            Read::Started { at_us: 100 },
            native_frame(
                120,
                &[
                    (110, 1, 272, 1),
                    (111, 2, 0, 7),
                    (111, 2, 1, -5),
                    (112, 2, 8, 1),
                    (113, 2, 6, -1),
                    (114, 2, 11, 15),
                    (115, 2, 12, -40),
                ],
            ),
        ],
        vec![200],
    );
    let (mut c, id) = r.start(external());
    c.poll_recording(id).unwrap();
    assert_eq!(c.poll_recording(id).unwrap().steps, 1);
    c.stop_recording(id).unwrap();
    let done = c.poll_recording(id).unwrap();
    assert_eq!((done.phase, done.steps), (RecordingPhase::Completed, 2));
    let steps = c.recording_steps(&done).unwrap();
    assert_eq!(steps[0].at_us, 10);
    let first = as_native(&steps[0]);
    assert_eq!(first.samples.len(), 7);
    assert_eq!(
        first.samples.iter().map(|s| s.at_us).collect::<Vec<_>>(),
        [0, 1, 1, 2, 3, 4, 5]
    );
    assert_eq!(
        first.samples[5].event,
        E::Relative {
            axis: A::WheelHighResolution,
            value: 15
        }
    );
    assert_eq!(
        first.samples[6].event,
        E::Relative {
            axis: A::HWheelHighResolution,
            value: -40
        }
    );
    assert_eq!(steps[1].at_us, 90);
    let release = as_native(&steps[1]);
    assert_eq!(release.samples.len(), 1);
    assert_eq!(release.samples[0].at_us, 90);
    assert_eq!(
        release.samples[0].event,
        E::Key {
            code: 272,
            down: false
        }
    );
    r.dropped();
}
#[test]
fn native_stop_prefix_uses_original_report_time_and_excludes_control_and_suffix() {
    use razinux_core::workspace::LinuxInputEvent as E;
    let r = Running::new(
        vec![
            Read::Started { at_us: 100 },
            native_frame(
                200,
                &[
                    (110, 1, 30, 1),
                    (120, 2, 0, 9),
                    (130, 1, 88, 1),
                    (140, 2, 0, 999),
                    (150, 1, 31, 1),
                ],
            ),
        ],
        vec![],
    );
    let (mut c, id) = r.start(StopTrigger::Key { code: 88 });
    c.poll_recording(id).unwrap();
    let done = c.poll_recording(id).unwrap();
    assert_eq!(done.phase, RecordingPhase::Completed);
    let steps = c.recording_steps(&done).unwrap();
    assert_eq!(steps.len(), 2);
    assert_eq!((steps[0].at_us, steps[1].at_us), (90, 90));
    assert_eq!(as_native(&steps[0]).samples.len(), 2);
    assert_eq!(as_native(&steps[0]).samples[1].at_us, 10);
    assert_eq!(
        as_native(&steps[1]).samples[0].event,
        E::Key {
            code: 30,
            down: false
        }
    );
    r.dropped();
}
#[test]
fn native_result_larger_than_one_socket_frame_transfers_as_validated_chunks() {
    let mut reads = vec![Read::Started { at_us: 100 }];
    for frame_index in 0..16 {
        let report = 110 + frame_index * 20;
        let rows = (0..200)
            .map(|i| (report, 2, [0, 1, 11, 12][i % 4], [1, -1, 15, -15][i % 4]))
            .collect::<Vec<_>>();
        reads.push(native_frame(report, &rows));
    }
    let r = Running::new(reads, vec![5000]);
    let (mut c, id) = r.start(external());
    c.poll_recording(id).unwrap();
    for n in 1..=16 {
        assert_eq!(c.poll_recording(id).unwrap().steps, n);
    }
    c.stop_recording(id).unwrap();
    let done = c.poll_recording(id).unwrap();
    assert_eq!((done.phase, done.steps), (RecordingPhase::Completed, 16));
    let steps = c.recording_steps(&done).unwrap();
    assert_eq!(steps.len(), 16);
    assert!(serde_json::to_vec(&steps).unwrap().len() > razinux_core::ipc::MAX_FRAME);
    assert!(steps.iter().all(|s| as_native(s).samples.len() == 200));
    r.dropped();
}
#[test]
fn unmapped_relative_axis_or_bad_suffix_time_discards_the_entire_recording() {
    for rows in [
        vec![(110, 2, 3, 1)],
        vec![(110, 2, 0, 1), (120, 1, 88, 1), (201, 1, 31, 1)],
    ] {
        let r = Running::new(
            vec![Read::Started { at_us: 100 }, native_frame(200, &rows)],
            vec![],
        );
        let (mut c, id) = r.start(StopTrigger::Key { code: 88 });
        c.poll_recording(id).unwrap();
        assert!(c.poll_recording(id).is_err());
        r.dropped();
    }
}
