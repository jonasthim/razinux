use super::{FRAME_TIMEOUT, deadline::Deadline, endpoint, invalid};
use crate::wire::{read_message, write_message};
use razinux_core::{ProfileId, ipc::*};
use std::{io, os::unix::net::UnixStream, path::Path};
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
            if is_status && reply.request_id == id && super::upgrade::is_v8_rejection(&reply) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    super::OutdatedSession,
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
    pub fn shutdown(&mut self) -> io::Result<()> {
        match self.request(RequestBody::Shutdown)? {
            ResponseBody::ShutdownAccepted => {
                self.stream = None;
                self.recording = None;
                Ok(())
            }
            _ => self.reject("Unexpected shutdown response"),
        }
    }
}

pub(super) fn wire_error(error: crate::wire::Error) -> io::Error {
    match error {
        crate::wire::Error::Io(error) => error,
        other => invalid(format!("Invalid session frame: {other:?}")),
    }
}
