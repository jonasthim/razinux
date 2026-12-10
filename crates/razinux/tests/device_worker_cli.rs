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

#[cfg(target_os = "linux")]
#[test]
fn loaded_image_workers_survive_an_unlinked_or_replaced_cli_without_substitution() {
    // The real internal worker pins the copied image while its pathname changes.
    // A fresh private resident starts from that loaded image, so its first inventory
    // must re-exec after deletion (no cached/pre-deletion capture can satisfy this).
    let code = r#"
import ctypes as C,json,os,pathlib,shutil,signal,struct,subprocess,sys,tempfile,time
assert os.geteuid()!=0
assert C.CDLL(None).prctl(36,1,0,0,0)==0
binary=pathlib.Path(sys.argv[1])
def exchange(child,operation):
    body=json.dumps({'version':1,'id':1,'bytes':list(json.dumps(operation).encode())}).encode()
    signal.alarm(3)
    try:
        child.stdin.write(struct.pack('<I',len(body))+body);child.stdin.flush()
        size=struct.unpack('<I',child.stdout.read(4))[0];assert size<=4096
        return json.loads(bytes(json.loads(child.stdout.read(size))['bytes']))
    finally:signal.alarm(0)
for replace in [False,True]:
    with tempfile.TemporaryDirectory(prefix='rz-loaded-worker-')as directory:
        root=pathlib.Path(directory);image=root/'razinux';shutil.copy2(binary,image)
        marker=root/'substitution';runtime=root/'runtime';runtime.mkdir(mode=0o700)
        holder=None;resident=None
        try:
            holder=subprocess.Popen([str(image),'--internal-device-worker',str(os.getpid())],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
            hello=exchange(holder,{'operation':'hello'})
            assert hello=={'result':'hello','parent_pid':os.getpid(),'termination_guard':True},hello
            pinned=pathlib.Path('/proc')/str(holder.pid)/'exe';identity=pinned.stat()
            assert pinned.read_bytes()==binary.read_bytes()
            if replace:
                substitute=root/'replacement';substitute.write_text('#!/bin/sh\nprintf substituted > "'+str(marker)+'"\nexit 71\n');substitute.chmod(0o700);os.replace(substitute,image)
            else:image.unlink()
            assert os.readlink(pinned)==str(image)+' (deleted)'
            env=dict(os.environ,XDG_RUNTIME_DIR=str(runtime),XDG_STATE_HOME=str(root/'state'),XDG_CONFIG_HOME=str(root/'config'),XDG_DATA_HOME=str(root/'data'))
            resident=subprocess.Popen([str(pinned),'service','run','--devices','native','--runtime-dir',str(runtime),'--state-dir',str(root/'state')],env=env,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE)
            until=time.monotonic()+8;observed=None
            while time.monotonic()<until:
                assert resident.poll()is None,'private resident exited before metadata completion'
                result=subprocess.run([str(binary),'service','inventory','--runtime-dir',str(runtime)],env=env,capture_output=True,text=True,timeout=3)
                if 'Inventory: ready' in result.stdout:
                    assert result.returncode==0;observed='ready';break
                if 'Inventory: unavailable' in result.stdout:
                    # Kernels without a hidraw class must expose the genuine typed
                    # metadata failure, never an executable-spawn/handshake failure.
                    assert 'HID metadata discovery failed:' in result.stdout,(result.stdout,result.stderr)
                    assert result.returncode!=0;observed='typed metadata error';break
                time.sleep(.01)
            assert observed is not None,'metadata worker did not finish'
            if not replace and pathlib.Path('/sys/class/input').is_dir():
                # Exercise only source listing. Neither path opens a capture stream.
                picker=subprocess.run([str(binary),'recording-sources','--runtime-dir',str(runtime)],env=env,capture_output=True,text=True,timeout=4)
                assert picker.returncode==0,picker.stderr
                direct=subprocess.run([str(pinned),'input-sources','--json'],env=env,capture_output=True,text=True,timeout=12)
                assert direct.returncode==0,direct.stderr
                assert isinstance(json.loads(direct.stdout)['sources'],list)
            own=pathlib.Path('/proc')/str(resident.pid)/'exe'
            assert (own.stat().st_dev,own.stat().st_ino)==(identity.st_dev,identity.st_ino)
            assert not marker.exists(),'replacement executable was invoked'
            stopped=subprocess.run([str(binary),'service','stop','--runtime-dir',str(runtime)],env=env,capture_output=True,timeout=3)
            assert stopped.returncode==0 and resident.wait(timeout=5)==0
            holder.stdin.close();assert holder.wait(timeout=3)==0
            print(('replaced'if replace else'unlinked')+': guarded original image -> '+observed)
        finally:
            for child in [resident,holder]:
                if child and child.poll()is None:
                    child.terminate()
                    try:child.wait(timeout=3)
                    except subprocess.TimeoutExpired:child.kill();child.wait(timeout=3)
                if child:
                    for stream in [child.stdin,child.stdout,child.stderr]:
                        if stream:stream.close()
            end=time.monotonic()+3
            while True:
                try:pid,status=os.waitpid(-1,os.WNOHANG)
                except ChildProcessError:break
                if pid:continue
                assert time.monotonic()<end,'owned worker descendant was not reaped'
                time.sleep(.01)
"#;
    let result = Command::new("/usr/bin/python3")
        .args(["-u", "-c", code])
        .arg(env!("CARGO_BIN_EXE_razinux"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    print!("{}", String::from_utf8_lossy(&result.stdout));
}
