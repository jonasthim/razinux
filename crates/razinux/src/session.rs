//! Foreground per-user service controls. No authentication or hardware action.
use razinux_service::session::{self, Client};
use std::{env, ffi::OsString, path::PathBuf, process::ExitCode};
const USAGE: &str = "Usage: razinux service run|status|stop [--runtime-dir ABSOLUTE_PRIVATE_DIRECTORY] [--state-dir ABSOLUTE_PRIVATE_DIRECTORY]";
pub fn command(args: &[OsString]) -> ExitCode {
    let Some(mode) = args
        .first()
        .filter(|m| matches!(m.to_str(), Some("run" | "status" | "stop")))
    else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let mut runtime = None;
    let mut state = None;
    let mut flags = args[1..].chunks_exact(2);
    for pair in &mut flags {
        if pair[0] == "--runtime-dir" && runtime.is_none() {
            runtime = Some(PathBuf::from(&pair[1]));
        } else if pair[0] == "--state-dir" && state.is_none() && mode == "run" {
            state = Some(PathBuf::from(&pair[1]));
        } else {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    }
    if !flags.remainder().is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let Some(runtime) = runtime.or_else(|| env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from))
    else {
        eprintln!(
            "XDG_RUNTIME_DIR is not set. Start from an active user session or provide a private --runtime-dir."
        );
        return ExitCode::FAILURE;
    };
    let result = (|| {
        if mode == "run" {
            let state = match state {
                Some(p) => p,
                None => session::state::default_directory()?,
            };
            return session::run_state(&runtime, &state);
        }
        let mut c = Client::connect(&runtime)?;
        if mode == "status" {
            let s = c.status()?;
            println!(
                "Instance: {}\nWorkspace: {}\nDevice control: {}",
                s.instance,
                if s.workspace_ready {
                    "connected"
                } else {
                    "not connected"
                },
                if s.device_control_ready {
                    "connected"
                } else {
                    "not connected"
                }
            );
            Ok(())
        } else {
            c.shutdown()?;
            println!("Shutdown accepted.");
            Ok(())
        }
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!(
                "Session service: {}",
                e.to_string().chars().take(4096).collect::<String>()
            );
            ExitCode::FAILURE
        }
    }
}
