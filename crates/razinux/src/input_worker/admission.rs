//! Conditional Linux recording boundary, not atomic queue/state reconciliation.
use super::{
    CaptureSession, Selection,
    client::{check, deadline},
    protocol::invalid,
};
use razinux_platform::{
    input_capture::{CaptureRead, InputObservation},
    input_output::LinuxKeyCode,
};
use razinux_service::isolated_worker::WorkerPool;
use std::{
    io,
    path::Path,
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecorderWait {
    QueuedFrame,
    PartialFrame,
    HeldKeys(Vec<LinuxKeyCode>),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecorderRead {
    Waiting(RecorderWait),
    /// Proposed CLOCK_MONOTONIC microsecond boundary. Later backdated input
    /// invalidates this capture instead of being clipped or invented.
    Started {
        at_us: u64,
    },
    Input(CaptureRead),
}
pub struct RecorderInput {
    session: Option<CaptureSession>,
    arm_until: Instant,
    origin: Option<u64>,
    last_observation: Option<u64>,
    drained_report: u64,
}
impl RecorderInput {
    /// The caller must supply a trusted fixed sibling CLI and an explicitly
    /// selected source; no public IPC may select an executable. One original
    /// deadline covers the guard/open handshake and all admission polls.
    pub fn spawn(
        executable: &Path,
        pool: &WorkerPool,
        generation: &str,
        selection: Selection,
        arm_timeout: Duration,
        cancel: &AtomicBool,
    ) -> io::Result<Self> {
        let until = deadline(arm_timeout)?;
        let session =
            CaptureSession::spawn_until(executable, pool, generation, selection, until, cancel)?;
        check(until, cancel)?;
        Ok(Self::from_session(session, until))
    }
    pub(super) fn from_session(session: CaptureSession, arm_until: Instant) -> Self {
        Self {
            session: Some(session),
            arm_until,
            origin: None,
            last_observation: None,
            drained_report: 0,
        }
    }
    /// Consumes at most one logical frame, or one Pending plus a state
    /// observation. Pre-start frames are discarded, never published as input.
    pub fn poll(&mut self, timeout: Duration, cancel: &AtomicBool) -> io::Result<RecorderRead> {
        if self.session.is_none() {
            return Ok(RecorderRead::Input(CaptureRead::Closed));
        }
        let result = deadline(timeout).and_then(|until| self.poll_before(until, cancel));
        if result.is_err() {
            self.close();
        }
        result
    }
    /// Retain the caller's original absolute deadline through every worker page.
    /// It must be no more than30s ahead; invalid/expired/cancelled calls retire.
    pub fn poll_before(&mut self, until: Instant, cancel: &AtomicBool) -> io::Result<RecorderRead> {
        if self.session.is_none() {
            return Ok(RecorderRead::Input(CaptureRead::Closed));
        }
        let result = (|| {
            if until > deadline(Duration::from_secs(30))? {
                return Err(invalid("Input deadline exceeds the operation limit"));
            }
            let until = if self.origin.is_none() {
                until.min(self.arm_until)
            } else {
                until
            };
            let value = self.poll_until(until, cancel)?;
            check(until, cancel)?;
            Ok(value)
        })();
        if result.is_err() {
            self.close();
        }
        result
    }
    fn poll_until(&mut self, until: Instant, cancel: &AtomicBool) -> io::Result<RecorderRead> {
        check(until, cancel)?;
        let read = self
            .session
            .as_mut()
            .expect("live session")
            .poll_until(until, cancel)?;
        match read {
            CaptureRead::Frame(frame) => {
                if let Some(origin) = self.origin {
                    if frame.report_at_us < origin
                        || frame.events.iter().any(|sample| sample.at_us < origin)
                    {
                        return Err(invalid(
                            "Input predates the recording boundary; startup changed",
                        ));
                    }
                    check(until, cancel)?;
                    Ok(RecorderRead::Input(CaptureRead::Frame(frame)))
                } else {
                    self.drained_report = frame.report_at_us;
                    check(until, cancel)?;
                    Ok(RecorderRead::Waiting(RecorderWait::QueuedFrame))
                }
            }
            CaptureRead::Pending { partial_frame } => {
                if self.origin.is_some() {
                    return Ok(RecorderRead::Input(CaptureRead::Pending { partial_frame }));
                }
                if partial_frame {
                    return Ok(RecorderRead::Waiting(RecorderWait::PartialFrame));
                }
                let observation = self
                    .session
                    .as_mut()
                    .expect("live session")
                    .observe_until(until, cancel)?;
                self.observe(observation, until, cancel)
            }
            terminal @ (CaptureRead::Lost(_) | CaptureRead::Ended { .. } | CaptureRead::Closed) => {
                self.close();
                Ok(RecorderRead::Input(terminal))
            }
        }
    }
    fn observe(
        &mut self,
        observation: InputObservation,
        until: Instant,
        cancel: &AtomicBool,
    ) -> io::Result<RecorderRead> {
        observation.validate()?;
        if self
            .last_observation
            .is_some_and(|last| observation.before_us < last)
            || observation.before_us < self.drained_report
        {
            return Err(invalid(
                "Input observation clock regressed or predates drained input",
            ));
        }
        check(until, cancel)?;
        self.last_observation = Some(observation.after_us);
        if observation.codes.is_empty() {
            self.origin = Some(observation.after_us);
            Ok(RecorderRead::Started {
                at_us: observation.after_us,
            })
        } else {
            let keys = observation
                .codes
                .into_iter()
                .map(LinuxKeyCode::new)
                .collect::<io::Result<Vec<_>>>()?;
            Ok(RecorderRead::Waiting(RecorderWait::HeldKeys(keys)))
        }
    }
    /// Retire the owned worker; pool capacity remains held until collection.
    pub fn close(&mut self) {
        self.session = None;
    }
}
