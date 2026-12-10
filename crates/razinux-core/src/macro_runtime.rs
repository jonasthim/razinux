//! Deterministic recording/playback. Hosts supply monotonic time and an output
//! backend. All clock inputs and saved offsets are integer microseconds;
//! this module never captures or injects operating-system input.
use crate::{
    settings::MouseAction,
    workspace::{
        LinuxInputEvent, LinuxInputFrame, MAX_DURATION_US, MAX_STEPS, Macro, MacroKey, RunMode,
        StepAction,
    },
};
pub const MAX_RECORDED_STEPS: usize = MAX_STEPS;
pub const MAX_EVENTS_PER_POLL: usize = 256;
pub use crate::workspace::MAX_HELD_INPUTS;
#[derive(Clone, Debug, PartialEq, Eq)]
enum Held {
    Key(MacroKey),
    Mouse(MouseAction),
}
impl Held {
    fn release(&self) -> StepAction {
        match self {
            Self::Key(k) => StepAction::KeyUp(k.clone()),
            Self::Mouse(b) => StepAction::MouseUp(*b),
        }
    }
}
fn edge(action: &StepAction) -> Option<(Held, bool)> {
    match action {
        StepAction::KeyDown(k) => Some((Held::Key(k.clone()), true)),
        StepAction::KeyUp(k) => Some((Held::Key(k.clone()), false)),
        StepAction::MouseDown(b) => Some((Held::Mouse(*b), true)),
        StepAction::MouseUp(b) => Some((Held::Mouse(*b), false)),
        StepAction::DelayUs(_) | StepAction::LinuxInputFrame(_) => None,
    }
}
fn update(held: &mut Vec<Held>, token: Held, down: bool) {
    if down {
        if !held.contains(&token) {
            held.push(token);
        }
    } else {
        held.retain(|v| v != &token);
    }
}
mod recorder;
pub use recorder::Recorder;

/// Whether a failed grouped output could have written any input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameOutputError {
    /// Grouped output is unsupported and no input was written.
    Unsupported,
    /// Some input may have been written; all possible Downs need cleanup.
    Uncertain(String),
}
impl std::fmt::Display for FrameOutputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported => f.write_str("Grouped Linux input output is unavailable"),
            Self::Uncertain(error) => f.write_str(error),
        }
    }
}
impl std::error::Error for FrameOutputError {}

/// An edge error can mean a partially completed write. The player therefore
/// owns a Down before attempting it and retries releases until confirmed.
pub trait MacroOutput {
    fn emit(&mut self, action: &StepAction) -> Result<(), String>;
    /// One report is one output operation. A backend must explicitly support
    /// grouping; silently falling back to individual writes loses semantics.
    /// Return `Unsupported` only when no input was written, otherwise `Uncertain`.
    fn emit_linux_frame(&mut self, _frame: &LinuxInputFrame) -> Result<(), FrameOutputError> {
        Err(FrameOutputError::Unsupported)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackState {
    Idle,
    Running,
    Stopping,
    Finished,
}
pub struct Player {
    program: Macro,
    schedule: Vec<(u64, StepAction)>,
    duration_us: u64,
    start_us: u64,
    last_us: Option<u64>,
    cursor: usize,
    held: Vec<Held>,
    pressed: bool,
    state: PlaybackState,
}
impl Player {
    pub fn new(program: Macro) -> Result<Self, String> {
        program.validate().map_err(|e| e.to_string())?;
        let mut held = vec![];
        let mut schedule = vec![];
        let mut end = 0;
        let scale = |us: u64| {
            if program.keep_delays {
                us * 100 / u64::from(program.speed_pct)
            } else {
                0
            }
        };
        for step in &program.steps {
            end = end.max(scale(step.at_us));
            if let Some((token, down)) = edge(&step.action) {
                update(&mut held, token, down);
                if held.len() > MAX_HELD_INPUTS {
                    return Err("Macro holds too many inputs at once".into());
                }
                schedule.push((scale(step.at_us), step.action.clone()));
            } else if let StepAction::DelayUs(us) = step.action {
                end = end.max(scale(step.at_us + us));
            } else if let StepAction::LinuxInputFrame(frame) = &step.action {
                for sample in &frame.samples {
                    if let LinuxInputEvent::Key { code, down } = sample.event {
                        update(&mut held, Held::Key(MacroKey::LinuxEvdev(code)), down);
                    }
                }
                schedule.push((scale(step.at_us), step.action.clone()));
            }
        }
        Ok(Self {
            program,
            schedule,
            duration_us: end,
            start_us: 0,
            last_us: None,
            cursor: 0,
            held: vec![],
            pressed: false,
            state: PlaybackState::Idle,
        })
    }
    pub fn state(&self) -> PlaybackState {
        self.state
    }
    fn time(&mut self, now_us: u64) -> Result<u64, String> {
        if self.last_us.is_some_and(|last| now_us < last) {
            if self.state == PlaybackState::Running {
                self.state = PlaybackState::Stopping;
            }
            return Err("Playback time moved backwards".into());
        }
        self.last_us = Some(now_us);
        Ok(now_us)
    }
    pub fn trigger(
        &mut self,
        pressed: bool,
        now_us: u64,
        output: &mut dyn MacroOutput,
    ) -> Result<(), String> {
        // Releasing already-owned inputs needs no valid scheduling clock.
        if self.state == PlaybackState::Stopping {
            return self.cancel(output);
        }
        let micros = self.time(now_us)?;
        let rising = pressed && !self.pressed;
        let falling = !pressed && self.pressed;
        self.pressed = pressed;
        let running = self.state == PlaybackState::Running;
        if (falling && self.program.run == RunMode::WhileHeld)
            || (rising && running && self.program.run == RunMode::Toggle)
        {
            return self.cancel(output);
        }
        if rising && !running {
            self.check_horizon(micros)?;
            self.cursor = 0;
            self.start_us = micros;
            self.state = PlaybackState::Running;
        }
        Ok(())
    }
    fn check_horizon(&mut self, start_us: u64) -> Result<(), String> {
        let span = if self.program.run == RunMode::Once {
            self.duration_us
        } else {
            self.duration_us.max(1000)
        };
        if start_us.checked_add(span).is_none() {
            self.state = PlaybackState::Stopping;
            return Err("Playback time overflow".into());
        }
        Ok(())
    }
    pub fn cancel(&mut self, output: &mut dyn MacroOutput) -> Result<(), String> {
        self.state = PlaybackState::Stopping;
        let mut failure = None;
        // Rotate failed releases behind untouched candidates. A permanently
        // failing first batch must not starve other possibly delivered keys.
        let batch: Vec<_> = self
            .held
            .drain(..self.held.len().min(MAX_EVENTS_PER_POLL))
            .collect();
        for token in batch {
            match output.emit(&token.release()) {
                Ok(()) => {}
                Err(error) => {
                    failure.get_or_insert(error);
                    self.held.push(token);
                }
            }
        }
        if let Some(e) = failure {
            Err(e)
        } else if self.held.is_empty() {
            self.state = PlaybackState::Finished;
            Ok(())
        } else {
            Err("Input release work is pending".into())
        }
    }
    pub fn poll(
        &mut self,
        now_us: u64,
        output: &mut dyn MacroOutput,
    ) -> Result<PlaybackState, String> {
        if self.state == PlaybackState::Stopping {
            self.cancel(output)?;
            return Ok(self.state);
        }
        let micros = self.time(now_us)?;
        if self.state != PlaybackState::Running {
            return Ok(self.state);
        }
        if micros < self.start_us {
            return Ok(self.state);
        }
        let elapsed = micros.saturating_sub(self.start_us);
        let mut work = 0;
        while self.cursor < self.schedule.len() && work < MAX_EVENTS_PER_POLL {
            let (at, action) = &self.schedule[self.cursor];
            if *at > elapsed {
                break;
            }
            let weight = match action {
                StepAction::LinuxInputFrame(frame) => frame.samples.len(),
                _ => 1,
            };
            if work > 0 && work + weight > MAX_EVENTS_PER_POLL {
                break;
            }
            if let StepAction::LinuxInputFrame(frame) = action {
                let mut next = self.held.clone();
                let mut possible = self.held.clone();
                for sample in &frame.samples {
                    if let LinuxInputEvent::Key { code, down } = sample.event {
                        let token = Held::Key(MacroKey::LinuxEvdev(code));
                        if down {
                            update(&mut possible, token.clone(), true);
                        }
                        update(&mut next, token, down);
                    }
                }
                let previous = std::mem::replace(&mut self.held, possible);
                if let Err(error) = output.emit_linux_frame(frame) {
                    if error == FrameOutputError::Unsupported {
                        self.held = previous;
                    }
                    self.state = PlaybackState::Stopping;
                    return Err(error.to_string());
                }
                self.held = next;
            } else {
                let (token, down) = edge(action).expect("scheduled input edge");
                // Never release a key owned by another producer. Duplicate downs
                // remain explicit repeat events, but do not acquire another lease.
                if down || self.held.contains(&token) {
                    if down {
                        update(&mut self.held, token.clone(), true);
                    }
                    if let Err(error) = output.emit(action) {
                        self.state = PlaybackState::Stopping;
                        return Err(error);
                    }
                    if !down {
                        update(&mut self.held, token, false);
                    }
                }
            }
            self.cursor += 1;
            work += weight;
        }
        if self.cursor == self.schedule.len() && elapsed >= self.duration_us {
            self.cancel(output)?;
            if self.program.run != RunMode::Once {
                // Missed cycles are not burst-replayed after a suspended host.
                // A zero-duration loop still yields at least one millisecond.
                let next = self
                    .start_us
                    .checked_add(self.duration_us.max(1000))
                    .ok_or("Playback time overflow")?
                    .max(micros);
                self.check_horizon(next)?;
                self.start_us = next;
                self.cursor = 0;
                self.state = PlaybackState::Running;
            }
        }
        Ok(self.state)
    }
}
