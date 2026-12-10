//! Fixed private metadata/getter process. No settings/write command is admitted here.
mod client;
mod dpi;
mod host;
mod inventory_client;
mod inventory_transfer;
mod protocol;
mod server;
pub(super) use client::Session;
pub(crate) use dpi::read_naga_dpi;
pub(crate) use inventory_client::capture as capture_inventory;
use std::{io, process::ExitCode};
pub(super) fn run(parent: &std::ffi::OsStr) -> ExitCode {
    if razinux_platform::hid::current_user_id() == 0 {
        eprintln!("Device workers must run as the ordinary desktop user");
        return ExitCode::FAILURE;
    }
    let guarded = parent
        .to_str()
        .and_then(|p| p.parse::<u32>().ok())
        .ok_or_else(|| io::Error::other("Invalid expected parent identity"))
        .and_then(razinux_platform::worker_parent::guard);
    if let Err(error) = guarded {
        eprintln!("Device worker parent guard failed: {error}");
        return ExitCode::FAILURE;
    }
    match server::serve(
        &mut io::stdin().lock(),
        &mut io::stdout().lock(),
        host::Hardware::default(),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!(
                "Device worker: {}",
                error.to_string().chars().take(1024).collect::<String>()
            );
            ExitCode::FAILURE
        }
    }
}
#[cfg(test)]
mod tests;

#[cfg(test)]
mod inventory_tests;
