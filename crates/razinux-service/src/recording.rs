//! Trusted resident integration port. Public IPC cannot choose implementations.
use std::{io, sync::atomic::AtomicBool};
pub const ADMISSION_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(1);
pub const STOP_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(2);
pub trait Provider: Send + Sync {
    fn sources(&self, cancel: &AtomicBool) -> io::Result<Vec<Box<dyn Source>>>;
}
pub trait Source: Send {
    fn path(&self) -> &[u8];
    fn name(&self) -> Option<&[u8]>;
    fn open(self: Box<Self>, cancel: &AtomicBool) -> io::Result<Box<dyn Driver>>;
}
pub trait Driver: Send {
    /// One bounded operation, checking the supplied shutdown cancellation flag.
    fn poll(&mut self, until: std::time::Instant, cancel: &AtomicBool) -> io::Result<Read>;
    /// Local CLOCK_MONOTONIC, in the capture timestamp domain. Not supplied by IPC.
    fn clock_us(&mut self, _cancel: &AtomicBool) -> io::Result<u64> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Capture finish clock is unavailable",
        ))
    }
}
#[derive(Clone, Debug)]
pub struct Sample {
    pub at_us: u64,
    pub event_type: u16,
    pub code: u16,
    pub value: i32,
}
#[derive(Clone, Debug)]
pub struct Frame {
    pub report_at_us: u64,
    pub samples: Vec<Sample>,
}
#[derive(Clone, Debug)]
pub enum Read {
    Waiting,
    Started { at_us: u64 },
    Pending { partial_frame: bool },
    Frame(Frame),
    Ended,
}
