use super::{FrameSink, OutputCapabilities, OutputEvent, RelativeAxis, invalid};
use evdev::{
    AttributeSet, BusType, EventType, InputEvent, InputId, KeyCode, RelativeAxisCode,
    uinput::VirtualDevice,
};
use nix::fcntl::{FcntlArg, OFlag, fcntl};
use std::{io, path::PathBuf};

pub(super) fn admit(instance: u64, effective_uid: u32) -> io::Result<String> {
    if instance == 0 {
        return Err(invalid("Virtual input instance must be nonzero"));
    }
    if effective_uid == 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Run the input worker as your ordinary desktop user",
        ));
    }
    Ok(format!("Razinux macro output {instance:x}"))
}

fn axis_code(axis: RelativeAxis) -> RelativeAxisCode {
    match axis {
        RelativeAxis::X => RelativeAxisCode::REL_X,
        RelativeAxis::Y => RelativeAxisCode::REL_Y,
        RelativeAxis::Wheel => RelativeAxisCode::REL_WHEEL,
        RelativeAxis::HWheel => RelativeAxisCode::REL_HWHEEL,
        RelativeAxis::WheelHighResolution => RelativeAxisCode::REL_WHEEL_HI_RES,
        RelativeAxis::HWheelHighResolution => RelativeAxisCode::REL_HWHEEL_HI_RES,
    }
}

pub(super) fn encode_frame(events: &[OutputEvent]) -> Vec<InputEvent> {
    events
        .iter()
        .map(|event| match *event {
            OutputEvent::KeyDown(code) => InputEvent::new(EventType::KEY.0, code.code(), 1),
            OutputEvent::KeyUp(code) => InputEvent::new(EventType::KEY.0, code.code(), 0),
            OutputEvent::Relative(axis, value) => {
                InputEvent::new(EventType::RELATIVE.0, axis_code(axis).0, value)
            }
        })
        .collect()
}

pub(super) struct NativeSink {
    device: Option<VirtualDevice>,
    pub(super) syspath: PathBuf,
}
impl NativeSink {
    pub(super) fn open(name: &str, capabilities: &OutputCapabilities) -> io::Result<Self> {
        let mut keys = AttributeSet::<KeyCode>::new();
        for key in &capabilities.keys {
            keys.insert(KeyCode::new(key.code()));
        }
        let mut axes = AttributeSet::<RelativeAxisCode>::new();
        for axis in &capabilities.axes {
            axes.insert(axis_code(*axis));
        }
        let mut builder = VirtualDevice::builder()?.name(name).input_id(InputId::new(
            BusType::BUS_VIRTUAL,
            0,
            0,
            1,
        ));
        if !capabilities.keys.is_empty() {
            builder = builder.with_keys(&keys)?;
        }
        if !capabilities.axes.is_empty() {
            builder = builder.with_relative_axes(&axes)?;
        }
        let mut device = builder.build()?;
        let flags = OFlag::from_bits_truncate(fcntl(&device, FcntlArg::F_GETFL)?);
        fcntl(&device, FcntlArg::F_SETFL(flags | OFlag::O_NONBLOCK))?;
        let syspath = device.get_syspath()?;
        Ok(Self {
            device: Some(device),
            syspath,
        })
    }
}
impl FrameSink for NativeSink {
    fn write_frame(&mut self, events: &[OutputEvent]) -> io::Result<()> {
        self.device
            .as_mut()
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::BrokenPipe, "Virtual input device is retired")
            })?
            .emit(&encode_frame(events))
    }
    fn retire(&mut self) {
        // Closing the only fd destroys this job's virtual device. This is not a
        // compositor acknowledgement; measured kernel cleanup is recorded separately.
        self.device.take();
    }
}
