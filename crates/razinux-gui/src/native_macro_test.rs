//! A desktop Test owns one resident connection from start through cleanup.
use crate::workspace_connection::ServiceConfig;
use razinux_core::{ProfileId, ipc::MacroPlaybackPhase};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const FOCUS_DELAY: Duration = Duration::from_secs(3);
const POLL_INTERVAL: Duration = Duration::from_millis(50);

pub(crate) enum TestOutcome {
    Completed,
    Stopped,
}

pub(crate) struct TestRun {
    cancel: Arc<AtomicBool>,
    worker: Option<JoinHandle<Result<TestOutcome, String>>>,
    starts_at: Instant,
}

impl TestRun {
    pub(crate) fn start(
        config: ServiceConfig,
        id: ProfileId,
        generation: u64,
    ) -> Result<Self, String> {
        let cancel = Arc::new(AtomicBool::new(false));
        let signal = cancel.clone();
        let starts_at = Instant::now() + FOCUS_DELAY;
        let worker = thread::Builder::new()
            .name("razinux-desktop-macro-test".into())
            .spawn(move || {
                while !signal.load(Ordering::Acquire) {
                    let remaining = starts_at.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        break;
                    }
                    thread::park_timeout(remaining);
                }
                if signal.load(Ordering::Acquire) {
                    return Ok(TestOutcome::Stopped);
                }
                let mut connection = match config.connect_existing_cancellable(&signal) {
                    Ok(connection) => connection,
                    Err(_) if signal.load(Ordering::Acquire) => {
                        return Ok(TestOutcome::Stopped);
                    }
                    Err(error) => return Err(error),
                };
                if signal.load(Ordering::Acquire) {
                    return Ok(TestOutcome::Stopped);
                }
                let job = connection
                    .start_macro_playback(id, generation, true)
                    .map_err(|error| error.to_string())?;
                let mut stop_sent = false;
                loop {
                    let phase = if !stop_sent && signal.load(Ordering::Acquire) {
                        stop_sent = true;
                        connection.stop_macro_playback(job)
                    } else {
                        connection.poll_macro_playback(job)
                    }
                    .map_err(|error| error.to_string())?;
                    match phase {
                        MacroPlaybackPhase::Completed => return Ok(TestOutcome::Completed),
                        MacroPlaybackPhase::Cancelled => return Ok(TestOutcome::Stopped),
                        MacroPlaybackPhase::Failed { message } => return Err(message),
                        MacroPlaybackPhase::Running | MacroPlaybackPhase::Stopping => {}
                    }
                    thread::park_timeout(POLL_INTERVAL);
                }
            })
            .map_err(|error| error.to_string())?;
        Ok(Self {
            cancel,
            worker: Some(worker),
            starts_at,
        })
    }

    pub(crate) fn status(&self) -> &'static str {
        if self.cancel.load(Ordering::Acquire) {
            "Stopping test…"
        } else if Instant::now() < self.starts_at {
            "Switch to the app you want to test in. Playback starts shortly."
        } else {
            "Testing macro. Your desktop may ask for permission to send input."
        }
    }

    pub(crate) fn stop(&self) {
        self.cancel.store(true, Ordering::Release);
        if let Some(worker) = &self.worker {
            worker.thread().unpark();
        }
    }

    pub(crate) fn poll(&mut self) -> Option<Result<TestOutcome, String>> {
        if !self.worker.as_ref()?.is_finished() {
            return None;
        }
        self.join()
    }

    pub(crate) fn finish(mut self) -> Option<Result<TestOutcome, String>> {
        self.stop();
        self.join()
    }

    fn join(&mut self) -> Option<Result<TestOutcome, String>> {
        Some(
            self.worker
                .take()?
                .join()
                .unwrap_or_else(|_| Err("The macro test worker stopped unexpectedly".into())),
        )
    }
}

impl Drop for TestRun {
    fn drop(&mut self) {
        self.stop();
    }
}
