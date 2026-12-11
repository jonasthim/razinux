//! Own the virtual input or consented Wayland session in a guarded subprocess.
use razinux::{
    linux_macro_playback::{LinuxMacroPlan, LinuxMacroPlayback},
    wayland_macro_playback::WaylandPlan,
    xorg_playback::XorgAdmission,
};
use razinux_core::{
    ProfileId,
    macro_runtime::PlaybackState,
    workspace::{Macro, RunMode},
};
use razinux_service::{
    isolated_worker::{MAX_BODY, Message, ProcessWorker, VERSION, WorkerPool},
    session::{PlaybackCancel, PlaybackOutcome, Server},
    wire::{read_message, write_message},
    workspace_repository::MAX_DOCUMENT,
};
use serde::{Deserialize, Serialize};
use std::{
    env,
    ffi::OsStr,
    io::{self, Read, Write},
    process::{self, Command, ExitCode},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const CHUNK_BYTES: usize = 768;
const EXCHANGE_TIMEOUT: Duration = Duration::from_millis(500);
const POLL_INTERVAL: Duration = Duration::from_millis(2);
const XORG_ADMISSION_TIMEOUT: Duration = Duration::from_secs(4);
const XORG_ADMISSION_POLL: Duration = Duration::from_millis(20);
const STOP_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Hello {},
    Prepare { length: usize },
    Chunk { offset: usize, bytes: Vec<u8> },
    Open { instance: u64 },
    CheckXorg {},
    Tick {},
    Stop {},
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case", deny_unknown_fields)]
enum Reply {
    Hello { parent: u32 },
    Ready {},
    Uploaded { next: usize },
    WaitingForXorg {},
    Running {},
    Cancelling {},
    Finished {},
    Cancelled {},
    Failed { message: String },
}

pub(super) fn configure(server: Server) -> io::Result<Server> {
    let executable = crate::worker_executable()?;
    let pool = WorkerPool::new(1)?;
    Ok(server.with_macro_playback(move |job, program, cancel| {
        let mut command = Command::new(&executable);
        command
            .arg("--internal-playback-worker")
            .arg(process::id().to_string());
        play(&pool, command, job, program, cancel).map_err(|error| error.to_string())
    }))
}

fn play(
    pool: &WorkerPool,
    command: Command,
    job: ProfileId,
    program: Macro,
    cancel: &PlaybackCancel,
) -> io::Result<PlaybackOutcome> {
    let document = serde_json::to_vec(&program)?;
    if cancel.requested() {
        return Ok(PlaybackOutcome::Cancelled);
    }
    let mut worker = pool.spawn("macro-playback", command)?;
    require(
        &mut worker,
        Request::Hello {},
        Reply::Hello {
            parent: process::id(),
        },
    )?;
    require(
        &mut worker,
        Request::Prepare {
            length: document.len(),
        },
        Reply::Ready {},
    )?;
    let mut offset = 0;
    for bytes in document.chunks(CHUNK_BYTES) {
        if cancel.requested() {
            return Ok(PlaybackOutcome::Cancelled);
        }
        let next = offset + bytes.len();
        require(
            &mut worker,
            Request::Chunk {
                offset,
                bytes: bytes.to_vec(),
            },
            Reply::Uploaded { next },
        )?;
        offset = next;
    }
    if cancel.requested() {
        return Ok(PlaybackOutcome::Cancelled);
    }
    let opened = exchange(
        &mut worker,
        Request::Open {
            instance: (job.as_u128() as u64).max(1),
        },
    )?;
    if opened == (Reply::WaitingForXorg {}) {
        if !wait_for_xorg(&mut worker, cancel)? {
            return Ok(PlaybackOutcome::Cancelled);
        }
    } else if opened != (Reply::Ready {}) {
        return Err(invalid("Invalid macro worker output acknowledgement"));
    }
    loop {
        if cancel.requested() {
            return stop_playback(&mut worker);
        }
        match exchange(&mut worker, Request::Tick {})? {
            Reply::Running {} => thread::sleep(POLL_INTERVAL),
            Reply::Finished {} => return Ok(PlaybackOutcome::Completed),
            Reply::Cancelled {} => return Ok(PlaybackOutcome::Cancelled),
            _ => return Err(invalid("Unexpected macro worker tick response")),
        }
    }
}

fn stop_playback(worker: &mut ProcessWorker) -> io::Result<PlaybackOutcome> {
    let until = Instant::now() + STOP_TIMEOUT;
    while Instant::now() < until {
        match exchange(worker, Request::Stop {})? {
            Reply::Cancelled {} => return Ok(PlaybackOutcome::Cancelled),
            Reply::Finished {} => return Ok(PlaybackOutcome::Completed),
            Reply::Cancelling {} => thread::sleep(POLL_INTERVAL),
            _ => return Err(invalid("Unexpected macro worker stop response")),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "Macro worker did not confirm input cleanup",
    ))
}

fn wait_for_xorg(worker: &mut ProcessWorker, cancel: &PlaybackCancel) -> io::Result<bool> {
    let until = Instant::now() + XORG_ADMISSION_TIMEOUT;
    while Instant::now() < until {
        if cancel.requested() {
            require(worker, Request::Stop {}, Reply::Cancelled {})?;
            return Ok(false);
        }
        match exchange(worker, Request::CheckXorg {})? {
            Reply::Ready {} => return Ok(true),
            Reply::WaitingForXorg {} => thread::sleep(XORG_ADMISSION_POLL),
            _ => return Err(invalid("Unexpected Xorg input admission response")),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "Xorg did not admit the macro output device",
    ))
}

fn exchange(worker: &mut ProcessWorker, request: Request) -> io::Result<Reply> {
    // The owner requests a typed Stop between bounded exchanges so the
    // worker has a chance to release its input before the reaper intervenes.
    let response = worker.exchange(
        &serde_json::to_vec(&request)?,
        EXCHANGE_TIMEOUT,
        &AtomicBool::new(false),
    )?;
    match serde_json::from_slice(&response)? {
        Reply::Failed { message } => Err(io::Error::other(message)),
        reply => Ok(reply),
    }
}

fn require(worker: &mut ProcessWorker, request: Request, expected: Reply) -> io::Result<()> {
    match exchange(worker, request)? {
        reply if reply == expected => Ok(()),
        _ => Err(invalid("Unexpected macro worker acknowledgement")),
    }
}

pub(super) fn run(parent: &OsStr) -> ExitCode {
    let result = (|| {
        if razinux_platform::hid::current_user_id() == 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Macro workers require an ordinary user",
            ));
        }
        let parent = parent
            .to_str()
            .and_then(|value| value.parse::<u32>().ok())
            .ok_or_else(|| invalid("Invalid macro worker parent"))?;
        razinux_platform::worker_parent::guard(parent)?;
        serve(&mut io::stdin().lock(), &mut io::stdout().lock())
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Macro worker: {}", bounded(error));
            ExitCode::FAILURE
        }
    }
}

fn serve(input: &mut impl Read, output: &mut impl Write) -> io::Result<()> {
    let mut sequence = 0u64;
    let mut state = State::Handshake;
    while let Some(message) = read_message::<Message>(input)
        .map_err(|error| invalid(format!("Invalid macro worker envelope: {error:?}")))?
    {
        if message.version != VERSION
            || Some(message.id) != sequence.checked_add(1)
            || message.bytes.len() > MAX_BODY
        {
            return Err(invalid("Invalid macro worker request identity or size"));
        }
        sequence = message.id;
        let reply = match state.handle(serde_json::from_slice(&message.bytes)?) {
            Ok(reply) => reply,
            Err(error) => {
                state = State::Done;
                Reply::Failed {
                    message: bounded(error),
                }
            }
        };
        write_message(
            output,
            &Message {
                version: VERSION,
                id: sequence,
                bytes: serde_json::to_vec(&reply)?,
            },
        )
        .map_err(|error| invalid(format!("Could not reply to macro worker: {error:?}")))?;
        output.flush()?;
        if matches!(state, State::Done) {
            break;
        }
    }
    Ok(())
}

enum State {
    Handshake,
    AwaitProgram,
    Receiving {
        length: usize,
        document: Vec<u8>,
    },
    OwnsOutput {
        output: Box<LinuxMacroPlayback>,
        started: Option<Instant>,
        xorg: Option<Box<XorgAdmission>>,
    },
    Wayland(WaylandJob),
    Done,
}

impl State {
    fn handle(&mut self, request: Request) -> io::Result<Reply> {
        match (self, request) {
            (state @ Self::Handshake, Request::Hello {}) => {
                let (parent, armed) = razinux_platform::worker_parent::state()?;
                if !armed || parent <= 1 {
                    return Err(invalid("Macro worker guard is not armed"));
                }
                *state = Self::AwaitProgram;
                Ok(Reply::Hello { parent })
            }
            (state @ Self::AwaitProgram, Request::Prepare { length })
                if (1..=MAX_DOCUMENT).contains(&length) =>
            {
                *state = Self::Receiving {
                    length,
                    document: Vec::new(),
                };
                Ok(Reply::Ready {})
            }
            (Self::Receiving { length, document }, Request::Chunk { offset, bytes })
                if offset == document.len()
                    && (1..=CHUNK_BYTES).contains(&bytes.len())
                    && bytes.len() <= *length - offset =>
            {
                document.extend(bytes);
                Ok(Reply::Uploaded {
                    next: document.len(),
                })
            }
            (state @ Self::Receiving { .. }, Request::Open { instance }) => {
                let Self::Receiving { length, document } = state else {
                    unreachable!()
                };
                if document.len() != *length || instance == 0 {
                    return Err(invalid(
                        "Incomplete macro upload or invalid output identity",
                    ));
                }
                let program: Macro = serde_json::from_slice(document)?;
                if program.run != RunMode::Once {
                    return Err(invalid("Manual playback must run exactly once"));
                }
                if wayland_session() {
                    *state = Self::Wayland(WaylandJob::start(WaylandPlan::prepare(program)?)?);
                    return Ok(Reply::Ready {});
                }
                let output = LinuxMacroPlan::prepare(program)?.open(instance)?;
                let xorg = XorgAdmission::session_display()?
                    .map(|display| {
                        let syspath = output
                            .syspath()
                            .ok_or_else(|| invalid("Missing virtual input device path"))?;
                        XorgAdmission::connect(&display, syspath, instance).map(Box::new)
                    })
                    .transpose()?;
                let reply = if xorg.is_some() {
                    Reply::WaitingForXorg {}
                } else {
                    Reply::Ready {}
                };
                *state = Self::OwnsOutput {
                    output: Box::new(output),
                    started: None,
                    xorg,
                };
                Ok(reply)
            }
            (
                Self::OwnsOutput {
                    xorg: pending @ Some(_),
                    ..
                },
                Request::CheckXorg {},
            ) => {
                let ready = pending.as_ref().expect("pending Xorg admission").ready()?;
                if ready {
                    *pending = None;
                    Ok(Reply::Ready {})
                } else {
                    Ok(Reply::WaitingForXorg {})
                }
            }
            (state @ Self::OwnsOutput { xorg: None, .. }, Request::Tick {}) => {
                let Self::OwnsOutput {
                    output, started, ..
                } = state
                else {
                    unreachable!()
                };
                if started.is_none() {
                    output.trigger(true, 0).map_err(io::Error::other)?;
                }
                let now = started.get_or_insert_with(Instant::now).elapsed();
                match output
                    .poll(now.as_micros().try_into().unwrap_or(u64::MAX))
                    .map_err(io::Error::other)?
                {
                    PlaybackState::Running => Ok(Reply::Running {}),
                    PlaybackState::Finished => {
                        *state = Self::Done;
                        Ok(Reply::Finished {})
                    }
                    _ => Err(invalid("Unexpected manual playback scheduler state")),
                }
            }
            (state @ Self::OwnsOutput { .. }, Request::Stop {}) => {
                let Self::OwnsOutput { output, .. } = state else {
                    unreachable!()
                };
                output.cancel().map_err(io::Error::other)?;
                *state = Self::Done;
                Ok(Reply::Cancelled {})
            }
            (state @ Self::Wayland(_), request @ (Request::Tick {} | Request::Stop {})) => {
                let Self::Wayland(job) = state else {
                    unreachable!()
                };
                let reply = job.poll(matches!(request, Request::Stop {}))?;
                if matches!(reply, Reply::Finished {} | Reply::Cancelled {}) {
                    *state = Self::Done;
                }
                Ok(reply)
            }
            _ => Err(invalid(
                "Invalid macro worker operation for the current state",
            )),
        }
    }
}

fn wayland_session() -> bool {
    match env::var("XDG_SESSION_TYPE").as_deref() {
        Ok("wayland") => true,
        Ok("x11") => false,
        _ => env::var_os("WAYLAND_DISPLAY").is_some(),
    }
}

struct WaylandJob {
    cancel: Arc<AtomicBool>,
    thread: Option<JoinHandle<io::Result<PlaybackOutcome>>>,
}

impl WaylandJob {
    fn start(plan: WaylandPlan) -> io::Result<Self> {
        let cancel = Arc::new(AtomicBool::new(false));
        let signal = Arc::clone(&cancel);
        let thread = thread::Builder::new()
            .name("razinux-wayland-output".into())
            .spawn(move || plan.play(&signal))?;
        Ok(Self {
            cancel,
            thread: Some(thread),
        })
    }

    fn poll(&mut self, stop: bool) -> io::Result<Reply> {
        if stop {
            self.cancel.store(true, Ordering::Release);
        }
        if self
            .thread
            .as_ref()
            .is_some_and(|thread| thread.is_finished())
        {
            let result = self
                .thread
                .take()
                .expect("finished Wayland job")
                .join()
                .map_err(|_| io::Error::other("Wayland macro worker failed"))??;
            Ok(match result {
                PlaybackOutcome::Completed => Reply::Finished {},
                PlaybackOutcome::Cancelled => Reply::Cancelled {},
            })
        } else if stop {
            Ok(Reply::Cancelling {})
        } else {
            Ok(Reply::Running {})
        }
    }
}

impl Drop for WaylandJob {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let until = Instant::now() + STOP_TIMEOUT;
            while !thread.is_finished() && Instant::now() < until {
                thread::sleep(POLL_INTERVAL);
            }
            if thread.is_finished() {
                let _ = thread.join();
            }
        }
    }
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn bounded(error: io::Error) -> String {
    error.to_string().chars().take(512).collect()
}
