use super::{Held, MAX_DURATION_US, MAX_HELD_INPUTS, MAX_RECORDED_STEPS, edge, update};
use crate::{
    settings::MouseAction,
    workspace::{
        LinuxInputEvent, LinuxInputFrame, LinuxInputSample, MAX_INPUT_SAMPLES,
        MAX_LINUX_FRAME_SAMPLES, MacroKey, MacroStep, StepAction,
    },
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Edges,
    Frames,
}
pub struct Recorder {
    origin: Option<u64>,
    last: u64,
    steps: Vec<MacroStep>,
    held: Vec<Held>,
    finished: bool,
    mode: Option<Mode>,
    samples: usize,
}
impl Recorder {
    pub fn new(now_us: u64) -> Self {
        Self {
            origin: None,
            last: now_us,
            steps: vec![],
            held: vec![],
            finished: false,
            mode: None,
            samples: 0,
        }
    }
    pub fn steps(&self) -> &[MacroStep] {
        &self.steps
    }
    fn timestamp(&self, now_us: u64) -> Result<u64, String> {
        if self.finished {
            return Err("Recording has stopped".into());
        }
        if now_us < self.last {
            return Err("Recording time moved backwards".into());
        }
        let delta = now_us - self.origin.unwrap_or(now_us);
        (delta <= MAX_DURATION_US)
            .then_some(delta)
            .ok_or_else(|| "Recording exceeds the duration limit".into())
    }
    fn mode(&self, mode: Mode) -> Result<(), String> {
        if self.mode.is_some_and(|current| current != mode) {
            Err("Recording input modes cannot be mixed".into())
        } else {
            Ok(())
        }
    }
    /// False means autorepeat or an unowned release. A rejected event is transactional.
    pub fn push(&mut self, action: StepAction, now_us: u64) -> Result<bool, String> {
        self.mode(Mode::Edges)?;
        let at_us = self.timestamp(now_us)?;
        let (token, down) =
            edge(&action).ok_or("A recording accepts key and mouse button edges")?;
        match &token {
            Held::Key(k) if k.validate().is_err() => return Err("Invalid recorded key".into()),
            Held::Mouse(MouseAction::ScrollUp | MouseAction::ScrollDown) => {
                return Err("Wheel movement is not a held button".into());
            }
            _ => {}
        }
        if self.held.contains(&token) == down {
            self.last = now_us;
            self.mode = Some(Mode::Edges);
            return Ok(false);
        }
        let mut next = self.held.clone();
        update(&mut next, token, down);
        if next.len() > MAX_HELD_INPUTS || self.steps.len() + 1 + next.len() > MAX_RECORDED_STEPS {
            return Err("Recording exceeds the input limit".into());
        }
        self.held = next;
        self.origin.get_or_insert(now_us);
        self.last = now_us;
        self.mode = Some(Mode::Edges);
        self.steps.push(MacroStep { at_us, action });
        Ok(true)
    }
    /// Input times are absolute kernel-domain microseconds. Stored times are
    /// relative to the first accepted sample; report grouping remains intact.
    pub fn push_linux_frame(
        &mut self,
        samples: &[LinuxInputSample],
        report_at_us: u64,
    ) -> Result<(), String> {
        self.mode(Mode::Frames)?;
        self.timestamp(report_at_us)?;
        if samples.len() > MAX_LINUX_FRAME_SAMPLES {
            return Err("Linux recording frame exceeds its sample limit".into());
        }
        let mut last = self.last;
        let mut next = self.held.clone();
        let mut accepted = Vec::new();
        for sample in samples {
            if sample.at_us < last || sample.at_us > report_at_us || !sample.event.valid() {
                return Err("Invalid Linux recording sample or time".into());
            }
            last = sample.at_us;
            if let LinuxInputEvent::Key { code, down } = sample.event {
                let token = Held::Key(MacroKey::LinuxEvdev(code));
                if next.contains(&token) == down {
                    continue;
                }
                update(&mut next, token, down);
                if next.len() > MAX_HELD_INPUTS {
                    return Err("Recording holds too many inputs".into());
                }
            }
            accepted.push(sample.clone());
        }
        if !accepted.is_empty() {
            let origin = self.origin.unwrap_or(accepted[0].at_us);
            let at_us = report_at_us
                .checked_sub(origin)
                .filter(|v| *v <= MAX_DURATION_US)
                .ok_or("Recording exceeds the duration limit")?;
            if self.steps.len() + 1 + usize::from(!next.is_empty()) > MAX_RECORDED_STEPS
                || self.samples + accepted.len() + next.len() > MAX_INPUT_SAMPLES
            {
                return Err("Recording exceeds the input limit".into());
            }
            for sample in &mut accepted {
                sample.at_us -= origin;
            }
            let frame = LinuxInputFrame { samples: accepted };
            let previous = self.origin.map_or(0, |start| self.last - start);
            frame.validate(at_us, previous).map_err(|e| e.to_string())?;
            self.samples += frame.samples.len();
            self.origin = Some(origin);
            self.held = next;
            self.steps.push(MacroStep {
                at_us,
                action: StepAction::LinuxInputFrame(frame),
            });
        }
        self.last = report_at_us;
        self.mode = Some(Mode::Frames);
        Ok(())
    }
    pub fn finish(&mut self, now_us: u64) -> Result<Vec<MacroStep>, String> {
        if self.finished {
            return Err("Recording has stopped".into());
        }
        if self.mode == Some(Mode::Frames) {
            let at_us = self.timestamp(now_us)?;
            if !self.held.is_empty() {
                let mut samples = Vec::with_capacity(self.held.len());
                for held in &self.held {
                    let Held::Key(MacroKey::LinuxEvdev(code)) = held else {
                        return Err("Invalid native recording ownership".into());
                    };
                    samples.push(LinuxInputSample {
                        at_us,
                        event: LinuxInputEvent::Key {
                            code: *code,
                            down: false,
                        },
                    });
                }
                self.steps.push(MacroStep {
                    at_us,
                    action: StepAction::LinuxInputFrame(LinuxInputFrame { samples }),
                });
            }
            self.held.clear();
        } else {
            let now_us = now_us.max(self.last);
            let at_us = (now_us - self.origin.unwrap_or(now_us)).min(MAX_DURATION_US);
            self.steps.extend(self.held.drain(..).map(|key| MacroStep {
                at_us,
                action: key.release(),
            }));
        }
        self.finished = true;
        Ok(self.steps.clone())
    }
}
