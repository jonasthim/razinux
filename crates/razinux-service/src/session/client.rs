use super::{FRAME_TIMEOUT, deadline::Deadline, endpoint, invalid};
use crate::wire::{read_message, write_message};
use razinux_core::{ProfileId, ipc::*};
use std::{
    fs, io,
    os::unix::{fs::MetadataExt, net::UnixStream},
    path::Path,
    thread,
    time::Duration,
};
pub struct Client {
    stream: Option<UnixStream>,
    next: u64,
    pub(super) recording: Option<super::recording_control::Control>,
}
impl Client {
    pub fn connect(runtime: &Path) -> io::Result<Self> {
        Ok(Self {
            stream: Some(endpoint::client(runtime)?),
            next: 1,
            recording: None,
        })
    }
    fn exchange(
        &mut self,
        body: RequestBody,
        response_budget: std::time::Duration,
        until: Option<std::time::Instant>,
    ) -> io::Result<ResponseBody> {
        let until = match (until, self.recording.and_then(|c| c.stop_until)) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        let stream = self.stream.as_mut().ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotConnected, "Session must be reconnected")
        })?;
        let id = self.next;
        self.next = self
            .next
            .checked_add(1)
            .ok_or_else(|| invalid("Session request identity exhausted"))?;
        let deadline = |budget| {
            let normal = std::time::Instant::now() + budget;
            until.map_or(normal, |u| u.min(normal))
        };
        let is_status = matches!(body, RequestBody::Status);
        write_message(
            &mut Deadline::until(stream, deadline(FRAME_TIMEOUT)),
            &Request {
                version: VERSION,
                request_id: id,
                body,
            },
        )
        .map_err(wire_error)?;
        let reply: Response = read_message(&mut Deadline::until(stream, deadline(response_budget)))
            .map_err(wire_error)?
            .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "Session disconnected"))?;
        if reply.version != VERSION || reply.request_id != id {
            if is_status && reply.request_id == id && super::upgrade::is_retirable_rejection(&reply)
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    super::OutdatedSession(reply.version),
                ));
            }
            return Err(invalid(
                "Session response version or request identity does not match",
            ));
        }
        if let ResponseBody::Error { code, message } = reply.body {
            let kind = match code {
                ErrorCode::Conflict => io::ErrorKind::AlreadyExists,
                ErrorCode::Busy => io::ErrorKind::WouldBlock,
                ErrorCode::Unavailable => io::ErrorKind::Unsupported,
                ErrorCode::Expired => io::ErrorKind::TimedOut,
                ErrorCode::Storage => io::ErrorKind::Other,
                _ => io::ErrorKind::InvalidData,
            };
            return Err(io::Error::new(kind, message));
        }
        Ok(reply.body)
    }
    pub(super) fn request_with_budget(
        &mut self,
        body: RequestBody,
        budget: std::time::Duration,
    ) -> io::Result<ResponseBody> {
        let result = self.exchange(body, budget, None);
        if result.is_err() {
            self.stream = None;
            self.recording = None;
        }
        result
    }
    pub(super) fn request_before(
        &mut self,
        body: RequestBody,
        until: std::time::Instant,
    ) -> io::Result<ResponseBody> {
        let result = self.exchange(body, FRAME_TIMEOUT, Some(until));
        if result.is_err() {
            self.stream = None;
            self.recording = None;
        }
        result
    }
    fn request(&mut self, body: RequestBody) -> io::Result<ResponseBody> {
        self.request_with_budget(body, FRAME_TIMEOUT)
    }
    pub(super) fn reject<T>(&mut self, message: &str) -> io::Result<T> {
        self.reject_with_kind(io::ErrorKind::InvalidData, message)
    }
    pub(super) fn reject_with_kind<T>(
        &mut self,
        kind: io::ErrorKind,
        message: &str,
    ) -> io::Result<T> {
        self.stream = None;
        self.recording = None;
        Err(io::Error::new(kind, message))
    }
    pub fn observe_foreground_profile(
        &mut self,
        generation: Option<u64>,
    ) -> io::Result<ForegroundProfile> {
        match self.request(RequestBody::ForegroundProfileObserve { generation })? {
            ResponseBody::ForegroundProfileObserved(ForegroundProfile::Resolved {
                profile: Some(id),
            }) if id.is_nil() => self.reject("Foreground profile identity is invalid"),
            ResponseBody::ForegroundProfileObserved(observation) => Ok(observation),
            _ => self.reject("Unexpected foreground profile response"),
        }
    }
    pub fn observe_foreground_wheel_browsing(
        &mut self,
        generation: Option<u64>,
    ) -> io::Result<ForegroundWheelBrowsing> {
        match self.request(RequestBody::ForegroundWheelBrowsingObserve { generation })? {
            ResponseBody::ForegroundWheelBrowsingObserved(ForegroundWheelBrowsing::Resolved {
                profile,
                ref entries,
            }) if profile.is_nil()
                || entries.is_empty()
                || entries.iter().any(|entry| entry.entry.is_nil())
                || entries
                    .windows(2)
                    .any(|pair| pair[0].entry >= pair[1].entry) =>
            {
                self.reject("Foreground wheel browsing identities are invalid")
            }
            ResponseBody::ForegroundWheelBrowsingObserved(observation) => Ok(observation),
            _ => self.reject("Unexpected foreground wheel browsing response"),
        }
    }
    pub fn ping(&mut self) -> io::Result<ProfileId> {
        match self.request(RequestBody::Ping)? {
            ResponseBody::Pong { instance } if !instance.is_nil() => Ok(instance),
            _ => self.reject("Unexpected ping response"),
        }
    }
    pub fn status(&mut self) -> io::Result<SessionStatus> {
        match self.request(RequestBody::Status)? {
            ResponseBody::Status(status)
                if !status.instance.is_nil() && status.inventory.validate().is_ok() =>
            {
                Ok(status)
            }
            _ => self.reject("Unexpected status response"),
        }
    }
    /// Retire the helper left running after its installed path was replaced.
    /// A differently located or still-linked helper stays in use.
    pub fn retire_replaced_helper(
        &mut self,
        installed: &Path,
        expected: &DirectoryIdentity,
    ) -> io::Result<Option<ProfileId>> {
        if !self.has_replaced_executable(installed) {
            return Ok(None);
        }
        for _ in 0..5 {
            let status = self.status()?;
            if !status.workspace_ready || status.workspace_directory.as_ref() != Some(expected) {
                return Err(invalid("The outdated resident does not own this workspace"));
            }
            if status.active_connections == 1 {
                if !self.has_replaced_executable(installed) {
                    return Err(invalid(
                        "The installed helper changed during upgrade recovery",
                    ));
                }
                self.shutdown()?;
                return Ok(Some(status.instance));
            }
            // Startup inventory checks can still be closing their connections.
            thread::sleep(Duration::from_millis(40));
        }
        Err(io::Error::new(
            io::ErrorKind::WouldBlock,
            "The outdated resident reports other active connections. Close them before retrying",
        ))
    }

    fn has_replaced_executable(&self, installed: &Path) -> bool {
        let Some(stream) = self.stream.as_ref() else {
            return false;
        };
        let Ok(peer) =
            nix::sys::socket::getsockopt(stream, nix::sys::socket::sockopt::PeerCredentials)
        else {
            return false;
        };
        peer.uid() == nix::unistd::geteuid().as_raw()
            && peer.pid() > 0
            && path_was_replaced(Path::new(&format!("/proc/{}/exe", peer.pid())), installed)
    }

    pub fn shutdown_idle(
        &mut self,
        instance: ProfileId,
        workspace: DirectoryIdentity,
    ) -> io::Result<()> {
        self.request_shutdown(RequestBody::ShutdownIdle {
            instance,
            workspace,
        })
    }

    pub fn shutdown(&mut self) -> io::Result<()> {
        self.request_shutdown(RequestBody::Shutdown)
    }

    fn request_shutdown(&mut self, command: RequestBody) -> io::Result<()> {
        match self.request(command)? {
            ResponseBody::ShutdownAccepted => {
                self.stream = None;
                self.recording = None;
                Ok(())
            }
            _ => self.reject("Unexpected shutdown response"),
        }
    }
}

fn path_was_replaced(executable: &Path, installed: &Path) -> bool {
    if !installed.is_absolute() {
        return false;
    }
    let (Ok(running), Ok(path)) = (fs::read_link(executable), fs::canonicalize(installed)) else {
        return false;
    };
    let mut previous = path.as_os_str().to_os_string();
    previous.push(" (deleted)");
    if running.as_os_str() != previous.as_os_str() {
        return false;
    }
    let (Ok(old), Ok(new)) = (fs::metadata(executable), fs::metadata(path)) else {
        return false;
    };
    old.is_file()
        && new.is_file()
        && new.mode() & 0o111 != 0
        && old.nlink() == 0
        && (old.dev(), old.ino()) != (new.dev(), new.ino())
}

pub(super) fn wire_error(error: crate::wire::Error) -> io::Error {
    match error {
        crate::wire::Error::Io(error) => error,
        other => invalid(format!("Invalid session frame: {other:?}")),
    }
}
