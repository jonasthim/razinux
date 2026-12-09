use razinux_core::{macro_runtime::*, settings::MouseAction, workspace::*};
fn down(code: &str) -> StepAction {
    StepAction::KeyDown(razinux_core::workspace::MacroKey::DesktopPhysical(
        code.into(),
    ))
}
fn up(code: &str) -> StepAction {
    StepAction::KeyUp(razinux_core::workspace::MacroKey::DesktopPhysical(
        code.into(),
    ))
}
fn program(run: RunMode) -> Macro {
    Macro {
        id: razinux_core::ProfileId::new_v4(),
        name: "Example".into(),
        steps: vec![
            MacroStep {
                at_ms: 0,
                action: down("A"),
            },
            MacroStep {
                at_ms: 40,
                action: up("A"),
            },
            MacroStep {
                at_ms: 40,
                action: StepAction::Delay(120),
            },
            MacroStep {
                at_ms: 160,
                action: down("B"),
            },
        ],
        run,
        speed_pct: 100,
        keep_delays: true,
    }
}
#[derive(Default)]
struct Output {
    events: Vec<StepAction>,
    fail_once: Option<StepAction>,
}
impl MacroOutput for Output {
    fn emit(&mut self, action: &StepAction) -> Result<(), String> {
        if self.fail_once.as_ref() == Some(action) {
            self.fail_once = None;
            return Err("output failed".into());
        }
        self.events.push(action.clone());
        Ok(())
    }
}
#[test]
fn recorder_normalises_time_filters_repeats_and_unowned_releases_and_balances_stop() {
    let mut r = Recorder::new(100);
    assert!(!r.push(up("Enter"), 101).unwrap());
    assert!(r.push(down("Ctrl"), 120).unwrap());
    assert!(!r.push(down("Ctrl"), 125).unwrap());
    r.push(down("A"), 155).unwrap();
    r.push(up("A"), 180).unwrap();
    r.push(StepAction::MouseDown(MouseAction::Back), 190)
        .unwrap();
    let steps = r.finish(200).unwrap();
    assert_eq!(steps[0].at_ms, 0);
    assert_eq!(steps[1].at_ms, 35);
    assert_eq!(steps.len(), 6);
    assert_eq!(
        steps[4],
        MacroStep {
            at_ms: 80,
            action: up("Ctrl")
        }
    );
    assert_eq!(steps[5].action, StepAction::MouseUp(MouseAction::Back));
    assert!(r.push(down("B"), 210).is_err());
}
#[test]
fn recorder_errors_preserve_previous_input_and_leave_room_for_releases() {
    let mut r = Recorder::new(0);
    r.push(down("A"), 10).unwrap();
    let before = r.steps().to_vec();
    assert!(r.push(down("B"), 9).is_err());
    assert!(r.push(down("\n"), 20).is_err());
    assert!(
        r.push(StepAction::MouseDown(MouseAction::ScrollUp), 20)
            .is_err()
    );
    assert_eq!(r.steps(), before);
    let steps = r.finish(30).unwrap();
    assert_eq!(steps.last().unwrap().action, up("A"));
    let mut r = Recorder::new(0);
    for i in 0..MAX_RECORDED_STEPS / 2 {
        r.push(down("A"), i as u64).unwrap();
        r.push(up("A"), i as u64).unwrap();
    }
    assert!(r.push(down("B"), MAX_RECORDED_STEPS as u64).is_err());
    assert_eq!(
        r.finish(MAX_RECORDED_STEPS as u64).unwrap().len(),
        MAX_RECORDED_STEPS
    );
}
#[test]
fn once_uses_source_timing_and_releases_an_unbalanced_final_down() {
    let mut p = Player::new(program(RunMode::Once)).unwrap();
    let mut o = Output::default();
    p.trigger(true, 1000, &mut o).unwrap();
    p.poll(1000, &mut o).unwrap();
    assert_eq!(o.events, [down("A")]);
    p.poll(1039, &mut o).unwrap();
    assert_eq!(o.events.len(), 1);
    p.poll(1040, &mut o).unwrap();
    assert_eq!(o.events.last(), Some(&up("A")));
    p.poll(1160, &mut o).unwrap();
    assert_eq!(o.events, [down("A"), up("A"), down("B"), up("B")]);
    assert_eq!(p.state(), PlaybackState::Finished);
    p.poll(2000, &mut o).unwrap();
    assert_eq!(o.events.len(), 4);
}
#[test]
fn speed_and_delay_options_change_schedule_without_reordering_events() {
    let mut m = program(RunMode::Once);
    m.speed_pct = 200;
    let mut p = Player::new(m.clone()).unwrap();
    let mut o = Output::default();
    p.trigger(true, 0, &mut o).unwrap();
    p.poll(79, &mut o).unwrap();
    assert_eq!(o.events, [down("A"), up("A")]);
    p.poll(80, &mut o).unwrap();
    assert_eq!(p.state(), PlaybackState::Finished);
    m.keep_delays = false;
    let mut p = Player::new(m).unwrap();
    let mut o = Output::default();
    p.trigger(true, 0, &mut o).unwrap();
    p.poll(0, &mut o).unwrap();
    assert_eq!(o.events, [down("A"), up("A"), down("B"), up("B")]);
}
#[test]
fn held_repeats_until_release_and_toggle_uses_rising_edges() {
    let mut p = Player::new(program(RunMode::WhileHeld)).unwrap();
    let mut o = Output::default();
    p.trigger(true, 0, &mut o).unwrap();
    p.poll(0, &mut o).unwrap();
    p.trigger(false, 10, &mut o).unwrap();
    assert_eq!(o.events, [down("A"), up("A")]);
    assert_eq!(p.state(), PlaybackState::Finished);
    let mut p = Player::new(program(RunMode::Toggle)).unwrap();
    p.trigger(true, 0, &mut o).unwrap();
    p.poll(0, &mut o).unwrap();
    p.trigger(true, 1, &mut o).unwrap();
    assert_eq!(p.state(), PlaybackState::Running);
    p.trigger(false, 2, &mut o).unwrap();
    p.trigger(true, 3, &mut o).unwrap();
    assert_eq!(p.state(), PlaybackState::Finished);
    p.trigger(false, 4, &mut o).unwrap();
    p.trigger(true, 5, &mut o).unwrap();
    p.poll(165, &mut o).unwrap();
    assert_eq!(p.state(), PlaybackState::Running);
    p.cancel(&mut o).unwrap();
}
#[test]
fn cancellation_and_output_failure_stop_future_downs_and_retry_failed_releases() {
    let mut p = Player::new(program(RunMode::Once)).unwrap();
    let mut o = Output::default();
    p.trigger(true, 0, &mut o).unwrap();
    p.poll(0, &mut o).unwrap();
    o.fail_once = Some(up("A"));
    assert!(p.cancel(&mut o).is_err());
    assert_eq!(p.state(), PlaybackState::Stopping);
    p.poll(1000, &mut o).unwrap();
    assert_eq!(p.state(), PlaybackState::Finished);
    assert_eq!(o.events, [down("A"), up("A")]);
    let mut p = Player::new(program(RunMode::Once)).unwrap();
    let mut o = Output {
        fail_once: Some(down("A")),
        ..Default::default()
    };
    p.trigger(true, 0, &mut o).unwrap();
    assert!(p.poll(0, &mut o).is_err());
    p.poll(1000, &mut o).unwrap();
    assert!(!o.events.contains(&down("B")));
    assert_eq!(p.state(), PlaybackState::Finished);
}
#[test]
fn each_poll_is_bounded_and_late_polling_does_not_replay_missed_cycles() {
    let mut m = program(RunMode::Once);
    m.steps = (0..1000)
        .map(|i| MacroStep {
            at_ms: 0,
            action: if i % 2 == 0 { down("A") } else { up("A") },
        })
        .collect();
    let mut p = Player::new(m).unwrap();
    let mut o = Output::default();
    p.trigger(true, 0, &mut o).unwrap();
    p.poll(0, &mut o).unwrap();
    assert!(o.events.len() <= MAX_EVENTS_PER_POLL + MAX_HELD_INPUTS);
    while p.state() == PlaybackState::Running {
        p.poll(0, &mut o).unwrap();
    }
    assert_eq!(o.events.len(), 1000);
    let mut p = Player::new(program(RunMode::Toggle)).unwrap();
    let mut o = Output::default();
    p.trigger(true, 0, &mut o).unwrap();
    p.poll(1_000_000, &mut o).unwrap();
    assert!(o.events.len() <= 4);
    p.cancel(&mut o).unwrap();
}
#[test]
fn invalid_programs_and_nonmonotonic_time_are_explicit_errors() {
    let mut m = program(RunMode::Once);
    m.speed_pct = 0;
    assert!(Player::new(m).is_err());
    let mut p = Player::new(program(RunMode::Once)).unwrap();
    let mut o = Output::default();
    p.trigger(true, 100, &mut o).unwrap();
    assert!(p.poll(99, &mut o).is_err());
    p.cancel(&mut o).unwrap();
    assert_eq!(p.state(), PlaybackState::Finished);
}
#[test]
fn zero_duration_repeat_yields_until_the_next_millisecond() {
    let mut m = program(RunMode::Toggle);
    m.keep_delays = false;
    let mut p = Player::new(m).unwrap();
    let mut o = Output::default();
    p.trigger(true, 0, &mut o).unwrap();
    p.poll(0, &mut o).unwrap();
    let count = o.events.len();
    p.poll(0, &mut o).unwrap();
    assert_eq!(o.events.len(), count);
    p.poll(1, &mut o).unwrap();
    assert!(o.events.len() > count);
    p.cancel(&mut o).unwrap();
}
#[test]
fn clock_failure_stops_playback_and_a_long_recording_can_always_be_stopped() {
    let mut p = Player::new(program(RunMode::Once)).unwrap();
    let mut o = Output::default();
    p.trigger(true, 100, &mut o).unwrap();
    assert!(p.poll(99, &mut o).is_err());
    p.poll(1000, &mut o).unwrap();
    assert!(o.events.is_empty());
    let mut r = Recorder::new(0);
    r.push(down("A"), 0).unwrap();
    let steps = r.finish(u64::from(MAX_DURATION_MS) + 100).unwrap();
    assert_eq!(steps.last().unwrap().at_ms, MAX_DURATION_MS);
    assert_eq!(steps.last().unwrap().action, up("A"));
}
#[test]
fn stopping_after_a_clock_error_preserves_and_balances_the_last_valid_recording() {
    let mut r = Recorder::new(0);
    r.push(down("A"), 10).unwrap();
    assert!(r.push(down("B"), 9).is_err());
    let steps = r.finish(9).unwrap();
    assert_eq!(
        steps,
        vec![
            MacroStep {
                at_ms: 0,
                action: down("A")
            },
            MacroStep {
                at_ms: 0,
                action: up("A")
            }
        ]
    );
    assert!(r.push(down("B"), 20).is_err());
}
#[test]
fn structural_validation_enforces_the_same_owned_input_limit_as_playback() {
    let mut m = program(RunMode::Once);
    m.steps = (0..=MAX_HELD_INPUTS)
        .map(|i| MacroStep {
            at_ms: 0,
            action: down(&format!("Key{i}")),
        })
        .collect();
    assert!(m.validate().is_err());
    assert!(Player::new(m.clone()).is_err());
    m.steps.pop();
    m.validate().unwrap();
    Player::new(m).unwrap();
}
