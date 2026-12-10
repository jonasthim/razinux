//! Non-grabbing Linux capture; only isolated resident workers may open nodes.
//!
//! Kernel event timestamps are CLOCK_MONOTONIC microseconds, not wall time or
//! receipt time. This transport never converts vendor scan codes or HID usages.
use crate::input_output::LinuxKeyCode;
use crate::input_sources::InputSelection;
use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, io};

mod native;
mod observation;
pub use observation::{InputObservation, monotonic_time_us};

pub const MAX_CAPTURE_FRAME_EVENTS: usize = 4096;
const READ_BATCH: usize = 128;

/// A kernel input ID match, not a unique or stable physical-device identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputIdentity {
    pub bus: u16,
    pub vendor: u16,
    pub product: u16,
    pub version: u16,
}

pub struct LinuxInput {
    capture: Capture<native::NativeSource>,
}
impl LinuxInput {
    /// State through the independent evdev client, bracketed by reads of the
    /// same CLOCK_MONOTONIC domain used by the event stream. Not queue-atomic.
    pub fn observe(&self) -> io::Result<InputObservation> {
        let before_us = monotonic_time_us()?;
        let codes = self
            .key_state()?
            .into_iter()
            .map(|key| key.code())
            .collect();
        let value = InputObservation {
            before_us,
            after_us: monotonic_time_us()?,
            codes,
        };
        value.validate()?;
        Ok(value)
    }
    /// Open an explicitly selected node read-only without grabbing it. No device
    /// discovery, unique-ID query, input injection or automatic reconnect occurs.
    pub fn open(selection: &InputSelection) -> io::Result<Self> {
        native::admit(nix::unistd::geteuid().as_raw())?;
        selection.validate()?;
        Ok(Self {
            capture: Capture::new(native::NativeSource::open(selection)?),
        })
    }
    /// At most one bounded kernel read per call. Complete queued frames precede
    /// subsequent reads; pending does not imply the device has disconnected.
    pub fn read_frame(&mut self) -> io::Result<CaptureRead> {
        self.capture.next()
    }

    /// Current EV_KEY state through a separate evdev client, so the state ioctl
    /// cannot flush this capture's pending keys. Not atomic with queued events;
    /// a snapshot cannot reconstruct missed motion, edges or timing.
    pub fn key_state(&self) -> io::Result<Vec<LinuxKeyCode>> {
        self.capture
            .source
            .as_ref()
            .ok_or_else(|| io::Error::new(io::ErrorKind::BrokenPipe, "Input capture is closed"))?
            .key_state()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyValue {
    Up,
    Down,
    Repeat,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleKind {
    Key(LinuxKeyCode, KeyValue),
    /// Linux EV_REL axis code, including high-resolution wheel codes.
    Relative {
        code: u16,
        value: i32,
    },
    Other {
        event_type: u16,
        code: u16,
        value: i32,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputSample {
    pub at_us: u64,
    pub event_type: u16,
    pub code: u16,
    pub value: i32,
}
impl InputSample {
    pub fn kind(self) -> SampleKind {
        if self.event_type == 1 {
            let state = match self.value {
                0 => Some(KeyValue::Up),
                1 => Some(KeyValue::Down),
                2 => Some(KeyValue::Repeat),
                _ => None,
            };
            if let (Ok(key), Some(state)) = (LinuxKeyCode::new(self.code), state) {
                return SampleKind::Key(key, state);
            }
        } else if self.event_type == 2 {
            return SampleKind::Relative {
                code: self.code,
                value: self.value,
            };
        }
        SampleKind::Other {
            event_type: self.event_type,
            code: self.code,
            value: self.value,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputFrame {
    pub report_at_us: u64,
    /// All samples preceding SYN_REPORT, without rewriting uninterpreted events.
    pub events: Vec<InputSample>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputLoss {
    /// Kernel SYN_DROPPED observation; overflow and clock changes can both cause it.
    SynDropped,
    FrameLimit,
    InvalidTimestamp,
    TimestampRegression,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputEnd {
    /// ENODEV: removed device or revoked evdev client; cause is not inferred.
    Unavailable,
    Eof,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureRead {
    /// Only samples already buffered in Rust, without a completed report.
    /// False says nothing about unread kernel data or clean startup.
    Pending {
        partial_frame: bool,
    },
    Frame(InputFrame),
    /// Terminal: the capture is incomplete. No synthetic resync edges are made.
    Lost(InputLoss),
    Ended {
        reason: InputEnd,
        /// Only a partial frame already buffered in Rust. False makes no claim
        /// about unread events the kernel may discard on removal/revocation.
        partial_frame_discarded: bool,
    },
    Closed,
}

#[derive(Debug, Clone, Copy, Default)]
struct RawSample {
    seconds: i64,
    microseconds: i64,
    event_type: u16,
    code: u16,
    value: i32,
}
trait Source {
    fn read(&mut self, out: &mut [RawSample]) -> io::Result<usize>;
}
struct Capture<S> {
    source: Option<S>,
    queued: VecDeque<RawSample>,
    frame: Vec<InputSample>,
    last_us: Option<u64>,
}
impl<S: Source> Capture<S> {
    fn new(source: S) -> Self {
        Self {
            source: Some(source),
            queued: VecDeque::new(),
            frame: Vec::new(),
            last_us: None,
        }
    }
    fn close(&mut self) {
        self.source.take();
        self.queued.clear();
        self.frame.clear();
    }
    fn lost(&mut self, reason: InputLoss) -> CaptureRead {
        self.close();
        CaptureRead::Lost(reason)
    }
    fn ended(&mut self, reason: InputEnd) -> CaptureRead {
        let partial_frame_discarded = !self.frame.is_empty();
        self.close();
        CaptureRead::Ended {
            reason,
            partial_frame_discarded,
        }
    }
    fn next(&mut self) -> io::Result<CaptureRead> {
        let Some(source) = self.source.as_mut() else {
            return Ok(CaptureRead::Closed);
        };
        if self.queued.is_empty() {
            let mut rows = [RawSample::default(); READ_BATCH];
            match source.read(&mut rows) {
                Ok(0) => return Ok(self.ended(InputEnd::Eof)),
                Ok(n) if n <= READ_BATCH => self.queued.extend(&rows[..n]),
                Ok(_) => {
                    self.close();
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Input source exceeded its read bound",
                    ));
                }
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                    ) =>
                {
                    return Ok(CaptureRead::Pending {
                        partial_frame: !self.frame.is_empty(),
                    });
                }
                Err(e) if e.raw_os_error() == Some(nix::libc::ENODEV) => {
                    return Ok(self.ended(InputEnd::Unavailable));
                }
                Err(e) => {
                    self.close();
                    return Err(e);
                }
            }
        }
        while let Some(row) = self.queued.pop_front() {
            // Handle loss before timestamp validation: there is no complete
            // recording left even if a driver's loss marker has an odd time.
            if row.event_type == 0 && row.code == 3 {
                return Ok(self.lost(InputLoss::SynDropped));
            }
            let time = if row.seconds >= 0 && (0..1_000_000).contains(&row.microseconds) {
                u64::try_from(row.seconds)
                    .ok()
                    .and_then(|s| s.checked_mul(1_000_000))
                    .and_then(|s| s.checked_add(row.microseconds as u64))
            } else {
                None
            };
            let Some(at_us) = time else {
                return Ok(self.lost(InputLoss::InvalidTimestamp));
            };
            if self.last_us.is_some_and(|last| last > at_us) {
                return Ok(self.lost(InputLoss::TimestampRegression));
            }
            self.last_us = Some(at_us);
            if row.event_type == 0 && row.code == 0 {
                return Ok(CaptureRead::Frame(InputFrame {
                    report_at_us: at_us,
                    events: std::mem::take(&mut self.frame),
                }));
            }
            if self.frame.len() == MAX_CAPTURE_FRAME_EVENTS {
                return Ok(self.lost(InputLoss::FrameLimit));
            }
            self.frame.push(InputSample {
                at_us,
                event_type: row.event_type,
                code: row.code,
                value: row.value,
            });
        }
        Ok(CaptureRead::Pending {
            partial_frame: !self.frame.is_empty(),
        })
    }
}

#[cfg(test)]
mod tests;
