use razinux_service::isolated_worker::{MAX_BODY, WorkerPool};
use std::{
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};
fn python(code: &str) -> Command {
    let mut command = Command::new("/usr/bin/python3");
    command.args(["-u", "-c", code]);
    command
}
const ECHO: &str = r#"
import sys,struct,json
while True:
    header=sys.stdin.buffer.read(4)
    if not header:break
    message=json.loads(sys.stdin.buffer.read(struct.unpack('<I',header)[0]))
    body=json.dumps(message).encode()
    sys.stdout.buffer.write(struct.pack('<I',len(body))+body)
    sys.stdout.buffer.flush()
"#;
fn await_empty(pool: &WorkerPool) {
    let until = Instant::now() + Duration::from_secs(3);
    while pool.active_count() != 0 && Instant::now() < until {
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(pool.active_count(), 0, "owned children not reaped");
}
#[test]
fn native_worker_serialises_correlated_exchanges_and_maximum_body() {
    let pool = WorkerPool::new(1).unwrap();
    let mut worker = pool.spawn("generation-a", python(ECHO)).unwrap();
    let cancel = AtomicBool::new(false);
    for bytes in [vec![42], vec![255; MAX_BODY], vec![]] {
        assert_eq!(
            worker
                .exchange(&bytes, Duration::from_secs(3), &cancel)
                .unwrap(),
            bytes
        );
    }
    assert!(worker.is_usable());
    drop(worker);
    await_empty(&pool);
}
#[test]
fn terminal_reply_cleanup_releases_the_generation_before_a_follow_up() {
    let pool = WorkerPool::new(1).unwrap();
    let mut worker = pool.spawn("one-shot", python(ECHO)).unwrap();
    let cancel = AtomicBool::new(false);
    let until = Instant::now() + Duration::from_secs(3);
    assert_eq!(
        worker.exchange_until(b"verified", until, &cancel).unwrap(),
        b"verified"
    );
    worker.finish_one_shot(until, &cancel).unwrap();
    assert_eq!(pool.active_count(), 0);
    drop(pool.spawn("one-shot", python(ECHO)).unwrap());
    await_empty(&pool);
}
#[test]
fn terminal_reply_cleanup_reclaims_workers_that_timeout_cancel_or_fail() {
    use std::io::ErrorKind;
    for (after_input, cancellation, expected) in [
        ("import time; time.sleep(30)", false, ErrorKind::TimedOut),
        (
            "import time; time.sleep(30)",
            true,
            ErrorKind::ConnectionAborted,
        ),
        ("sys.exit(19)", false, ErrorKind::Other),
    ] {
        let pool = WorkerPool::new(1).unwrap();
        let code = format!("{ECHO}\n{after_input}");
        let mut worker = pool.spawn("one-shot", python(&code)).unwrap();
        let cancel = AtomicBool::new(false);
        assert_eq!(
            worker
                .exchange(b"terminal", Duration::from_secs(3), &cancel)
                .unwrap(),
            b"terminal"
        );
        assert!(pool.spawn("one-shot", python(ECHO)).is_err());
        let error = thread::scope(|scope| {
            if cancellation {
                scope.spawn(|| {
                    thread::sleep(Duration::from_millis(30));
                    cancel.store(true, Ordering::Release);
                });
            }
            let budget = if expected == ErrorKind::TimedOut {
                Duration::from_millis(100)
            } else {
                Duration::from_secs(3)
            };
            worker
                .finish_one_shot(Instant::now() + budget, &cancel)
                .unwrap_err()
        });
        assert_eq!(error.kind(), expected, "{error}");
        if expected == ErrorKind::Other {
            assert!(error.to_string().contains("19"), "{error}");
        }
        await_empty(&pool);
        drop(pool.spawn("one-shot", python(ECHO)).unwrap());
        await_empty(&pool);
    }
}
#[test]
fn capacity_and_generation_leases_include_owned_children() {
    assert!(WorkerPool::new(0).is_err());
    assert!(WorkerPool::new(17).is_err());
    let pool = WorkerPool::new(2).unwrap();
    let a = pool.spawn("a", python(ECHO)).unwrap();
    assert!(pool.spawn("a", python(ECHO)).is_err());
    let b = pool.spawn("b", python(ECHO)).unwrap();
    assert!(pool.spawn("c", python(ECHO)).is_err());
    drop((a, b));
    await_empty(&pool);
    let c = pool.spawn("a", python(ECHO)).unwrap();
    drop(c);
    await_empty(&pool);
}
#[test]
fn invalid_inputs_and_spawn_failure_do_not_poison_a_usable_worker_or_leak_slots() {
    let pool = WorkerPool::new(1).unwrap();
    assert!(
        pool.spawn("a", Command::new("/nonexistent/razinux-worker"))
            .is_err()
    );
    assert_eq!(pool.active_count(), 0);
    let mut worker = pool.spawn("a", python(ECHO)).unwrap();
    let cancel = AtomicBool::new(false);
    assert!(
        worker
            .exchange(&vec![0; MAX_BODY + 1], Duration::from_secs(1), &cancel)
            .is_err()
    );
    assert!(
        worker
            .exchange(&[], Duration::from_secs(31), &cancel)
            .is_err()
    );
    assert!(worker.is_usable());
    assert_eq!(
        worker
            .exchange(b"valid", Duration::from_secs(3), &cancel)
            .unwrap(),
        b"valid"
    );
    drop(worker);
    await_empty(&pool);
}
#[test]
fn blocked_response_times_out_invalidates_and_is_not_automatically_replayed() {
    let pool = WorkerPool::new(1).unwrap();
    let mut worker = pool
        .spawn("a", python("import time; time.sleep(30)"))
        .unwrap();
    let start = Instant::now();
    let error = worker
        .exchange(b"once", Duration::from_millis(100), &AtomicBool::new(false))
        .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
    assert!(start.elapsed() < Duration::from_secs(2));
    assert!(!worker.is_usable());
    assert!(
        worker
            .exchange(b"again", Duration::from_secs(1), &AtomicBool::new(false))
            .is_err()
    );
    await_empty(&pool);
}
#[test]
fn external_cancellation_aborts_a_blocked_exchange_and_reaps_its_child() {
    let pool = WorkerPool::new(1).unwrap();
    let mut worker = pool
        .spawn("a", python("import time; time.sleep(30)"))
        .unwrap();
    let cancel = AtomicBool::new(false);
    thread::scope(|s| {
        s.spawn(|| {
            thread::sleep(Duration::from_millis(100));
            cancel.store(true, Ordering::Release);
        });
        let start = Instant::now();
        let error = worker
            .exchange(b"once", Duration::from_secs(10), &cancel)
            .unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::ConnectionAborted);
        assert!(start.elapsed() < Duration::from_secs(2));
    });
    assert!(!worker.is_usable());
    await_empty(&pool);
}
#[test]
fn malformed_or_uncorrelated_responses_and_crashes_invalidate_without_reuse() {
    let bad = [
        "sys.stdout.buffer.write(struct.pack('<I',65537))",
        "sys.stdout.buffer.write(struct.pack('<I',0))",
        "sys.stdout.buffer.write(struct.pack('<I',10)+b'{}')",
        "sys.stdout.buffer.write(struct.pack('<I',1)+b'{')",
        "message['id']+=1; body=json.dumps(message).encode(); sys.stdout.buffer.write(struct.pack('<I',len(body))+body)",
        "message['version']+=1; body=json.dumps(message).encode(); sys.stdout.buffer.write(struct.pack('<I',len(body))+body)",
        "message['bytes']=[0]*4097; body=json.dumps(message).encode(); sys.stdout.buffer.write(struct.pack('<I',len(body))+body)",
        "message['extra']=True; body=json.dumps(message).encode(); sys.stdout.buffer.write(struct.pack('<I',len(body))+body)",
        "sys.exit(19)",
    ];
    for response in bad {
        let pool = WorkerPool::new(1).unwrap();
        let code = format!(
            "import sys,struct,json\nheader=sys.stdin.buffer.read(4)\nmessage=json.loads(sys.stdin.buffer.read(struct.unpack('<I',header)[0]))\n{response}\nsys.stdout.buffer.flush()\n"
        );
        let mut worker = pool.spawn("a", python(&code)).unwrap();
        assert!(
            worker
                .exchange(b"once", Duration::from_secs(3), &AtomicBool::new(false))
                .is_err(),
            "accepted {response}"
        );
        assert!(!worker.is_usable());
        assert!(
            worker
                .exchange(b"again", Duration::from_secs(1), &AtomicBool::new(false))
                .is_err()
        );
        await_empty(&pool);
    }
}
#[test]
fn trickled_partial_reply_cannot_extend_the_absolute_operation_deadline() {
    let pool = WorkerPool::new(1).unwrap();
    let code = r#"
import sys,struct,json,time
header=sys.stdin.buffer.read(4)
message=json.loads(sys.stdin.buffer.read(struct.unpack('<I',header)[0]))
body=json.dumps(message).encode()
for byte in struct.pack('<I',len(body))+body:
    sys.stdout.buffer.write(bytes([byte]));sys.stdout.buffer.flush();time.sleep(.03)
"#;
    let mut worker = pool.spawn("a", python(code)).unwrap();
    let start = Instant::now();
    assert_eq!(
        worker
            .exchange(b"slow", Duration::from_millis(160), &AtomicBool::new(false))
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::TimedOut
    );
    assert!(start.elapsed() < Duration::from_secs(2));
    assert!(!worker.is_usable());
    await_empty(&pool);
}
#[test]
fn dropping_a_worker_does_not_terminate_an_unrelated_child() {
    let mut unrelated = python("import time; time.sleep(30)").spawn().unwrap();
    let pool = WorkerPool::new(1).unwrap();
    let worker = pool.spawn("a", python(ECHO)).unwrap();
    drop(worker);
    await_empty(&pool);
    assert!(unrelated.try_wait().unwrap().is_none());
    unrelated.kill().unwrap();
    unrelated.wait().unwrap();
}
