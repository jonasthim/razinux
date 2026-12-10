//! One socket-owned native recording intent. UI calls only enqueue or poll.
use crate::workspace_connection::ServiceConfig;
use razinux_core::{
    ProfileId,
    recording::{RecordingPhase, RecordingSource, RecordingStatus, StopTrigger},
    workspace::MacroStep,
};
use razinux_service::session::Client;
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU8, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
#[derive(Debug)]
pub enum Command {
    Refresh,
    Start {
        source: ProfileId,
        consent: bool,
        stop: StopTrigger,
    },
    Stop,
    Cancel,
    Close,
}
#[derive(Debug)]
pub enum Event {
    Catalogue(Vec<RecordingSource>),
    Status(RecordingStatus),
    Completed {
        recording: ProfileId,
        steps: Vec<MacroStep>,
    },
    Cancelled,
    Failed(String),
    Closed,
}
pub trait RecordingIo {
    fn command(&mut self, command: Command) -> Result<(), String>;
    fn poll(&mut self) -> Option<Event>;
}
const STOP: u8 = 1;
const CANCEL: u8 = 2;
const CLOSE: u8 = 3;
const HEARTBEAT: Duration = Duration::from_millis(750);
// Conservative client-side bound, measured before the catalogue RPC. The
// server owns the actual fifteen-second catalogue lifetime and validates Start.
const CATALOGUE_LIFETIME: Duration = Duration::from_secs(14);
#[derive(Default)]
struct Inbox {
    events: VecDeque<Event>,
    closed: bool,
}
impl Inbox {
    fn push(&mut self, event: Event) {
        if self.closed {
            return;
        }
        match &event {
            Event::Catalogue(_) => self.events.retain(|e| !matches!(e, Event::Catalogue(_))),
            Event::Status(next) => {
                if let Some(old) = self.events.iter_mut().find(
                    |e| matches!(e, Event::Status(s) if s.id == next.id && s.phase == next.phase),
                ) {
                    *old = event;
                    return;
                }
            }
            Event::Closed => self.closed = true,
            _ => {}
        }
        // At most one catalogue, four monotone phases, a terminal result and
        // Closed. Reserve terminal delivery even if future producers change.
        if self.events.len() >= 8
            && let Some(index) = self
                .events
                .iter()
                .position(|e| matches!(e, Event::Catalogue(_) | Event::Status(_)))
        {
            self.events.remove(index);
        }
        self.events.push_back(event);
    }
}
#[derive(Default)]
struct Shared {
    inbox: Mutex<Inbox>,
    priority: AtomicU8,
    abort: AtomicBool,
    started: AtomicBool,
    finished: AtomicBool,
}
impl Shared {
    fn emit(&self, event: Event) {
        self.inbox
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(event);
    }
    fn priority(&self, request: u8) {
        if request >= CANCEL {
            self.abort.store(true, Ordering::Release);
        }
        self.priority.fetch_max(request, Ordering::AcqRel);
    }
}
pub struct Worker {
    tx: SyncSender<Command>,
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}
impl Worker {
    pub fn open(config: ServiceConfig) -> Result<Self, String> {
        Self::open_with_lifetime(config, CATALOGUE_LIFETIME)
    }
    fn open_with_lifetime(config: ServiceConfig, lifetime: Duration) -> Result<Self, String> {
        let (tx, commands) = mpsc::sync_channel(2);
        let shared = Arc::new(Shared::default());
        let state = shared.clone();
        let thread = thread::Builder::new()
            .name("razinux-recording-rpc".into())
            .spawn(move || {
                // run owns and drops its Client before any terminal delivery.
                match run(config, &commands, &state, lifetime) {
                    Ok(Some(event)) => state.emit(event),
                    Ok(None) => {}
                    Err(error) => state.emit(Event::Failed(error.chars().take(1024).collect())),
                }
                state.emit(Event::Closed);
                state.finished.store(true, Ordering::Release);
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            tx,
            shared,
            thread: Some(thread),
        })
    }
}
impl RecordingIo for Worker {
    fn command(&mut self, command: Command) -> Result<(), String> {
        if self.shared.finished.load(Ordering::Acquire) || self.shared.abort.load(Ordering::Acquire)
        {
            return Err("The recording worker is closing or closed".into());
        }
        if matches!(command, Command::Close) {
            self.shared.priority(CLOSE);
            return Ok(());
        }
        if self.shared.abort.load(Ordering::Acquire) {
            return Err("The recording worker is closing or closed".into());
        }
        match command {
            Command::Close => unreachable!("handled above"),
            Command::Cancel => self.shared.priority(CANCEL),
            Command::Stop => self.shared.priority(STOP),
            Command::Refresh => {
                if self.shared.started.load(Ordering::Acquire) {
                    return Err("A recording has already started".into());
                }
                self.tx
                    .try_send(Command::Refresh)
                    .map_err(|_| "A recording request is already pending".to_owned())?;
            }
            Command::Start {
                source,
                consent,
                stop,
            } => {
                if !consent || source.is_nil() || !stop.valid() {
                    return Err("Choose a source and explicitly consent to global recording".into());
                }
                if self.shared.started.swap(true, Ordering::AcqRel) {
                    return Err("A recording has already started".into());
                }
                if self
                    .tx
                    .try_send(Command::Start {
                        source,
                        consent,
                        stop,
                    })
                    .is_err()
                {
                    self.shared.started.store(false, Ordering::Release);
                    return Err("A recording request is already pending".into());
                }
            }
        }
        Ok(())
    }
    fn poll(&mut self) -> Option<Event> {
        self.shared
            .inbox
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .events
            .pop_front()
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.shared.priority(CLOSE);
        if self.thread.as_ref().is_some_and(|t| t.is_finished())
            && let Some(thread) = self.thread.take()
        {
            let _ = thread.join();
        }
        // Dropping an in-flight JoinHandle detaches the bounded RPC thread;
        // it retains ownership until cancellation and socket teardown finish.
    }
}
fn cancel(client: &mut Client, recording: Option<ProfileId>) -> Result<Option<Event>, String> {
    if let Some(id) = recording {
        client.cancel_recording(id).map_err(|e| {
            format!("Recording cancellation was not confirmed; the connection is closed: {e}")
        })?;
    }
    Ok(Some(Event::Cancelled))
}
fn catalogue(
    client: &mut Client,
    shared: &Shared,
    lifetime: Duration,
) -> Result<(Vec<ProfileId>, Instant), String> {
    let expires = Instant::now() + lifetime;
    let sources = client.recording_sources().map_err(|e| e.to_string())?;
    let ids = sources.iter().map(|s| s.id).collect();
    if !shared.abort.load(Ordering::Acquire) {
        shared.emit(Event::Catalogue(sources));
    }
    Ok((ids, expires))
}
fn run(
    config: ServiceConfig,
    commands: &Receiver<Command>,
    shared: &Shared,
    lifetime: Duration,
) -> Result<Option<Event>, String> {
    let mut client = match config.connect_existing_cancellable(&shared.abort) {
        Ok(client) => client,
        Err(_) if shared.abort.load(Ordering::Acquire) => return Ok(None),
        Err(error) => return Err(error),
    };
    if shared.abort.load(Ordering::Acquire) {
        return Ok(None);
    }
    let (mut sources, expires) = catalogue(&mut client, shared, lifetime)?;
    let mut expires = Some(expires);
    let mut heartbeat = Instant::now() + HEARTBEAT;
    let mut recording = None;
    let mut phase = RecordingPhase::Waiting;
    let mut previous_progress = None;
    let mut progressing_polls = 0;
    loop {
        let priority = shared.priority.swap(0, Ordering::AcqRel);
        if priority >= CANCEL {
            return if recording.is_some() || priority == CANCEL {
                cancel(&mut client, recording)
            } else {
                Ok(None)
            };
        }
        if priority == STOP {
            let Some(id) = recording else {
                return Ok(Some(Event::Cancelled));
            };
            if phase == RecordingPhase::Waiting {
                return cancel(&mut client, recording);
            }
            let status = client.stop_recording(id).map_err(|e| e.to_string())?;
            phase = status.phase;
            shared.emit(Event::Status(status.clone()));
            if phase == RecordingPhase::Completed {
                return completed(&mut client, shared, status);
            }
        }
        if let Some(id) = recording {
            let status = client.poll_recording(id).map_err(|e| e.to_string())?;
            phase = status.phase;
            shared.emit(Event::Status(status.clone()));
            if phase == RecordingPhase::Completed {
                return completed(&mut client, shared, status);
            }
            let progressing = matches!(phase, RecordingPhase::Recording | RecordingPhase::Stopping)
                && previous_progress.is_none_or(|(last_phase, last_reports)| {
                    phase != last_phase || status.reports > last_reports
                });
            previous_progress = Some((phase, status.reports));
            if progressing {
                progressing_polls += 1;
                if progressing_polls == 64 {
                    thread::sleep(Duration::from_millis(1));
                    progressing_polls = 0;
                }
            } else {
                progressing_polls = 0;
                thread::sleep(Duration::from_millis(10));
            }
            continue;
        }
        if expires.is_some_and(|until| Instant::now() >= until) {
            sources.clear();
            expires = None;
            shared.emit(Event::Catalogue(vec![]));
        }
        match commands.recv_timeout(Duration::from_millis(10)) {
            Ok(command) => {
                // Priority close/cancel beats a queued consented Start too.
                if shared.priority.load(Ordering::Acquire) >= CANCEL {
                    continue;
                }
                match command {
                    Command::Refresh => {
                        sources.clear();
                        let (ids, until) = catalogue(&mut client, shared, lifetime)?;
                        sources = ids;
                        expires = Some(until);
                        heartbeat = Instant::now() + HEARTBEAT;
                    }
                    Command::Start {
                        source,
                        consent,
                        stop,
                    } => {
                        if !consent
                            || !sources.contains(&source)
                            || !expires.is_some_and(|until| Instant::now() < until)
                        {
                            return Err(
                                "Source selection expired or changed; refresh and consent again"
                                    .into(),
                            );
                        }
                        recording = Some(
                            client
                                .start_recording(source, consent, stop)
                                .map_err(|e| e.to_string())?,
                        );
                    }
                    _ => return Err("Invalid queued recording command".into()),
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(None),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if recording.is_none() && Instant::now() >= heartbeat {
            // Only metadata selection is idle: unrelated RPC during capture
            // would invalidate it. Never heartbeat with a live recording.
            client.ping().map_err(|e| e.to_string())?;
            heartbeat = Instant::now() + HEARTBEAT;
        }
    }
}
fn completed(
    client: &mut Client,
    shared: &Shared,
    status: RecordingStatus,
) -> Result<Option<Event>, String> {
    // Client validates bounded chunks and the complete native frame program.
    let steps = client.recording_steps(&status).map_err(|e| e.to_string())?;
    if shared.abort.load(Ordering::Acquire) {
        return Ok(Some(Event::Cancelled));
    }
    // Validated local data is not gated by redundant fallible cancellation.
    Ok(Some(Event::Completed {
        recording: status.id,
        steps,
    }))
}
#[cfg(test)]
mod tests;
