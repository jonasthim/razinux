use razinux_core::recording::RecordingPhase;
use razinux_service::session::Client;
use std::{
    env,
    ffi::{OsStr, OsString},
    io::{self, Write},
    os::unix::ffi::OsStrExt,
    path::PathBuf,
    process::ExitCode,
    time::Duration,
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
    let mut i = 0;
    let usage = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Use recording-sources [--runtime-dir PATH], or record-keys --source PATH --consent [--runtime-dir PATH]. Records global Linux keys from that source; F12 stops and is excluded. No automatic save.",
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
        } else {
            return Err(usage());
        }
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
        "Selected path {:?}; name bytes {:?}. Release all keys. Global key recording starts after admission; F12 stops. Unsupported input discards the draft.",
        source, chosen.name
    );
    let id = client.start_recording(chosen.id, true)?;
    let mut phase = None;
    loop {
        let status = client.poll_recording(id)?;
        if phase != Some(status.phase) {
            match status.phase {
                RecordingPhase::Waiting => {
                    eprintln!("Waiting for source admission; release all keys.")
                }
                RecordingPhase::Recording => eprintln!("Recording global keys; press F12 to stop."),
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
        std::thread::sleep(Duration::from_millis(10));
    }
}
