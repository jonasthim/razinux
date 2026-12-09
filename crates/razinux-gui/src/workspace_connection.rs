//! Ordinary-user helper startup and storage binding, used only off the UI thread.
use razinux_core::ipc::DirectoryIdentity;
use razinux_service::session::{Client, state::StateDirectory};
use std::{
    io,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};
mod launcher;
use launcher::launch;
enum CheckError {
    Transport(String),
    Binding(String),
}
impl CheckError {
    fn message(self) -> String {
        match self {
            Self::Transport(e) | Self::Binding(e) => e,
        }
    }
}
#[derive(Clone, Debug)]
pub struct ServiceConfig {
    pub runtime: PathBuf,
    pub state: PathBuf,
    pub executable: PathBuf,
    /// Explicit in fixtures: false never starts native metadata discovery.
    pub devices: bool,
}
impl ServiceConfig {
    pub fn desktop() -> Result<Self, String> {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .ok_or("An absolute XDG_RUNTIME_DIR is required for the session service")?;
        let state = super::workspace_io::default_directory()?;
        let executable = std::env::current_exe()
            .map_err(|e| e.to_string())?
            .parent()
            .ok_or("Application directory is unavailable")?
            .join("razinux");
        Ok(Self {
            runtime,
            state,
            executable,
            devices: true,
        })
    }
    fn verify(
        &self,
        mut client: Client,
        expected: &DirectoryIdentity,
    ) -> Result<Client, CheckError> {
        let status = client.status().map_err(|e| {
            CheckError::Transport(format!(
                "Session status failed; restart an outdated service: {e}"
            ))
        })?;
        if !status.workspace_ready || status.workspace_directory.as_ref() != Some(expected) {
            return Err(CheckError::Binding("The session service does not own this workspace directory. Stop that service before opening another state directory.".into()));
        }
        Ok(client)
    }
    pub fn connect(&self) -> Result<Client, String> {
        let directory = StateDirectory::prepare(&self.state).map_err(|e| e.to_string())?;
        let expected = directory.identity().map_err(|e| e.to_string())?;
        match Client::connect(&self.runtime) {
            Ok(c) => return self.verify(c, &expected).map_err(CheckError::message),
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
                ) => {}
            Err(e) => return Err(e.to_string()),
        }
        if !self.executable.is_absolute() {
            return Err("The session helper path must be absolute".into());
        }
        let mut startup = launch(self)?;
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            if let Ok(c) = Client::connect(&self.runtime) {
                match self.verify(c, &expected) {
                    Ok(c) => {
                        startup.detach();
                        return Ok(c);
                    }
                    Err(CheckError::Binding(e)) => return Err(e),
                    Err(CheckError::Transport(_)) => {}
                }
            }
            if let Ok(message) = startup.exited.try_recv() {
                return Err(message);
            }
            if Instant::now() >= until {
                return Err(
                    "The session service did not become available within five seconds".into(),
                );
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}
