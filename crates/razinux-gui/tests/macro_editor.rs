use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect};
use razinux_core::{settings::MouseAction, workspace::*};
use razinux_gui::macro_editor::MacroEditor;
fn workspace() -> Workspace {
    razinux_gui::app::DesktopApp::demo().workspace
}
#[test]
fn editor_keeps_edits_as_drafts_and_locks_selection_while_dirty_or_recording() {
    let w = workspace();
    let mut e = MacroEditor::default();
    e.select(&w, w.macros[0].id).unwrap();
    e.draft.as_mut().unwrap().edited.name = "Edited".into();
    assert!(e.dirty());
    assert!(e.select(&w, w.macros[1].id).is_err());
    assert_eq!(w.macros[0].name, "Quick buy");
    e.discard(&w).unwrap();
    assert!(!e.dirty());
    e.record(0).unwrap();
    assert!(e.select(&w, w.macros[1].id).is_err());
    e.cancel_recording();
    assert!(!e.dirty());
    e.new_macro(&w, 0, false).unwrap();
    assert!(e.dirty());
}
#[test]
fn actual_focused_events_capture_chords_mouse_and_timing_but_exclude_controls() {
    let w = workspace();
    let mut e = MacroEditor::default();
    e.select(&w, w.macros[0].id).unwrap();
    e.record(0).unwrap();
    let region = Rect::from_min_max(Pos2::new(300., 180.), Pos2::new(1200., 700.));
    let mods = Modifiers {
        ctrl: true,
        shift: true,
        ..Modifiers::NONE
    };
    let key = |pressed| Event::Key {
        key: Key::S,
        physical_key: Some(Key::S),
        pressed,
        repeat: false,
        modifiers: mods,
    };
    e.capture(&[key(true)], mods, 10_000, true, false, region)
        .unwrap();
    e.capture(&[key(false)], mods, 45_000, true, false, region)
        .unwrap();
    e.capture(
        &[Event::PointerButton {
            pos: Pos2::new(500., 300.),
            button: PointerButton::Extra1,
            pressed: true,
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
        80_000,
        true,
        false,
        region,
    )
    .unwrap();
    e.capture(
        &[Event::PointerButton {
            pos: Pos2::new(1180., 90.),
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
        90_000,
        true,
        false,
        region,
    )
    .unwrap();
    e.capture(&[], Modifiers::NONE, 100_000, false, false, region)
        .unwrap();
    assert!(!e.recording());
    let steps = &e.draft.as_ref().unwrap().edited.steps;
    assert_eq!(
        steps[0].action,
        StepAction::KeyDown(razinux_core::workspace::MacroKey::DesktopModifier(
            razinux_core::workspace::ModifierKey::Control
        ))
    );
    assert_eq!(
        steps[2].action,
        StepAction::KeyDown(razinux_core::workspace::MacroKey::DesktopPhysical(
            "KeyS".into()
        ))
    );
    assert_eq!(steps[3].at_us, 35_000);
    assert!(
        steps
            .iter()
            .any(|s| s.action == StepAction::MouseDown(MouseAction::Back))
    );
    assert!(
        !steps
            .iter()
            .any(|s| s.action == StepAction::MouseDown(MouseAction::LeftClick))
    );
    assert_eq!(
        steps.last().unwrap().action,
        StepAction::MouseUp(MouseAction::Back)
    );
    assert!(e.dirty());
}
#[test]
fn recorder_controls_are_not_inputs_cancel_restores_steps_and_bad_step_edits_are_atomic() {
    let w = workspace();
    let mut e = MacroEditor::default();
    e.select(&w, w.macros[0].id).unwrap();
    let original = e.draft.as_ref().unwrap().edited.clone();
    e.record(0).unwrap();
    e.capture(
        &[Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        Modifiers::NONE,
        5_000,
        true,
        true,
        Rect::EVERYTHING,
    )
    .unwrap();
    e.stop_recording(10_000).unwrap();
    assert!(e.draft.as_ref().unwrap().edited.steps.is_empty());
    e.discard(&w).unwrap();
    e.record(20_000).unwrap();
    e.cancel_recording();
    assert_eq!(e.draft.as_ref().unwrap().edited, original);
    assert!(
        e.replace_step(
            0,
            MacroStep {
                at_us: 500_000,
                action: StepAction::KeyDown(razinux_core::workspace::MacroKey::DesktopPhysical(
                    "A".into()
                ))
            }
        )
        .is_err()
    );
    assert_eq!(e.draft.as_ref().unwrap().edited, original);
    e.remove_step(2).unwrap();
    assert_eq!(e.draft.as_ref().unwrap().edited.steps.len(), 5);
}
#[test]
fn test_playback_is_bounded_demo_output_and_stops_cleanly_on_navigation() {
    let w = workspace();
    let mut e = MacroEditor::default();
    e.select(&w, w.macros[0].id).unwrap();
    e.test_once(0).unwrap();
    e.poll_test(0).unwrap();
    assert!(e.testing());
    assert_eq!(e.output.events.len(), 1);
    e.stop_test().unwrap();
    assert!(!e.testing());
    assert_eq!(
        e.output.events.back().unwrap(),
        &StepAction::KeyUp(razinux_core::workspace::MacroKey::DesktopPhysical(
            "KeyB".into()
        ))
    );
    assert!(!e.dirty());
}
#[test]
fn cancelling_record_a_new_macro_restores_the_previous_selection_or_empty_state() {
    let mut e = MacroEditor::default();
    e.new_macro(&Workspace::default(), 0, true).unwrap();
    e.cancel_recording();
    assert!(e.draft.is_none());
    assert_eq!(e.selected, None);
    let w = workspace();
    e.select(&w, w.macros[0].id).unwrap();
    e.new_macro(&w, 10_000, true).unwrap();
    e.cancel_recording();
    assert_eq!(e.selected, Some(w.macros[0].id));
    assert!(!e.dirty());
    assert_eq!(e.draft.as_ref().unwrap().edited, w.macros[0]);
}
#[test]
fn a_coalesced_focus_loss_stops_recording_and_playback_before_regained_input() {
    let w = workspace();
    let mut e = MacroEditor::default();
    e.select(&w, w.macros[0].id).unwrap();
    e.record(0).unwrap();
    let key = |key| Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    e.capture(
        &[
            key(Key::A),
            Event::WindowFocused(false),
            Event::WindowFocused(true),
            key(Key::B),
        ],
        Modifiers::NONE,
        10_000,
        true,
        false,
        Rect::EVERYTHING,
    )
    .unwrap();
    assert!(!e.recording());
    let steps = &e.draft.as_ref().unwrap().edited.steps;
    assert_eq!(steps.len(), 2);
    assert_eq!(
        steps[0].action,
        StepAction::KeyDown(razinux_core::workspace::MacroKey::DesktopPhysical(
            "KeyA".into()
        ))
    );
    assert_eq!(
        steps[1].action,
        StepAction::KeyUp(razinux_core::workspace::MacroKey::DesktopPhysical(
            "KeyA".into()
        ))
    );
    e.discard(&w).unwrap();
    e.test_once(20_000).unwrap();
    e.poll_test(20_000).unwrap();
    e.capture(
        &[Event::WindowFocused(false), Event::WindowFocused(true)],
        Modifiers::NONE,
        1_000_000,
        true,
        false,
        Rect::EVERYTHING,
    )
    .unwrap();
    assert!(!e.testing());
    assert_eq!(e.output.total, 2);
    assert_eq!(
        e.output.events.back().unwrap(),
        &StepAction::KeyUp(razinux_core::workspace::MacroKey::DesktopPhysical(
            "KeyB".into()
        ))
    );
}
#[test]
fn native_frame_demonstration_preserves_grouped_input_and_source_times() {
    use razinux_core::workspace::{
        LinuxInputEvent, LinuxInputFrame, LinuxInputSample, LinuxRelativeAxis,
    };
    let mut w = workspace();
    let action = StepAction::LinuxInputFrame(LinuxInputFrame {
        samples: vec![
            LinuxInputSample {
                at_us: 0,
                event: LinuxInputEvent::Relative {
                    axis: LinuxRelativeAxis::X,
                    value: 7,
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
    });
    w.macros[0].steps = vec![MacroStep {
        at_us: 10_000,
        action: action.clone(),
    }];
    let mut e = MacroEditor::default();
    e.select(&w, w.macros[0].id).unwrap();
    e.test_once(0).unwrap();
    e.poll_test(9_999).unwrap();
    assert_eq!(e.output.total, 0);
    e.poll_test(10_000).unwrap();
    assert_eq!(e.output.total, 1);
    assert_eq!(e.output.events.front(), Some(&action));
    assert!(!e.testing());
    assert!(!e.dirty());
    assert_eq!(e.draft.as_ref().unwrap().edited.steps, w.macros[0].steps);
}
