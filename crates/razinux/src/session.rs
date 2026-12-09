//! Foreground per-user service controls. No authentication or hardware action.
use razinux_service::session::{self, Client};
use std::{env, ffi::OsString, path::PathBuf, process::ExitCode};
const USAGE: &str =
    "Usage: razinux service run|status|stop [--runtime-dir ABSOLUTE_PRIVATE_DIRECTORY]";
pub fn command(args: &[OsString]) -> ExitCode {
    let (mode, runtime) = match args {
        [mode] if matches!(mode.to_str(), Some("run" | "status" | "stop")) => {
            (mode, env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from))
        }
        [mode, flag, path]
            if flag == "--runtime-dir"
                && matches!(mode.to_str(), Some("run" | "status" | "stop")) =>
        {
            (mode, Some(PathBuf::from(path)))
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let Some(runtime) = runtime else {
        eprintln!(
            "XDG_RUNTIME_DIR is not set. Start from an active user session or provide a private --runtime-dir."
        );
        return ExitCode::FAILURE;
    };
    let result = (|| {
        if mode == "run" {
            return session::run(&runtime);
        }
        let mut client = Client::connect(&runtime)?;
        if mode == "status" {
            let status = client.status()?;
            println!(
                "Instance: {}\nWorkspace: {}\nDevice control: {}",
                status.instance,
                if status.workspace_ready {
                    "connected"
                } else {
                    "not connected"
                },
                if status.device_control_ready {
                    "connected"
                } else {
                    "not connected"
                }
            );
            Ok(())
        } else {
            client.shutdown()?;
            println!("Shutdown accepted.");
            Ok(())
        }
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Session service: {error}");
            ExitCode::FAILURE
        }
    }
}
