//! Private ordinary-user capture process and its resident-side Rust client.
//! This boundary preserves Linux events; it performs no vendor-key conversion.
mod client;
mod host;
mod protocol;
mod server;
pub use client::CaptureSession;
use razinux_platform::input_capture::InputIdentity;
use serde::{Deserialize, Serialize};
use std::{io, os::unix::ffi::OsStrExt, path::Path, process::ExitCode};

/// Explicit node selection. Kernel input IDs match a class of devices, not a
/// unique/stable physical identity. No discovery or reconnect is performed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub path: Vec<u8>,
    pub identity: InputIdentity,
}
impl Selection {
    pub fn new(path: &Path, identity: InputIdentity) -> io::Result<Self> {
        let value = Self {
            path: path.as_os_str().as_bytes().to_vec(),
            identity,
        };
        value.validate()?;
        Ok(value)
    }
    pub fn validate(&self) -> io::Result<()> {
        if self.path.is_empty()
            || self.path.len() > 512
            || self.path[0] != b'/'
            || self.path.contains(&0)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Expected an absolute input byte path of at most 512 bytes without NUL",
            ));
        }
        Ok(())
    }
}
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
mod tests;
