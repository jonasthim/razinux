use super::{FRAME_TIMEOUT, deadline::Deadline, endpoint, invalid};
use crate::wire::{read_message, write_message};
use razinux_core::{ProfileId, ipc::*};
use std::{io, os::unix::net::UnixStream, path::Path};
pub struct Client {
    stream: Option<UnixStream>,
    next: u64,
}
impl Client {
    pub fn connect(runtime: &Path) -> io::Result<Self> {
        Ok(Self {
            stream: Some(endpoint::client(runtime)?),
            next: 1,
        })
    }
    fn exchange(
        &mut self,
        body: RequestBody,
        response_budget: std::time::Duration,
    ) -> io::Result<ResponseBody> {
        let stream = self.stream.as_mut().ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotConnected, "Session must be reconnected")
        })?;
        let id = self.next;
        self.next = self
            .next
            .checked_add(1)
            .ok_or_else(|| invalid("Session request identity exhausted"))?;
        write_message(
            &mut Deadline::new(stream, FRAME_TIMEOUT),
            &Request {
                version: VERSION,
                request_id: id,
                body,
            },
        )
        .map_err(wire_error)?;
        let reply: Response = read_message(&mut Deadline::new(stream, response_budget))
            .map_err(wire_error)?
            .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "Session disconnected"))?;
        if reply.version != VERSION || reply.request_id != id {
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
        let result = self.exchange(body, budget);
        if result.is_err() {
            self.stream = None;
        }
        result
    }
    fn request(&mut self, body: RequestBody) -> io::Result<ResponseBody> {
        self.request_with_budget(body, FRAME_TIMEOUT)
    }
    pub(super) fn reject<T>(&mut self, message: &str) -> io::Result<T> {
        self.stream = None;
        Err(invalid(message))
    }
    pub fn ping(&mut self) -> io::Result<ProfileId> {
        match self.request(RequestBody::Ping)? {
            ResponseBody::Pong { instance } if !instance.is_nil() => Ok(instance),
            _ => self.reject("Unexpected ping response"),
        }
    }
    pub fn status(&mut self) -> io::Result<SessionStatus> {
        match self.request(RequestBody::Status)? {
            ResponseBody::Status(status) if !status.instance.is_nil() => Ok(status),
            _ => self.reject("Unexpected status response"),
        }
    }
    pub fn shutdown(&mut self) -> io::Result<()> {
        match self.request(RequestBody::Shutdown)? {
            ResponseBody::ShutdownAccepted => {
                self.stream = None;
                Ok(())
            }
            _ => self.reject("Unexpected shutdown response"),
        }
    }
}

fn wire_error(error: crate::wire::Error) -> io::Error {
    match error {
        crate::wire::Error::Io(error) => error,
        other => invalid(format!("Invalid session frame: {other:?}")),
    }
}
