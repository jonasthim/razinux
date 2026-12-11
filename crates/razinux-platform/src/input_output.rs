//! Explicit Linux virtual-input frames and per-device ownership.
//!
//! These codes are Linux EV_KEY codes, never Windows virtual keys, vendor scan
//! codes or HID usages. Scheduling and vendor behavior are separate boundaries.
use std::{collections::BTreeSet, error::Error, fmt, io, path::Path};

mod native;

/// One job's original virtual input device. Create only inside an isolated
/// resident worker; never in a GUI or metadata-inventory process.
pub struct LinuxOutput {
    session: Session<native::NativeSink>,
}
impl LinuxOutput {
    /// Construction advertises only the supplied Linux output capabilities.
    /// No physical device identity or vendor support is inferred.
    pub fn open(instance: u64, capabilities: OutputCapabilities) -> io::Result<Self> {
        let name = native::admit(instance, nix::unistd::geteuid().as_raw())?;
        let sink = native::NativeSink::open(&name, &capabilities)?;
        Ok(Self {
            session: Session::new(sink, capabilities),
        })
    }
    pub fn emit(&mut self, events: &[OutputEvent]) -> io::Result<()> {
        self.session.emit(events)
    }
    pub fn release_all(&mut self) -> io::Result<()> {
        self.session.release_all()
    }
    pub fn syspath(&self) -> &Path {
        &self.session.sink.syspath
    }
}

pub const MAX_FRAME_EVENTS: usize = 256;
// Inspected Linux UAPI KEY_MAX. Zero is KEY_RESERVED, not an output key.
const KEY_MAX: u16 = 0x2ff;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct LinuxKeyCode(u16);
impl LinuxKeyCode {
    pub fn new(code: u16) -> io::Result<Self> {
        if code == 0 || code > KEY_MAX {
            return Err(invalid("Linux EV_KEY code is reserved or outside KEY_MAX"));
        }
        Ok(Self(code))
    }
    pub fn code(self) -> u16 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RelativeAxis {
    X,
    Y,
    Wheel,
    HWheel,
    WheelHighResolution,
    HWheelHighResolution,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputEvent {
    KeyDown(LinuxKeyCode),
    KeyUp(LinuxKeyCode),
    Relative(RelativeAxis, i32),
}

#[derive(Debug, Clone)]
pub struct OutputCapabilities {
    keys: BTreeSet<LinuxKeyCode>,
    axes: BTreeSet<RelativeAxis>,
}
impl OutputCapabilities {
    pub fn new(keys: &[LinuxKeyCode], axes: &[RelativeAxis]) -> io::Result<Self> {
        if keys.len() > usize::from(KEY_MAX)
            || axes.len() > 6
            || (keys.is_empty() && axes.is_empty())
        {
            return Err(invalid(
                "Output capability list is empty or exceeds the Linux bounds",
            ));
        }
        Ok(Self {
            keys: keys.iter().copied().collect(),
            axes: axes.iter().copied().collect(),
        })
    }
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

#[derive(Debug)]
struct UncertainDelivery(io::Error);
impl fmt::Display for UncertainDelivery {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Input delivery is uncertain; virtual device retired: {}",
            self.0
        )
    }
}
impl Error for UncertainDelivery {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

trait FrameSink {
    /// A frame has implicit synchronization. An error may follow partial delivery.
    fn write_frame(&mut self, events: &[OutputEvent]) -> io::Result<()>;
    fn retire(&mut self);
}

struct Session<S: FrameSink> {
    sink: S,
    capabilities: OutputCapabilities,
    held: BTreeSet<LinuxKeyCode>,
    retired: bool,
}
impl<S: FrameSink> Session<S> {
    fn new(sink: S, capabilities: OutputCapabilities) -> Self {
        Self {
            sink,
            capabilities,
            held: BTreeSet::new(),
            retired: false,
        }
    }
    fn ensure_active(&self) -> io::Result<()> {
        if self.retired {
            Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "Virtual input device is retired after uncertain delivery",
            ))
        } else {
            Ok(())
        }
    }
    fn retire(&mut self) {
        if !self.retired {
            self.retired = true;
            self.sink.retire();
        }
    }
    fn emit(&mut self, events: &[OutputEvent]) -> io::Result<()> {
        self.ensure_active()?;
        if events.is_empty() || events.len() > MAX_FRAME_EVENTS {
            return Err(invalid("Input frame is empty or exceeds its event limit"));
        }
        let mut next = self.held.clone();
        for event in events {
            match *event {
                OutputEvent::KeyDown(code) => {
                    if !self.capabilities.keys.contains(&code) || !next.insert(code) {
                        return Err(invalid(
                            "Input key is unsupported or already held by this job",
                        ));
                    }
                }
                OutputEvent::KeyUp(code) => {
                    if !self.capabilities.keys.contains(&code) || !next.remove(&code) {
                        return Err(invalid(
                            "Input release is unsupported or not owned by this job",
                        ));
                    }
                }
                OutputEvent::Relative(axis, _) => {
                    if !self.capabilities.axes.contains(&axis) {
                        return Err(invalid("Relative input axis is unsupported"));
                    }
                }
            }
        }
        if let Err(error) = self.sink.write_frame(events) {
            self.retire();
            return Err(io::Error::new(error.kind(), UncertainDelivery(error)));
        }
        self.held = next;
        Ok(())
    }
    fn release_all(&mut self) -> io::Result<()> {
        self.ensure_active()?;
        while !self.held.is_empty() {
            let events: Vec<_> = self
                .held
                .iter()
                .copied()
                .take(MAX_FRAME_EVENTS)
                .map(OutputEvent::KeyUp)
                .collect();
            self.emit(&events)?;
        }
        Ok(())
    }
}
impl<S: FrameSink> Drop for Session<S> {
    fn drop(&mut self) {
        if !self.retired {
            let _ = self.release_all();
            self.retire();
        }
    }
}

#[cfg(test)]
mod tests;
