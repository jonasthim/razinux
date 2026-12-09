//! One absolute budget for the entire frame, including all partial syscalls.
use std::{
    io::{self, Read, Write},
    os::unix::net::UnixStream,
    time::{Duration, Instant},
};
pub(super) struct Deadline<'a> {
    stream: &'a mut UnixStream,
    until: Instant,
}
impl<'a> Deadline<'a> {
    pub fn new(stream: &'a mut UnixStream, budget: Duration) -> Self {
        Self {
            stream,
            until: Instant::now() + budget,
        }
    }
    pub fn until(stream: &'a mut UnixStream, until: Instant) -> Self {
        Self { stream, until }
    }
    fn remaining(&self) -> io::Result<Duration> {
        self.until
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::TimedOut, "Session frame deadline expired")
            })
    }
}
impl Read for Deadline<'_> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        self.stream.set_read_timeout(Some(self.remaining()?))?;
        self.stream.read(bytes)
    }
}
impl Write for Deadline<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.stream.set_write_timeout(Some(self.remaining()?))?;
        self.stream.write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nix::sys::socket::{setsockopt, sockopt};
    #[test]
    fn a_blocked_write_has_an_absolute_timeout() {
        let (mut writer, _reader) = UnixStream::pair().unwrap();
        setsockopt(&writer, sockopt::SndBuf, &512).unwrap();
        let start = Instant::now();
        let error = Deadline::new(&mut writer, Duration::from_millis(40))
            .write_all(&vec![0; 65536])
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(start.elapsed() < Duration::from_secs(1));
    }
}
