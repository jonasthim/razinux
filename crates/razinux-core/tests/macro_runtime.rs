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
                at_us: 0,
                action: down("A"),
            },
            MacroStep {
                at_us: 40_000,
                action: up("A"),
            },
            MacroStep {
                at_us: 40_000,
                action: StepAction::DelayUs(120_000),
            },
            MacroStep {
                at_us: 160_000,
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
    let mut r = Recorder::new(100_000);
    assert!(!r.push(up("Enter"), 101_000).unwrap());
    assert!(r.push(down("Ctrl"), 120_000).unwrap());
    assert!(!r.push(down("Ctrl"), 125_000).unwrap());
    r.push(down("A"), 155_000).unwrap();
    r.push(up("A"), 180_000).unwrap();
    r.push(StepAction::MouseDown(MouseAction::Back), 190_000)
        .unwrap();
    let steps = r.finish(200_000).unwrap();
    assert_eq!(steps[0].at_us, 0);
    assert_eq!(steps[1].at_us, 35_000);
    assert_eq!(steps.len(), 6);
    assert_eq!(
        steps[4],
        MacroStep {
            at_us: 80_000,
            action: up("Ctrl")
        }
    );
    assert_eq!(steps[5].action, StepAction::MouseUp(MouseAction::Back));
    assert!(r.push(down("B"), 210_000).is_err());
}
#[test]
fn recorder_errors_preserve_previous_input_and_leave_room_for_releases() {
    let mut r = Recorder::new(0);
    r.push(down("A"), 10_000).unwrap();
    let before = r.steps().to_vec();
    assert!(r.push(down("B"), 9_000).is_err());
    assert!(r.push(down("\n"), 20_000).is_err());
    assert!(
        r.push(StepAction::MouseDown(MouseAction::ScrollUp), 20_000)
            .is_err()
    );
    assert_eq!(r.steps(), before);
    let steps = r.finish(30_000).unwrap();
    assert_eq!(steps.last().unwrap().action, up("A"));
    let mut r = Recorder::new(0);
    for i in 0..MAX_RECORDED_STEPS / 2 {
        r.push(down("A"), (i as u64) * 1000).unwrap();
        r.push(up("A"), (i as u64) * 1000).unwrap();
    }
    assert!(
        r.push(down("B"), (MAX_RECORDED_STEPS as u64) * 1000)
            .is_err()
    );
    assert_eq!(
        r.finish((MAX_RECORDED_STEPS as u64) * 1000).unwrap().len(),
        MAX_RECORDED_STEPS
    );
}
#[test]
fn once_uses_source_timing_and_releases_an_unbalanced_final_down() {
    let mut p = Player::new(program(RunMode::Once)).unwrap();
    let mut o = Output::default();
    p.trigger(true, 1_000_000, &mut o).unwrap();
    p.poll(1_000_000, &mut o).unwrap();
    assert_eq!(o.events, [down("A")]);
    p.poll(1_039_000, &mut o).unwrap();
    assert_eq!(o.events.len(), 1);
    p.poll(1_040_000, &mut o).unwrap();
    assert_eq!(o.events.last(), Some(&up("A")));
    p.poll(1_160_000, &mut o).unwrap();
    assert_eq!(o.events, [down("A"), up("A"), down("B"), up("B")]);
    assert_eq!(p.state(), PlaybackState::Finished);
    p.poll(2_000_000, &mut o).unwrap();
    assert_eq!(o.events.len(), 4);
}
#[test]
fn speed_and_delay_options_change_schedule_without_reordering_events() {
    let mut m = program(RunMode::Once);
    m.speed_pct = 200;
    let mut p = Player::new(m.clone()).unwrap();
    let mut o = Output::default();
    p.trigger(true, 0, &mut o).unwrap();
    p.poll(79_000, &mut o).unwrap();
    assert_eq!(o.events, [down("A"), up("A")]);
    p.poll(80_000, &mut o).unwrap();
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
    p.trigger(false, 10_000, &mut o).unwrap();
    assert_eq!(o.events, [down("A"), up("A")]);
    assert_eq!(p.state(), PlaybackState::Finished);
    let mut p = Player::new(program(RunMode::Toggle)).unwrap();
    p.trigger(true, 0, &mut o).unwrap();
    p.poll(0, &mut o).unwrap();
    p.trigger(true, 1_000, &mut o).unwrap();
    assert_eq!(p.state(), PlaybackState::Running);
    p.trigger(false, 2_000, &mut o).unwrap();
    p.trigger(true, 3_000, &mut o).unwrap();
    assert_eq!(p.state(), PlaybackState::Finished);
    p.trigger(false, 4_000, &mut o).unwrap();
    p.trigger(true, 5_000, &mut o).unwrap();
    p.poll(165_000, &mut o).unwrap();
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
    p.poll(1_000_000, &mut o).unwrap();
    assert_eq!(p.state(), PlaybackState::Finished);
    assert_eq!(o.events, [down("A"), up("A")]);
    let mut p = Player::new(program(RunMode::Once)).unwrap();
    let mut o = Output {
        fail_once: Some(down("A")),
        ..Default::default()
    };
    p.trigger(true, 0, &mut o).unwrap();
    assert!(p.poll(0, &mut o).is_err());
    p.poll(1_000_000, &mut o).unwrap();
    assert!(!o.events.contains(&down("B")));
    assert_eq!(p.state(), PlaybackState::Finished);
}
#[test]
fn each_poll_is_bounded_and_late_polling_does_not_replay_missed_cycles() {
    let mut m = program(RunMode::Once);
    m.steps = (0..1000)
        .map(|i| MacroStep {
            at_us: 0,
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
    p.poll(1_000_000_000, &mut o).unwrap();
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
    p.trigger(true, 100_000, &mut o).unwrap();
    assert!(p.poll(99_000, &mut o).is_err());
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
    p.poll(1_000, &mut o).unwrap();
    assert!(o.events.len() > count);
    p.cancel(&mut o).unwrap();
}
#[test]
fn clock_failure_stops_playback_and_a_long_recording_can_always_be_stopped() {
    let mut p = Player::new(program(RunMode::Once)).unwrap();
    let mut o = Output::default();
    p.trigger(true, 100_000, &mut o).unwrap();
    assert!(p.poll(99_000, &mut o).is_err());
    p.poll(1_000_000, &mut o).unwrap();
    assert!(o.events.is_empty());
    let mut r = Recorder::new(0);
    r.push(down("A"), 0).unwrap();
    let steps = r.finish(MAX_DURATION_US + 100).unwrap();
    assert_eq!(steps.last().unwrap().at_us, MAX_DURATION_US);
    assert_eq!(steps.last().unwrap().action, up("A"));
}
#[test]
fn stopping_after_a_clock_error_preserves_and_balances_the_last_valid_recording() {
    let mut r = Recorder::new(0);
    r.push(down("A"), 10_000).unwrap();
    assert!(r.push(down("B"), 9_000).is_err());
    let steps = r.finish(9_000).unwrap();
    assert_eq!(
        steps,
        vec![
            MacroStep {
                at_us: 0,
                action: down("A")
            },
            MacroStep {
                at_us: 0,
                action: up("A")
            }
        ]
    );
    assert!(r.push(down("B"), 20_000).is_err());
}
#[test]
fn structural_validation_enforces_the_same_owned_input_limit_as_playback() {
    let mut m = program(RunMode::Once);
    m.steps = (0..=MAX_HELD_INPUTS)
        .map(|i| MacroStep {
            at_us: 0,
            action: down(&format!("Key{i}")),
        })
        .collect();
    assert!(m.validate().is_err());
    assert!(Player::new(m.clone()).is_err());
    m.steps.pop();
    m.validate().unwrap();
    Player::new(m).unwrap();
}

#[test]
fn a_regressed_clock_cannot_block_owned_release_retries() {
    for through_trigger in [false, true] {
        let mut p = Player::new(program(RunMode::Once)).unwrap();
        let mut o = Output::default();
        p.trigger(true, 100_000, &mut o).unwrap();
        p.poll(100_000, &mut o).unwrap();
        assert_eq!(o.events, [down("A")]);
        assert_eq!(
            p.poll(90_000, &mut o).unwrap_err(),
            "Playback time moved backwards"
        );
        o.fail_once = Some(up("A"));
        let retry = |p: &mut Player, o: &mut Output, now| {
            if through_trigger {
                p.trigger(false, now, o)
            } else {
                p.poll(now, o).map(|_| ())
            }
        };
        assert_eq!(retry(&mut p, &mut o, 90_001).unwrap_err(), "output failed");
        assert_eq!(p.state(), PlaybackState::Stopping);
        retry(&mut p, &mut o, 90_002).unwrap();
        assert_eq!(p.state(), PlaybackState::Finished);
        assert_eq!(o.events, [down("A"), up("A")]);
    }
}
