//! Private ordinary-user IPC. Hardware and workspace RPC are separate work.
mod audio_inventory;
mod client;
mod deadline;
mod dpi;
mod endpoint;
mod equalizer;
mod foreground;
mod inventory;
mod inventory_client;
mod playback;
mod playback_client;
mod recording;
mod recording_client;
mod recording_control;
mod server;
pub mod state;
mod upgrade;
mod workspace;
mod workspace_client;
pub use client::Client;
pub use foreground::Sample as ForegroundSample;
pub use playback::{PlaybackCancel, PlaybackOutcome};
pub use server::{Server, Shutdown};
pub use upgrade::{OutdatedSession, retire_idle_outdated};
pub use workspace::{CHUNK_BYTES, MAX_TRANSFERS, TRANSFER_LIFETIME};
pub const MAX_CLIENTS: usize = 8;
pub const FRAME_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(2);
fn invalid(message: impl Into<String>) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, message.into())
}

/// Ordinary-user foreground service entry. It does not configure permissions.
pub fn run(runtime: &std::path::Path) -> std::io::Result<()> {
    if nix::unistd::geteuid().is_root() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "Run the session service as your ordinary desktop user",
        ));
    }
    Server::bind(runtime)?.run()
}

pub fn run_state(runtime: &std::path::Path, directory: &std::path::Path) -> std::io::Result<()> {
    if nix::unistd::geteuid().is_root() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "Run the session service as your ordinary desktop user",
        ));
    }
    Server::bind_state(runtime, directory)?.run()
}
