//! Ordinary-user helper startup and storage binding, used only off the UI thread.
use razinux_core::{ProfileId, ipc::DirectoryIdentity};
use razinux_service::session::{
    Client, OutdatedSession, retire_idle_outdated, state::StateDirectory,
};
use std::{
    io,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};
mod launcher;
pub(crate) use launcher::in_appimage;
use launcher::launch;
pub(crate) const HELPER_STARTUP_WAIT: Duration = Duration::from_secs(5);

pub(crate) enum ExistingConnectionError {
    Waiting(io::Error),
    Failed(String),
}
impl ExistingConnectionError {
    pub(crate) fn message(self) -> String {
        match self {
            Self::Waiting(error) => error.to_string(),
            Self::Failed(message) => message,
        }
    }
}

enum CheckError {
    Transport(String),
    Binding(String),
    Outdated(String),
}
impl CheckError {
    fn message(self) -> String {
        match self {
            Self::Transport(e) | Self::Binding(e) | Self::Outdated(e) => e,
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
        cancel: Option<&AtomicBool>,
    ) -> Result<Client, CheckError> {
        check_cancel(cancel).map_err(CheckError::Transport)?;
        let status = client.status().map_err(|e| {
            if e.get_ref()
                .is_some_and(|cause| cause.is::<OutdatedSession>())
            {
                return CheckError::Outdated(e.to_string());
            }
            CheckError::Transport(format!(
                "Session status failed; restart an outdated service: {e}"
            ))
        })?;
        if !status.workspace_ready || status.workspace_directory.as_ref() != Some(expected) {
            return Err(CheckError::Binding("The session service does not own this workspace directory. Stop that service before opening another state directory.".into()));
        }
        check_cancel(cancel).map_err(CheckError::Transport)?;
        Ok(client)
    }
    /// The workspace worker alone launches the resident process. A native
    /// inventory client must not own/kill a competing startup during close.
    pub fn connect_existing_cancellable(&self, cancel: &AtomicBool) -> Result<Client, String> {
        self.observe_existing_cancellable(cancel)
            .map_err(ExistingConnectionError::message)
    }
    pub(crate) fn observe_existing_cancellable(
        &self,
        cancel: &AtomicBool,
    ) -> Result<Client, ExistingConnectionError> {
        use ExistingConnectionError::{Failed, Waiting};
        check_cancel(Some(cancel)).map_err(Failed)?;
        let directory = StateDirectory::prepare(&self.state).map_err(|e| Failed(e.to_string()))?;
        let expected = directory.identity().map_err(|e| Failed(e.to_string()))?;
        check_cancel(Some(cancel)).map_err(Failed)?;
        let client = Client::connect(&self.runtime).map_err(|error| {
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
            ) {
                Waiting(error)
            } else {
                Failed(error.to_string())
            }
        })?;
        self.verify(client, &expected, Some(cancel))
            .map_err(|error| Failed(error.message()))
    }
    pub fn connect(&self) -> Result<Client, String> {
        self.connect_workspace(false)
    }

    pub(crate) fn connect_initial(&self) -> Result<Client, String> {
        self.connect_workspace(true)
    }

    fn connect_workspace(&self, retire_old: bool) -> Result<Client, String> {
        let directory = StateDirectory::prepare(&self.state).map_err(|e| e.to_string())?;
        self.connect_workspace_in(&directory, retire_old)
    }

    fn connect_workspace_in(
        &self,
        directory: &StateDirectory,
        retire_old: bool,
    ) -> Result<Client, String> {
        let expected = directory.identity().map_err(|e| e.to_string())?;
        match Client::connect(&self.runtime) {
            Ok(c) => match self.verify(c, &expected, None) {
                Ok(mut c) if retire_old => {
                    if let Some(retired) = c
                        .retire_replaced_helper(&self.executable, &expected)
                        .map_err(|error| error.to_string())?
                    {
                        if let Some(replacement) =
                            self.wait_for_retirement(&expected, Some(retired))?
                        {
                            return Ok(replacement);
                        }
                    } else {
                        return Ok(c);
                    }
                }
                Ok(c) => return Ok(c),
                Err(CheckError::Outdated(_)) if retire_old => {
                    retire_idle_outdated(&self.runtime, &expected).map_err(|e| e.to_string())?;
                    if let Some(replacement) = self.wait_for_retirement(&expected, None)? {
                        return Ok(replacement);
                    }
                }
                Err(error) => return Err(error.message()),
            },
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
        directory.check().map_err(|error| error.to_string())?;
        let mut startup = launch(self)?;
        let until = Instant::now() + HELPER_STARTUP_WAIT;
        loop {
            if let Ok(c) = Client::connect(&self.runtime) {
                match self.verify(c, &expected, None) {
                    Ok(c) => {
                        startup.detach();
                        return Ok(c);
                    }
                    Err(CheckError::Binding(e)) => return Err(e),
                    Err(CheckError::Transport(_) | CheckError::Outdated(_)) => {}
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

    /// Restart the verified resident without taking an active peer's session away.
    pub(crate) fn restart_resident(&self) -> Result<Client, String> {
        let directory = StateDirectory::prepare(&self.state).map_err(|error| error.to_string())?;
        let expected = directory.identity().map_err(|error| error.to_string())?;
        let mut target = None;
        let retry_until = Instant::now() + Duration::from_millis(250);
        loop {
            let client = match Client::connect(&self.runtime) {
                Ok(client) => client,
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
                    ) =>
                {
                    // There is no live resident at this endpoint. The regular
                    // launcher preserves the state-directory ownership check.
                    return self.connect_workspace_in(&directory, false);
                }
                Err(error) => return Err(error.to_string()),
            };
            let mut client = self
                .verify(client, &expected, None)
                .map_err(|error| error.message())?;
            let instance = client.ping().map_err(|error| error.to_string())?;
            if *target.get_or_insert(instance) != instance {
                return Err("The resident changed before accepting restart.".into());
            }
            directory.check().map_err(|error| error.to_string())?;
            match client.shutdown_idle(instance, expected.clone()) {
                Ok(()) => {
                    let replacement = match self.wait_for_retirement(&expected, Some(instance))? {
                        Some(client) => client,
                        None => self.connect_workspace_in(&directory, false)?,
                    };
                    return Ok(replacement);
                }
                Err(error)
                    if error.kind() == io::ErrorKind::WouldBlock
                        && Instant::now() < retry_until =>
                {
                    thread::sleep(Duration::from_millis(45));
                }
                Err(error) => return Err(error.to_string()),
            }
        }
    }

    fn wait_for_retirement(
        &self,
        expected: &DirectoryIdentity,
        retired: Option<ProfileId>,
    ) -> Result<Option<Client>, String> {
        let until = Instant::now() + Duration::from_secs(3);
        while Instant::now() < until {
            match Client::connect(&self.runtime) {
                Ok(client) => match self.verify(client, expected, None) {
                    Ok(mut current) => {
                        if retired.is_none()
                            || current
                                .status()
                                .is_ok_and(|status| Some(status.instance) != retired)
                        {
                            return Ok(Some(current));
                        }
                    }
                    Err(CheckError::Binding(error)) => return Err(error),
                    Err(CheckError::Transport(_) | CheckError::Outdated(_)) => {}
                },
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
                Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => {}
                Err(error) => return Err(error.to_string()),
            }
            thread::sleep(Duration::from_millis(25));
        }
        Err("The resident accepted shutdown but its endpoint remained busy".into())
    }
}
pub(crate) fn check_cancel(cancel: Option<&AtomicBool>) -> Result<(), String> {
    if cancel.is_some_and(|c| c.load(Ordering::Acquire)) {
        Err("Native inventory connection cancelled".into())
    } else {
        Ok(())
    }
}
