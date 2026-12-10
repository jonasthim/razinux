//! Project admission rules over owned inert peers. Native comparison is separate.
use super::{CaptureSession, RecorderInput, RecorderRead, RecorderWait, Selection};
use razinux_platform::{input_capture::*, input_sources::InputNodeStamp};
use razinux_service::isolated_worker::WorkerPool;
use serde_json::{Value, json};
use std::{
    io,
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

type Step = (&'static str, Value, u64);
#[test]
fn caller_absolute_deadline_bounds_the_real_worker_exchange_and_retires_it() {
    let (mut input, pool) = gate(vec![
        pending(false),
        observe(100, 101, &[]),
        (
            "poll",
            json!({"result":"pending","partial_frame":false}),
            150,
        ),
    ]);
    assert!(matches!(
        poll(&mut input).unwrap(),
        RecorderRead::Started { .. }
    ));
    let until = Instant::now() + Duration::from_millis(30);
    assert!(input.poll_before(until, &AtomicBool::new(false)).is_err());
    assert_eq!(
        poll(&mut input).unwrap(),
        RecorderRead::Input(CaptureRead::Closed)
    );
    empty(&pool);
}
const PEER: &str = r#"import json,struct,sys,os,time
steps=json.loads(sys.argv[1])
while True:
 h=sys.stdin.buffer.read(4)
 if not h:break
 m=json.loads(sys.stdin.buffer.read(struct.unpack('<I',h)[0]))
 q=json.loads(bytes(m['bytes']));op=q['operation']
 if op=='hello':r={'result':'hello','parent_pid':os.getppid(),'termination_guard':True}
 elif op=='open':r={'result':'ready'}
 else:
  expected,r,delay=steps.pop(0)
  if op!=expected:raise RuntimeError('Unexpected operation')
  if delay:time.sleep(delay/1000)
 payload=json.dumps(r).encode();out=json.dumps({'version':1,'id':m['id'],'bytes':list(payload)}).encode()
 sys.stdout.buffer.write(struct.pack('<I',len(out))+out);sys.stdout.buffer.flush()
"#;
fn selection() -> Selection {
    Selection {
        path: b"/unused-admission-fixture".to_vec(),
        identity: InputIdentity {
            bus: 6,
            vendor: 0,
            product: 0,
            version: 1,
        },
        node: InputNodeStamp {
            filesystem: 6,
            inode: 137,
            device: 3394,
        },
    }
}
fn session(steps: Vec<Step>) -> (CaptureSession, WorkerPool) {
    let pool = WorkerPool::new(1).unwrap();
    let mut command = Command::new("python3");
    command
        .args(["-I", "-B", "-u", "-c", PEER])
        .arg(serde_json::to_string(&steps).unwrap());
    let worker = pool.spawn("admission-fixture", command).unwrap();
    // These state-machine fixtures use logical timestamps. Independent live
    // peer/guest tests exercise the default real receipt clock.
    let mut before = true;
    let client = CaptureSession::from_worker_with_clock(
        worker,
        &selection(),
        Instant::now() + Duration::from_secs(3),
        &AtomicBool::new(false),
        move || {
            let value = if before { 0 } else { u64::MAX };
            before = !before;
            Ok(value)
        },
    )
    .unwrap();
    (client, pool)
}
fn gate(steps: Vec<Step>) -> (RecorderInput, WorkerPool) {
    let (client, pool) = session(steps);
    (
        RecorderInput::from_session(client, Instant::now() + Duration::from_secs(3)),
        pool,
    )
}
fn pending(partial: bool) -> Step {
    (
        "poll",
        json!({"result":"pending","partial_frame":partial}),
        0,
    )
}
fn observe(before: u64, after: u64, codes: &[u16]) -> Step {
    (
        "observe",
        json!({"result":"observed","observation":{"before_us":before,"after_us":after,"codes":codes}}),
        0,
    )
}
fn sample(at: u64, value: i32) -> InputSample {
    InputSample {
        at_us: at,
        event_type: 1,
        code: 30,
        value,
    }
}
fn frame(id: u64, report: u64, events: Vec<InputSample>) -> Step {
    (
        "poll",
        json!({"result":"frame","frame":id,"offset":0,"total":events.len(),"report_at_us":report,"events":events}),
        0,
    )
}
fn poll(input: &mut RecorderInput) -> io::Result<RecorderRead> {
    input.poll(Duration::from_secs(1), &AtomicBool::new(false))
}
fn empty(pool: &WorkerPool) {
    let until = Instant::now() + Duration::from_secs(3);
    while pool.active_count() != 0 && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(pool.active_count(), 0);
}

#[test]
fn admission_waits_for_preheld_release_and_discards_prestart_frames() {
    let (mut input, pool) = gate(vec![
        pending(false),
        observe(100, 101, &[30]),
        frame(1, 110, vec![sample(110, 0)]),
        pending(false),
        observe(120, 121, &[]),
        frame(2, 130, vec![sample(130, 1)]),
    ]);
    let RecorderRead::Waiting(RecorderWait::HeldKeys(keys)) = poll(&mut input).unwrap() else {
        panic!("held input must wait")
    };
    assert_eq!(keys.iter().map(|k| k.code()).collect::<Vec<_>>(), [30]);
    assert_eq!(
        poll(&mut input).unwrap(),
        RecorderRead::Waiting(RecorderWait::QueuedFrame)
    );
    assert_eq!(
        poll(&mut input).unwrap(),
        RecorderRead::Started { at_us: 121 }
    );
    assert_eq!(
        poll(&mut input).unwrap(),
        RecorderRead::Input(CaptureRead::Frame(InputFrame {
            report_at_us: 130,
            events: vec![sample(130, 1)]
        }))
    );
    input.close();
    empty(&pool);
}

#[test]
fn partial_and_queued_frames_are_not_started_or_observed_prematurely() {
    let (mut input, pool) = gate(vec![
        pending(true),
        frame(1, 10, vec![sample(9, 1), sample(10, 0)]),
        pending(false),
        observe(20, 21, &[]),
    ]);
    assert_eq!(
        poll(&mut input).unwrap(),
        RecorderRead::Waiting(RecorderWait::PartialFrame)
    );
    assert_eq!(
        poll(&mut input).unwrap(),
        RecorderRead::Waiting(RecorderWait::QueuedFrame)
    );
    assert_eq!(
        poll(&mut input).unwrap(),
        RecorderRead::Started { at_us: 21 }
    );
    input.close();
    empty(&pool);
}

#[test]
fn clean_or_completed_preopen_input_starts_without_fabricated_history() {
    let (mut input, pool) = gate(vec![
        pending(false),
        observe(100, 101, &[]),
        frame(1, 110, vec![sample(110, 1)]),
        frame(2, 120, vec![sample(120, 0)]),
    ]);
    assert_eq!(
        poll(&mut input).unwrap(),
        RecorderRead::Started { at_us: 101 }
    );
    for (at, value) in [(110, 1), (120, 0)] {
        assert_eq!(
            poll(&mut input).unwrap(),
            RecorderRead::Input(CaptureRead::Frame(InputFrame {
                report_at_us: at,
                events: vec![sample(at, value)]
            }))
        );
    }
    input.close();
    empty(&pool);
}

#[test]
fn an_empty_snapshot_does_not_allow_a_later_backdated_sample_report_or_empty_frame() {
    for (report, events) in [
        (120, vec![sample(109, 1)]),
        (109, vec![sample(109, 1)]),
        (109, vec![]),
    ] {
        let (mut input, pool) = gate(vec![
            pending(false),
            observe(100, 110, &[]),
            frame(1, report, events),
        ]);
        assert_eq!(
            poll(&mut input).unwrap(),
            RecorderRead::Started { at_us: 110 }
        );
        assert_eq!(
            poll(&mut input).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(
            poll(&mut input).unwrap(),
            RecorderRead::Input(CaptureRead::Closed)
        );
        empty(&pool);
    }
}

#[test]
fn exact_microsecond_boundary_and_poststart_partial_state_are_preserved() {
    let (mut input, pool) = gate(vec![
        pending(false),
        observe(110, 110, &[]),
        frame(1, 110, vec![]),
        pending(true),
        frame(2, 110, vec![sample(110, 1)]),
    ]);
    assert_eq!(
        poll(&mut input).unwrap(),
        RecorderRead::Started { at_us: 110 }
    );
    assert_eq!(
        poll(&mut input).unwrap(),
        RecorderRead::Input(CaptureRead::Frame(InputFrame {
            report_at_us: 110,
            events: vec![]
        }))
    );
    assert_eq!(
        poll(&mut input).unwrap(),
        RecorderRead::Input(CaptureRead::Pending {
            partial_frame: true
        })
    );
    assert_eq!(
        poll(&mut input).unwrap(),
        RecorderRead::Input(CaptureRead::Frame(InputFrame {
            report_at_us: 110,
            events: vec![sample(110, 1)]
        }))
    );
    input.close();
    empty(&pool);
}

#[test]
fn observation_clock_cannot_regress_across_retries_or_predate_a_drained_report() {
    let cases = vec![
        vec![
            pending(false),
            observe(100, 110, &[30]),
            pending(false),
            observe(109, 120, &[]),
        ],
        vec![
            frame(1, 200, vec![]),
            pending(false),
            observe(100, 199, &[]),
        ],
        vec![
            frame(1, 200, vec![]),
            pending(false),
            observe(199, 201, &[]),
        ],
    ];
    for steps in cases {
        let (mut input, pool) = gate(steps);
        assert!(matches!(
            poll(&mut input).unwrap(),
            RecorderRead::Waiting(_)
        ));
        assert_eq!(
            poll(&mut input).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(
            poll(&mut input).unwrap(),
            RecorderRead::Input(CaptureRead::Closed)
        );
        empty(&pool);
    }
}

#[test]
fn observation_may_begin_at_the_drained_report_at_microsecond_resolution() {
    let (mut input, pool) = gate(vec![
        frame(1, 200, vec![]),
        pending(false),
        observe(200, 200, &[]),
    ]);
    assert_eq!(
        poll(&mut input).unwrap(),
        RecorderRead::Waiting(RecorderWait::QueuedFrame)
    );
    assert_eq!(
        poll(&mut input).unwrap(),
        RecorderRead::Started { at_us: 200 }
    );
    input.close();
    empty(&pool);
}

#[test]
fn original_arming_deadline_survives_multiple_polls_and_observation_io() {
    let (client, pool) = session(vec![
        pending(false),
        observe(100, 101, &[30]),
        pending(false),
        observe(110, 111, &[]),
    ]);
    let until = Instant::now() + Duration::from_millis(80);
    let mut input = RecorderInput::from_session(client, until);
    assert!(matches!(
        poll(&mut input).unwrap(),
        RecorderRead::Waiting(_)
    ));
    std::thread::sleep(until.saturating_duration_since(Instant::now()) + Duration::from_millis(1));
    assert_eq!(
        poll(&mut input).unwrap_err().kind(),
        io::ErrorKind::TimedOut
    );
    empty(&pool);

    let mut delayed = observe(100, 101, &[]);
    delayed.2 = 150;
    let (client, pool) = session(vec![pending(false), delayed]);
    let mut input = RecorderInput::from_session(client, Instant::now() + Duration::from_millis(60));
    assert_eq!(
        poll(&mut input).unwrap_err().kind(),
        io::ErrorKind::TimedOut
    );
    empty(&pool);
}

#[test]
fn admitted_capture_uses_new_poll_budget_after_arming_deadline_has_passed() {
    let (client, pool) = session(vec![
        pending(false),
        observe(100, 101, &[]),
        frame(1, 120, vec![sample(120, 1)]),
    ]);
    let until = Instant::now() + Duration::from_millis(100);
    let mut input = RecorderInput::from_session(client, until);
    assert_eq!(
        poll(&mut input).unwrap(),
        RecorderRead::Started { at_us: 101 }
    );
    std::thread::sleep(until.saturating_duration_since(Instant::now()) + Duration::from_millis(1));
    assert!(matches!(
        poll(&mut input).unwrap(),
        RecorderRead::Input(CaptureRead::Frame(_))
    ));
    input.close();
    empty(&pool);
}

#[test]
fn cancellation_expiry_and_explicit_close_retire_the_session() {
    for start in [false, true] {
        let steps = if start {
            vec![pending(false), observe(100, 101, &[])]
        } else {
            vec![]
        };
        let (mut input, pool) = gate(steps);
        if start {
            assert!(matches!(
                poll(&mut input).unwrap(),
                RecorderRead::Started { .. }
            ));
        }
        let cancel = AtomicBool::new(true);
        assert_eq!(
            input
                .poll(Duration::from_secs(1), &cancel)
                .unwrap_err()
                .kind(),
            io::ErrorKind::ConnectionAborted
        );
        cancel.store(false, Ordering::Release);
        assert_eq!(
            poll(&mut input).unwrap(),
            RecorderRead::Input(CaptureRead::Closed)
        );
        empty(&pool);
    }
    let (mut input, pool) = gate(vec![]);
    input.close();
    assert_eq!(
        input.poll(Duration::ZERO, &AtomicBool::new(false)).unwrap(),
        RecorderRead::Input(CaptureRead::Closed)
    );
    empty(&pool);
}

#[test]
fn invalid_live_poll_budgets_retire_even_with_cancellation_and_do_not_resume() {
    for started in [false, true] {
        for cancel in [false, true] {
            for timeout in [Duration::ZERO, Duration::from_secs(31)] {
                let mut steps = vec![];
                if started {
                    steps.extend([pending(false), observe(100, 101, &[])]);
                }
                steps.extend([pending(false), observe(110, 111, &[])]);
                let (mut input, pool) = gate(steps);
                if started {
                    assert!(matches!(
                        poll(&mut input).unwrap(),
                        RecorderRead::Started { .. }
                    ));
                }
                assert_eq!(
                    input
                        .poll(timeout, &AtomicBool::new(cancel))
                        .unwrap_err()
                        .kind(),
                    io::ErrorKind::InvalidInput
                );
                assert_eq!(
                    poll(&mut input).unwrap(),
                    RecorderRead::Input(CaptureRead::Closed)
                );
                empty(&pool);
            }
        }
    }
}

#[test]
fn loss_end_and_closed_remain_terminal_before_or_after_admission() {
    for (reply, expected) in [
        (
            json!({"result":"lost","reason":"syn_dropped"}),
            CaptureRead::Lost(InputLoss::SynDropped),
        ),
        (
            json!({"result":"ended","reason":"unavailable","partial_frame_discarded":true}),
            CaptureRead::Ended {
                reason: InputEnd::Unavailable,
                partial_frame_discarded: true,
            },
        ),
        (json!({"result":"closed"}), CaptureRead::Closed),
    ] {
        for started in [false, true] {
            let mut steps = vec![];
            if started {
                steps.extend([pending(false), observe(100, 101, &[])]);
            }
            steps.push(("poll", reply.clone(), 0));
            let (mut input, pool) = gate(steps);
            if started {
                assert!(matches!(
                    poll(&mut input).unwrap(),
                    RecorderRead::Started { .. }
                ));
            }
            assert_eq!(
                poll(&mut input).unwrap(),
                RecorderRead::Input(expected.clone())
            );
            assert_eq!(
                poll(&mut input).unwrap(),
                RecorderRead::Input(CaptureRead::Closed)
            );
            empty(&pool);
        }
    }
}
