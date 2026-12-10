use super::*;
use razinux_core::{inventory::InventoryStatus, recording::RecordingPhase};
use razinux_service::{
    recording::{Driver, Frame, Provider, Read, Sample, Source},
    session::{Server, Shutdown},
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
struct Authored {
    rows: Vec<Read>,
    opens: Arc<AtomicUsize>,
    drops: Arc<AtomicUsize>,
}
struct Selected(Authored);
struct Capture {
    rows: VecDeque<Read>,
    drops: Arc<AtomicUsize>,
    started: bool,
}
impl Drop for Capture {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}
impl Driver for Capture {
    fn poll(&mut self, _: Instant, _: &AtomicBool) -> io::Result<Read> {
        let row = self.rows.pop_front().unwrap_or(if self.started {
            Read::Pending {
                partial_frame: false,
            }
        } else {
            Read::Waiting
        });
        if matches!(row, Read::Started { .. }) {
            self.started = true;
        }
        Ok(row)
    }
    fn clock_us(&mut self, _: &AtomicBool) -> io::Result<u64> {
        Ok(1_000_000)
    }
}
impl Source for Selected {
    fn path(&self) -> &[u8] {
        b"/dev/authored-input"
    }
    fn name(&self) -> Option<&[u8]> {
        Some(b"Authored private source")
    }
    fn open(self: Box<Self>, _: &AtomicBool) -> io::Result<Box<dyn Driver>> {
        self.0.opens.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(Capture {
            rows: self.0.rows.into(),
            drops: self.0.drops,
            started: false,
        }))
    }
}
impl Provider for Authored {
    fn sources(&self, _: &AtomicBool) -> io::Result<Vec<Box<dyn Source>>> {
        Ok(vec![Box::new(Selected(Authored {
            rows: self.rows.clone(),
            opens: self.opens.clone(),
            drops: self.drops.clone(),
        }))])
    }
}
struct Fixture {
    root: PathBuf,
    stop: Shutdown,
    thread: Option<thread::JoinHandle<io::Result<()>>>,
    opens: Arc<AtomicUsize>,
    drops: Arc<AtomicUsize>,
}
impl Fixture {
    fn new(rows: Vec<Read>) -> Self {
        let root = std::env::temp_dir().join(format!("rz-gui-record-{}", ProfileId::new_v4()));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let opens = Arc::new(AtomicUsize::new(0));
        let drops = Arc::new(AtomicUsize::new(0));
        let server = Server::bind_state(&root, &root.join("state"))
            .unwrap()
            .with_recording(Arc::new(Authored {
                rows,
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
    fn config(&self) -> ServiceConfig {
        ServiceConfig {
            runtime: self.root.clone(),
            state: self.root.join("state"),
            executable: "/does/not/launch".into(),
            devices: false,
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.stop.stop().unwrap();
        self.thread.take().unwrap().join().unwrap().unwrap();
        fs::remove_dir_all(&self.root).unwrap();
    }
}
fn next(w: &mut Worker) -> Event {
    let until = Instant::now() + Duration::from_secs(4);
    loop {
        if let Some(e) = w.poll() {
            return e;
        }
        assert!(Instant::now() < until, "recording worker did not answer");
        thread::sleep(Duration::from_millis(1));
    }
}
fn source(w: &mut Worker) -> ProfileId {
    let Event::Catalogue(s) = next(w) else {
        panic!("expected sources")
    };
    assert_eq!(s.len(), 1);
    s[0].id
}
fn key_frame(at: u64, code: u16, value: i32) -> Read {
    Read::Frame(Frame {
        report_at_us: at,
        samples: vec![Sample {
            at_us: at,
            event_type: 1,
            code,
            value,
        }],
    })
}
#[test]
fn catalogue_requires_consent_and_close_never_opens_input() {
    let f = Fixture::new(vec![]);
    let mut w = Worker::open(f.config()).unwrap();
    let id = source(&mut w);
    assert_eq!(f.opens.load(Ordering::SeqCst), 0);
    assert!(
        w.command(Command::Start {
            source: id,
            consent: false,
            stop: StopTrigger::Key { code: 88 }
        })
        .is_err()
    );
    w.command(Command::Close).unwrap();
    assert!(matches!(next(&mut w), Event::Closed));
    assert_eq!(f.opens.load(Ordering::SeqCst), 0);
}
#[test]
fn one_owned_connection_returns_validated_native_frames_then_closed() {
    let f = Fixture::new(vec![
        Read::Started { at_us: 100 },
        key_frame(200, 30, 1),
        key_frame(250, 30, 0),
        key_frame(300, 88, 1),
    ]);
    let mut w = Worker::open(f.config()).unwrap();
    let id = source(&mut w);
    w.command(Command::Start {
        source: id,
        consent: true,
        stop: StopTrigger::Key { code: 88 },
    })
    .unwrap();
    let mut completed = false;
    let mut recording = false;
    loop {
        match next(&mut w) {
            Event::Status(s) => {
                recording |= s.phase == RecordingPhase::Recording;
            }
            Event::Completed {
                recording: id,
                steps,
            } => {
                assert!(!id.is_nil());
                assert_eq!(steps.len(), 2);
                assert!(steps.iter().all(|s| matches!(
                    s.action,
                    razinux_core::workspace::StepAction::LinuxInputFrame(_)
                )));
                completed = true;
            }
            Event::Closed => break,
            other => panic!("{other:?}"),
        }
    }
    assert!(recording && completed);
    assert_eq!(f.opens.load(Ordering::SeqCst), 1);
    assert_eq!(f.drops.load(Ordering::SeqCst), 1);
    assert!(w.command(Command::Refresh).is_err());
    assert!(w.poll().is_none());
}
#[test]
fn consumed_ignored_reports_drain_independently_of_gui_repaints_before_external_stop() {
    let mut rows = vec![Read::Started { at_us: 100 }];
    rows.extend((0..600).map(|i| {
        Read::Frame(Frame {
            report_at_us: 200 + i,
            samples: vec![Sample {
                at_us: 200 + i,
                event_type: 4,
                code: 4,
                value: 1,
            }],
        })
    }));
    let f = Fixture::new(rows);
    let mut w = Worker::open(f.config()).unwrap();
    let id = source(&mut w);
    w.command(Command::Start {
        source: id,
        consent: true,
        stop: StopTrigger::External {},
    })
    .unwrap();
    let until = Instant::now() + Duration::from_secs(4);
    loop {
        assert!(Instant::now() < until, "ignored-report backlog stalled");
        if let Some(e) = w.poll() {
            match e {
                Event::Status(s) if s.reports == 600 => break,
                Event::Status(_) => {}
                other => panic!("{other:?}"),
            }
        }
        thread::sleep(Duration::from_millis(2));
    }
    w.command(Command::Stop).unwrap();
    let mut complete = false;
    loop {
        match next(&mut w) {
            Event::Completed { steps, .. } => {
                assert!(steps.is_empty());
                complete = true;
            }
            Event::Status(_) => {}
            Event::Closed => break,
            other => panic!("{other:?}"),
        }
    }
    assert!(complete);
    assert_eq!(f.drops.load(Ordering::SeqCst), 1);
}
#[test]
fn cancellation_during_admission_restores_no_partial_completed_data() {
    let f = Fixture::new(vec![]);
    let mut w = Worker::open(f.config()).unwrap();
    let id = source(&mut w);
    w.command(Command::Start {
        source: id,
        consent: true,
        stop: StopTrigger::Key { code: 88 },
    })
    .unwrap();
    assert!(matches!(
        next(&mut w),
        Event::Status(RecordingStatus {
            phase: RecordingPhase::Waiting,
            ..
        })
    ));
    w.command(Command::Cancel).unwrap();
    assert!(matches!(next(&mut w), Event::Cancelled));
    assert!(matches!(next(&mut w), Event::Closed));
    assert_eq!(f.drops.load(Ordering::SeqCst), 1);
}
#[test]
fn loss_is_terminal_without_reconnect_or_completed_steps() {
    let f = Fixture::new(vec![
        Read::Started { at_us: 100 },
        key_frame(200, 30, 1),
        Read::Ended,
    ]);
    let mut w = Worker::open(f.config()).unwrap();
    let id = source(&mut w);
    w.command(Command::Start {
        source: id,
        consent: true,
        stop: StopTrigger::Key { code: 88 },
    })
    .unwrap();
    let mut failed = false;
    loop {
        match next(&mut w) {
            Event::Status(_) => {}
            Event::Failed(_) => failed = true,
            Event::Closed => break,
            other => panic!("{other:?}"),
        }
    }
    assert!(failed);
    assert_eq!(f.opens.load(Ordering::SeqCst), 1);
    assert_eq!(f.drops.load(Ordering::SeqCst), 1);
}

// A real authenticated private socket, held inside a metadata-only heartbeat.
// This proves queue/close/drop ordering without input devices or a launcher.
struct HeldPeer {
    root: PathBuf,
    entered: mpsc::Receiver<()>,
    release: mpsc::SyncSender<()>,
    thread: Option<thread::JoinHandle<()>>,
    stop: Arc<AtomicBool>,
}
impl HeldPeer {
    fn new() -> Self {
        use razinux_core::ipc::*;
        use razinux_service::{
            session::state::StateDirectory,
            wire::{read_message, write_message},
        };
        use std::os::unix::{fs::PermissionsExt, net::UnixListener};
        let root = std::env::temp_dir().join(format!("rz-gui-record-peer-{}", ProfileId::new_v4()));
        for p in [&root, &root.join("run"), &root.join("run/razinux")] {
            fs::DirBuilder::new().mode(0o700).create(p).unwrap();
        }
        let identity = StateDirectory::prepare(&root.join("state"))
            .unwrap()
            .identity()
            .unwrap();
        let path = root.join("run/razinux/session.sock");
        let listener = UnixListener::bind(&path).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let cancelled = stop.clone();
        let (entered, at_heartbeat) = mpsc::sync_channel(1);
        let (release, wait) = mpsc::sync_channel(1);
        let thread = thread::spawn(move || {
            let mut socket = loop {
                match listener.accept() {
                    Ok((socket, _)) => break socket,
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        if cancelled.load(Ordering::Acquire) {
                            return;
                        }
                        thread::sleep(Duration::from_millis(1));
                    }
                    Err(e) => panic!("{e}"),
                }
            };
            socket
                .set_read_timeout(Some(Duration::from_secs(4)))
                .unwrap();
            let catalogue = ProfileId::new_v4();
            let source = ProfileId::new_v4();
            loop {
                let Some(request) = read_message::<Request>(&mut socket).unwrap() else {
                    return;
                };
                let held = matches!(request.body, RequestBody::Ping);
                let body = match request.body {
                    RequestBody::Status => ResponseBody::Status(SessionStatus {
                        instance: ProfileId::new_v4(),
                        uptime_ms: 0,
                        active_connections: 1,
                        workspace_ready: true,
                        workspace_directory: Some(identity.clone()),
                        device_control_ready: false,
                        inventory: InventoryStatus::disabled(),
                    }),
                    RequestBody::RecordingSources {} => ResponseBody::RecordingSources {
                        catalogue,
                        count: 1,
                    },
                    RequestBody::RecordingSource {
                        catalogue: id,
                        offset: 0,
                    } => {
                        assert_eq!(id, catalogue);
                        ResponseBody::RecordingSource {
                            catalogue,
                            offset: 0,
                            source: RecordingSource {
                                id: source,
                                path: b"/dev/authored-peer".to_vec(),
                                name: None,
                            },
                        }
                    }
                    RequestBody::Ping => {
                        entered.send(()).unwrap();
                        wait.recv_timeout(Duration::from_secs(4)).unwrap();
                        ResponseBody::Pong {
                            instance: ProfileId::new_v4(),
                        }
                    }
                    other => panic!("No input Start may follow priority Close: {other:?}"),
                };
                if write_message(
                    &mut socket,
                    &Response {
                        version: VERSION,
                        request_id: request.request_id,
                        body,
                    },
                )
                .is_err()
                {
                    return;
                }
                if held {
                    assert!(read_message::<Request>(&mut socket).unwrap().is_none());
                    return;
                }
            }
        });
        Self {
            root,
            entered: at_heartbeat,
            release,
            thread: Some(thread),
            stop,
        }
    }
    fn config(&self) -> ServiceConfig {
        ServiceConfig {
            runtime: self.root.join("run"),
            state: self.root.join("state"),
            executable: "/does/not/launch".into(),
            devices: false,
        }
    }
}
impl Drop for HeldPeer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        let _ = self.release.try_send(());
        self.thread.take().unwrap().join().unwrap();
        fs::remove_dir_all(&self.root).unwrap();
    }
}
#[test]
fn priority_close_beats_a_start_queued_during_a_held_heartbeat() {
    let peer = HeldPeer::new();
    let mut w = Worker::open(peer.config()).unwrap();
    let id = source(&mut w);
    peer.entered.recv_timeout(Duration::from_secs(3)).unwrap();
    w.command(Command::Start {
        source: id,
        consent: true,
        stop: StopTrigger::Key { code: 88 },
    })
    .unwrap();
    let now = Instant::now();
    w.command(Command::Close).unwrap();
    assert!(now.elapsed() < Duration::from_millis(100));
    peer.release.send(()).unwrap();
    assert!(matches!(next(&mut w), Event::Closed));
}
#[test]
fn drop_never_joins_an_inflight_rpc_and_socket_closes_after_that_reply() {
    let peer = HeldPeer::new();
    let mut w = Worker::open(peer.config()).unwrap();
    source(&mut w);
    peer.entered.recv_timeout(Duration::from_secs(3)).unwrap();
    let state = w.shared.clone();
    let now = Instant::now();
    drop(w);
    assert!(now.elapsed() < Duration::from_millis(100));
    peer.release.send(()).unwrap();
    let until = Instant::now() + Duration::from_secs(3);
    while !state.finished.load(Ordering::Acquire) {
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(1));
    }
}
