//! Designed macro editor. All changes remain in the editor draft until Save.
use super::common::*;
use crate::{
    macro_editor::MacroEditor,
    ui::{
        icons::Icon,
        state::{DeviceSection, Route},
        theme::{self, FontRole, home as h, macros as p, metrics as m, shell as s},
        widgets as w,
    },
};
use eframe::egui::{self, Id, Pos2, Rect, Ui, Vec2};
use razinux_core::{
    ProfileId,
    device::Device,
    recording::{RecordingPhase, StopTrigger},
    settings::{Assignment, DeviceSettings, MouseAction},
    workspace::*,
};
mod dialogs;
mod playback;
pub mod recording;
mod table;
#[cfg(test)]
mod key_identity_tests {
    use super::*;
    #[test]
    fn step_form_roundtrips_all_identity_namespaces_without_relabeling() {
        for key in [
            MacroKey::LinuxEvdev(28),
            MacroKey::LinuxEvdev(96),
            MacroKey::DesktopPhysical("Enter".into()),
            MacroKey::DesktopLogical("Enter".into()),
            MacroKey::DesktopModifier(ModifierKey::Control),
        ] {
            let step = MacroStep {
                at_us: 42,
                action: StepAction::KeyDown(key),
            };
            assert_eq!(StepForm::new(0, step.clone()).step().unwrap(), step);
        }
    }
    #[test]
    fn linux_step_form_rejects_an_ambiguous_label_or_reserved_code() {
        for code in ["KeyA", "0", "768"] {
            let mut form = StepForm::new(
                0,
                MacroStep {
                    at_us: 0,
                    action: StepAction::KeyUp(MacroKey::LinuxEvdev(28)),
                },
            );
            form.code = code.into();
            assert!(form.step().is_err());
        }
    }
}
#[cfg(test)]
mod timing_tests {
    use super::*;
    #[test]
    fn milliseconds_roundtrip_exactly_without_float_or_extra_precision() {
        for (us, ms) in [
            (0, "0"),
            (1, "0.001"),
            (10_166, "10.166"),
            (120_000, "120"),
            (35_120, "35.12"),
            (MAX_DURATION_US, "86400000"),
        ] {
            assert_eq!(format_ms(us), ms);
            assert_eq!(parse_ms(ms).unwrap(), us);
            let step = MacroStep {
                at_us: us,
                action: StepAction::DelayUs(937_576),
            };
            let form = StepForm::new(0, step.clone());
            assert_eq!(form.at, ms);
            assert_eq!(form.duration, "937.576");
            assert_eq!(form.step().unwrap(), step);
        }
        for bad in [
            "",
            "-1",
            "+1",
            "1e3",
            "NaN",
            "inf",
            " 1",
            "1 ",
            "1.",
            ".1",
            "1.0001",
            "1.2.3",
            "86400000.001",
            "18446744073709551615",
        ] {
            assert!(parse_ms(bad).is_err(), "accepted {bad}");
        }
        assert_eq!(action_label(&StepAction::DelayUs(120_000)).1, "Wait 120 ms");
        assert_eq!(
            action_label(&StepAction::DelayUs(937_576)).1,
            "Wait 937.576 ms"
        );
    }
}
#[cfg(test)]
mod native_frame_tests {
    use super::*;
    fn original() -> MacroStep {
        MacroStep {
            at_us: 10_000,
            action: StepAction::LinuxInputFrame(LinuxInputFrame {
                samples: vec![
                    LinuxInputSample {
                        at_us: 0,
                        event: LinuxInputEvent::Relative {
                            axis: LinuxRelativeAxis::X,
                            value: 9,
                        },
                    },
                    LinuxInputSample {
                        at_us: 5_000,
                        event: LinuxInputEvent::Relative {
                            axis: LinuxRelativeAxis::WheelHighResolution,
                            value: -15,
                        },
                    },
                ],
            }),
        }
    }
    #[test]
    fn frame_form_shifts_every_sample_without_losing_its_group_or_values() {
        let source = original();
        let mut form = StepForm::new(0, source.clone());
        assert!(form.kind == StepKind::LinuxFrame);
        assert_eq!(form.step().unwrap(), source);
        form.at = "15".into();
        let shifted = form.step().unwrap();
        assert_eq!(shifted.at_us, 15_000);
        let StepAction::LinuxInputFrame(frame) = shifted.action else {
            panic!("frame lost")
        };
        assert_eq!(
            frame.samples.iter().map(|s| s.at_us).collect::<Vec<_>>(),
            [5_000, 10_000]
        );
        assert_eq!(
            frame.samples[1].event,
            LinuxInputEvent::Relative {
                axis: LinuxRelativeAxis::WheelHighResolution,
                value: -15
            }
        );
        form.at = "4".into();
        assert!(form.step().is_err());
        form.at = "10".into();
        assert_eq!(form.step().unwrap(), source);
        assert_eq!(
            action_label(&source.action),
            ("Linux frame", "2 samples".into())
        );
    }
    #[test]
    fn a_plain_step_form_cannot_invent_missing_native_frame_data() {
        let mut form = StepForm::new(
            0,
            MacroStep {
                at_us: 0,
                action: StepAction::DelayUs(0),
            },
        );
        form.kind = StepKind::LinuxFrame;
        assert!(form.step().is_err());
    }
}
#[derive(Default)]
pub struct PageState {
    pub dialog: Option<Dialog>,
    pub focus: bool,
    pub waiting: bool,
    pub native_enabled: bool,
    pub native_status: Option<razinux_core::recording::RecordingStatus>,
    pub native_test_feedback: Option<&'static str>,
}
fn native_phase(state: &PageState) -> RecordingPhase {
    state
        .native_status
        .as_ref()
        .map_or(RecordingPhase::Waiting, |s| s.phase)
}
fn native_sidebar(state: &PageState) -> &'static str {
    match native_phase(state) {
        RecordingPhase::Waiting => "Waiting",
        RecordingPhase::Recording => "Recording",
        RecordingPhase::Stopping => "Stopping",
        RecordingPhase::Completed => "Loading",
    }
}
fn native_help(state: &PageState) -> &'static str {
    match native_phase(state) {
        RecordingPhase::Waiting => {
            "Keep the source idle and release all keys and buttons. Waiting for recording admission."
        }
        RecordingPhase::Stopping => {
            "Finishing the selected recording. Wait for completion, or Cancel to discard."
        }
        RecordingPhase::Completed => {
            "Loading the completed recording into the draft. Cancel to discard."
        }
        RecordingPhase::Recording => {
            if state
                .native_status
                .as_ref()
                .is_some_and(|s| matches!(s.stop, StopTrigger::Key { .. }))
            {
                "Recording the selected global input source. Use Stop or the selected stop key to finish; Cancel to discard."
            } else {
                "Recording the selected global input source. Use Stop to finish, or Cancel to discard."
            }
        }
    }
}
pub enum Dialog {
    Step(StepForm),
    Delete(ProfileId),
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    KeyDown,
    KeyUp,
    MouseDown,
    MouseUp,
    Delay,
    LinuxFrame,
}
pub struct StepForm {
    pub index: usize,
    pub at: String,
    pub code: String,
    pub key_source: KeySource,
    pub duration: String,
    pub kind: StepKind,
    pub button: MouseAction,
    pub frame: Option<(u64, LinuxInputFrame)>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeySource {
    LinuxEvdev,
    DesktopPhysical,
    DesktopLogical,
    DesktopModifier,
}
impl KeySource {
    fn split(key: MacroKey) -> (Self, String) {
        match key {
            MacroKey::LinuxEvdev(code) => (Self::LinuxEvdev, code.to_string()),
            MacroKey::DesktopPhysical(code) => (Self::DesktopPhysical, code),
            MacroKey::DesktopLogical(code) => (Self::DesktopLogical, code),
            MacroKey::DesktopModifier(code) => (Self::DesktopModifier, format!("{code:?}")),
        }
    }
    fn key(self, code: &str) -> Result<MacroKey, String> {
        let key = match self {
            Self::LinuxEvdev => {
                MacroKey::LinuxEvdev(code.parse().map_err(|_| "Enter a numeric Linux key code")?)
            }
            Self::DesktopPhysical => MacroKey::DesktopPhysical(code.into()),
            Self::DesktopLogical => MacroKey::DesktopLogical(code.into()),
            Self::DesktopModifier => MacroKey::DesktopModifier(match code {
                "Control" => ModifierKey::Control,
                "Shift" => ModifierKey::Shift,
                "Alt" => ModifierKey::Alt,
                "Meta" => ModifierKey::Meta,
                _ => return Err("Choose Control, Shift, Alt or Meta".into()),
            }),
        };
        key.validate().map_err(|e| e.to_string())?;
        Ok(key)
    }
}
// Keep the handoff's millisecond fields while retaining exact integer microseconds.
fn format_ms(us: u64) -> String {
    let whole = us / 1000;
    if us.is_multiple_of(1000) {
        return whole.to_string();
    }
    let fraction = format!("{:03}", us % 1000);
    format!("{whole}.{}", fraction.trim_end_matches('0'))
}
fn parse_ms(text: &str) -> Result<u64, String> {
    let (whole, fraction) = text
        .split_once('.')
        .map_or((text, None), |(a, b)| (a, Some(b)));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let error =
        || "Enter milliseconds with at most three decimal places (maximum 24 hours)".to_owned();
    if !digits(whole) || fraction.is_some_and(|s| !digits(s) || s.len() > 3) {
        return Err(error());
    }
    let whole: u64 = whole.parse().map_err(|_| error())?;
    let fraction = fraction
        .map_or(Ok(0), |s| {
            s.parse::<u64>().map(|n| n * 10u64.pow(3 - s.len() as u32))
        })
        .map_err(|_| error())?;
    whole
        .checked_mul(1000)
        .and_then(|n| n.checked_add(fraction))
        .filter(|n| *n <= MAX_DURATION_US)
        .ok_or_else(error)
}
impl StepForm {
    pub fn new(index: usize, step: MacroStep) -> Self {
        let frame = match &step.action {
            StepAction::LinuxInputFrame(frame) => Some((step.at_us, frame.clone())),
            _ => None,
        };
        let (kind, code, button, duration) = match step.action {
            StepAction::KeyDown(k) => (StepKind::KeyDown, Some(k), MouseAction::LeftClick, 0),
            StepAction::KeyUp(k) => (StepKind::KeyUp, Some(k), MouseAction::LeftClick, 0),
            StepAction::MouseDown(b) => (StepKind::MouseDown, None, b, 0),
            StepAction::MouseUp(b) => (StepKind::MouseUp, None, b, 0),
            StepAction::DelayUs(us) => (StepKind::Delay, None, MouseAction::LeftClick, us),
            StepAction::LinuxInputFrame(_) => {
                (StepKind::LinuxFrame, None, MouseAction::LeftClick, 0)
            }
        };
        let (key_source, code) = code
            .map(KeySource::split)
            .unwrap_or((KeySource::DesktopPhysical, String::new()));
        Self {
            index,
            at: format_ms(step.at_us),
            code,
            key_source,
            duration: format_ms(duration),
            kind,
            button,
            frame,
        }
    }
    fn step(&self) -> Result<MacroStep, String> {
        let at_us = parse_ms(&self.at)?;
        let action = match self.kind {
            StepKind::KeyDown => StepAction::KeyDown(self.key_source.key(&self.code)?),
            StepKind::KeyUp => StepAction::KeyUp(self.key_source.key(&self.code)?),
            StepKind::MouseDown => StepAction::MouseDown(self.button),
            StepKind::MouseUp => StepAction::MouseUp(self.button),
            StepKind::Delay => StepAction::DelayUs(parse_ms(&self.duration)?),
            StepKind::LinuxFrame => {
                let (original, frame) = self
                    .frame
                    .as_ref()
                    .ok_or("Native frame data is unavailable")?;
                let mut shifted = frame.clone();
                for sample in &mut shifted.samples {
                    let at = i128::from(sample.at_us) + i128::from(at_us) - i128::from(*original);
                    sample.at_us = u64::try_from(at).map_err(
                        |_| "The frame would begin before zero or exceed its time limit",
                    )?;
                }
                shifted.validate(at_us, 0).map_err(|e| e.to_string())?;
                StepAction::LinuxInputFrame(shifted)
            }
        };
        Ok(MacroStep { at_us, action })
    }
}
#[derive(Clone)]
pub struct AssignmentTarget {
    pub route: Route,
    pub layer: usize,
    pub key: Option<String>,
    pub button: Option<usize>,
    pub detail: Option<String>,
}
pub enum Action {
    Select(ProfileId),
    New(bool),
    Record,
    StopRecord,
    CancelRecord,
    Test,
    StopTest,
    Save,
    Discard,
    Delete(ProfileId),
    Duplicate(ProfileId),
    Remove(usize),
    Replace(usize, MacroStep),
    Link(AssignmentTarget),
}
#[allow(clippy::too_many_arguments)] // The screen borrows the workspace, backend metadata and isolated draft/UI states.
pub fn show(
    ui: &mut Ui,
    content: Rect,
    workspace: &Workspace,
    devices: &[Device],
    editor: &mut MacroEditor,
    state: &mut PageState,
    interactive: bool,
) -> Vec<Action> {
    let mut actions = vec![];
    let locked = !interactive || state.dialog.is_some();
    let side = Rect::from_min_size(content.min, Vec2::new(theme::SIDE_PANE, content.height()));
    ui.painter()
        .rect_filled(side, egui::CornerRadius::ZERO, theme::CHROME);
    ui.painter().line_segment(
        [side.right_top(), side.right_bottom()],
        egui::Stroke::new(m::HAIRLINE, theme::LINE),
    );
    let inner = side.shrink(p::SIDE_PAD);
    label(
        ui,
        Id::unique("macros-title"),
        inner.min + Vec2::new(s::ZERO, p::TABLE_PAD_Y),
        "Macros",
        FontRole::SectionHeading,
    );
    let add = Rect::from_min_size(
        Pos2::new(inner.right() - theme::CONTROL_HEIGHT, inner.top()),
        Vec2::splat(theme::CONTROL_HEIGHT),
    );
    let new_button = w::button(
        ui,
        Id::unique("macro-new"),
        add,
        "+",
        w::ButtonKind::Normal,
        !locked && !editor.recording() && !editor.testing(),
    )
    .on_hover_text("New macro");
    new_button.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Button,
            !locked && !editor.recording() && !editor.testing(),
            "New macro",
        )
    });
    if new_button.clicked() {
        actions.push(Action::New(false));
    }
    let list = Rect::from_min_max(
        Pos2::new(inner.left(), side.top() + p::LIST_Y),
        Pos2::new(inner.right(), inner.bottom() - p::FOOTER_HEIGHT),
    );
    scope(ui, list, Id::unique("macro-list-scope"), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("macro-list")
            .show(ui, |ui| {
                let mut rows: Vec<_> = workspace
                    .macros
                    .iter()
                    .map(|v| (v.id, v.name.clone(), v.steps.len()))
                    .collect();
                if let Some(draft) = &editor.draft
                    && let Some(row) = rows.iter_mut().find(|(id, ..)| *id == draft.edited.id)
                {
                    row.1 = draft.edited.name.clone();
                    row.2 = draft.edited.steps.len();
                }
                if let Some(draft) = &editor.draft
                    && !rows.iter().any(|(id, ..)| *id == draft.edited.id)
                {
                    rows.insert(
                        0,
                        (
                            draft.edited.id,
                            draft.edited.name.clone(),
                            draft.edited.steps.len(),
                        ),
                    );
                }
                if rows.is_empty() {
                    ui.label(
                        egui::RichText::new("No macros yet.")
                            .font(FontRole::Hint.id())
                            .color(theme::MUTED),
                    );
                }
                for (id, name, count) in rows {
                    let (r, _) = ui.allocate_exact_size(
                        Vec2::new(list.width(), p::LIST_ROW),
                        egui::Sense::hover(),
                    );
                    let selected = editor.selected == Some(id);
                    if selected {
                        ui.painter()
                            .rect_filled(r, theme::RADIUS_CONTROL, theme::RAISED);
                    }
                    let response = w::interaction(
                        ui,
                        Id::unique(("macro-select", id)),
                        r,
                        &name,
                        !locked && !editor.recording() && !editor.testing(),
                    );
                    w::elided_label(
                        ui,
                        response.id.with("label"),
                        Rect::from_min_max(
                            r.min + Vec2::new(m::CARD_GAP, s::ZERO),
                            Pos2::new(r.right() - p::NUMBER_WIDTH, r.bottom()),
                        ),
                        &name,
                        if selected {
                            FontRole::BodyStrong
                        } else {
                            FontRole::Body
                        },
                        theme::TEXT,
                    );
                    let text = if selected && editor.recording() {
                        if editor.native_recording() {
                            native_sidebar(state)
                        } else {
                            "Recording"
                        }
                        .into()
                    } else {
                        format!("{count} steps")
                    };
                    let g = w::galley(
                        ui,
                        &text,
                        FontRole::Hint,
                        if selected && editor.recording() {
                            theme::DANGER
                        } else {
                            theme::FAINT
                        },
                    );
                    let pos = Pos2::new(
                        r.right() - m::CARD_GAP - g.size().x,
                        r.center().y - g.size().y / 2.,
                    );
                    w::accessible_galley(ui, response.id.with("count"), pos, g, theme::FAINT);
                    if response.clicked() {
                        actions.push(Action::Select(id));
                    }
                    if !locked && !editor.recording() && !editor.testing() {
                        response.context_menu(|ui| {
                            if ui.button("Duplicate").clicked() {
                                actions.push(Action::Duplicate(id));
                                ui.close();
                            }
                            if ui
                                .add_enabled(!editor.dirty(), egui::Button::new("Delete"))
                                .clicked()
                            {
                                state.dialog = Some(Dialog::Delete(id));
                                state.focus = true;
                                ui.close();
                            }
                        });
                    }
                    ui.add_space(p::LIST_GAP);
                }
            });
    });
    if !editor.recording() {
        paragraph(
            ui,
            Id::unique("macro-scope-note"),
            Rect::from_min_max(
                Pos2::new(inner.left(), inner.bottom() - p::FOOTER_HEIGHT),
                inner.max,
            ),
            if state.native_enabled {
                "Record from a selected input source. Test sends a saved macro to the focused app once."
            } else {
                "Recording is limited to this focused window. Test uses demonstration output."
            },
        );
    }
    let page = Rect::from_min_max(
        Pos2::new(side.right() + m::PAGE_PAD_X, content.top() + m::PAGE_PAD_Y),
        content.max - Vec2::new(m::PAGE_PAD_X, m::PAGE_PAD_Y),
    );
    if editor.draft.is_none() {
        empty(ui, page, interactive, &mut actions);
        return actions;
    }
    let recording = editor.recording();
    let testing = editor.testing();
    let name = Rect::from_min_size(page.min, Vec2::new(p::NAME_WIDTH, p::HEADER_HEIGHT));
    scope(ui, name, Id::unique("macro-name-scope"), |ui| {
        ui.add_enabled_ui(!locked && !testing && !editor.native_recording(), |ui| {
            ui.add_sized(
                name.size(),
                egui::TextEdit::singleline(
                    &mut editor.draft.as_mut().expect("draft exists").edited.name,
                )
                .id(Id::unique("macro-name"))
                .font(FontRole::MacroName.id()),
            );
        });
    });
    let steps = if recording {
        editor.recording_steps()
    } else {
        &editor.draft.as_ref().expect("draft exists").edited.steps
    };
    let duration = steps.last().map_or(0, |step| {
        step.at_us
            + if let StepAction::DelayUs(us) = step.action {
                us
            } else {
                0
            }
    });
    let badge = if editor.native_recording()
        && state
            .native_status
            .as_ref()
            .is_some_and(|s| s.phase == razinux_core::recording::RecordingPhase::Stopping)
    {
        "Stopping…".into()
    } else if editor.native_recording()
        && state
            .native_status
            .as_ref()
            .is_some_and(|s| s.phase == razinux_core::recording::RecordingPhase::Completed)
    {
        "Loading recording…".into()
    } else if editor.native_recording() && !editor.native_recording_started() {
        "Waiting for source".into()
    } else if recording {
        format!(
            "Recording · {:02}:{:02}",
            editor.now_us.saturating_sub(editor.recording_started_us) / 60_000_000,
            editor.now_us.saturating_sub(editor.recording_started_us) / 1_000_000 % 60
        )
    } else if state.native_enabled && testing {
        "Test in progress".into()
    } else {
        format!("{} steps · {} ms", steps.len(), format_ms(duration))
    };
    w::badge_at(
        ui,
        Id::unique("macro-state"),
        Pos2::new(
            name.right() + p::NAME_GAP,
            name.center().y - m::BADGE_HEIGHT / 2.,
        ),
        &badge,
        if recording {
            w::BadgeKind::Danger
        } else {
            w::BadgeKind::Muted
        },
    );
    let primary = if recording { "Stop" } else { "Record" };
    let primary_width = w::icon_text_width(ui, primary);
    let pr = Rect::from_min_size(
        Pos2::new(
            page.right() - primary_width,
            page.top() + (p::HEADER_HEIGHT - theme::CONTROL_HEIGHT) / 2.,
        ),
        Vec2::new(primary_width, theme::CONTROL_HEIGHT),
    );
    if w::icon_text_button(
        ui,
        Id::unique(if recording {
            "macro-stop"
        } else {
            "macro-record"
        }),
        pr,
        if recording { Icon::Stop } else { Icon::Record },
        primary,
        w::ButtonKind::Primary,
        !locked
            && !testing
            && (!editor.native_recording() || editor.native_recording_started())
            && !state.native_status.as_ref().is_some_and(|s| {
                matches!(
                    s.phase,
                    razinux_core::recording::RecordingPhase::Stopping
                        | razinux_core::recording::RecordingPhase::Completed
                )
            }),
    )
    .clicked()
    {
        actions.push(if recording {
            Action::StopRecord
        } else {
            Action::Record
        });
    }
    let secondary = if recording {
        "Cancel"
    } else if testing {
        "Stop test"
    } else {
        "Test"
    };
    let test_needs_saved_steps = editor.dirty() || steps.is_empty();
    let secondary_hint = if recording {
        "Discard the current recording."
    } else if testing {
        "Stop the current macro test."
    } else if !state.native_enabled {
        "Play one cycle into demonstration output."
    } else if editor.dirty() {
        "Save the macro before testing it."
    } else if steps.is_empty() {
        "Add a step before testing the macro."
    } else {
        "Run the saved macro once in the focused app after a three-second delay."
    };
    let sw = w::button_width(ui, secondary);
    let sr = Rect::from_min_size(
        Pos2::new(pr.left() - theme::GAP - sw, pr.top()),
        Vec2::new(sw, theme::CONTROL_HEIGHT),
    );
    if w::button(
        ui,
        Id::unique(if recording {
            "macro-cancel"
        } else {
            "macro-test"
        }),
        sr,
        secondary,
        if recording {
            w::ButtonKind::Ghost
        } else {
            w::ButtonKind::Normal
        },
        !locked && (recording || testing || !state.native_enabled || !test_needs_saved_steps),
    )
    .on_hover_text(secondary_hint)
    .on_disabled_hover_text(secondary_hint)
    .clicked()
    {
        actions.push(if recording {
            Action::CancelRecord
        } else if testing {
            Action::StopTest
        } else {
            Action::Test
        });
    }
    let body = Rect::from_min_max(
        page.min + Vec2::new(s::ZERO, p::HEADER_HEIGHT + theme::GAP),
        page.max,
    );
    scope(ui, body, Id::unique("macro-body"), |ui| {
        if locked {
            ui.disable();
        }
        egui::ScrollArea::vertical()
            .id_salt("macro-page-scroll")
            .show(ui, |ui| {
                render_body(ui, body, workspace, devices, editor, state, &mut actions)
            });
    });
    if state.dialog.is_some() {
        dialogs::show(ui, state, editor, interactive, &mut actions);
    }
    actions
}
#[allow(clippy::too_many_arguments)] // The scrolling body shares the screen's borrowed data and isolated editing states.
fn render_body(
    ui: &mut Ui,
    body: Rect,
    workspace: &Workspace,
    devices: &[Device],
    editor: &mut MacroEditor,
    state: &mut PageState,
    actions: &mut Vec<Action>,
) {
    let recording = editor.recording();
    let testing = editor.testing();
    if recording {
        let (banner, _) = ui.allocate_exact_size(
            Vec2::new(body.width(), p::BANNER_HEIGHT),
            egui::Sense::hover(),
        );
        ui.painter().rect(
            banner,
            theme::RADIUS_CONTROL,
            theme::accent_tint(ui),
            egui::Stroke::new(m::HAIRLINE, theme::accent(ui)),
            egui::StrokeKind::Inside,
        );
        Icon::Info.paint(
            ui,
            Rect::from_center_size(
                Pos2::new(banner.left() + p::SIDE_PAD, banner.center().y),
                Vec2::splat(theme::profiles::ICON_SIZE),
            ),
            theme::TEXT,
        );
        label(
            ui,
            Id::unique("macro-recording-help"),
            banner.min + Vec2::new(p::SIDE_PAD + theme::GAP + p::SIDE_PAD, p::SIDE_PAD),
            if editor.native_recording() {
                native_help(state)
            } else {
                "Press the keys and mouse buttons you want in the macro. Timing between them is recorded too."
            },
            FontRole::Body,
        );
        ui.add_space(theme::GAP);
    }
    let steps = if recording {
        editor.recording_steps()
    } else {
        &editor.draft.as_ref().expect("draft exists").edited.steps
    };
    let count = steps.len() + usize::from(recording);
    let height = (p::TABLE_PAD_Y * 2.
        + m::TABLE_HEADER
        + m::TABLE_ROW * count as f32
        + if recording {
            m::HAIRLINE * 2.
        } else {
            p::TABLE_FOOTER
        })
    .max(if recording {
        s::ZERO
    } else {
        p::PANEL_MIN_HEIGHT
    })
    .min(body.height());
    let table_width = if recording {
        body.width()
    } else {
        body.width() - p::PLAYBACK_WIDTH - theme::GAP
    };
    let (all, _) = ui.allocate_exact_size(Vec2::new(body.width(), height), egui::Sense::hover());
    let tr = Rect::from_min_size(all.min, Vec2::new(table_width, height));
    let progress = editor.native_recording().then(|| {
        state.native_status.as_ref().map_or_else(
            || "Waiting for source admission…".to_owned(),
            |s| {
                format!(
                    "{} reports · {} frames · steps appear after Stop",
                    s.reports, s.steps
                )
            },
        )
    });
    table::show(
        ui,
        tr,
        steps,
        recording,
        testing,
        progress.as_deref(),
        state,
        actions,
    );
    if !recording {
        let pr = Rect::from_min_max(Pos2::new(tr.right() + theme::GAP, all.top()), all.max);
        playback::show(ui, pr, workspace, devices, editor, actions);
    }
    ui.advance_cursor_after_rect(all);
    if let Some(error) = editor.error.as_deref() {
        ui.add_space(theme::GAP);
        ui.colored_label(theme::DANGER, error);
    } else if let Some(status) = state.native_test_feedback {
        ui.add_space(theme::GAP);
        ui.label(
            egui::RichText::new(status)
                .font(FontRole::Hint.id())
                .color(theme::MUTED),
        );
    }
    if editor.output.total > 0 && !recording {
        ui.add_space(theme::GAP);
        ui.label(
            egui::RichText::new(format!(
                "Demonstration output · {} events (last {})",
                editor.output.total,
                editor.output.events.len()
            ))
            .font(FontRole::SectionHeading.id()),
        );
        egui::ScrollArea::vertical()
            .id_salt("macro-output")
            .max_height(p::OUTPUT_MAX_HEIGHT)
            .show(ui, |ui| {
                for action in &editor.output.events {
                    ui.label(
                        egui::RichText::new(format!("{action:?}"))
                            .font(FontRole::Mono.id())
                            .color(theme::MUTED),
                    );
                }
            });
    }
}

fn empty(ui: &mut Ui, page: Rect, interactive: bool, actions: &mut Vec<Action>) {
    let top = page.center().y - h::EMPTY_HEIGHT / 2.;
    let x = page.center().x;
    let icon = Rect::from_min_size(
        Pos2::new(x - h::EMPTY_ICON / 2., top),
        Vec2::splat(h::EMPTY_ICON),
    );
    w::dashed_panel_at(ui, icon, h::EMPTY_RADIUS, theme::KEY_STROKE);
    Icon::Macros.paint(
        ui,
        Rect::from_center_size(icon.center(), Vec2::splat(h::EMPTY_ICON_SIZE)),
        theme::MUTED,
    );
    w::label_center(
        ui,
        Id::unique("macro-empty-title"),
        Pos2::new(x, top + h::EMPTY_TITLE + FontRole::EmptyTitle.size() / 2.),
        "Record your first macro",
        FontRole::EmptyTitle,
        theme::TEXT,
    );
    let g = w::centred_wrapped_galley(
        ui,
        "A macro replays a sequence of keys and clicks from one button. Record it once, then assign it to any mouse button or key.",
        FontRole::Body,
        theme::MUTED,
        h::EMPTY_WIDTH,
    );
    w::accessible_galley(
        ui,
        Id::unique("macro-empty-copy"),
        Pos2::new(x - g.size().x / 2., top + h::EMPTY_COPY),
        g,
        theme::MUTED,
    );
    let width = w::icon_text_width(ui, "Record a macro");
    let r = Rect::from_min_size(
        Pos2::new(x - width / 2., top + h::EMPTY_ACTIONS),
        Vec2::new(width, theme::CONTROL_HEIGHT),
    );
    if w::icon_text_button(
        ui,
        Id::unique("macro-first-record"),
        r,
        Icon::Record,
        "Record a macro",
        w::ButtonKind::Primary,
        interactive,
    )
    .clicked()
    {
        actions.push(Action::New(true));
    }
}
fn action_label(action: &StepAction) -> (&'static str, String) {
    match action {
        StepAction::KeyDown(k) => ("Key down", macro_key_label(k)),
        StepAction::KeyUp(k) => ("Key up", macro_key_label(k)),
        StepAction::MouseDown(b) => ("Mouse down", format!("{b:?}")),
        StepAction::MouseUp(b) => ("Mouse up", format!("{b:?}")),
        StepAction::DelayUs(us) => ("Delay", format!("Wait {} ms", format_ms(*us))),
        StepAction::LinuxInputFrame(frame) => {
            ("Linux frame", format!("{} samples", frame.samples.len()))
        }
    }
}
fn macro_key_label(key: &MacroKey) -> String {
    match key {
        MacroKey::LinuxEvdev(code) => format!("Linux key {code}"),
        MacroKey::DesktopPhysical(code) => key_label(code),
        MacroKey::DesktopLogical(code) => format!("{} (logical)", key_label(code)),
        MacroKey::DesktopModifier(code) => {
            format!("{} (modifier)", key_label(&format!("{code:?}")))
        }
    }
}
fn key_label(code: &str) -> String {
    if code == "Control" {
        return "Ctrl".into();
    }
    code.strip_prefix("Key")
        .or_else(|| code.strip_prefix("Digit"))
        .unwrap_or(code)
        .to_owned()
}
