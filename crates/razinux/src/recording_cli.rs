use razinux_core::recording::{RecordingPhase, StopTrigger};
use razinux_service::session::Client;
use std::{
    env,
    ffi::{OsStr, OsString},
    io::{self, Write},
    os::unix::ffi::OsStrExt,
    path::PathBuf,
    process::ExitCode,
    time::{Duration, Instant},
};
pub fn command(args: &[OsString], record: bool) -> ExitCode {
    let result = run(args, record);
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!(
                "Recording: {}",
                error.to_string().chars().take(1024).collect::<String>()
            );
            ExitCode::FAILURE
        }
    }
}
fn run(args: &[OsString], record: bool) -> io::Result<()> {
    let mut runtime = None;
    let mut source = None;
    let mut consent = false;
    let mut stop_after = None;
    let mut explicit_stop = None;
    let mut i = 0;
    let usage = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Use recording-sources [--runtime-dir PATH], or record-input --source PATH --consent [--runtime-dir PATH] [--stop-after-ms 1..86400000] [--stop-key CODE|none]. Records global input: Linux keys/buttons and raw relative motion/wheel frames. Keep the source idle and release all keys/buttons before admission. Default F12 stops; a timer defaults to no reserved key. No automatic save.",
        )
    };
    while i < args.len() {
        if args[i] == "--runtime-dir" && runtime.is_none() && i + 1 < args.len() {
            runtime = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if record && args[i] == "--source" && source.is_none() && i + 1 < args.len() {
            source = Some(args[i + 1].clone());
            i += 2;
        } else if record && args[i] == "--consent" && !consent {
            consent = true;
            i += 1;
        } else if record
            && args[i] == "--stop-after-ms"
            && stop_after.is_none()
            && i + 1 < args.len()
        {
            let ms = args[i + 1]
                .to_str()
                .and_then(|v| v.parse::<u64>().ok())
                .filter(|v| *v > 0 && *v <= razinux_core::workspace::MAX_DURATION_US / 1000)
                .ok_or_else(usage)?;
            stop_after = Some(Duration::from_millis(ms));
            i += 2;
        } else if record && args[i] == "--stop-key" && explicit_stop.is_none() && i + 1 < args.len()
        {
            let trigger = if args[i + 1] == "none" {
                StopTrigger::External {}
            } else {
                let code = args[i + 1]
                    .to_str()
                    .and_then(|v| v.parse::<u16>().ok())
                    .ok_or_else(usage)?;
                StopTrigger::Key { code }
            };
            if !trigger.valid() {
                return Err(usage());
            }
            explicit_stop = Some(trigger);
            i += 2;
        } else {
            return Err(usage());
        }
    }
    let stop = explicit_stop.unwrap_or(if stop_after.is_some() {
        StopTrigger::External {}
    } else {
        StopTrigger::Key { code: 88 }
    });
    if record && stop == (StopTrigger::External {}) && stop_after.is_none() {
        return Err(usage());
    }
    if record && (source.is_none() || !consent) {
        return Err(usage());
    }
    let runtime = runtime
        .or_else(|| env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from))
        .ok_or_else(usage)?;
    let mut client = Client::connect(&runtime)?;
    let sources = client.recording_sources()?;
    if !record {
        for s in sources {
            println!(
                "{:?}; name: {:?}",
                OsStr::from_bytes(&s.path),
                s.name.as_deref().map(OsStr::from_bytes)
            );
        }
        return Ok(());
    }
    let source = source.expect("validated source");
    let chosen = sources
        .into_iter()
        .find(|s| s.path == source.as_os_str().as_bytes())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "Selected source is absent from the fresh observation",
            )
        })?;
    eprintln!(
        "Selected path {:?}; name bytes {:?}. Keep the source idle and release all keys/buttons before admission. Captures keys/buttons and raw relative motion/wheel frames. Unsupported input discards the draft.",
        source, chosen.name
    );
    let id = client.start_recording(chosen.id, true, stop)?;
    let mut phase = None;
    let mut recording_since = None;
    let mut previous_progress = None;
    let mut progress_polls = 0;
    loop {
        let mut status = client.poll_recording(id)?;
        if status.phase == RecordingPhase::Recording {
            let origin = recording_since.get_or_insert_with(Instant::now);
            if stop_after.is_some_and(|delay| origin.elapsed() >= delay) {
                status = client.stop_recording(id)?;
            }
        }
        if phase != Some(status.phase) {
            match status.phase {
                RecordingPhase::Waiting => {
                    eprintln!(
                        "Waiting for source admission; keep the source idle and release all keys/buttons."
                    )
                }
                RecordingPhase::Recording => match stop {
                    StopTrigger::Key { code: 88 } => {
                        eprintln!("Recording global input; press F12 to stop.")
                    }
                    StopTrigger::Key { code } => {
                        eprintln!("Recording global input; Linux code {code} stops.")
                    }
                    StopTrigger::External {} => {
                        eprintln!("Recording global input; timed Stop is enabled.")
                    }
                },
                RecordingPhase::Stopping => eprintln!("Stopping; draining available input frames."),
                RecordingPhase::Completed => {
                    eprintln!("Recording stopped; returning an unsaved draft.")
                }
            }
            phase = Some(status.phase);
        }
        if status.phase == RecordingPhase::Completed {
            let steps = client.recording_steps(&status)?;
            // The complete local draft is validated. Connection teardown releases
            // server state; a redundant fallible cleanup must not gate this data.
            drop(client);
            let mut out = io::stdout().lock();
            serde_json::to_writer(&mut out, &steps)?;
            writeln!(out)?;
            return Ok(());
        }
        // Every complete consumed report advances reports, even when its
        // samples are filtered from macro intent. Drain those reports promptly,
        // while bounding uninterrupted control work and checking the timer on
        // every pass above. Statuses with no consumed report retain idle backoff.
        let progressing = matches!(
            status.phase,
            RecordingPhase::Recording | RecordingPhase::Stopping
        ) && previous_progress.is_none_or(|(last_phase, last_reports)| {
            status.phase != last_phase || status.reports > last_reports
        });
        previous_progress = Some((status.phase, status.reports));
        if progressing {
            progress_polls += 1;
            if progress_polls == 64 {
                std::thread::sleep(Duration::from_millis(1));
                progress_polls = 0;
            }
        } else {
            progress_polls = 0;
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
