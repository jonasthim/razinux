//! Bounded subprocess supervision, independent of any physical device adapter.
//!
//! An exchange failure is an uncertain outcome. The caller must observe state
//! before deciding on another operation; this module never replays requests.
use crate::wire::{self, read_message, write_message};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    io,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Sender},
    },
    thread,
    time::{Duration, Instant},
};
mod pipe;
mod reaper;
use pipe::{DeadlinePipe, nonblocking};

pub const MAX_BODY: usize = 4096;
pub const VERSION: u16 = 1;
const MAX_EXCHANGE: Duration = Duration::from_secs(30);

/// Internal transport envelope. Device workers must additionally validate their
/// typed operation; these opaque bytes are never raw HID reports by themselves.
#[derive(Debug, Serialize)]
pub struct Message {
    pub version: u16,
    pub id: u64,
    pub bytes: Vec<u8>,
}
impl<'de> Deserialize<'de> for Message {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            version: u16,
            id: u64,
            bytes: Vec<u8>,
        }
        struct Object;
        impl<'de> serde::de::Visitor<'de> for Object {
            type Value = Message;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a named worker message object")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(self, map: A) -> Result<Message, A::Error> {
                let f = Fields::deserialize(serde::de::value::MapAccessDeserializer::new(map))?;
                Ok(Message {
                    version: f.version,
                    id: f.id,
                    bytes: f.bytes,
                })
            }
        }
        deserializer.deserialize_map(Object)
    }
}

struct Inner {
    keys: Mutex<HashSet<String>>,
    maximum: usize,
    retired: Sender<Retired>,
    alive: Arc<AtomicBool>,
}
struct Permit {
    inner: Arc<Inner>,
    key: String,
}
impl Drop for Permit {
    fn drop(&mut self) {
        self.inner
            .keys
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&self.key);
    }
}
struct Retired {
    child: Child,
    _permit: Permit,
}
/// Construct one pool for the service. Its capacity includes retiring children,
/// even if a kernel operation has not yet responded to the termination signal.
#[derive(Clone)]
pub struct WorkerPool(Arc<Inner>);
impl WorkerPool {
    pub fn new(maximum: usize) -> io::Result<Self> {
        if !(1..=16).contains(&maximum) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Worker capacity must be 1..16",
            ));
        }
        let (retired, rx) = mpsc::channel();
        let alive = Arc::new(AtomicBool::new(true));
        let guard = reaper::Alive(alive.clone());
        thread::Builder::new()
            .name("razinux-device-reaper".into())
            .spawn(move || reaper::run(rx, guard))?;
        Ok(Self(Arc::new(Inner {
            keys: Mutex::new(HashSet::new()),
            maximum,
            retired,
            alive,
        })))
    }
    pub fn active_count(&self) -> usize {
        self.0.keys.lock().unwrap_or_else(|e| e.into_inner()).len()
    }
    /// The caller supplies a trusted, fixed worker command. Never construct this
    /// command from a client-selected executable or shell text in public IPC.
    pub fn spawn(&self, generation: &str, mut command: Command) -> io::Result<ProcessWorker> {
        if generation.is_empty() || generation.len() > 256 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid device generation key",
            ));
        }
        let permit = {
            let mut keys = self.0.keys.lock().unwrap_or_else(|e| e.into_inner());
            if !self.0.alive.load(Ordering::Acquire) {
                return Err(io::Error::new(
                    io::ErrorKind::NotConnected,
                    "Worker reaper unavailable",
                ));
            }
            if keys.len() >= self.0.maximum || !keys.insert(generation.into()) {
                return Err(io::Error::new(
                    io::ErrorKind::WouldBlock,
                    "Device generation or worker pool busy",
                ));
            }
            Permit {
                inner: self.0.clone(),
                key: generation.into(),
            }
        };
        let child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut worker = ProcessWorker {
            owned: Some(Retired {
                child,
                _permit: permit,
            }),
            stdin: None,
            stdout: None,
            sequence: 0,
        };
        let child = &mut worker.owned.as_mut().expect("new worker").child;
        worker.stdin = child.stdin.take();
        worker.stdout = child.stdout.take();
        nonblocking(
            worker
                .stdin
                .as_ref()
                .ok_or_else(|| io::Error::other("Worker input pipe missing"))?,
        )?;
        nonblocking(
            worker
                .stdout
                .as_ref()
                .ok_or_else(|| io::Error::other("Worker output pipe missing"))?,
        )?;
        if !worker.is_usable() {
            return Err(io::Error::new(
                io::ErrorKind::NotConnected,
                "Worker reaper stopped",
            ));
        }
        Ok(worker)
    }
}
pub struct ProcessWorker {
    owned: Option<Retired>,
    stdin: Option<ChildStdin>,
    stdout: Option<ChildStdout>,
    sequence: u64,
}
impl ProcessWorker {
    pub fn is_usable(&self) -> bool {
        self.owned
            .as_ref()
            .is_some_and(|o| o._permit.inner.alive.load(Ordering::Acquire))
    }

    /// Reap a worker after its terminal reply before publishing the result.
    /// If exit cannot be confirmed within the original budget, Drop passes the
    /// child and its generation permit to the reaper.
    pub fn finish_one_shot(mut self, until: Instant, cancel: &AtomicBool) -> io::Result<()> {
        self.stdin = None;
        self.stdout = None;
        let owned = self.owned.as_mut().ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotConnected, "Worker is already retired")
        })?;
        loop {
            if let Some(status) = owned.child.try_wait()? {
                self.owned = None;
                return if status.success() {
                    Ok(())
                } else {
                    Err(io::Error::other(format!("Worker exited with {status}")))
                };
            }
            if cancel.load(Ordering::Acquire) {
                return Err(io::Error::new(
                    io::ErrorKind::ConnectionAborted,
                    "Worker exit confirmation was cancelled",
                ));
            }
            let remaining = until.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "Worker did not exit after the final response",
                ));
            }
            thread::sleep(remaining.min(Duration::from_millis(2)));
        }
    }

    fn retire(&mut self) {
        self.stdin = None;
        self.stdout = None;
        if let Some(mut owned) = self.owned.take() {
            let _ = owned.child.kill();
            // The permit moves with the child and is held until try_wait confirms
            // exit. A kill request alone does not permit a replacement worker.
            let tx = owned._permit.inner.retired.clone();
            if let Err(failed) = tx.send(owned) {
                failed.0._permit.inner.alive.store(false, Ordering::Release);
                // A failed pool admits no new workers. Avoid a blocking wait if
                // the child is stuck in the kernel; retain normal OS ownership.
                let mut owned = failed.0;
                let _ = owned.child.try_wait();
            }
        }
    }
    pub fn exchange(
        &mut self,
        bytes: &[u8],
        timeout: Duration,
        cancel: &AtomicBool,
    ) -> io::Result<Vec<u8>> {
        if bytes.len() > MAX_BODY || timeout.is_zero() || timeout > MAX_EXCHANGE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid worker body or deadline",
            ));
        }
        self.exchange_until(bytes, Instant::now() + timeout, cancel)
    }
    /// Use the caller's original absolute deadline across multiple exchanges.
    /// Never convert a previously computed remaining duration back to a new
    /// Instant: descheduling/serialization could otherwise extend the budget.
    pub fn exchange_until(
        &mut self,
        bytes: &[u8],
        until: Instant,
        cancel: &AtomicBool,
    ) -> io::Result<Vec<u8>> {
        self.exchange_bounded(bytes, until, cancel, MAX_EXCHANGE, false)
    }

    /// Run one bounded final exchange and confirm the worker exits within the
    /// same deadline. A complete Spectrum cycle needs more than 30 seconds.
    /// Once the request has been sent, closing stdin signals the worker to
    /// stop sending frames and finish restoring the device.
    #[cfg(feature = "naga-lighting-write-lab")]
    pub fn exchange_one_shot_until(
        mut self,
        bytes: &[u8],
        until: Instant,
        cancel: &AtomicBool,
    ) -> io::Result<Vec<u8>> {
        const MAX_ONE_SHOT: Duration = Duration::from_secs(60);
        let response = self.exchange_bounded(bytes, until, cancel, MAX_ONE_SHOT, true)?;
        self.finish_one_shot(until, &AtomicBool::new(false))?;
        Ok(response)
    }

    fn exchange_bounded(
        &mut self,
        bytes: &[u8],
        until: Instant,
        cancel: &AtomicBool,
        maximum: Duration,
        finish_after_cancel: bool,
    ) -> io::Result<Vec<u8>> {
        if bytes.len() > MAX_BODY
            || until
                .checked_duration_since(Instant::now())
                .is_some_and(|remaining| remaining > maximum)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid worker body or absolute deadline",
            ));
        }
        if !self.is_usable() {
            self.retire();
            return Err(io::Error::new(
                io::ErrorKind::NotConnected,
                "Worker is no longer usable; do not replay uncertain operations",
            ));
        }
        let result = (|| {
            self.sequence = self
                .sequence
                .checked_add(1)
                .ok_or_else(|| io::Error::other("Worker request IDs exhausted"))?;
            let request = Message {
                version: VERSION,
                id: self.sequence,
                bytes: bytes.into(),
            };
            let mut input =
                DeadlinePipe::new(self.stdin.as_mut().expect("usable input"), until, cancel);
            write_message(&mut input, &request).map_err(wire_error)?;
            let input = &mut self.stdin;
            let mut close_input = || drop(input.take());
            let mut output =
                DeadlinePipe::new(self.stdout.as_mut().expect("usable output"), until, cancel)
                    .with_cancel_signal(finish_after_cancel.then_some(&mut close_input));
            let response: Message =
                read_message(&mut output)
                    .map_err(wire_error)?
                    .ok_or_else(|| {
                        io::Error::new(
                            io::ErrorKind::UnexpectedEof,
                            "Worker exited without a reply",
                        )
                    })?;
            if response.version != VERSION
                || response.id != request.id
                || response.bytes.len() > MAX_BODY
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid worker response identity or size",
                ));
            }
            if !finish_after_cancel && cancel.load(Ordering::Acquire) {
                return Err(io::Error::new(
                    io::ErrorKind::ConnectionAborted,
                    "Worker operation cancelled; outcome uncertain",
                ));
            }
            if Instant::now() >= until {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "Worker operation deadline expired; outcome uncertain",
                ));
            }
            Ok(response.bytes)
        })();
        if result.is_err() {
            self.retire();
        }
        result
    }
}
impl Drop for ProcessWorker {
    fn drop(&mut self) {
        self.retire();
    }
}
fn wire_error(error: wire::Error) -> io::Error {
    match error {
        wire::Error::Io(e) => e,
        e => io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Invalid worker frame: {e:?}"),
        ),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn python(code: &str) -> Command {
        let mut c = Command::new("/usr/bin/python3");
        c.args(["-u", "-c", code]);
        c
    }
    fn await_empty(pool: &WorkerPool) {
        let until = Instant::now() + Duration::from_secs(3);
        while pool.active_count() != 0 && Instant::now() < until {
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(pool.active_count(), 0);
    }

    #[cfg(feature = "naga-lighting-write-lab")]
    #[test]
    fn lighting_preview_one_shot_has_a_separate_bounded_deadline_and_reaps_the_worker() {
        let pool = WorkerPool::new(1).unwrap();
        let echo_once = "import struct,sys\nh=sys.stdin.buffer.read(4)\nb=sys.stdin.buffer.read(struct.unpack('<I',h)[0])\nsys.stdout.buffer.write(h+b)";
        let mut worker = pool.spawn("preview", python(echo_once)).unwrap();
        let cancel = AtomicBool::new(false);
        let spectrum = razinux_core::ipc::LightingPreviewEffect::Spectrum {};
        let until = Instant::now() + spectrum.worker_budget();
        assert_eq!(
            worker
                .exchange_until(b"preview", until, &cancel)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(
            worker
                .exchange_one_shot_until(b"preview", until, &cancel)
                .unwrap(),
            b"preview"
        );
        assert_eq!(pool.active_count(), 0);

        let worker = pool.spawn("preview", python(echo_once)).unwrap();
        assert_eq!(
            worker
                .exchange_one_shot_until(
                    b"too long",
                    Instant::now() + Duration::from_secs(61),
                    &cancel,
                )
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );
        await_empty(&pool);
    }

    #[cfg(feature = "naga-lighting-write-lab")]
    #[test]
    fn lighting_preview_one_shot_signals_stop_and_keeps_the_final_reply() {
        use std::os::{
            linux::net::SocketAddrExt,
            unix::net::{SocketAddr, UnixDatagram},
        };

        let name = format!("razinux-preview-{}", razinux_core::ProfileId::new_v4());
        let address = SocketAddr::from_abstract_name(&name).unwrap();
        let ready = UnixDatagram::bind_addr(&address).unwrap();
        ready
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut command = python(
            r#"import socket,struct,sys
header = sys.stdin.buffer.read(4)
body = sys.stdin.buffer.read(struct.unpack('<I', header)[0])
socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM).sendto(b'!', '\0' + sys.argv[1])
assert sys.stdin.buffer.read(1) == b''
sys.stdout.buffer.write(header + body)"#,
        );
        command.arg(name);
        let pool = WorkerPool::new(1).unwrap();
        let worker = pool.spawn("preview", command).unwrap();
        let cancel = AtomicBool::new(false);
        thread::scope(|scope| {
            scope.spawn(|| {
                let mut marker = [0];
                assert_eq!(ready.recv(&mut marker).unwrap(), 1);
                assert_eq!(marker, *b"!");
                cancel.store(true, Ordering::Release);
            });
            let until = Instant::now() + Duration::from_secs(3);
            assert_eq!(
                worker
                    .exchange_one_shot_until(b"restored", until, &cancel)
                    .unwrap(),
                b"restored"
            );
        });
        assert_eq!(pool.active_count(), 0);
    }

    #[test]
    fn a_full_worker_input_pipe_obeys_the_same_absolute_deadline() {
        use nix::fcntl::{FcntlArg, fcntl};
        let pool = WorkerPool::new(1).unwrap();
        let mut worker = pool
            .spawn("a", python("import time; time.sleep(30)"))
            .unwrap();
        fcntl(worker.stdin.as_ref().unwrap(), FcntlArg::F_SETPIPE_SZ(4096)).unwrap();
        let start = Instant::now();
        let error = worker
            .exchange(
                &vec![255; MAX_BODY],
                Duration::from_millis(120),
                &AtomicBool::new(false),
            )
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(start.elapsed() < Duration::from_secs(2));
        assert!(!worker.is_usable());
        await_empty(&pool);
    }
    #[test]
    fn a_live_retired_child_keeps_its_generation_until_exit_is_confirmed() {
        let pool = WorkerPool::new(1).unwrap();
        let code = "import sys,struct,json\nwhile True:\n h=sys.stdin.buffer.read(4)\n if not h:break\n b=sys.stdin.buffer.read(struct.unpack('<I',h)[0]);sys.stdout.buffer.write(h+b);sys.stdout.buffer.flush()";
        let mut worker = pool.spawn("a", python(code)).unwrap();
        worker
            .exchange(b"ready", Duration::from_secs(3), &AtomicBool::new(false))
            .unwrap();
        // Deliberately retain a live child without a termination signal, modelling
        // a child for which a kill request has not yet produced a confirmed exit.
        let mut pending = vec![worker.owned.take().unwrap()];
        reaper::sweep(&mut pending);
        assert_eq!(pending.len(), 1);
        assert_eq!(pool.active_count(), 1);
        assert!(pool.spawn("a", python(code)).is_err());
        assert!(pool.spawn("another", python(code)).is_err());
        // Closing the actual input pipe lets this controlled child exit itself.
        drop(worker);
        let until = Instant::now() + Duration::from_secs(3);
        while !pending.is_empty() && Instant::now() < until {
            reaper::sweep(&mut pending);
            thread::sleep(Duration::from_millis(10));
        }
        assert!(pending.is_empty());
        assert_eq!(pool.active_count(), 0);
    }
    #[test]
    fn a_failed_reaper_refuses_replacements_even_after_old_slots_are_released() {
        let pool = WorkerPool::new(1).unwrap();
        let mut worker = pool
            .spawn("a", python("import time; time.sleep(30)"))
            .unwrap();
        pool.0.alive.store(false, Ordering::Release);
        assert!(!worker.is_usable());
        assert!(pool.spawn("b", python("pass")).is_err());
        assert_eq!(
            worker
                .exchange(b"once", Duration::from_secs(1), &AtomicBool::new(false))
                .unwrap_err()
                .kind(),
            io::ErrorKind::NotConnected
        );
        await_empty(&pool);
        assert!(pool.spawn("a", python("pass")).is_err());
    }
    #[test]
    fn expired_absolute_deadline_sends_no_request_and_reaps_the_owned_peer() {
        use std::{
            fs::OpenOptions,
            io::Read,
            os::{
                fd::AsRawFd,
                unix::fs::{FileTypeExt, OpenOptionsExt},
            },
        };
        let pool = WorkerPool::new(1).unwrap();
        let mut worker = pool
            .spawn("absolute-expired", python("import time;time.sleep(30)"))
            .unwrap();
        let pipe = worker.stdin.as_ref().unwrap().as_raw_fd();
        // Observe our own anonymous pipe, not any input/USB node. Keeping a
        // reader does not prevent EOF once retirement closes the last writer.
        let mut observer = OpenOptions::new()
            .read(true)
            .custom_flags(nix::libc::O_NONBLOCK | nix::libc::O_CLOEXEC)
            .open(format!("/proc/self/fd/{pipe}"))
            .unwrap();
        assert!(observer.metadata().unwrap().file_type().is_fifo());
        let expired = Instant::now() - Duration::from_millis(1);
        assert_eq!(
            worker
                .exchange_until(b"must-not-be-sent", expired, &AtomicBool::new(false))
                .unwrap_err()
                .kind(),
            io::ErrorKind::TimedOut
        );
        assert!(!worker.is_usable());
        await_empty(&pool);
        // A concurrent spawn may still hold the close-on-exec writer until
        // exec, even after the pool has reaped this test's worker.
        let cancelled = AtomicBool::new(false);
        let until = Instant::now() + Duration::from_secs(3);
        let mut observer = DeadlinePipe::new(&mut observer, until, &cancelled);
        assert_eq!(observer.read(&mut [0]).unwrap(), 0);
    }
}
