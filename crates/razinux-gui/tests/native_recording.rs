use eframe::egui::{Event as Input, Key, Modifiers, Rect};
use razinux_core::{
    ProfileId,
    recording::{RecordingPhase, RecordingSource, RecordingStatus, StopTrigger},
    workspace::*,
};
use razinux_gui::{
    macro_editor::MacroEditor,
    recording_control::Control,
    recording_io::{Command, Event, RecordingIo},
};
use std::{cell::RefCell, collections::VecDeque, rc::Rc};

#[derive(Default)]
struct Port {
    events: VecDeque<Event>,
    commands: Vec<Command>,
    fail_queue: bool,
}
struct Io(Rc<RefCell<Port>>);
impl RecordingIo for Io {
    fn command(&mut self, command: Command) -> Result<(), String> {
        let mut port = self.0.borrow_mut();
        if port.fail_queue {
            return Err("queue unavailable".into());
        }
        port.commands.push(command);
        Ok(())
    }
    fn poll(&mut self) -> Option<Event> {
        self.0.borrow_mut().events.pop_front()
    }
}
fn fixture(
    new_macro: bool,
) -> (
    Control,
    Rc<RefCell<Port>>,
    MacroEditor,
    Workspace,
    ProfileId,
) {
    let workspace = razinux_gui::app::DesktopApp::demo().workspace;
    let mut editor = MacroEditor::default();
    editor.select(&workspace, workspace.macros[0].id).unwrap();
    let port = Rc::new(RefCell::new(Port::default()));
    let source = ProfileId::new_v4();
    port.borrow_mut()
        .events
        .push_back(Event::Catalogue(vec![RecordingSource {
            id: source,
            path: b"/dev/input/event-test".to_vec(),
            name: Some(b"Private fixture".to_vec()),
        }]));
    let mut control = Control::new(Box::new(Io(port.clone())), new_macro);
    control.poll(&mut editor, 10);
    (control, port, editor, workspace, source)
}
fn begin(
    control: &mut Control,
    editor: &mut MacroEditor,
    workspace: &Workspace,
    source: ProfileId,
) {
    control.select(source).unwrap();
    control.consent = true;
    control.start(editor, workspace, 100).unwrap();
}
fn status(id: ProfileId, phase: RecordingPhase, steps: u32) -> Event {
    Event::Status(RecordingStatus {
        id,
        phase,
        steps,
        reports: u64::from(steps),
        stop: StopTrigger::External {},
    })
}
fn steps() -> Vec<MacroStep> {
    vec![MacroStep {
        at_us: 10,
        action: StepAction::LinuxInputFrame(LinuxInputFrame {
            samples: vec![LinuxInputSample {
                at_us: 0,
                event: LinuxInputEvent::Relative {
                    axis: LinuxRelativeAxis::WheelHighResolution,
                    value: -17,
                },
            }],
        }),
    }]
}
#[test]
fn start_requires_current_source_and_explicit_consent_without_changing_the_draft() {
    let (mut control, port, mut editor, w, source) = fixture(false);
    let original = editor.draft.as_ref().unwrap().edited.clone();
    assert!(control.start(&mut editor, &w, 20).is_err());
    control.select(source).unwrap();
    assert!(control.start(&mut editor, &w, 30).is_err());
    assert!(control.select(ProfileId::new_v4()).is_err());
    assert_eq!(editor.draft.as_ref().unwrap().edited, original);
    assert!(port.borrow().commands.is_empty());
}
#[test]
fn native_waiting_locks_editor_and_ignores_focused_events_and_focus_loss() {
    let (mut control, port, mut editor, w, source) = fixture(false);
    let original = editor.draft.as_ref().unwrap().edited.clone();
    begin(&mut control, &mut editor, &w, source);
    assert!(control.active());
    assert!(editor.recording());
    assert!(editor.native_recording());
    assert!(!editor.native_recording_started());
    assert!(editor.select(&w, w.macros[1].id).is_err());
    let id = ProfileId::new_v4();
    port.borrow_mut()
        .events
        .push_back(status(id, RecordingPhase::Waiting, 0));
    control.poll(&mut editor, 1_000);
    editor
        .capture(
            &[
                Input::Key {
                    key: Key::A,
                    physical_key: Some(Key::A),
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                },
                Input::WindowFocused(false),
            ],
            Modifiers::NONE,
            2_000,
            false,
            false,
            Rect::EVERYTHING,
        )
        .unwrap();
    assert!(editor.recording());
    assert_eq!(editor.draft.as_ref().unwrap().edited, original);
    assert!(!editor.native_recording_started());
    port.borrow_mut()
        .events
        .push_back(status(id, RecordingPhase::Recording, 0));
    control.poll(&mut editor, 3_000);
    assert!(editor.native_recording_started());
    assert_eq!(editor.recording_started_us, 3_000);
    control.poll(&mut editor, 4_000);
    assert_eq!(editor.recording_started_us, 3_000);
}
#[test]
fn matching_completed_transfer_stages_exact_native_frames_without_saving() {
    let (mut control, port, mut editor, w, source) = fixture(false);
    let saved = editor.draft.as_ref().unwrap().saved.clone();
    begin(&mut control, &mut editor, &w, source);
    let id = ProfileId::new_v4();
    port.borrow_mut()
        .events
        .push_back(status(id, RecordingPhase::Recording, 1));
    control.poll(&mut editor, 200);
    control.stop().unwrap();
    port.borrow_mut().events.extend([
        status(id, RecordingPhase::Completed, 1),
        Event::Completed {
            recording: id,
            steps: steps(),
        },
        Event::Closed,
    ]);
    control.poll(&mut editor, 300);
    assert!(!control.active());
    assert!(!editor.recording());
    assert_eq!(editor.draft.as_ref().unwrap().edited.steps, steps());
    assert_eq!(editor.draft.as_ref().unwrap().saved, saved);
    assert!(editor.dirty());
    assert!(control.closed());
}
#[test]
fn cancelled_new_macro_restores_prior_selection_and_complete_draft() {
    let (mut control, port, mut editor, w, source) = fixture(true);
    let original = editor.draft.as_ref().unwrap().edited.clone();
    let saved = editor.draft.as_ref().unwrap().saved.clone();
    begin(&mut control, &mut editor, &w, source);
    assert_ne!(editor.selected, Some(original.id));
    control.cancel().unwrap();
    port.borrow_mut().events.push_back(Event::Cancelled);
    control.poll(&mut editor, 200);
    assert_eq!(editor.selected, Some(original.id));
    assert_eq!(editor.draft.as_ref().unwrap().edited, original);
    assert_eq!(editor.draft.as_ref().unwrap().saved, saved);
    assert!(!editor.recording());
}
#[test]
fn queue_failure_rolls_back_a_new_macro_before_returning() {
    let (mut control, port, mut editor, w, source) = fixture(true);
    let original = editor.draft.as_ref().unwrap().edited.clone();
    control.select(source).unwrap();
    control.consent = true;
    port.borrow_mut().fail_queue = true;
    assert!(control.start(&mut editor, &w, 100).is_err());
    assert_eq!(editor.draft.as_ref().unwrap().edited, original);
    assert!(!editor.recording());
}
#[test]
fn mismatched_or_unvalidated_completion_never_overwrites_prior_intent() {
    for kind in 0..4 {
        let (mut control, port, mut editor, w, source) = fixture(false);
        let original = editor.draft.as_ref().unwrap().edited.clone();
        begin(&mut control, &mut editor, &w, source);
        let id = ProfileId::new_v4();
        port.borrow_mut()
            .events
            .push_back(status(id, RecordingPhase::Recording, 1));
        control.poll(&mut editor, 200);
        control.stop().unwrap();
        if kind != 0 {
            port.borrow_mut()
                .events
                .push_back(status(id, RecordingPhase::Completed, 1));
        }
        let mut data = steps();
        if kind == 2
            && let StepAction::LinuxInputFrame(frame) = &mut data[0].action
        {
            frame.samples[0].at_us = 11;
        }
        if kind == 3 {
            data.clear();
        }
        port.borrow_mut().events.push_back(Event::Completed {
            recording: if kind == 1 { ProfileId::new_v4() } else { id },
            steps: data,
        });
        control.poll(&mut editor, 300);
        assert_eq!(
            editor.draft.as_ref().unwrap().edited,
            original,
            "case {kind}"
        );
        assert!(control.error.is_some(), "case {kind}");
        assert!(!editor.recording());
    }
}
#[test]
fn close_failure_and_late_completion_cannot_resurrect_cancelled_recording() {
    let (mut control, port, mut editor, w, source) = fixture(true);
    let original = editor.draft.as_ref().unwrap().edited.clone();
    begin(&mut control, &mut editor, &w, source);
    let id = ProfileId::new_v4();
    port.borrow_mut()
        .events
        .push_back(status(id, RecordingPhase::Recording, 1));
    control.poll(&mut editor, 200);
    control.close().unwrap();
    assert!(control.closing());
    port.borrow_mut().events.extend([
        status(id, RecordingPhase::Completed, 1),
        Event::Completed {
            recording: id,
            steps: steps(),
        },
        Event::Closed,
    ]);
    control.poll(&mut editor, 300);
    assert!(control.closed());
    assert!(!editor.recording());
    assert_eq!(editor.draft.as_ref().unwrap().edited, original);
}
#[test]
fn failed_or_prematurely_closed_worker_restores_new_macro_origin() {
    for event in [Event::Failed("source disappeared".into()), Event::Closed] {
        let (mut control, port, mut editor, w, source) = fixture(true);
        let original = editor.draft.as_ref().unwrap().edited.clone();
        begin(&mut control, &mut editor, &w, source);
        port.borrow_mut().events.push_back(event);
        control.poll(&mut editor, 200);
        assert_eq!(editor.draft.as_ref().unwrap().edited, original);
        assert!(!editor.recording());
        assert!(control.error.is_some());
    }
}
#[test]
fn refresh_retires_selection_and_consent_and_cannot_replace_an_active_epoch() {
    let (mut control, port, mut editor, w, source) = fixture(false);
    control.select(source).unwrap();
    control.consent = true;
    control.refresh().unwrap();
    assert!(control.loading);
    assert_eq!(control.selected, None);
    assert!(!control.consent);
    assert!(control.start(&mut editor, &w, 100).is_err());
    port.borrow_mut()
        .events
        .push_back(Event::Catalogue(vec![RecordingSource {
            id: source,
            path: b"/dev/input/event-test".to_vec(),
            name: None,
        }]));
    control.poll(&mut editor, 150);
    begin(&mut control, &mut editor, &w, source);
    assert!(control.refresh().is_err());
    assert!(control.select(source).is_err());
}
#[test]
fn regressing_or_changed_status_identity_rolls_back_without_accepting_late_data() {
    for wrong_identity in [false, true] {
        let (mut control, port, mut editor, w, source) = fixture(false);
        let original = editor.draft.as_ref().unwrap().edited.clone();
        begin(&mut control, &mut editor, &w, source);
        let id = ProfileId::new_v4();
        port.borrow_mut()
            .events
            .push_back(status(id, RecordingPhase::Recording, 1));
        control.poll(&mut editor, 200);
        port.borrow_mut().events.push_back(status(
            if wrong_identity {
                ProfileId::new_v4()
            } else {
                id
            },
            RecordingPhase::Waiting,
            0,
        ));
        control.poll(&mut editor, 300);
        assert!(control.error.is_some());
        assert!(!editor.recording());
        assert_eq!(editor.draft.as_ref().unwrap().edited, original);
        port.borrow_mut().events.extend([
            status(id, RecordingPhase::Completed, 1),
            Event::Completed {
                recording: id,
                steps: steps(),
            },
            Event::Closed,
        ]);
        control.poll(&mut editor, 400);
        assert_eq!(editor.draft.as_ref().unwrap().edited, original);
    }
}
#[test]
fn native_completion_rejects_toolkit_edges_unreleased_keys_and_the_reserved_stop_key() {
    for kind in 0..3 {
        let (mut control, port, mut editor, w, source) = fixture(false);
        let original = editor.draft.as_ref().unwrap().edited.clone();
        control.stop = StopTrigger::Key { code: 88 };
        begin(&mut control, &mut editor, &w, source);
        let id = ProfileId::new_v4();
        let mut data = match kind {
            0 => vec![MacroStep {
                at_us: 0,
                action: StepAction::KeyDown(MacroKey::DesktopPhysical("KeyA".into())),
            }],
            _ => vec![MacroStep {
                at_us: 0,
                action: StepAction::LinuxInputFrame(LinuxInputFrame {
                    samples: vec![LinuxInputSample {
                        at_us: 0,
                        event: LinuxInputEvent::Key {
                            code: if kind == 2 { 88 } else { 30 },
                            down: true,
                        },
                    }],
                }),
            }],
        };
        if kind == 2
            && let StepAction::LinuxInputFrame(frame) = &mut data[0].action
        {
            // Balance the reserved key so this case specifically catches
            // admission of the recording control, rather than a held lease.
            frame.samples.push(LinuxInputSample {
                at_us: 0,
                event: LinuxInputEvent::Key {
                    code: 88,
                    down: false,
                },
            });
        }
        port.borrow_mut()
            .events
            .push_back(Event::Status(RecordingStatus {
                id,
                phase: RecordingPhase::Recording,
                steps: 1,
                reports: 1,
                stop: StopTrigger::Key { code: 88 },
            }));
        control.poll(&mut editor, 200);
        port.borrow_mut().events.extend([
            Event::Status(RecordingStatus {
                id,
                phase: RecordingPhase::Completed,
                steps: 1,
                reports: 1,
                stop: StopTrigger::Key { code: 88 },
            }),
            Event::Completed {
                recording: id,
                steps: data,
            },
        ]);
        control.poll(&mut editor, 300);
        assert!(control.error.is_some(), "case {kind}");
        assert!(!editor.recording());
        assert_eq!(editor.draft.as_ref().unwrap().edited, original);
    }
}
#[test]
fn cancelling_new_recording_from_an_empty_editor_restores_empty_state() {
    let (mut control, port, mut editor, _w, source) = fixture(true);
    editor.draft = None;
    editor.selected = None;
    begin(&mut control, &mut editor, &Workspace::default(), source);
    assert!(editor.draft.is_some());
    control.cancel().unwrap();
    port.borrow_mut().events.push_back(Event::Cancelled);
    control.poll(&mut editor, 200);
    assert!(editor.draft.is_none());
    assert_eq!(editor.selected, None);
}
#[test]
fn source_change_requires_new_consent_and_dirty_drafts_survive_source_loss() {
    let (mut control, port, mut editor, w, source) = fixture(false);
    let second = ProfileId::new_v4();
    port.borrow_mut().events.push_back(Event::Catalogue(vec![
        RecordingSource {
            id: source,
            path: b"/dev/input/event-one".to_vec(),
            name: None,
        },
        RecordingSource {
            id: second,
            path: b"/dev/input/event-two".to_vec(),
            name: None,
        },
    ]));
    control.poll(&mut editor, 50);
    control.select(source).unwrap();
    control.consent = true;
    control.select(second).unwrap();
    assert!(!control.consent);
    editor.draft.as_mut().unwrap().edited.name = "Unsaved intent".into();
    editor.draft.as_mut().unwrap().edited.speed_pct = 175;
    let original = editor.draft.as_ref().unwrap().edited.clone();
    let saved = editor.draft.as_ref().unwrap().saved.clone();
    begin(&mut control, &mut editor, &w, second);
    port.borrow_mut()
        .events
        .push_back(Event::Failed("selected node was replaced".into()));
    control.poll(&mut editor, 200);
    assert_eq!(editor.draft.as_ref().unwrap().edited, original);
    assert_eq!(editor.draft.as_ref().unwrap().saved, saved);
    assert!(editor.dirty());
    assert!(!editor.recording());
}
#[test]
fn cancel_intent_survives_queue_failure_and_ignores_already_queued_completion() {
    let (mut control, port, mut editor, w, source) = fixture(true);
    let original = editor.draft.as_ref().unwrap().edited.clone();
    control.stop = StopTrigger::Key { code: 88 };
    begin(&mut control, &mut editor, &w, source);
    let id = ProfileId::new_v4();
    port.borrow_mut()
        .events
        .push_back(Event::Status(RecordingStatus {
            id,
            phase: RecordingPhase::Recording,
            steps: 1,
            reports: 1,
            stop: StopTrigger::Key { code: 88 },
        }));
    control.poll(&mut editor, 200);
    port.borrow_mut().events.extend([
        Event::Status(RecordingStatus {
            id,
            phase: RecordingPhase::Completed,
            steps: 1,
            reports: 1,
            stop: StopTrigger::Key { code: 88 },
        }),
        Event::Completed {
            recording: id,
            steps: steps(),
        },
        Event::Closed,
    ]);
    port.borrow_mut().fail_queue = true;
    assert!(control.cancel().is_err());
    control.poll(&mut editor, 300);
    assert_eq!(editor.selected, Some(original.id));
    assert_eq!(editor.draft.as_ref().unwrap().edited, original);
    assert!(!editor.recording());
    assert!(control.closed());
}
