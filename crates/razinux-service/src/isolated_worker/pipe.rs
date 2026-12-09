use nix::{
    fcntl::{FcntlArg, OFlag, fcntl},
    poll::{PollFd, PollFlags, PollTimeout, poll},
};
use std::{
    io::{self, Read, Write},
    os::fd::AsFd,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
pub(super) fn nonblocking(fd: &impl AsFd) -> io::Result<()> {
    let flags = OFlag::from_bits_truncate(fcntl(fd, FcntlArg::F_GETFL)?);
    fcntl(fd, FcntlArg::F_SETFL(flags | OFlag::O_NONBLOCK))?;
    Ok(())
}
pub(super) struct DeadlinePipe<'a, T> {
    pipe: &'a mut T,
    until: Instant,
    cancel: &'a AtomicBool,
}
impl<'a, T: AsFd> DeadlinePipe<'a, T> {
    pub fn new(pipe: &'a mut T, until: Instant, cancel: &'a AtomicBool) -> Self {
        Self {
            pipe,
            until,
            cancel,
        }
    }
    fn remaining(&self) -> io::Result<Duration> {
        if self.cancel.load(Ordering::Acquire) {
            // Read/Write::read_exact/write_all retry Interrupted automatically.
            // Cancellation must escape those loops rather than spinning forever.
            return Err(io::Error::new(
                io::ErrorKind::ConnectionAborted,
                "Worker operation cancelled; outcome uncertain",
            ));
        }
        self.until
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::TimedOut,
                    "Worker operation deadline expired; outcome uncertain",
                )
            })
    }
    fn wait(&self, flags: PollFlags) -> io::Result<()> {
        let remaining = self.remaining()?.min(Duration::from_millis(20));
        let timeout = PollTimeout::try_from(remaining).map_err(io::Error::other)?;
        match poll(&mut [PollFd::new(self.pipe.as_fd(), flags)], timeout) {
            Ok(_) | Err(nix::errno::Errno::EINTR) => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}
impl<T: Read + AsFd> Read for DeadlinePipe<'_, T> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        loop {
            self.remaining()?;
            match self.pipe.read(bytes) {
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => self.wait(PollFlags::POLLIN)?,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                result => return result,
            }
        }
    }
}
impl<T: Write + AsFd> Write for DeadlinePipe<'_, T> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        loop {
            self.remaining()?;
            match self.pipe.write(bytes) {
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => self.wait(PollFlags::POLLOUT)?,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                result => return result,
            }
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        self.remaining()?;
        self.pipe.flush()
    }
}
