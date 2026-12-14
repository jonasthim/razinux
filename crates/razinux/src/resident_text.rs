//! A resident-owned clipboard worker that outlives each text playback request.
use razinux::{x11_text_paste::X11TextClipboard, xorg_playback::XorgAdmission};
use razinux_core::workspace::MouseButtonAction;
use razinux_service::{
    isolated_worker::{MAX_BODY, Message, ProcessWorker, VERSION, WorkerPool},
    session::{PlaybackCancel, PlaybackOutcome, Server},
    wire::{read_message, write_message},
};
use rustix::event::{PollFd, PollFlags, poll};
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsStr,
    io::{self, Write},
    path::Path,
    process::{self, Command, ExitCode},
    sync::{
        atomic::AtomicBool,
        mpsc::{SyncSender, sync_channel},
    },
    thread,
    time::Duration,
};

const EXCHANGE_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Deserialize, Serialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Prepare { text: String },
    Discard,
    Paste,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "result", rename_all = "snake_case", deny_unknown_fields)]
enum Reply {
    Prepared,
    Discarded,
    Pasted,
    Failed { message: String },
}

struct Job {
    text: String,
    cancel: PlaybackCancel,
    result: SyncSender<io::Result<PlaybackOutcome>>,
}

pub(super) fn configure(server: Server) -> io::Result<Server> {
    let executable = crate::worker_executable()?;
    let pool = WorkerPool::new(1)?;
    let (submit, jobs) = sync_channel::<Job>(1);
    // The thread that spawns the child must outlive the client job. Linux
    // delivers the parent-death signal when that creating thread exits.
    thread::Builder::new()
        .name("razinux-clipboard-supervisor".into())
        .spawn(move || {
            let mut worker = None;
            while let Ok(job) = jobs.recv() {
                let completed = play(&mut worker, &pool, &executable, job.text, &job.cancel);
                let _ = job.result.send(completed);
            }
        })?;
    Ok(server.with_saved_text_playback(move |_, text, cancel| {
        let (result, completed) = sync_channel(1);
        submit
            .send(Job {
                text,
                cancel: cancel.clone(),
                result,
            })
            .map_err(|_| "The X11 clipboard supervisor stopped")?;
        completed
            .recv()
            .map_err(|_| "The X11 clipboard supervisor stopped")?
            .map_err(|error| error.to_string())
    }))
}

fn play(
    slot: &mut Option<ProcessWorker>,
    pool: &WorkerPool,
    executable: &Path,
    text: String,
    cancel: &PlaybackCancel,
) -> io::Result<PlaybackOutcome> {
    if cancel.requested() {
        return Ok(PlaybackOutcome::Cancelled);
    }
    if slot.as_ref().is_some_and(|worker| !worker.is_usable()) {
        *slot = None;
    }
    if slot.is_none() {
        if XorgAdmission::session_display()?.is_none() {
            return Err(io::Error::other(
                "Saved text playback requires a native X11 session",
            ));
        }
        let mut command = Command::new(executable);
        command
            .arg("--internal-saved-text-worker")
            .arg(process::id().to_string());
        *slot = Some(pool.spawn("x11-clipboard", command)?);
    }
    let worker = slot.as_mut().expect("clipboard worker started");
    if !matches!(
        exchange(worker, Request::Prepare { text })?,
        Reply::Prepared
    ) {
        return Err(io::Error::other(
            "Unexpected X11 preparation acknowledgement",
        ));
    }
    if cancel.requested() {
        return match exchange(worker, Request::Discard)? {
            Reply::Discarded => Ok(PlaybackOutcome::Cancelled),
            _ => Err(io::Error::other(
                "Unexpected X11 cancellation acknowledgement",
            )),
        };
    }
    // Once the chord is issued, the worker finishes or restores the
    // selection even if the requesting peer closes its connection.
    match exchange(worker, Request::Paste)? {
        Reply::Pasted => Ok(PlaybackOutcome::Completed),
        _ => Err(io::Error::other("Unexpected X11 paste acknowledgement")),
    }
}

fn exchange(worker: &mut ProcessWorker, request: Request) -> io::Result<Reply> {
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

pub(super) fn run(parent: &OsStr) -> ExitCode {
    let serve = || -> io::Result<()> {
        if razinux_platform::hid::current_user_id() == 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Clipboard workers require an ordinary user",
            ));
        }
        let parent = parent
            .to_str()
            .and_then(|value| value.parse::<u32>().ok())
            .ok_or_else(|| io::Error::other("Invalid clipboard worker parent"))?;
        razinux_platform::worker_parent::guard(parent)?;
        let display = XorgAdmission::session_display()?
            .ok_or_else(|| io::Error::other("Saved text playback requires a native X11 session"))?;
        let mut clipboard = X11TextClipboard::connect(&display)?;
        listen(&mut clipboard)
    };
    match serve() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Clipboard worker: {}", error.to_string().escape_debug());
            ExitCode::FAILURE
        }
    }
}

fn listen(clipboard: &mut X11TextClipboard) -> io::Result<()> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut sequence = 0u64;
    loop {
        clipboard.dispatch_pending()?;
        let request_events = {
            let mut fds = [
                PollFd::new(&input, PollFlags::IN),
                PollFd::from_borrowed_fd(clipboard.event_descriptor(), PollFlags::IN),
            ];
            match poll(&mut fds, None) {
                Err(rustix::io::Errno::INTR) => continue,
                result => result?,
            };
            fds[0].revents()
        };
        if !request_events.contains(PollFlags::IN) {
            if request_events.intersects(PollFlags::HUP | PollFlags::ERR | PollFlags::NVAL) {
                return Ok(());
            }
            continue;
        }
        let Some(message) = read_message::<Message>(&mut input).map_err(|error| {
            io::Error::other(format!("Invalid clipboard worker envelope: {error:?}"))
        })?
        else {
            return Ok(());
        };
        if message.version != VERSION
            || Some(message.id) != sequence.checked_add(1)
            || message.bytes.len() > MAX_BODY
        {
            return Err(io::Error::other(
                "Invalid clipboard worker request identity or size",
            ));
        }
        sequence = message.id;
        let reply = match handle(clipboard, serde_json::from_slice(&message.bytes)?) {
            Ok(reply) => reply,
            Err(error) => Reply::Failed {
                message: error.to_string().chars().take(500).collect(),
            },
        };
        write_message(
            &mut output,
            &Message {
                version: VERSION,
                id: sequence,
                bytes: serde_json::to_vec(&reply)?,
            },
        )
        .map_err(|error| {
            io::Error::other(format!("Could not reply to clipboard worker: {error:?}"))
        })?;
        output.flush()?;
    }
}

fn handle(clipboard: &mut X11TextClipboard, request: Request) -> io::Result<Reply> {
    match request {
        Request::Prepare { text } => {
            if !MouseButtonAction::naga_text_is_valid(&text) {
                return Err(io::Error::other("Invalid saved text"));
            }
            clipboard.prepare_paste(&text)?;
            Ok(Reply::Prepared)
        }
        Request::Discard => {
            clipboard.discard_prepared_paste();
            Ok(Reply::Discarded)
        }
        Request::Paste => {
            clipboard.commit_paste()?;
            Ok(Reply::Pasted)
        }
    }
}
