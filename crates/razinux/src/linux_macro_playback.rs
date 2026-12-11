//! Compose the macro scheduler with one owned Linux virtual input device.
//! The caller owns consent, the monotonic clock and scheduling of the worker.
use razinux_core::{
    macro_runtime::{FrameOutputError, MacroOutput, PlaybackState, Player},
    workspace::{LinuxInputEvent, LinuxInputFrame, LinuxRelativeAxis, Macro, MacroKey, StepAction},
};
use razinux_platform::input_output::{
    LinuxKeyCode, LinuxOutput, OutputCapabilities, OutputEvent, RelativeAxis,
};
use std::{collections::BTreeSet, io, path::Path};

// On the measured kernel, an eight-sample keyboard-only batch received an
// inserted sync in place of its explicit report. Keep one slot free.
const MAX_REPORT_SAMPLES: usize = 7;

/// A fully checked program. Preparing it does not open or emit input.
pub struct LinuxMacroPlan {
    player: Player,
    capabilities: OutputCapabilities,
}

impl LinuxMacroPlan {
    pub fn prepare(program: Macro) -> io::Result<Self> {
        Self::prepare_with(program, |_| Ok(()))
    }

    pub(crate) fn prepare_with(
        program: Macro,
        mut validate: impl FnMut(&[OutputEvent]) -> io::Result<()>,
    ) -> io::Result<Self> {
        program
            .validate()
            .map_err(|error| invalid(error.to_string()))?;
        let mut keys = BTreeSet::new();
        let mut axes = BTreeSet::new();
        let mut held = BTreeSet::new();
        let mut register = |event| {
            match event {
                OutputEvent::KeyDown(code) => {
                    if !held.insert(code) {
                        return Err(invalid("Linux input key is already held in the macro"));
                    }
                    keys.insert(code);
                }
                OutputEvent::KeyUp(code) => {
                    if !held.remove(&code) {
                        return Err(invalid("Linux input key release has no preceding press"));
                    }
                }
                OutputEvent::Relative(axis, _) => {
                    axes.insert(axis);
                }
            }
            Ok(())
        };

        for step in &program.steps {
            match &step.action {
                StepAction::LinuxInputFrame(frame) => {
                    if frame.samples.len() > MAX_REPORT_SAMPLES {
                        return Err(invalid(format!(
                            "Linux playback supports at most {MAX_REPORT_SAMPLES} samples in one report"
                        )));
                    }
                    let events = frame
                        .samples
                        .iter()
                        .map(|sample| linux_sample(&sample.event))
                        .collect::<Result<Vec<_>, _>>()?;
                    validate(&events)?;
                    for event in events {
                        register(event)?;
                    }
                }
                StepAction::DelayUs(_) => {}
                action => {
                    let event = linux_edge(action)?;
                    validate(&[event])?;
                    register(event)?;
                }
            }
        }

        let capabilities = OutputCapabilities::new(
            &keys.into_iter().collect::<Vec<_>>(),
            &axes.into_iter().collect::<Vec<_>>(),
        )?;
        let player = Player::new(program).map_err(invalid)?;
        Ok(Self {
            player,
            capabilities,
        })
    }

    /// Open an owned output for this program without running it.
    pub fn open(self, instance: u64) -> io::Result<LinuxMacroPlayback> {
        let output = LinuxOutput::open(instance, self.capabilities)?;
        Ok(LinuxMacroPlayback {
            player: self.player,
            output: Some(output),
        })
    }

    pub(crate) fn into_player(self) -> Player {
        self.player
    }
}

/// Single-owner playback. Dropping the session releases its output and device.
pub struct LinuxMacroPlayback {
    player: Player,
    output: Option<LinuxOutput>,
}

impl LinuxMacroPlayback {
    pub fn syspath(&self) -> Option<&Path> {
        self.output.as_ref().map(LinuxOutput::syspath)
    }

    pub fn trigger(&mut self, pressed: bool, now_us: u64) -> Result<(), String> {
        self.run(|player, output| player.trigger(pressed, now_us, output))
    }

    pub fn poll(&mut self, now_us: u64) -> Result<PlaybackState, String> {
        self.run(|player, output| player.poll(now_us, output))
    }

    pub fn cancel(&mut self) -> Result<(), String> {
        self.run(Player::cancel)
    }

    fn run<T>(
        &mut self,
        action: impl FnOnce(&mut Player, &mut dyn MacroOutput) -> Result<T, String>,
    ) -> Result<T, String> {
        let output = self.output.as_mut().ok_or("Linux macro output is closed")?;
        let result = action(
            &mut self.player,
            &mut MacroSink(|events: &[OutputEvent]| output.emit(events)),
        );
        if result.is_err() {
            // Close after any scheduler or writer failure. The platform adapter
            // releases known held keys and retires immediately on uncertain I/O.
            self.output.take();
        }
        result
    }
}

pub(crate) struct MacroSink<F>(pub(crate) F);

impl<F: FnMut(&[OutputEvent]) -> io::Result<()>> MacroOutput for MacroSink<F> {
    fn emit(&mut self, action: &StepAction) -> Result<(), String> {
        linux_edge(action)
            .and_then(|event| self.0(&[event]))
            .map_err(|error| error.to_string())
    }

    fn emit_linux_frame(&mut self, frame: &LinuxInputFrame) -> Result<(), FrameOutputError> {
        let events: Vec<_> = frame
            .samples
            .iter()
            .map(|sample| linux_sample(&sample.event))
            .collect::<Result<_, _>>()
            .map_err(|_| FrameOutputError::Unsupported)?;
        (self.0)(&events).map_err(|error| FrameOutputError::Uncertain(error.to_string()))
    }
}

fn linux_edge(action: &StepAction) -> io::Result<OutputEvent> {
    match action {
        StepAction::KeyDown(MacroKey::LinuxEvdev(code)) => {
            LinuxKeyCode::new(*code).map(OutputEvent::KeyDown)
        }
        StepAction::KeyUp(MacroKey::LinuxEvdev(code)) => {
            LinuxKeyCode::new(*code).map(OutputEvent::KeyUp)
        }
        _ => Err(invalid(
            "Native key and button edges need a Linux EV_KEY code",
        )),
    }
}

fn linux_sample(event: &LinuxInputEvent) -> io::Result<OutputEvent> {
    match *event {
        LinuxInputEvent::Key { code, down: true } => {
            LinuxKeyCode::new(code).map(OutputEvent::KeyDown)
        }
        LinuxInputEvent::Key { code, down: false } => {
            LinuxKeyCode::new(code).map(OutputEvent::KeyUp)
        }
        LinuxInputEvent::Relative { value: 0, .. } => {
            Err(invalid("The kernel filters zero relative input samples"))
        }
        LinuxInputEvent::Relative { axis, value } => {
            let axis = match axis {
                LinuxRelativeAxis::X => RelativeAxis::X,
                LinuxRelativeAxis::Y => RelativeAxis::Y,
                LinuxRelativeAxis::Wheel => RelativeAxis::Wheel,
                LinuxRelativeAxis::HWheel => RelativeAxis::HWheel,
                LinuxRelativeAxis::WheelHighResolution => RelativeAxis::WheelHighResolution,
                LinuxRelativeAxis::HWheelHighResolution => RelativeAxis::HWheelHighResolution,
            };
            Ok(OutputEvent::Relative(axis, value))
        }
    }
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

#[cfg(test)]
mod tests;
