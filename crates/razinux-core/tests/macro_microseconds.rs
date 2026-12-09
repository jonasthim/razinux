use razinux_core::{macro_runtime::*, workspace::*};

fn key(down: bool) -> StepAction {
    let key = MacroKey::LinuxEvdev(28);
    if down {
        StepAction::KeyDown(key)
    } else {
        StepAction::KeyUp(key)
    }
}
#[derive(Default)]
struct Output(Vec<StepAction>);
impl MacroOutput for Output {
    fn emit(&mut self, action: &StepAction) -> Result<(), String> {
        self.0.push(action.clone());
        Ok(())
    }
}
fn program(run: RunMode) -> Macro {
    Macro {
        id: uuid::Uuid::new_v4(),
        name: "Exact timing".into(),
        steps: vec![
            MacroStep {
                at_us: 0,
                action: key(true),
            },
            MacroStep {
                at_us: 10_166,
                action: key(false),
            },
            MacroStep {
                at_us: 10_166,
                action: StepAction::DelayUs(937_576),
            },
        ],
        run,
        speed_pct: 100,
        keep_delays: true,
    }
}
#[test]
fn recorder_preserves_microseconds_and_fractional_stop_release() {
    let mut r = Recorder::new(1_000_000);
    r.push(key(true), 1_000_123).unwrap();
    r.push(key(false), 1_010_289).unwrap();
    r.push(key(true), 1_947_865).unwrap();
    let steps = r.finish(1_948_000).unwrap();
    assert_eq!(
        steps.iter().map(|s| s.at_us).collect::<Vec<_>>(),
        [0, 10_166, 947_742, 947_877]
    );
    assert_eq!(steps[3].action, key(false));
}
#[test]
fn playback_never_emits_a_fractional_event_early_and_scales_integer_microseconds() {
    for (speed, release, finish) in [(100, 10_166, 947_742), (200, 5_083, 473_871)] {
        let mut m = program(RunMode::Once);
        m.speed_pct = speed;
        let mut p = Player::new(m).unwrap();
        let mut o = Output::default();
        p.trigger(true, 5_000_007, &mut o).unwrap();
        p.poll(5_000_007 + release - 1, &mut o).unwrap();
        assert_eq!(o.0, [key(true)]);
        p.poll(5_000_007 + release, &mut o).unwrap();
        assert_eq!(o.0, [key(true), key(false)]);
        p.poll(5_000_007 + finish - 1, &mut o).unwrap();
        assert_eq!(p.state(), PlaybackState::Running);
        p.poll(5_000_007 + finish, &mut o).unwrap();
        assert_eq!(p.state(), PlaybackState::Finished);
    }
}
#[test]
fn microsecond_payload_has_explicit_units_and_checks_full_24_hour_boundary() {
    let mut m = program(RunMode::Once);
    let json = serde_json::to_value(&m).unwrap();
    assert_eq!(json["steps"][1]["at_us"], 10_166);
    assert_eq!(json["steps"][2]["action"]["DelayUs"], 937_576);
    assert!(json["steps"][1].get("at_ms").is_none());
    assert_eq!(serde_json::from_value::<Macro>(json).unwrap(), m);
    m.steps = vec![MacroStep {
        at_us: MAX_DURATION_US - 1,
        action: StepAction::DelayUs(1),
    }];
    m.validate().unwrap();
    m.steps[0].action = StepAction::DelayUs(2);
    assert!(m.validate().is_err());
    m.steps[0].action = StepAction::DelayUs(u64::MAX);
    assert!(m.validate().is_err());
}
#[test]
fn unrepresentable_start_or_repeat_horizon_errors_without_replaying() {
    let mut p = Player::new(program(RunMode::Once)).unwrap();
    let mut o = Output::default();
    assert!(p.trigger(true, u64::MAX - 1, &mut o).is_err());
    assert_ne!(p.state(), PlaybackState::Running);
    assert!(o.0.is_empty());
    let mut m = program(RunMode::Toggle);
    m.keep_delays = false;
    let mut p = Player::new(m).unwrap();
    p.trigger(true, u64::MAX - 2000, &mut o).unwrap();
    p.poll(u64::MAX - 2000, &mut o).unwrap();
    assert!(p.poll(u64::MAX, &mut o).is_err());
    let count = o.0.len();
    p.poll(u64::MAX, &mut o).unwrap();
    assert_eq!(o.0.len(), count);
    assert_ne!(p.state(), PlaybackState::Running);
}
