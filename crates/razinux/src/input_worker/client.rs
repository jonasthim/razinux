use super::{Selection, protocol::*};
use razinux_platform::{
    input_capture::{
        CaptureRead, InputFrame, InputObservation, MAX_CAPTURE_FRAME_EVENTS, monotonic_time_us,
    },
    input_output::LinuxKeyCode,
};
use razinux_service::isolated_worker::{ProcessWorker, WorkerPool};
use std::{
    io,
    path::Path,
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

/// A resident-owned capture. Failed or cancelled exchanges retire the process;
/// consuming reads are never replayed and a replacement is never auto-opened.
pub struct CaptureSession {
    worker: Option<ProcessWorker>,
    terminal: bool,
    last_frame: u64,
    last_report: u64,
    observation_clock: Box<dyn FnMut() -> io::Result<u64> + Send>,
}
pub(super) fn deadline(timeout: Duration) -> io::Result<Instant> {
    if timeout.is_zero() || timeout > Duration::from_secs(30) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Input operation deadline must be above zero and at most 30 seconds",
        ));
    }
    Ok(Instant::now() + timeout)
}
pub(super) fn check(until: Instant, cancel: &AtomicBool) -> io::Result<()> {
    if cancel.load(Ordering::Acquire) {
        return Err(io::Error::new(
            io::ErrorKind::ConnectionAborted,
            "Input capture cancelled",
        ));
    }
    if Instant::now() >= until {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "Input operation deadline expired",
        ));
    }
    Ok(())
}
impl CaptureSession {
    /// State through the independent evdev client, bracketed by kernel
    /// CLOCK_MONOTONIC reads. This is not atomic with the capture queue.
    pub fn observe(
        &mut self,
        timeout: Duration,
        cancel: &AtomicBool,
    ) -> io::Result<InputObservation> {
        self.observe_until(deadline(timeout)?, cancel)
    }
    pub(super) fn observe_until(
        &mut self,
        until: Instant,
        cancel: &AtomicBool,
    ) -> io::Result<InputObservation> {
        let result = (|| {
            check(until, cancel)?;
            let before = (self.observation_clock)()?;
            let Reply::Observed { observation } =
                self.request(&Operation::Observe {}, until, cancel)?
            else {
                return Err(invalid("Input worker returned no timed key observation"));
            };
            observation.validate()?;
            let after = (self.observation_clock)()?;
            if before > after || observation.before_us < before || observation.after_us > after {
                return Err(invalid(
                    "Input observation lies outside the resident monotonic request window",
                ));
            }
            check(until, cancel)?;
            Ok(observation)
        })();
        if result.is_err() {
            self.worker = None;
        }
        result
    }
    /// `executable` must be a trusted fixed sibling CLI, never a path supplied
    /// through public IPC. Pool generations/capacity include retiring children.
    /// The ID/path match does not establish stable physical identity.
    pub fn spawn(
        executable: &Path,
        pool: &WorkerPool,
        generation: &str,
        selection: Selection,
        timeout: Duration,
        cancel: &AtomicBool,
    ) -> io::Result<Self> {
        Self::spawn_until(
            executable,
            pool,
            generation,
            selection,
            deadline(timeout)?,
            cancel,
        )
    }
    pub(super) fn spawn_until(
        executable: &Path,
        pool: &WorkerPool,
        generation: &str,
        selection: Selection,
        until: Instant,
        cancel: &AtomicBool,
    ) -> io::Result<Self> {
        check(until, cancel)?;
        selection.validate()?;
        if razinux_platform::hid::current_user_id() == 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Input workers must run as the ordinary desktop user",
            ));
        }
        let mut command = Command::new(executable);
        command
            .arg("--internal-input-worker")
            .arg(std::process::id().to_string());
        check(until, cancel)?;
        let worker = pool.spawn(generation, command)?;
        Self::from_worker(worker, &selection, until, cancel)
    }
    pub(super) fn from_worker(
        worker: ProcessWorker,
        selection: &Selection,
        until: Instant,
        cancel: &AtomicBool,
    ) -> io::Result<Self> {
        Self::from_worker_with_clock(worker, selection, until, cancel, monotonic_time_us)
    }
    // Private dependency seam for inert logical-time state tests; public spawn
    // always uses the real resident CLOCK_MONOTONIC, never a caller clock.
    pub(super) fn from_worker_with_clock(
        worker: ProcessWorker,
        selection: &Selection,
        until: Instant,
        cancel: &AtomicBool,
        clock: impl FnMut() -> io::Result<u64> + Send + 'static,
    ) -> io::Result<Self> {
        let mut session = Self {
            observation_clock: Box::new(clock),
            worker: Some(worker),
            terminal: false,
            last_frame: 0,
            last_report: 0,
        };
        match session.request(&Operation::Hello {}, until, cancel)? {
            Reply::Hello {
                parent_pid,
                termination_guard: true,
            } if parent_pid == std::process::id() => {}
            _ => {
                return Err(invalid(
                    "Input worker did not confirm its launching parent guard",
                ));
            }
        }
        match session.request(
            &Operation::Open {
                selection: selection.clone(),
            },
            until,
            cancel,
        )? {
            Reply::Ready {} => Ok(session),
            _ => Err(invalid(
                "Input worker did not confirm its open/clock configuration",
            )),
        }
    }
    fn request(
        &mut self,
        operation: &Operation,
        until: Instant,
        cancel: &AtomicBool,
    ) -> io::Result<Reply> {
        check(until, cancel)?;
        let bytes = serde_json::to_vec(operation).map_err(io::Error::other)?;
        let worker = self.worker.as_mut().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::BrokenPipe,
                "Input worker is closed; do not replay uncertain reads",
            )
        })?;
        let body = worker.exchange_until(&bytes, until, cancel)?;
        let reply = decode_reply(&body)?;
        check(until, cancel)?;
        match reply {
            Reply::Failed { message } => Err(io::Error::other(message)),
            reply => Ok(reply),
        }
    }
    /// A snapshot uses another evdev client. It cannot reconstruct missing edges
    /// or motion and is not atomic with the capture queue.
    pub fn key_state(
        &mut self,
        timeout: Duration,
        cancel: &AtomicBool,
    ) -> io::Result<Vec<LinuxKeyCode>> {
        let until = deadline(timeout)?;
        let result = (|| {
            let Reply::Keys { codes } = self.request(&Operation::Keys {}, until, cancel)? else {
                return Err(invalid("Input worker returned no key snapshot"));
            };
            validate_keys(&codes)?;
            let keys = codes
                .into_iter()
                .map(LinuxKeyCode::new)
                .collect::<io::Result<Vec<_>>>()?;
            check(until, cancel)?;
            Ok(keys)
        })();
        if result.is_err() {
            self.worker = None;
        }
        result
    }
    /// Receive one complete frame or explicit pending/terminal state. All page
    /// requests share this deadline. Partial transfers are never exposed/spliced.
    pub fn poll(&mut self, timeout: Duration, cancel: &AtomicBool) -> io::Result<CaptureRead> {
        if self.terminal {
            return Ok(CaptureRead::Closed);
        }
        self.poll_until(deadline(timeout)?, cancel)
    }
    pub(super) fn poll_until(
        &mut self,
        until: Instant,
        cancel: &AtomicBool,
    ) -> io::Result<CaptureRead> {
        if self.terminal {
            return Ok(CaptureRead::Closed);
        }
        let result = self.poll_inner(until, cancel);
        if result.is_err() {
            self.worker = None;
        }
        result
    }
    fn poll_inner(&mut self, until: Instant, cancel: &AtomicBool) -> io::Result<CaptureRead> {
        let first = self.request(&Operation::Poll {}, until, cancel)?;
        let mut page = match first {
            Reply::Pending { partial_frame } => return Ok(CaptureRead::Pending { partial_frame }),
            Reply::Lost { reason } => {
                self.terminal = true;
                self.worker = None;
                return Ok(CaptureRead::Lost(reason));
            }
            Reply::Ended {
                reason,
                partial_frame_discarded,
            } => {
                self.terminal = true;
                self.worker = None;
                return Ok(CaptureRead::Ended {
                    reason,
                    partial_frame_discarded,
                });
            }
            Reply::Closed {} => {
                self.terminal = true;
                self.worker = None;
                return Ok(CaptureRead::Closed);
            }
            page @ Reply::Frame { .. } => page,
            _ => return Err(invalid("Unexpected input poll response")),
        };
        let (id, total, report) = match &page {
            Reply::Frame {
                frame,
                total,
                report_at_us,
                ..
            } => (*frame, *total as usize, *report_at_us),
            _ => unreachable!(),
        };
        if Some(id) != self.last_frame.checked_add(1)
            || total > MAX_CAPTURE_FRAME_EVENTS
            || report < self.last_report
        {
            return Err(invalid("Input frame identity, size or timestamp changed"));
        }
        let mut events = Vec::with_capacity(total);
        loop {
            let Reply::Frame {
                frame,
                offset,
                total: count,
                report_at_us,
                events: chunk,
            } = page
            else {
                return Err(invalid(
                    "Input frame transfer returned a different reply kind",
                ));
            };
            if frame != id
                || count as usize != total
                || report_at_us != report
                || offset as usize != events.len()
                || chunk.len() > PAGE_EVENTS
                || chunk.len() > total - events.len()
                || (chunk.is_empty() && events.len() < total)
            {
                return Err(invalid(
                    "Input frame page identity, bounds or progress invalid",
                ));
            }
            validate_samples(
                &chunk,
                events.last().map_or(
                    self.last_report,
                    |s: &razinux_platform::input_capture::InputSample| s.at_us,
                ),
                report,
            )?;
            events.extend(chunk);
            if events.len() == total {
                break;
            }
            page = self.request(
                &Operation::Continue {
                    frame: id,
                    offset: events.len() as u32,
                },
                until,
                cancel,
            )?;
        }
        check(until, cancel)?;
        self.last_frame = id;
        self.last_report = report;
        Ok(CaptureRead::Frame(InputFrame {
            report_at_us: report,
            events,
        }))
    }
}
