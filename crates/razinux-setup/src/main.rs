#![forbid(unsafe_code)]
use std::{env, ffi::OsString, path::Path, process::ExitCode};
const USAGE: &str = "Usage: razinux-setup check-access\n       razinux-setup request-access\n       razinux-setup install-access\n       razinux-setup stage-access --root ABSOLUTE_STAGING_DIRECTORY\n       razinux-setup system-helper\n       razinux-setup desktop-entry --prefix ABSOLUTE_PREFIX\n       razinux-setup --help\n       razinux-setup --version";
fn main() -> ExitCode {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let result = match args.as_slice() {
        [command] if command == "request-access" => {
            return match razinux_setup::request_access() {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("Device-access setup failed: {error}");
                    ExitCode::FAILURE
                }
            };
        }
        [command] if command == "system-helper" => match razinux_setup::system_helper_installed() {
            Ok(true) => return ExitCode::SUCCESS,
            Ok(false) => return ExitCode::from(3),
            Err(error) => Err(error),
        },
        [command, flag, prefix] if command == "desktop-entry" && flag == "--prefix" => {
            match razinux_setup::desktop_entry(Path::new(prefix)) {
                Ok(entry) => {
                    print!("{entry}");
                    return ExitCode::SUCCESS;
                }
                Err(error) => Err(error),
            }
        }
        [command] if command == "check-access" => match razinux_setup::access_installed() {
            Ok(true) => {
                println!("Razinux device-access policy is installed.");
                return ExitCode::SUCCESS;
            }
            Ok(false) => {
                eprintln!("Razinux device-access policy needs installer integration.");
                return ExitCode::from(3);
            }
            Err(error) => Err(error),
        },
        [command] if command == "install-access" => razinux_setup::install_access(),
        [command, flag, root] if command == "stage-access" && flag == "--root" => {
            razinux_setup::stage_access(Path::new(root))
        }
        [flag] if flag == "--help" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        [flag] if flag == "--version" => {
            println!("razinux-setup {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(outcome) => {
            println!("Device-access policy: {outcome:?}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Device-access setup failed: {error}");
            ExitCode::FAILURE
        }
    }
}
