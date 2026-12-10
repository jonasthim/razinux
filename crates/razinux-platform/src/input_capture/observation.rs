use nix::time::{ClockId, clock_gettime};
use serde::{Deserialize, Serialize};
use std::io;

/// An independent-client state operation bracketed by CLOCK_MONOTONIC
/// microseconds, including descriptor setup, ioctl, decoding and teardown.
/// The observation
/// is not atomic with the capture queue and cannot reconstruct prior edges.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputObservation {
    pub before_us: u64,
    pub after_us: u64,
    pub codes: Vec<u16>,
}
impl InputObservation {
    pub fn validate(&self) -> io::Result<()> {
        if self.before_us > self.after_us
            || self.codes.len() > 0x2ff
            || self.codes.iter().any(|c| !(1..=0x2ff).contains(c))
            || self.codes.windows(2).any(|p| p[0] >= p[1])
        {
            return Err(invalid(
                "Invalid monotonic interval or ordered Linux key observation",
            ));
        }
        Ok(())
    }
}
pub(super) fn clock_micros(seconds: i64, nanos: i64) -> io::Result<u64> {
    if seconds < 0 || !(0..1_000_000_000).contains(&nanos) {
        return Err(invalid("Invalid monotonic clock representation"));
    }
    (seconds as u64)
        .checked_mul(1_000_000)
        .and_then(|value| value.checked_add(nanos as u64 / 1000))
        .ok_or_else(|| invalid("Monotonic microsecond clock overflow"))
}
/// Current CLOCK_MONOTONIC microseconds, also usable by the resident to bound
/// observations from its child in the inherited clock namespace.
pub fn monotonic_time_us() -> io::Result<u64> {
    let value = clock_gettime(ClockId::CLOCK_MONOTONIC)?;
    clock_micros(value.tv_sec(), value.tv_nsec())
}
fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
