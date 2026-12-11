use razinux_core::ipc::MacroPlaybackPhase;
use razinux_service::session::Client;
use std::{env, ffi::OsString, io, path::PathBuf, process::ExitCode, thread, time::Duration};

pub(super) const USAGE: &str =
    "Usage: razinux play-macro --name NAME --consent [--runtime-dir PATH]";

pub(super) fn command(mut args: &[OsString]) -> ExitCode {
    let mut name = None;
    let mut runtime = None;
    let mut consent = false;
    loop {
        match args {
            [flag, value, rest @ ..] if flag == "--name" && name.is_none() => {
                name = value.to_str().filter(|name| !name.is_empty());
                if name.is_none() {
                    return usage();
                }
                args = rest;
            }
            [flag, value, rest @ ..] if flag == "--runtime-dir" && runtime.is_none() => {
                runtime = Some(PathBuf::from(value));
                args = rest;
            }
            [flag, rest @ ..] if flag == "--consent" && !consent => {
                consent = true;
                args = rest;
            }
            [] => break,
            _ => return usage(),
        }
    }
    let Some(name) = name.filter(|_| consent) else {
        return usage();
    };
    let Some(runtime) = runtime.or_else(|| env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from))
    else {
        eprintln!("Set XDG_RUNTIME_DIR or provide a private --runtime-dir.");
        return ExitCode::FAILURE;
    };
    match play(&runtime, name) {
        Ok(()) => {
            println!("Macro playback finished.");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Macro playback: {}", error.to_string().escape_debug());
            ExitCode::FAILURE
        }
    }
}

fn play(runtime: &std::path::Path, name: &str) -> io::Result<()> {
    let mut client = Client::connect(runtime)?;
    let snapshot = client
        .load_workspace()?
        .ok_or_else(|| io::Error::other("No saved workspace"))?;
    let mut matching = snapshot
        .workspace
        .macros
        .iter()
        .filter(|program| program.name == name);
    let program = matching
        .next()
        .ok_or_else(|| io::Error::other("No macro with that name"))?;
    if matching.next().is_some() {
        return Err(io::Error::other("More than one saved macro has that name"));
    }
    let job = client.start_macro_playback(program.id, snapshot.generation, true)?;
    loop {
        match client.poll_macro_playback(job)? {
            MacroPlaybackPhase::Running | MacroPlaybackPhase::Stopping => {
                thread::sleep(Duration::from_millis(25));
            }
            MacroPlaybackPhase::Completed => return Ok(()),
            MacroPlaybackPhase::Cancelled => return Err(io::Error::other("The run was cancelled")),
            MacroPlaybackPhase::Failed { message } => return Err(io::Error::other(message)),
        }
    }
}

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}
