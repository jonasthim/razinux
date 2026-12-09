use razinux_service::isolated_worker::WorkerPool;
use std::{process::Command, sync::atomic::AtomicBool, time::Duration};
#[test]
fn actual_internal_worker_rejects_a_query_before_initialisation_without_opening_hardware() {
    let pool = WorkerPool::new(1).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_razinux"));
    command
        .arg("--internal-device-worker")
        .arg(std::process::id().to_string());
    let mut worker = pool.spawn("isolated-uninitialised-test", command).unwrap();
    let reply = worker
        .exchange(
            br#"{"operation":"query","query":{"query":"firmware_version"}}"#,
            Duration::from_secs(3),
            &AtomicBool::new(false),
        )
        .unwrap();
    let reply: serde_json::Value = serde_json::from_slice(&reply).unwrap();
    assert_eq!(reply["result"], "failed");
    assert!(reply["message"].as_str().unwrap().contains("initialised"));
}
#[test]
fn actual_internal_worker_reports_a_kernel_parent_termination_guard_before_device_init() {
    let pool = WorkerPool::new(1).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_razinux"));
    command
        .arg("--internal-device-worker")
        .arg(std::process::id().to_string());
    let mut worker = pool.spawn("isolated-parent-guard-test", command).unwrap();
    let bytes = worker
        .exchange(
            br#"{"operation":"hello"}"#,
            Duration::from_secs(3),
            &AtomicBool::new(false),
        )
        .unwrap();
    let reply: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(reply["result"], "hello");
    assert_eq!(reply["parent_pid"], std::process::id());
    assert_eq!(reply["termination_guard"], true);
}
#[test]
fn a_changed_parent_is_refused_before_any_device_initialisation() {
    let pool = WorkerPool::new(1).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_razinux"));
    command.args(["--internal-device-worker", "1"]);
    let mut worker = pool.spawn("wrong-parent-test", command).unwrap();
    assert!(
        worker
            .exchange(
                br#"{"operation":"hello"}"#,
                Duration::from_secs(3),
                &AtomicBool::new(false)
            )
            .is_err()
    );
}
#[test]
fn a_real_worker_exits_and_is_reaped_after_its_launching_parent_disappears() {
    let code = r#"
import ctypes as C,json,os,signal,struct,subprocess,sys,time
libc=C.CDLL(None,use_errno=True)
libc.prctl.argtypes=[C.c_int,C.c_ulong,C.c_ulong,C.c_ulong,C.c_ulong]
assert libc.prctl(36,1,0,0,0)==0
readfd,writefd=os.pipe()
parent=os.fork()
if parent==0:
    try:
        os.close(readfd)
        worker=subprocess.Popen([sys.argv[1],'--internal-device-worker',str(os.getpid())],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL)
        os.write(writefd,str(worker.pid).encode());os.close(writefd)
        signal.alarm(3)
        request={'version':1,'id':1,'bytes':list(b'{"operation":"hello"}')}
        body=json.dumps(request).encode()
        worker.stdin.write(struct.pack('<I',len(body))+body);worker.stdin.flush()
        size=struct.unpack('<I',worker.stdout.read(4))[0]
        message=json.loads(worker.stdout.read(size));reply=json.loads(bytes(message['bytes']))
        assert reply['result']=='hello' and reply['termination_guard'] is True and reply['parent_pid']==os.getpid()
        os._exit(0)
    except BaseException:
        os._exit(1)
os.close(writefd)
worker=int(os.read(readfd,32));os.close(readfd)
parent_reaped=False;worker_reaped=False
try:
    _,status=os.waitpid(parent,0);parent_reaped=True
    assert os.WIFEXITED(status) and os.WEXITSTATUS(status)==0
    until=time.monotonic()+3
    while time.monotonic()<until:
        waited,status=os.waitpid(worker,os.WNOHANG)
        if waited==worker:
            worker_reaped=True;break
        time.sleep(.01)
    assert worker_reaped,'hardware worker survived launching-parent exit'
    assert os.WIFSIGNALED(status) or (os.WIFEXITED(status) and os.WEXITSTATUS(status)==0)
finally:
    for pid,reaped in [(parent,parent_reaped),(worker,worker_reaped)]:
        if not reaped:
            try:
                waited,_=os.waitpid(pid,os.WNOHANG)
                if waited==0:
                    os.kill(pid,signal.SIGKILL);os.waitpid(pid,0)
            except ChildProcessError:
                pass
"#;
    let result = Command::new("/usr/bin/python3")
        .args(["-u", "-c", code])
        .arg(env!("CARGO_BIN_EXE_razinux"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
