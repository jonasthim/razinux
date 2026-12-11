//! Macro draft and focused-window input adapter. The output here is explicitly
//! a demonstration trace; global capture/injection belongs to the daemon.
use eframe::egui::{Event, Key, Modifiers, PointerButton, Rect};
use razinux_core::{
    ProfileId,
    macro_runtime::{FrameOutputError, MacroOutput, PlaybackState, Player, Recorder},
    settings::MouseAction,
    workspace::{Macro, MacroStep, RunMode, StepAction, Workspace},
};
use std::collections::VecDeque;
#[derive(Clone)]
pub struct MacroDraft {
    pub saved: Option<Macro>,
    pub edited: Macro,
}
#[derive(Default)]
pub struct DemoOutput {
    pub events: VecDeque<StepAction>,
    pub total: u64,
}
impl MacroOutput for DemoOutput {
    fn emit(&mut self, action: &StepAction) -> Result<(), String> {
        const RETAINED: usize = 512;
        if self.events.len() == RETAINED {
            self.events.pop_front();
        }
        self.events.push_back(action.clone());
        self.total += 1;
        Ok(())
    }
    fn emit_linux_frame(
        &mut self,
        frame: &razinux_core::workspace::LinuxInputFrame,
    ) -> Result<(), FrameOutputError> {
        self.emit(&StepAction::LinuxInputFrame(frame.clone()))
            .map_err(FrameOutputError::Uncertain)
    }
}
struct Recording {
    recorder: Recorder,
    origin: RecordingOrigin,
    modifiers: Modifiers,
}
enum RecordingOrigin {
    Steps(Vec<MacroStep>),
    NewMacro(Option<MacroDraft>),
}
struct NativeRecording {
    draft: Option<MacroDraft>,
    selected: Option<ProfileId>,
    started: bool,
}
#[derive(Default)]
/// All clock fields and method clock arguments are monotonic microseconds.
pub struct MacroEditor {
    pub selected: Option<ProfileId>,
    pub draft: Option<MacroDraft>,
    pub error: Option<String>,
    pub output: DemoOutput,
    pub recording_started_us: u64,
    pub now_us: u64,
    recording: Option<Recording>,
    native: Option<NativeRecording>,
    pub(crate) native_testing: bool,
    player: Option<Player>,
}
impl MacroEditor {
    pub fn native_recording(&self) -> bool {
        self.native.is_some()
    }
    pub fn native_recording_started(&self) -> bool {
        self.native.as_ref().is_some_and(|native| native.started)
    }
    pub fn begin_native_recording(
        &mut self,
        workspace: &Workspace,
        new_macro: bool,
        now_us: u64,
    ) -> Result<(), String> {
        if self.recording() || self.testing() {
            return Err("A macro operation is already in progress".into());
        }
        let origin = NativeRecording {
            draft: self.draft.clone(),
            selected: self.selected,
            started: false,
        };
        if new_macro {
            self.new_macro(workspace, now_us, false)?;
        } else if self.draft.is_none() {
            return Err("Select a macro first".into());
        }
        self.native = Some(origin);
        self.now_us = now_us;
        self.recording_started_us = 0;
        self.error = None;
        Ok(())
    }
    pub fn native_status(&mut self, now_us: u64) {
        if let Some(native) = &mut self.native
            && !native.started
        {
            native.started = true;
            self.recording_started_us = now_us;
        }
    }
    pub fn complete_native_recording(&mut self, steps: Vec<MacroStep>) -> Result<(), String> {
        if self.native.is_none() {
            return Err("No native recording is active".into());
        }
        let draft = self.draft.as_ref().ok_or("Recording has no macro draft")?;
        let mut next = draft.edited.clone();
        next.steps = steps;
        next.validate().map_err(|error| error.to_string())?;
        self.draft.as_mut().expect("validated draft").edited = next;
        self.native = None;
        Ok(())
    }
    pub fn cancel_native_recording(&mut self) {
        if let Some(native) = self.native.take() {
            self.draft = native.draft;
            self.selected = native.selected;
        }
    }
    pub fn dirty(&self) -> bool {
        self.draft
            .as_ref()
            .is_some_and(|d| d.saved.as_ref() != Some(&d.edited))
    }
    pub fn recording(&self) -> bool {
        self.recording.is_some() || self.native.is_some()
    }
    pub fn recording_steps(&self) -> &[MacroStep] {
        self.recording.as_ref().map_or(&[], |r| r.recorder.steps())
    }
    pub fn testing(&self) -> bool {
        self.native_testing
            || self.player.as_ref().is_some_and(|p| {
                matches!(p.state(), PlaybackState::Running | PlaybackState::Stopping)
            })
    }
    fn can_select(&self) -> Result<(), String> {
        if self.recording() || self.testing() {
            Err("Stop recording or playback before selecting another macro".into())
        } else if self.dirty() {
            Err("Save or discard this macro before selecting another".into())
        } else {
            Ok(())
        }
    }
    pub fn select(&mut self, workspace: &Workspace, id: ProfileId) -> Result<(), String> {
        if self.selected == Some(id) && self.draft.is_some() {
            return Ok(());
        }
        self.can_select()?;
        let m = workspace
            .macros
            .iter()
            .find(|m| m.id == id)
            .ok_or("Macro no longer exists")?
            .clone();
        self.selected = Some(id);
        self.draft = Some(MacroDraft {
            saved: Some(m.clone()),
            edited: m,
        });
        self.error = None;
        Ok(())
    }
    pub fn new_macro(
        &mut self,
        workspace: &Workspace,
        now_us: u64,
        record: bool,
    ) -> Result<(), String> {
        self.can_select()?;
        let previous_draft = if record { self.draft.take() } else { None };
        let mut name = "New macro".to_owned();
        let mut suffix = 2;
        while workspace
            .macros
            .iter()
            .any(|m| m.name.to_lowercase() == name.to_lowercase())
        {
            name = format!("New macro {suffix}");
            suffix += 1;
        }
        let m = Macro {
            id: ProfileId::new_v4(),
            name,
            steps: vec![],
            run: RunMode::Once,
            speed_pct: 100,
            keep_delays: true,
        };
        self.selected = Some(m.id);
        self.draft = Some(MacroDraft {
            saved: None,
            edited: m,
        });
        self.error = None;
        if record {
            self.record(now_us)?;
            if let Some(recording) = &mut self.recording {
                recording.origin = RecordingOrigin::NewMacro(previous_draft);
            }
        }
        Ok(())
    }
    pub fn discard(&mut self, workspace: &Workspace) -> Result<(), String> {
        self.stop_test()?;
        self.cancel_recording();
        let id = self
            .selected
            .filter(|id| workspace.macros.iter().any(|m| m.id == *id))
            .or_else(|| workspace.macros.first().map(|m| m.id));
        self.draft = None;
        self.selected = None;
        self.error = None;
        if let Some(id) = id {
            self.select(workspace, id)?;
        }
        Ok(())
    }
    pub fn record(&mut self, now_us: u64) -> Result<(), String> {
        if self.recording() || self.testing() {
            return Err("A macro operation is already in progress".into());
        }
        let previous = self
            .draft
            .as_ref()
            .ok_or("Select a macro first")?
            .edited
            .steps
            .clone();
        self.recording = Some(Recording {
            recorder: Recorder::new(now_us),
            origin: RecordingOrigin::Steps(previous),
            modifiers: Modifiers::NONE,
        });
        self.recording_started_us = now_us;
        self.now_us = now_us;
        self.error = None;
        Ok(())
    }
    pub fn stop_recording(&mut self, now_us: u64) -> Result<(), String> {
        if self.native_recording() {
            return Err("Stop native recording through its resident controller".into());
        }
        if let Some(r) = &mut self.recording {
            let steps = r.recorder.finish(now_us)?;
            self.draft
                .as_mut()
                .ok_or("Recording has no macro draft")?
                .edited
                .steps = steps;
            self.recording = None;
        }
        Ok(())
    }
    pub fn cancel_recording(&mut self) {
        self.cancel_native_recording();
        if let Some(r) = self.recording.take() {
            match r.origin {
                RecordingOrigin::Steps(steps) => {
                    if let Some(d) = &mut self.draft {
                        d.edited.steps = steps;
                    }
                }
                RecordingOrigin::NewMacro(previous) => {
                    self.draft = previous;
                    self.selected = self.draft.as_ref().map(|d| d.edited.id);
                }
            }
        }
    }
    pub fn replace_step(&mut self, index: usize, step: MacroStep) -> Result<(), String> {
        if self.recording() || self.testing() {
            return Err("Stop recording or playback before editing steps".into());
        }
        let draft = self.draft.as_mut().ok_or("Select a macro first")?;
        let mut next = draft.edited.clone();
        if index == next.steps.len() {
            next.steps.push(step);
        } else {
            *next.steps.get_mut(index).ok_or("Step no longer exists")? = step;
        }
        next.validate().map_err(|e| e.to_string())?;
        draft.edited = next;
        self.error = None;
        Ok(())
    }
    pub fn remove_step(&mut self, index: usize) -> Result<(), String> {
        if self.recording() || self.testing() {
            return Err("Stop recording or playback before editing steps".into());
        }
        let draft = self.draft.as_mut().ok_or("Select a macro first")?;
        if index >= draft.edited.steps.len() {
            return Err("Step no longer exists".into());
        }
        draft.edited.steps.remove(index);
        Ok(())
    }
    pub fn test_once(&mut self, now_us: u64) -> Result<(), String> {
        if self.recording() || self.testing() {
            return Err("A macro operation is already in progress".into());
        }
        let mut program = self
            .draft
            .as_ref()
            .ok_or("Select a macro first")?
            .edited
            .clone();
        program.run = RunMode::Once;
        let mut player = Player::new(program)?;
        player.trigger(true, now_us, &mut self.output)?;
        self.output = DemoOutput::default();
        self.player = Some(player);
        self.error = None;
        Ok(())
    }
    pub fn poll_test(&mut self, now_us: u64) -> Result<(), String> {
        if let Some(player) = &mut self.player {
            player.poll(now_us, &mut self.output)?;
        }
        Ok(())
    }
    pub fn stop_test(&mut self) -> Result<(), String> {
        if let Some(player) = &mut self.player {
            player.cancel(&mut self.output)?;
        }
        self.player = None;
        Ok(())
    }
    #[allow(clippy::too_many_arguments)] // A frame's input, focus and capture bounds are explicit and independently testable.
    pub fn capture(
        &mut self,
        events: &[Event],
        modifiers: Modifiers,
        now_us: u64,
        focused: bool,
        controls_focused: bool,
        region: Rect,
    ) -> Result<(), String> {
        if now_us < self.now_us {
            return Err("Macro frame time moved backwards".into());
        }
        self.now_us = now_us;
        // The resident worker owns global input and its lifetime. Toolkit
        // events, focus loss and recorder controls cannot enter that capture.
        if self.native_recording() {
            return Ok(());
        }
        if let Some(lost) = events
            .iter()
            .position(|event| matches!(event, Event::WindowFocused(false)))
        {
            // Keep inputs that preceded the boundary, but never poll playback
            // or accept regained-focus input after the first loss in this frame.
            if let Some(recording) = &self.recording {
                let before = &events[..lost];
                let before_modifiers = before
                    .iter()
                    .rev()
                    .find_map(|event| match event {
                        Event::Key { modifiers, .. } | Event::PointerButton { modifiers, .. } => {
                            Some(*modifiers)
                        }
                        _ => None,
                    })
                    .unwrap_or(recording.modifiers);
                self.capture(
                    before,
                    before_modifiers,
                    now_us,
                    true,
                    controls_focused,
                    region,
                )?;
            }
            self.stop_recording(now_us)?;
            self.stop_test()?;
            return Ok(());
        }
        if !focused {
            self.stop_recording(now_us)?;
            self.stop_test()?;
            return Ok(());
        }
        let Some(recording) = &mut self.recording else {
            return self.poll_test(now_us);
        };
        if controls_focused {
            return Ok(());
        }
        for event in events {
            let (action, mods) = match event {
                Event::Key {
                    key,
                    physical_key,
                    pressed,
                    repeat,
                    modifiers,
                } if !repeat => {
                    let code = match physical_key {
                        Some(physical) => {
                            razinux_core::workspace::MacroKey::DesktopPhysical(key_code(*physical))
                        }
                        None => razinux_core::workspace::MacroKey::DesktopLogical(key_code(*key)),
                    };
                    (
                        if *pressed {
                            StepAction::KeyDown(code)
                        } else {
                            StepAction::KeyUp(code)
                        },
                        *modifiers,
                    )
                }
                Event::PointerButton {
                    pos,
                    button,
                    pressed,
                    modifiers,
                } if region.contains(*pos) || !pressed => {
                    let button = match button {
                        PointerButton::Primary => MouseAction::LeftClick,
                        PointerButton::Secondary => MouseAction::RightClick,
                        PointerButton::Middle => MouseAction::MiddleClick,
                        PointerButton::Extra1 => MouseAction::Back,
                        PointerButton::Extra2 => MouseAction::Forward,
                    };
                    (
                        if *pressed {
                            StepAction::MouseDown(button)
                        } else {
                            StepAction::MouseUp(button)
                        },
                        *modifiers,
                    )
                }
                _ => continue,
            };
            reconcile(recording, mods, now_us)?;
            recording.recorder.push(action, now_us)?;
        }
        reconcile(recording, modifiers, now_us)?;
        Ok(())
    }
}
fn reconcile(recording: &mut Recording, mods: Modifiers, now_us: u64) -> Result<(), String> {
    for (before, after, code) in [
        (
            recording.modifiers.ctrl,
            mods.ctrl,
            razinux_core::workspace::ModifierKey::Control,
        ),
        (
            recording.modifiers.shift,
            mods.shift,
            razinux_core::workspace::ModifierKey::Shift,
        ),
        (
            recording.modifiers.alt,
            mods.alt,
            razinux_core::workspace::ModifierKey::Alt,
        ),
        (
            recording.modifiers.mac_cmd,
            mods.mac_cmd,
            razinux_core::workspace::ModifierKey::Meta,
        ),
    ] {
        if before != after {
            recording.recorder.push(
                if after {
                    StepAction::KeyDown(razinux_core::workspace::MacroKey::DesktopModifier(code))
                } else {
                    StepAction::KeyUp(razinux_core::workspace::MacroKey::DesktopModifier(code))
                },
                now_us,
            )?;
        }
    }
    recording.modifiers = mods;
    Ok(())
}
fn key_code(key: Key) -> String {
    let name = format!("{key:?}");
    if name.len() == 1 && name.as_bytes()[0].is_ascii_uppercase() {
        format!("Key{name}")
    } else if let Some(number) = name.strip_prefix("Num") {
        format!("Digit{number}")
    } else {
        name
    }
}
