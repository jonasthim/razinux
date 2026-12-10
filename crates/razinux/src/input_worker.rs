//! Private ordinary-user capture process and its resident-side Rust client.
//! This boundary preserves Linux events; it performs no vendor-key conversion.
mod admission;
mod client;
pub use admission::{RecorderInput, RecorderRead, RecorderWait};
mod host;
mod protocol;
mod server;
mod sources_client;
mod sources_codec;
pub use client::CaptureSession;
pub use sources_client::{capture_sources, capture_sources_collected};
use std::{io, process::ExitCode};

pub use razinux_platform::input_sources::InputSelection as Selection;
/// Only the fixed CLI child entry calls this; do not arm a parent-death guard in
/// the deliberately resident service or GUI process.
#[doc(hidden)]
pub fn run(parent: &std::ffi::OsStr) -> ExitCode {
    if razinux_platform::hid::current_user_id() == 0 {
        eprintln!("Input workers must run as the ordinary desktop user");
        return ExitCode::FAILURE;
    }
    let result = parent
        .to_str()
        .and_then(|s| s.parse::<u32>().ok())
        .ok_or_else(|| io::Error::other("Invalid expected input-worker parent"))
        .and_then(razinux_platform::worker_parent::guard)
        .and_then(|()| {
            server::serve(
                &mut io::stdin().lock(),
                &mut io::stdout().lock(),
                host::Hardware::default(),
            )
        });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!(
                "Input worker: {}",
                e.to_string().chars().take(1024).collect::<String>()
            );
            ExitCode::FAILURE
        }
    }
}
#[cfg(test)]
mod admission_tests;
#[cfg(test)]
mod sources_tests;
#[cfg(test)]
mod tests;
